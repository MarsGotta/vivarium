//! Moves a whole tree in one step: out of the space, back into it, or into it from somewhere else on the computer.
//!
//! A tree goes whole or it does not go: each move is one rename, or a copy that takes its place only when it is complete.

use std::ffi::OsString;
use std::fs;
use std::io;
use std::os::fd::AsFd;
use std::path::{Path, PathBuf};

use rustix::fs::{CWD, RenameFlags, renameat_with};
use tempfile::TempDir;

use super::{Directory, SavedFile, Store, creation};

#[cfg(test)]
use std::cell::Cell;

/// How deep a folder may go, and how many files it may hold, to be brought into the space.
const DEPTH_LIMIT: usize = 32;
const FILE_LIMIT: usize = 10_000;

/// A Markdown file of a tree, by its path inside it, with its bytes.
pub(crate) type Texts = Vec<(PathBuf, Vec<u8>)>;

/// The Markdown files of a tree, as its versions keep them.
pub(crate) fn texts(tree: &Directory) -> io::Result<Texts> {
    let mut found = Vec::new();
    let mut folders = vec![(PathBuf::new(), 0)];
    while let Some((folder, depth)) = folders.pop() {
        if depth > DEPTH_LIMIT || found.len() > FILE_LIMIT {
            return Err(io::Error::other("the folder holds too much"));
        }
        for (name, is_folder) in tree.entries(&folder)? {
            if name.as_encoded_bytes().starts_with(b".") {
                continue;
            }
            let path = folder.join(name);
            if is_folder {
                folders.push((path, depth + 1));
            } else if super::library::is_markdown(&path)
                && let Ok(bytes) = tree.read(&path)
            {
                found.push((path, bytes));
            }
        }
    }
    Ok(found)
}

/// Whether the folder, or one inside it, holds a repository of its own.
pub(crate) fn holds_a_repository(folder: &Path) -> io::Result<bool> {
    let mut folders = vec![folder.to_path_buf()];
    while let Some(folder) = folders.pop() {
        for entry in fs::read_dir(folder)? {
            let entry = entry?;
            if entry.file_name().eq_ignore_ascii_case(".git") {
                return Ok(true);
            }
            if entry.file_type()?.is_dir() {
                folders.push(entry.path());
            }
        }
    }
    Ok(false)
}

fn left_behind() -> io::Error {
    io::Error::other("the folder is still in its place")
}

impl Store {
    /// Hands the tree's folder to `take`, which moves it out of the space whole and says where it is now.
    pub(crate) fn take_out(
        &mut self,
        tree: &Directory,
        texts: &Texts,
        take: impl FnOnce(&Path) -> io::Result<PathBuf>,
    ) -> io::Result<PathBuf> {
        if !tree.is_current() {
            return Err(io::Error::other("the folder moved"));
        }
        let now = take(tree.path())?;
        if fs::symlink_metadata(tree.path()).is_ok() {
            return Err(left_behind());
        }
        for (path, _) in texts {
            self.remember(SavedFile::removed(&tree.path().join(path)));
        }
        Ok(now)
    }

    /// Puts a folder at `name` in the space in one step. Nothing that is there already is replaced.
    pub(crate) fn bring_in_whole(
        &mut self,
        space: &Directory,
        from: &Path,
        name: &str,
    ) -> io::Result<()> {
        renameat_with(
            CWD,
            from,
            space.reopen()?.as_fd(),
            Path::new(name),
            RenameFlags::NOREPLACE,
        )?;
        self.remember_whole(space, name)
    }

    /// Puts a copy made by [`copy_aside`] at `name` in the space in one step. Nothing that is there already is replaced.
    pub(crate) fn take_in(
        &mut self,
        space: &Directory,
        staging: TempDir,
        name: &str,
    ) -> io::Result<()> {
        creation::publish(space, staging.path(), Path::new(name))?;
        let _staged = staging.keep();
        self.remember_whole(space, name)
    }

    fn remember_whole(&mut self, space: &Directory, name: &str) -> io::Result<()> {
        let tree = Directory::open(&space.path().join(name))?;
        let texts = texts(&tree)?;
        self.keep_copies(&tree, &texts);
        Ok(())
    }
}

/// Copies a folder beside the trees of the space, where it takes no place yet and goes away unless [`Store::take_in`] keeps it. The
/// folder it was made from is only read. A link, or a repository, is left out of the copy. It asks for no store: copying can take
/// long, and saves go on meanwhile.
pub(crate) fn copy_aside(space: &Directory, from: &Path) -> io::Result<TempDir> {
    let staging = creation::staging(space.path())?;
    copy_folder(from, staging.path())?;
    #[cfg(test)]
    if let Some(hook) = COPIED.take() {
        hook();
    }
    Ok(staging)
}

