//! SQLite cache writes bypass the version queue. The cache can always be regenerated.

mod excluded;

use std::collections::{BTreeMap, BTreeSet};
use std::io;
use std::os::fd::AsFd;
use std::path::Path;

use excluded::Rules;
use rusqlite::{Connection, OpenFlags, OptionalExtension, params};
use rustix::fs::{AtFlags, FileType, statat, unlinkat};
use serde::Serialize;
use serde::de::DeserializeOwned;

use super::git::Git;
use super::{Directory, create_new, hash, write_stamped};
use crate::base::trouble_log::{Heeded, Level, Line, note};

const FILE: &str = ".vivarium/index.sqlite";
const SUFFIXES: [&str; 4] = ["", "-journal", "-wal", "-shm"];
const EXCLUDE: &str = ".git/info/exclude";
/// What git is told to leave out: the index and its journals, and the pictures made smaller for the
/// screen (`.vivarium/cache/`), which can all be made again.
const RULES: [&[u8]; 2] = [b"**/.vivarium/index.sqlite*", b"**/.vivarium/cache/"];

/// The tables with a row for each branch.
const TABLES: [&str; 2] = ["appearance_cache", "craft_cache"];

/// What a branch's row was made from.
struct Row {
    table: &'static str,
    branch: String,
    revision: String,
}

pub(super) fn is_cache_file(path: &Path) -> bool {
    path.to_str()
        .and_then(|path| path.strip_prefix(FILE))
        .is_some_and(|suffix| SUFFIXES.contains(&suffix))
}

pub(crate) struct Cache(Connection);

impl Cache {
    pub(crate) fn open(space: &Path, work: &Directory) -> Option<Self> {
        Self::open_checked(space, work).noted("index", "unavailable")
    }

