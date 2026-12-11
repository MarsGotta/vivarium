//! SQLite cache writes bypass the version queue. The cache can always be regenerated.

use std::{io, os::fd::AsFd, path::Path};

use rusqlite::{Connection, OpenFlags, OptionalExtension, params};

use crate::index::{Edge, IndexedCraft};

use super::{Directory, create_new, git::Git, hash, write_stamped};

const FILE: &str = ".vivarium/index.sqlite";
const SUFFIXES: [&str; 4] = ["", "-journal", "-wal", "-shm"];
const EXCLUDE: &str = ".git/info/exclude";
const RULE: &[u8] = b"**/.vivarium/index.sqlite*";

pub(super) fn is_cache_file(path: &Path) -> bool {
    path.to_str()
        .and_then(|path| path.strip_prefix(FILE))
        .is_some_and(|suffix| SUFFIXES.contains(&suffix))
}

pub(crate) struct Cache(Connection);

impl Cache {
    pub(crate) fn open(space: &Path, work: &Directory) -> Option<Self> {
        Self::open_checked(space, work).ok()
    }

    fn open_checked(space: &Path, work: &Directory) -> io::Result<Self> {
        exclude_cache(space, work.path())?;
        let file = Path::new(FILE);
        let _parent = work.parent_of(file, true)?;
        if !work.is_current() {
            return Err(io::Error::other("the work moved"));
        }
        let db = Connection::open_with_flags(
            work.path().join(file),
            OpenFlags::default() | OpenFlags::SQLITE_OPEN_NOFOLLOW,
        )
        .map_err(io::Error::other)?;
        db.execute_batch(
            "PRAGMA trusted_schema = OFF;
             CREATE TABLE IF NOT EXISTS appearance_cache (
                 branch TEXT PRIMARY KEY, fingerprint TEXT NOT NULL, edges TEXT NOT NULL
             ) STRICT;
             CREATE TABLE IF NOT EXISTS declared_cache (
                 singleton INTEGER PRIMARY KEY CHECK (singleton = 1),
                 fingerprint TEXT NOT NULL, graph TEXT NOT NULL
             ) STRICT;
             CREATE TABLE IF NOT EXISTS craft_cache (
                 branch TEXT PRIMARY KEY, fingerprint TEXT NOT NULL, craft TEXT NOT NULL
             ) STRICT;",
        )
        .map_err(io::Error::other)?;
        Ok(Self(db))
    }

    pub(crate) fn read_declared<T: serde::de::DeserializeOwned>(
        &self,
        fingerprint: &str,
    ) -> Option<T> {
        let graph: String = self
            .0
            .query_row(
                "SELECT graph FROM declared_cache WHERE singleton = 1 AND fingerprint = ?1",
                [fingerprint],
                |row| row.get(0),
            )
            .ok()?;
        serde_json::from_str(&graph).ok()
    }

    pub(crate) fn replace_declared(&self, fingerprint: &str, graph: &impl serde::Serialize) {
        if let Ok(encoded) = serde_json::to_string(graph) {
            let _ = self.0.execute(
                "INSERT OR REPLACE INTO declared_cache VALUES (1, ?1, ?2)",
                params![fingerprint, encoded],
            );
        }
    }

    /// Opens the cache for reading only, when it exists: nothing is created, and git is not asked.
    pub(crate) fn peek(work: &Directory) -> Option<Self> {
        let file = work.path().join(FILE);
        file.is_file().then_some(())?;
        Connection::open_with_flags(
            file,
            OpenFlags::SQLITE_OPEN_READ_ONLY | OpenFlags::SQLITE_OPEN_NOFOLLOW,
        )
        .ok()
        .map(Self)
    }

