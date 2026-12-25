//! What one side of a sync holds: the files that travel, and what it leaves out, each with its reason. What is not listed is only
//! known to be gone once its folder says so (`gone`); anything a side could not read, or does not send, is left out and said.
//!
//! A name whose accents are written another way (in one character with the letter, or after it) is the same name to the disk of a Mac
//! and of an iPhone, which opens it either way and never holds the two. It is listed as both sides know it, each keeps its own, and
//! nothing is ever renamed for it. A name in another case is another name on an iPhone: that is a move.

use std::collections::BTreeMap;
use std::ffi::OsString;
use std::io::{self, Read};
use std::path::{Path, PathBuf};

use vivarium_core::{composed, normalize_name};

use super::{LeftOut, MAX_FILE, MAX_FILES, SHARED_HIDDEN, SHARED_IN_WORK, travels};
use crate::store::{Directory, EntryKind, aside_target, hash};

/// The most files left out that are told one by one; past them the whole space counts as not told.
const MAX_LEFT: usize = 2_000;

/// What a listing found of one file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Found {
    pub(crate) hash: String,
    pub(crate) size: u64,
}

/// The files of a space that travel, and what stays out of the sync.
#[derive(Debug, Default)]
pub(crate) struct Listing {
    pub(crate) files: BTreeMap<String, Found>,
    pub(crate) left: Vec<LeftOut>,
}

/// Whether one of `left` says nothing is known of `path`: it was left out, or a folder above it was.
pub(crate) fn covers<'a>(left: impl IntoIterator<Item = &'a str>, path: &str) -> bool {
    left.into_iter().any(|out| {
        out.is_empty()
            || path
                .strip_prefix(out)
                .is_some_and(|rest| rest.is_empty() || rest.starts_with('/'))
    })
}

impl Listing {
    /// Whether the listing cannot say what `path` holds, nor that it is gone.
    pub(crate) fn unknown(&self, path: &str) -> bool {
        covers(self.left.iter().map(|out| out.path.as_str()), path)
    }

    fn leave(&mut self, path: &str, reason: &str) {
        let (path, reason) = if self.left.len() < MAX_LEFT {
            (path, reason)
        } else {
            ("", LeftOut::MANY)
        };
        if !self.unknown(path) {
            self.left.push(LeftOut::new(path, reason));
        }
    }
}

/// The path and every folder above it.
fn prefixes(path: &str) -> impl Iterator<Item = &str> {
    path.match_indices('/')
        .map(|(at, _)| &path[..at])
        .chain(std::iter::once(path))
}

/// The paths the sides know, and every folder above them, by what they come to however their accents are written.
type Known<'a> = BTreeMap<String, &'a str>;

/// Lists a space. `known` are the files the sides already know: of two names that are the same but for case or accents, the known one
/// is listed and the other left out.
pub(crate) fn list<'a>(
    space: &Directory,
    known: impl IntoIterator<Item = &'a String>,
) -> io::Result<Listing> {
    let known: Known<'_> = known
        .into_iter()
        .flat_map(|path| prefixes(path))
        .map(|path| (composed(path), path))
        .collect();
    let mut listing = Listing::default();
    space.listing(Path::new(""))?;
    walk(space, "", &known, &mut listing);
    for shared in SHARED_HIDDEN {
        take(space, shared, &mut listing);
    }
    take_in_works(space, &mut listing);
    Ok(listing)
}

/// The hidden files that travel from inside each work: the top folders of the space.
fn take_in_works(space: &Directory, listing: &mut Listing) {
    for (name, kind) in space.listing(Path::new("")).unwrap_or_default() {
        let folder = matches!(kind, EntryKind::Directory);
        let Some(name) = name
            .to_str()
            .filter(|name| folder && !name.starts_with('.'))
        else {
            continue;
        };
        for shared in SHARED_IN_WORK {
            take(space, &format!("{name}/{shared}"), listing);
        }
    }
}

fn walk(space: &Directory, folder: &str, known: &Known<'_>, listing: &mut Listing) {
    let Ok(entries) = space.listing(Path::new(folder)) else {
        listing.leave(folder, LeftOut::UNREADABLE);
        return;
    };
    for mut same in by_name(folder, entries, known, listing).into_values() {
        same.sort_by_key(|(path, _)| (!known.contains_key(&composed(path)), path.clone()));
        let mut same = same.into_iter();
        if let Some((path, kind)) = same.next() {
            visit(space, &path, kind, known, listing);
        }
        for (other, _) in same {
            listing.leave(&other, LeftOut::SAME_NAME);
        }
    }
}