    fn open_checked(space: &Path, work: &Directory) -> io::Result<Self> {
        if !exclude_cache(space, work.path())? {
            // A cache made before the author's own rules let git see it goes, so that `git add -A`
            // never stages it: it is made again from the files once git leaves it out again.
            drop_cache(work);
            return Err(io::Error::other(
                "the repository does not exclude the cache",
            ));
        }
        let file = Path::new(FILE);
        let _parent = work.parent_of(file, true)?;
        if !work.is_current() {
            return Err(io::Error::other("the work moved"));
        }
        if !work.path().join(file).exists() {
            note(Level::Info, Line::new("index", "made-again"));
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

    /// The state on disk of the index itself: it changes when its rows do.
    pub(crate) fn state(work: &Directory) -> Vec<String> {
        [FILE.to_owned(), format!("{FILE}-wal")]
            .iter()
            .filter_map(|file| {
                let meta = std::fs::symlink_metadata(work.path().join(file)).ok()?;
                (meta.len() > 0)
                    .then(|| format!("{file}:{}:{:?}", meta.len(), meta.modified().ok()))
            })
            .collect()
    }

    /// The branches whose rows were made from a text their file no longer has. A row whose file is not there has nothing to be read
    /// again.
    pub(crate) fn stale_branches(&self, bytes: &impl Fn(&str) -> Option<Vec<u8>>) -> Vec<String> {
        let mut made: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
        for row in self.rows() {
            made.entry(row.branch).or_default().insert(row.revision);
        }
        let changed = |branch: &str, revisions: &BTreeSet<String>| {
            let now = bytes(branch).map(|bytes| hash(&bytes));
            now.is_some_and(|now| revisions.iter().any(|made| *made != now))
        };
        made.into_iter()
            .filter(|(branch, revisions)| changed(branch, revisions))
            .map(|(branch, _)| branch)
            .collect()
    }

    /// Forgets the rows of any text but the ones just `read`, each branch with its revision.
    pub(crate) fn keep_only(&self, read: &BTreeMap<String, String>) {
        for row in self.rows() {
            if read.get(&row.branch) != Some(&row.revision) {
                let _ = self.0.execute(
                    &format!("DELETE FROM {} WHERE branch = ?1", row.table),
                    [row.branch],
                );
            }
        }
    }

    fn rows(&self) -> Vec<Row> {
        TABLES
            .into_iter()
            .flat_map(|table| self.rows_of(table).unwrap_or_default())
            .collect()
    }

    fn rows_of(&self, table: &'static str) -> rusqlite::Result<Vec<Row>> {
        let mut query = self
            .0
            .prepare(&format!("SELECT branch, fingerprint FROM {table}"))?;
        let rows = query.query_map([], |row| {
            let fingerprint: String = row.get(1)?;
            Ok(Row {
                table,
                branch: row.get(0)?,
                // Whatever else the row was made with, the revision of its text is always the second part.
                revision: fingerprint.split(':').nth(1).unwrap_or_default().to_owned(),
            })
        })?;
        rows.collect()
    }

    /// Forgets the rows of `branches`: the cache fills them again from the files when it is asked.
    pub(crate) fn forget(&self, branches: &[String]) {
        for branch in branches {
            for table in TABLES {
                let _ = self
                    .0
                    .execute(&format!("DELETE FROM {table} WHERE branch = ?1"), [branch]);
            }
        }
    }

    pub(crate) fn read<T: DeserializeOwned>(
        &self,
        branch: &str,
        fingerprint: &str,
    ) -> Option<Vec<T>> {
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

    pub(crate) fn replace(&self, branch: &str, fingerprint: &str, edges: &[impl Serialize]) {
        if let Ok(encoded) = serde_json::to_string(edges) {
            let _ = self.0.execute(
                "INSERT INTO appearance_cache VALUES (?1, ?2, ?3)
                 ON CONFLICT(branch) DO UPDATE SET fingerprint = excluded.fingerprint, edges = excluded.edges",
                params![branch, fingerprint, encoded],
            );
        }
    }
    pub(crate) fn read_craft<T: DeserializeOwned>(
        &self,
        branch: &str,
        fingerprint: &str,
    ) -> Option<T> {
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

    pub(crate) fn replace_craft(&self, branch: &str, fingerprint: &str, craft: &impl Serialize) {
        if let Ok(encoded) = serde_json::to_string(craft) {
            let _ = self.0.execute(
                "INSERT INTO craft_cache VALUES (?1, ?2, ?3)
                 ON CONFLICT(branch) DO UPDATE SET fingerprint = excluded.fingerprint, craft = excluded.craft",
                params![branch, fingerprint, encoded],
            );
        }
    }
}

/// Makes git leave the cache out, and says whether it does: a space that keeps no versions has nothing to leave it out of.
fn exclude_cache(space: &Path, work: &Path) -> io::Result<bool> {
    if Rules::read(space, work).excluded(work) {
        return Ok(true);
    }
    let git = Git::new(space);
    if !git.keeps() {
        return if git.unavailable() {
            Err(io::Error::other("the repository is unavailable"))
        } else {
            Ok(true)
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
    // Read before git is asked: a rule that changes meanwhile is seen the next time.
    let rules = Rules::read(space, work);
    let excluded = git.ignores(&paths.each_ref().map(String::as_str));
    if excluded {
        rules.keep(work);
    }
    Ok(excluded)
}

/// Takes away the cache's files, only ordinary files under their own names: a link or a folder there is not the cache's.
fn drop_cache(work: &Directory) {
    let file = Path::new(FILE);
    let (Ok(parent), Some(name)) = (work.parent_of(file, false), file.file_name()) else {
        return;
    };
    for suffix in SUFFIXES {
        let mut each = name.to_os_string();
        each.push(suffix);
        let each = Path::new(&each);
        let ordinary = statat(&parent, each, AtFlags::SYMLINK_NOFOLLOW)
            .is_ok_and(|stat| FileType::from_raw_mode(stat.st_mode) == FileType::RegularFile);
        if ordinary {
            let _ = unlinkat(&parent, each, AtFlags::empty());
        }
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
    let held = |rule: &[u8]| {
        existing
            .split(|&byte| byte == b'\n')
            .any(|line| line.strip_suffix(b"\r").unwrap_or(line) == rule)
    };
    let missing: Vec<&[u8]> = RULES.into_iter().filter(|rule| !held(rule)).collect();
    if missing.is_empty() {
        return None;
    }
    let mut next = existing.to_vec();
    if !next.is_empty() && !next.ends_with(b"\n") {
        next.push(b'\n');
    }
    for rule in missing {
        next.extend_from_slice(rule);
        next.push(b'\n');
    }
    Some(next)
}

#[cfg(test)]
mod tests {
    use std::fs;
    use std::process::Command;

    use super::*;
    use crate::base::reads;

    fn git(space: &Path, args: &[&str]) -> Result<String, Box<dyn std::error::Error>> {
        let out = Command::new("git")
            .current_dir(space)
            .env("GIT_CONFIG_GLOBAL", "/dev/null")
            .env("GIT_CONFIG_NOSYSTEM", "1")
            .args(args)
            .output()?;
        assert!(out.status.success(), "git {args:?}");
        Ok(String::from_utf8(out.stdout)?)
    }

    /// A space with a repository and a work, in `folder`: the space and the work. The cache is opened
    /// without following a link anywhere in its path, and the temporary folder is under one.
    fn versioned_space(
        folder: &Path,
    ) -> Result<(std::path::PathBuf, std::path::PathBuf), Box<dyn std::error::Error>> {
        let space = fs::canonicalize(folder)?;
        let work = space.join("work");
        fs::create_dir_all(&work)?;
        git(&space, &["init", "-q"])?;
        Ok((space, work))
    }

    /// mentions-edges: a cache made before the author's `.gitignore` lets git see it is taken away the
    /// next time the cache is opened, so `git add -A` cannot stage it.
    #[test]
    fn a_cache_git_would_see_after_an_override_is_taken_away()
    -> Result<(), Box<dyn std::error::Error>> {
        let temp = tempfile::tempdir()?;
        let (space, work) = versioned_space(temp.path())?;
        let directory = Directory::open(&work)?;
        let cache = Cache::open_checked(&space, &directory)?;
        cache.replace("branches/part.md", "fingerprint", &[""; 0]);
        drop(cache);
        assert!(work.join(FILE).is_file());
        assert_eq!(
            git(&space, &["status", "--porcelain", "--untracked-files=all"])?,
            ""
        );

        fs::write(space.join(".gitignore"), "!**/.vivarium/index.sqlite*\n")?;
        assert!(Cache::open(&space, &directory).is_none());

        assert!(
            !work.join(FILE).exists(),
            "the cache stays where git sees it"
        );
        let status = git(&space, &["status", "--porcelain", "--untracked-files=all"])?;
        assert_eq!(status, "?? .gitignore\n");
        Ok(())
    }

    /// Git is asked once: not again while HEAD and the files its rules are read from are as they were. The mentions, the map
    /// and the counts each open the index, again and again.
    #[test]
    fn the_index_opened_again_asks_git_nothing_until_a_rule_or_a_version_changes()
    -> Result<(), Box<dyn std::error::Error>> {
        let temp = tempfile::tempdir()?;
        let (space, work) = versioned_space(temp.path())?;
        let directory = Directory::open(&work)?;
        let author = ["-c", "user.name=A", "-c", "user.email=a@example.invalid"];
        let version = [&author[..], &["commit", "-q", "--allow-empty", "-m", "Una"]].concat();
        git(&space, &version)?;
        let opened = || {
            let (cache, cost) = reads::of(|| Cache::open(&space, &directory));
            (cache.is_some(), cost.processes)
        };
        assert!(opened().0);
        assert_eq!(opened(), (true, 0));

        git(&space, &version)?;
        assert!(opened().1 > 0, "a version was made since git answered");

        fs::write(work.join(".vivarium/.gitignore"), "!index.sqlite*\n")?;
        assert!(!opened().0, "git sees the cache now");
        Ok(())
    }

    /// A branch whose rows were made from the file as it is now is not stale, whether the row is an appearance row
    /// (`rules:revision`) or a craft row (`rules:revision:tracked-words`); one made from other text is.
    fn stale(cache: &Cache, directory: &Directory) -> Vec<String> {
        cache.stale_branches(&|branch: &str| directory.read(Path::new(branch)).ok())
    }

    #[test]
    fn a_row_is_stale_only_when_its_branch_text_changed() -> Result<(), Box<dyn std::error::Error>>
    {
        let temp = tempfile::tempdir()?;
        let (space, work) = versioned_space(temp.path())?;
        fs::create_dir_all(work.join("branches"))?;
        fs::write(work.join("branches/part.md"), "Un texto.\n")?;
        let directory = Directory::open(&work)?;
        let revision = hash(b"Un texto.\n");
        let cache = Cache::open_checked(&space, &directory)?;
        cache.replace("branches/part.md", &format!("rules:{revision}"), &[""; 0]);
        cache.replace_craft(
            "branches/part.md",
            &format!("rules:{revision}:words"),
            &serde_json::json!({ "minutes": 1 }),
        );
        assert!(stale(&cache, &directory).is_empty());

        fs::write(work.join("branches/part.md"), "Otro texto.\n")?;
        assert_eq!(stale(&cache, &directory), ["branches/part.md"]);
        fs::remove_file(work.join("branches/part.md"))?;
        assert!(stale(&cache, &directory).is_empty(), "it is gone");
        Ok(())
    }

    /// The pictures made smaller for the screen are a cache too: git leaves them out, and an exclude
    /// file that already holds the index's rule gets this one as well.
    #[test]
    fn git_leaves_out_the_pictures_made_for_the_screen() -> Result<(), Box<dyn std::error::Error>> {
        let temp = tempfile::tempdir()?;
        let (space, work) = versioned_space(temp.path())?;
        fs::write(space.join(EXCLUDE), "**/.vivarium/index.sqlite*\n")?;
        let thumb = space.join(".vivarium/cache/thumbs/a-64-v2.png");
        fs::create_dir_all(thumb.parent().ok_or("no folder")?)?;
        fs::write(&thumb, b"png")?;

        assert!(Cache::open(&space, &Directory::open(&work)?).is_some());

        assert_eq!(
            git(&space, &["status", "--porcelain", "--untracked-files=all"])?,
            ""
        );
        let exclude = fs::read_to_string(space.join(EXCLUDE))?;
        assert_eq!(exclude, "**/.vivarium/index.sqlite*\n**/.vivarium/cache/\n");
        Ok(())
    }

    #[test]
    fn a_link_where_the_cache_would_be_is_left_alone() -> Result<(), Box<dyn std::error::Error>> {
        let space = tempfile::tempdir()?;
        let outside = tempfile::tempdir()?;
        let work = space.path().join("work");
        fs::create_dir_all(work.join(".vivarium"))?;
        fs::write(outside.path().join("kept"), "kept")?;
        std::os::unix::fs::symlink(outside.path().join("kept"), work.join(FILE))?;

        drop_cache(&Directory::open(&work)?);

        assert!(
            fs::symlink_metadata(work.join(FILE))?
                .file_type()
                .is_symlink()
        );
        assert_eq!(fs::read_to_string(outside.path().join("kept"))?, "kept");
        Ok(())
    }
}