    /// The branches whose cached rows were made from text the file no longer has. A fingerprint ends
    /// with the hash of the branch it was made from, so freshness is that hash against the file's now.
    pub(crate) fn stale_branches(&self, work: &Directory) -> Vec<String> {
        let mut stale = Vec::new();
        for table in ["appearance_cache", "craft_cache"] {
            let Ok(mut query) = self
                .0
                .prepare(&format!("SELECT branch, fingerprint FROM {table}"))
            else {
                continue;
            };
            let Ok(rows) = query.query_map([], |row| {
                Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?))
            }) else {
                continue;
            };
            for (branch, fingerprint) in rows.flatten() {
                let revision = fingerprint.rsplit(':').next().unwrap_or_default();
                let current = work.read(Path::new(&branch)).ok().map(|bytes| hash(&bytes));
                if current.as_deref() != Some(revision) && !stale.contains(&branch) {
                    stale.push(branch);
                }
            }
        }
        stale
    }

    /// Forgets the rows of `branches`: the cache fills them again from the files when it is asked.
    pub(crate) fn forget(&self, branches: &[String]) {
        for branch in branches {
            for table in ["appearance_cache", "craft_cache"] {
                let _ = self
                    .0
                    .execute(&format!("DELETE FROM {table} WHERE branch = ?1"), [branch]);
            }
        }
    }

    pub(crate) fn read(&self, branch: &str, fingerprint: &str) -> Option<Vec<Edge>> {
        let edges: String = self
            .0
            .query_row(
                "SELECT edges FROM appearance_cache WHERE branch = ?1 AND fingerprint = ?2",
                params![branch, fingerprint],
                |row| row.get(0),
            )
            .optional()
            .ok()
            .flatten()?;
        serde_json::from_str(&edges).ok()
    }

    pub(crate) fn replace(&self, branch: &str, fingerprint: &str, edges: &[Edge]) {
        if let Ok(encoded) = serde_json::to_string(edges) {
            let _ = self.0.execute(
                "INSERT INTO appearance_cache VALUES (?1, ?2, ?3)
                 ON CONFLICT(branch) DO UPDATE SET fingerprint = excluded.fingerprint, edges = excluded.edges",
                params![branch, fingerprint, encoded],
            );
        }
    }
    pub(crate) fn read_craft(&self, branch: &str, fingerprint: &str) -> Option<IndexedCraft> {
        let craft: String = self
            .0
            .query_row(
                "SELECT craft FROM craft_cache WHERE branch = ?1 AND fingerprint = ?2",
                params![branch, fingerprint],
                |row| row.get(0),
            )
            .optional()
            .ok()
            .flatten()?;
        serde_json::from_str(&craft).ok()
    }

    pub(crate) fn replace_craft(&self, branch: &str, fingerprint: &str, craft: &IndexedCraft) {
        if let Ok(encoded) = serde_json::to_string(craft) {
            let _ = self.0.execute(
                "INSERT INTO craft_cache VALUES (?1, ?2, ?3)
                 ON CONFLICT(branch) DO UPDATE SET fingerprint = excluded.fingerprint, craft = excluded.craft",
                params![branch, fingerprint, encoded],
            );
        }
    }
}

fn exclude_cache(space: &Path, work: &Path) -> io::Result<()> {
    let git = Git::new(space);
    if !git.keeps() {
        return if git.unavailable() {
            Err(io::Error::other("the repository is unavailable"))
        } else {
            Ok(())
        };
    }
    install_rule(space)?;
    let relative = work
        .strip_prefix(space)
        .map_err(io::Error::other)?
        .join(FILE);
    let name = relative
        .to_str()
        .ok_or_else(|| io::Error::other("invalid index path"))?;
    let paths = SUFFIXES.map(|suffix| format!("{name}{suffix}"));
    if git.ignores(&paths.each_ref().map(String::as_str)) {
        Ok(())
    } else {
        Err(io::Error::other(
            "the repository does not exclude the cache",
        ))
    }
}

fn install_rule(space: &Path) -> io::Result<()> {
    let space = Directory::open(space)?;
    let relative = Path::new(EXCLUDE);
    let existing = read_exclude(&space, relative)?;
    let Some(next) = with_rule(existing.as_deref().unwrap_or_default()) else {
        return Ok(());
    };
    let parent = space.parent_of(relative, true)?;
    let name = Path::new("exclude");
    match existing {
        Some(old) => write_stamped(parent.as_fd(), name, &next, &hash(&old))
            .map(|_| ())
            .map_err(|error| match error {
                super::WriteError::Changed => io::Error::other("the exclude file changed"),
                super::WriteError::Io(error) => error,
            }),
        None => create_new(parent.as_fd(), name, &next),
    }
}

fn read_exclude(space: &Directory, relative: &Path) -> io::Result<Option<Vec<u8>>> {
    match space.read(relative) {
        Ok(source) => Ok(Some(source)),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(None),
        Err(error) => Err(error),
    }
}

fn with_rule(existing: &[u8]) -> Option<Vec<u8>> {
    if existing
        .split(|&byte| byte == b'\n')
        .any(|line| line.strip_suffix(b"\r").unwrap_or(line) == RULE)
    {
        return None;
    }
    let mut next = existing.to_vec();
    if !next.is_empty() && !next.ends_with(b"\n") {
        next.push(b'\n');
    }
    next.extend_from_slice(RULE);
    next.push(b'\n');
    Some(next)
}