/// What a folder holds, by the name that is the same whatever its case and its accents. What has no name that travels is left out.
fn by_name(
    folder: &str,
    entries: Vec<(OsString, EntryKind)>,
    known: &Known<'_>,
    listing: &mut Listing,
) -> BTreeMap<String, Vec<(String, EntryKind)>> {
    let path_of = |name: &str| {
        let path = if folder.is_empty() {
            name.to_owned()
        } else {
            format!("{folder}/{name}")
        };
        known
            .get(&composed(&path))
            .map_or(path, |known| (*known).to_owned())
    };
    let mut by_name: BTreeMap<String, Vec<(String, EntryKind)>> = BTreeMap::new();
    let mut aside = Vec::new();
    for (name, kind) in entries {
        let shown = name.to_string_lossy();
        if shown.starts_with('.') {
            aside.extend(aside_target(&shown).map(&path_of));
            continue;
        }
        let path = path_of(&shown);
        if name.to_str().is_none() || !travels(&path) {
            listing.leave(&path, LeftOut::NAME);
            continue;
        }
        by_name
            .entry(normalize_name(&path))
            .or_default()
            .push((path, kind));
    }
    // Something the store was writing when it stopped is not gone: it comes back when the app starts again.
    for path in aside {
        if !by_name.contains_key(&normalize_name(&path)) {
            listing.leave(&path, LeftOut::UNREADABLE);
        }
    }
    by_name
}

/// A folder is walked into; a file that travels and fits is read.
fn visit(space: &Directory, path: &str, kind: EntryKind, known: &Known<'_>, listing: &mut Listing) {
    match kind {
        EntryKind::Directory => walk(space, path, known, listing),
        EntryKind::File if listing.files.len() >= MAX_FILES => listing.leave("", LeftOut::MANY),
        EntryKind::File => take(space, path, listing),
        EntryKind::Other => listing.leave(path, LeftOut::LINKED),
    }
}

fn take(space: &Directory, path: &str, listing: &mut Listing) {
    match read_one(space, path) {
        Ok(Some(file)) => {
            listing.files.insert(path.to_owned(), file);
        }
        // It went while the folder was being read: whether it is gone is asked of the folder (`gone`).
        Ok(None) => {}
        Err(reason) => listing.leave(path, reason),
    }
}

/// What a file holds, or why it stays out; nothing when it is not there.
pub(crate) fn read_one(space: &Directory, path: &str) -> Result<Option<Found>, &'static str> {
    let mut file = match space.open_regular(Path::new(path)) {
        Ok(file) => file,
        Err(error) => {
            return match error.kind() {
                io::ErrorKind::NotFound => Ok(None),
                // A link, a file with a second name, or no file at all.
                io::ErrorKind::Other => Err(LeftOut::LINKED),
                _ => Err(LeftOut::UNREADABLE),
            };
        }
    };
    let unreadable = |_| LeftOut::UNREADABLE;
    if file.metadata().map_err(unreadable)?.len() > MAX_FILE {
        return Err(LeftOut::BIG);
    }
    let mut bytes = Vec::new();
    file.read_to_end(&mut bytes).map_err(unreadable)?;
    Ok(Some(Found {
        hash: hash(&bytes),
        size: bytes.len() as u64,
    }))
}

/// How a path is written on the disk.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Spelling {
    /// Nothing is there under any spelling.
    Absent,
    /// It is there with that name, however its accents are written.
    Exact,
    /// It, or a folder above it, is there in another case.
    Other,
    /// A folder above it could not be read, or is no folder.
    Unknown,
}

/// How `path` is written in the space, read from its folders: a disk that does not tell case or accents apart opens it either way.
pub(crate) fn spelling(space: &Directory, path: &str) -> Spelling {
    let mut found = Spelling::Exact;
    let mut folder = PathBuf::new();
    let mut parts = path.split('/').peekable();
    while let Some(part) = parts.next() {
        let Ok(entries) = space.listing(&folder) else {
            return Spelling::Unknown;
        };
        let (key, written) = (normalize_name(part), composed(part));
        let named = |same: &dyn Fn(&str) -> bool| {
            entries
                .iter()
                .find(|(name, _)| name.to_str().is_some_and(same))
        };
        let entry = named(&|name| composed(name) == written).or_else(|| {
            found = Spelling::Other;
            named(&|name| normalize_name(name) == key)
        });
        match entry {
            None => return Spelling::Absent,
            Some((name, EntryKind::Directory)) => folder.push(name),
            // A file where a folder was holds nothing below it.
            Some((_, EntryKind::File)) if parts.peek().is_some() => return Spelling::Absent,
            Some((_, EntryKind::File)) => {}
            Some((_, EntryKind::Other)) => return Spelling::Unknown,
        }
    }
    found
}