#[cfg(test)]
thread_local! {
    static COPIED: Cell<Option<Box<dyn FnOnce()>>> = const { Cell::new(None) };
}

/// Lets a test act once the next copy this thread makes is whole, before it takes its place.
#[cfg(test)]
pub(crate) fn on_copied(hook: impl FnOnce() + 'static) {
    COPIED.set(Some(Box::new(hook)));
}

fn copy_folder(from: &Path, to: &Path) -> io::Result<()> {
    let mut copied = 0;
    let mut folders = vec![(PathBuf::new(), 0)];
    while let Some((folder, depth)) = folders.pop() {
        if depth > DEPTH_LIMIT {
            return Err(io::Error::other("the folder goes too deep"));
        }
        let (inside, files) = what_it_holds(&from.join(&folder))?;
        copied += files.len();
        if copied > FILE_LIMIT {
            return Err(io::Error::other("the folder holds too many files"));
        }
        for name in files {
            let path = folder.join(name);
            fs::copy(from.join(&path), to.join(&path))?;
        }
        for name in inside {
            let path = folder.join(name);
            fs::create_dir(to.join(&path))?;
            folders.push((path, depth + 1));
        }
    }
    Ok(())
}

/// The folders and the files right inside a folder. A repository stays out, and so does a link: what it points to is not in the folder.
fn what_it_holds(folder: &Path) -> io::Result<(Vec<OsString>, Vec<OsString>)> {
    let (mut folders, mut files) = (Vec::new(), Vec::new());
    for entry in fs::read_dir(folder)? {
        let entry = entry?;
        let (name, kind) = (entry.file_name(), entry.file_type()?);
        if name.eq_ignore_ascii_case(".git") {
            continue;
        }
        if kind.is_dir() {
            folders.push(name);
        } else if kind.is_file() {
            files.push(name);
        }
    }
    Ok((folders, files))
}

#[cfg(test)]
mod tests {
    use super::*;

    type Test = Result<(), Box<dyn std::error::Error>>;

    fn folder(at: &Path) -> io::Result<()> {
        fs::create_dir_all(at.join("branches"))?;
        fs::create_dir_all(at.join(".git"))?;
        fs::write(at.join("index.md"), "---\nokf_version: \"0.3\"\n---\n")?;
        fs::write(at.join("branches/part.md"), "Nora.\n")?;
        fs::write(at.join(".git/HEAD"), "ref")?;
        std::os::unix::fs::symlink("/etc/hosts", at.join("branches/hosts.md"))
    }

    #[test]
    fn a_copy_is_whole_and_leaves_out_links_and_repositories() -> Test {
        let (space, outside) = (tempfile::tempdir()?, tempfile::tempdir()?);
        let from = outside.path().join("faro");
        folder(&from)?;

        let directory = Directory::open(space.path())?;
        Store::default().take_in(&directory, copy_aside(&directory, &from)?, "faro")?;

        let copy = space.path().join("faro");
        assert_eq!(
            fs::read_to_string(copy.join("branches/part.md"))?,
            "Nora.\n"
        );
        assert!(!copy.join(".git").exists());
        assert!(fs::symlink_metadata(copy.join("branches/hosts.md")).is_err());
        assert!(from.join("branches/part.md").exists() && from.join(".git").exists());
        Ok(())
    }

    #[test]
    fn nothing_that_is_there_already_is_replaced() -> Test {
        let (space, outside) = (tempfile::tempdir()?, tempfile::tempdir()?);
        let from = outside.path().join("faro");
        folder(&from)?;
        fs::create_dir(space.path().join("faro"))?;
        fs::write(space.path().join("faro/mine.md"), "Mine.\n")?;
        let directory = Directory::open(space.path())?;

        assert!(
            Store::default()
                .take_in(&directory, copy_aside(&directory, &from)?, "faro")
                .is_err()
        );
        assert!(
            Store::default()
                .bring_in_whole(&directory, &from, "faro")
                .is_err()
        );

        assert_eq!(fs::read_dir(space.path())?.count(), 1);
        assert_eq!(
            fs::read_to_string(space.path().join("faro/mine.md"))?,
            "Mine.\n"
        );
        assert!(from.join("branches/part.md").exists());
        Ok(())
    }

    #[test]
    fn a_tree_that_stays_in_its_place_did_not_go() -> Test {
        let space = tempfile::tempdir()?;
        let at = space.path().join("faro");
        folder(&at)?;
        let tree = Directory::open(&at)?;

        let taken = Store::default().take_out(&tree, &texts(&tree)?, |path| Ok(path.to_owned()));

        assert!(taken.is_err());
        assert!(at.join("branches/part.md").exists());
        Ok(())
    }
}