/// Whether nothing is at `path` written so: it is gone, or it is one of `files` by now, in another case.
pub(crate) fn left_its_place(
    space: &Directory,
    files: &BTreeMap<String, Found>,
    path: &str,
) -> bool {
    match spelling(space, path) {
        Spelling::Absent => true,
        Spelling::Other => {
            let key = normalize_name(path);
            files.keys().any(|listed| normalize_name(listed) == key)
        }
        Spelling::Exact | Spelling::Unknown => false,
    }
}

/// Whether a file is truly not there: every folder above it could be read, and none holds it under any spelling.
pub(crate) fn gone(space: &Directory, path: &str) -> bool {
    spelling(space, path) == Spelling::Absent
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::error::Error;
    use std::fs;
    use std::os::unix::fs::PermissionsExt;

    type Test = Result<(), Box<dyn Error>>;

    fn space(files: &[&str]) -> Result<(tempfile::TempDir, Directory), Box<dyn Error>> {
        let folder = tempfile::tempdir()?;
        for file in files {
            let path = folder.path().join(file);
            fs::create_dir_all(path.parent().ok_or("no folder")?)?;
            fs::write(path, file)?;
        }
        let space = Directory::open(folder.path())?;
        Ok((folder, space))
    }

    fn reasons(listing: &Listing) -> Vec<(&str, &str)> {
        listing
            .left
            .iter()
            .map(|out| (out.path.as_str(), out.reason.as_str()))
            .collect()
    }

    /// Something of each kind that does not travel, beside `a.md`, which does.
    fn what_does_not_travel(work: &Path) -> Test {
        fs::hard_link(work.join("b.md"), work.join("../.second"))?;
        std::os::unix::fs::symlink(work.join("a.md"), work.join("link.md"))?;
        fs::File::create(work.join("big.bin"))?.set_len(MAX_FILE + 1)?;
        fs::write(work.join("odd\nname.md"), "x")?;
        fs::set_permissions(work.join("closed.md"), fs::Permissions::from_mode(0o000))?;
        fs::set_permissions(work.join("shut"), fs::Permissions::from_mode(0o000))?;
        Ok(())
    }

    #[test]
    fn what_stays_out_is_said_with_its_reason() -> Test {
        let (folder, space) = space(&[
            "work/a.md",
            "work/b.md",
            "work/closed.md",
            "work/shut/x.md",
            "work/.hidden",
        ])?;
        let work = folder.path().join("work");
        what_does_not_travel(&work)?;
        let listing = list(&space, [])?;
        fs::set_permissions(work.join("shut"), fs::Permissions::from_mode(0o755))?;
        assert_eq!(listing.files.keys().collect::<Vec<_>>(), ["work/a.md"]);
        let mut left = reasons(&listing);
        left.sort_unstable();
        assert_eq!(
            left,
            [
                ("work/b.md", "linked"),
                ("work/big.bin", "big"),
                ("work/closed.md", "unreadable"),
                ("work/link.md", "linked"),
                ("work/odd\nname.md", "name"),
                ("work/shut", "unreadable"),
            ]
        );
        assert!(listing.unknown("work/shut/x.md") && !listing.unknown("work/shut-too.md"));
        Ok(())
    }

    #[test]
    fn a_file_is_gone_only_when_every_folder_above_it_says_so() -> Test {
        let (folder, space) = space(&["work/branches/Marea.md", "work/shut/x.md"])?;
        assert!(!gone(&space, "work/branches/Marea.md"));
        assert!(!gone(&space, "work/branches/marea.md"), "another spelling");
        assert!(!gone(&space, "WORK/branches/Marea.md"));
        assert_eq!(spelling(&space, "work/branches/Marea.md"), Spelling::Exact);
        assert_eq!(spelling(&space, "Work/branches/Marea.md"), Spelling::Other);
        assert_eq!(spelling(&space, "work/branches/marea.md"), Spelling::Other);
        assert!(gone(&space, "work/branches/otra.md"));
        assert!(gone(&space, "other/branches/otra.md"));
        assert!(gone(&space, "work/branches/Marea.md/x.md"));
        let shut = folder.path().join("work/shut");
        fs::set_permissions(&shut, fs::Permissions::from_mode(0o000))?;
        assert!(!gone(&space, "work/shut/y.md"));
        fs::set_permissions(&shut, fs::Permissions::from_mode(0o755))?;
        assert!(gone(&space, "work/shut/y.md"));
        Ok(())
    }
}
