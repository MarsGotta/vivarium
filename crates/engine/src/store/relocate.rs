//! A file, or a folder with all it holds, taken to another place of the space with one rename, or written in another case where it is.
//! At every moment it has the old name or the new one. Nothing is ever replaced: what is at the new place stays, and then the move is
//! refused.

use std::fs::File;
use std::io;
use std::os::fd::AsFd;
use std::path::{Path, PathBuf};

use rustix::fs::{RenameFlags, renameat_with};
use vivarium_core::{composed, normalize_name};

use super::{Directory, SavedFile, Store, remove_empty_dir};

pub(super) fn rename(from: (&File, &str), to: (&File, &str)) -> io::Result<()> {
    renameat_with(
        from.0.as_fd(),
        Path::new(from.1),
        to.0.as_fd(),
        Path::new(to.1),
        RenameFlags::NOREPLACE,
    )?;
    to.0.sync_all()
}

/// The folder a path is in, and its last name.
fn split(path: &str) -> (&str, &str) {
    path.rsplit_once('/').unwrap_or(("", path))
}

fn rename_across(store: &Store, space: &Directory, from: &str, to: &str) -> io::Result<()> {
    let proof = store.review_move(&space.path().join(from), &space.path().join(to));
    let source = space.parent_of(Path::new(from), false)?;
    let target = space.parent_of(Path::new(to), true)?;
    rename((&source, split(from).1), (&target, split(to).1))?;
    if let Some(proof) = proof {
        proof.done();
    }
    Ok(())
}

/// Writes each name of the path the new way, from the first folder down. A folder that is there both ways, as an iPhone allows, keeps
/// both, and only the file goes to the other. A name that differs only in how its accents are written is the same one to the disk,
/// and stays as it is.
fn respell(store: &Store, space: &Directory, from: &str, to: &str) -> io::Result<()> {
    let mut parent = PathBuf::new();
    let (old, new): (Vec<&str>, Vec<&str>) = (from.split('/').collect(), to.split('/').collect());
    for (at, (was, is)) in old.iter().zip(&new).enumerate() {
        let names = space.listing(&parent)?;
        let there = |name: &str| {
            let name = composed(name);
            let mut found = names.iter().filter_map(|(found, _)| found.to_str());
            found.any(|found| composed(found) == name)
        };
        if composed(was) != composed(is) && there(was) {
            if there(is) {
                let rest = [&new[..at], &old[at..]].concat().join("/");
                return rename_across(store, space, &rest, to);
            }
            let now = [&new[..at], &old[at..=at]].concat().join("/");
            rename_across(store, space, &now, &new[..=at].join("/"))?;
        }
        parent.push(is);
    }
    Ok(())
}

impl Store {
    /// Takes the file or folder at `from` to `to`, both spelled from the space's folder, making the folders above it.
    pub(crate) fn relocate(&mut self, space: &Directory, from: &str, to: &str) -> io::Result<()> {
        if !space.is_current() {
            return Err(io::Error::other("the space's directory changed"));
        }
        if normalize_name(from) == normalize_name(to) {
            respell(self, space, from, to)?;
        } else {
            rename_across(self, space, from, to)?;
        }
        let gone = space.path().join(from);
        self.pending
            .retain(|(waiting, _), _| !waiting.starts_with(&gone));
        self.own.moved(&gone, &space.path().join(to));
        Ok(())
    }

    /// Has the next version hold a file at the place it was taken to, and not at the one it left. A folder is not read: the next sync
    /// puts what is in it in the history.
    pub(crate) fn keep_move(&mut self, space: &Directory, from: &str, to: &str) {
        let Ok(bytes) = space.read(Path::new(to)) else {
            return;
        };
        self.wait_for_version(SavedFile::removed(&space.path().join(from)));
        self.wait_for_version(SavedFile::new(&space.path().join(to), bytes));
    }
}

/// Removes the folders a file left empty, from the one it was in up, and never `top` nor what is above it.
pub(crate) fn clear_emptied(space: &Directory, path: &str, top: &str) {
    let mut folder = split(path).0;
    while folder.len() > top.len() && folder.starts_with(top) {
        let there = space.directory_metadata(Path::new(folder)).is_ok();
        if !there || !remove_empty_dir(&space.path().join(folder)).unwrap_or(false) {
            return;
        }
        folder = split(folder).0;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::error::Error;
    use std::fs;
    use std::os::unix::fs::PermissionsExt;

    fn names(folder: &Path) -> io::Result<Vec<String>> {
        let mut names: Vec<String> = fs::read_dir(folder)?
            .filter_map(|entry| Some(entry.ok()?.file_name().to_string_lossy().into_owned()))
            .collect();
        names.sort();
        Ok(names)
    }

    #[test]
    fn a_name_is_written_again_with_its_new_case_and_accents() -> Result<(), Box<dyn Error>> {
        let folder = tempfile::tempdir()?;
        let branches = folder.path().join("work/branches");
        fs::create_dir_all(branches.join("Ep1"))?;
        let old = ["Ep1/Cap\u{ed}tulo.md", "Ep1/Dos.md"];
        let new = ["ep1/capi\u{301}tulo.md", "ep1/dos.md"];
        old.iter()
            .try_for_each(|one| fs::write(branches.join(one), one))?;
        let space = Directory::open(folder.path())?;
        let mut store = Store::default();
        for (from, to) in old.into_iter().zip(new) {
            let [from, to] = [from, to].map(|name| format!("work/branches/{name}"));
            store.relocate(&space, &from, &to)?;
        }
        assert_eq!(names(&branches)?, ["ep1"]);
        let inside = names(&branches.join("ep1"))?;
        assert_eq!(inside, ["capi\u{301}tulo.md", "dos.md"]);
        assert_eq!(fs::read(branches.join(new[0]))?, old[0].as_bytes());
        Ok(())
    }

    #[test]
    fn a_move_never_replaces_what_is_there() -> Result<(), Box<dyn Error>> {
        let folder = tempfile::tempdir()?;
        fs::create_dir_all(folder.path().join("work/a"))?;
        fs::write(folder.path().join("work/a/x.md"), "uno")?;
        fs::write(folder.path().join("work/y.md"), "dos")?;
        let space = Directory::open(folder.path())?;
        let mut store = Store::default();
        assert!(store.relocate(&space, "work/a/x.md", "work/y.md").is_err());
        assert_eq!(space.read(Path::new("work/y.md"))?, b"dos");
        store.relocate(&space, "work/a/x.md", "work/b/c/x.md")?;
        clear_emptied(&space, "work/a/x.md", "work");
        assert_eq!(names(&folder.path().join("work"))?, ["b", "y.md"]);
        assert_eq!(space.read(Path::new("work/b/c/x.md"))?, b"uno");
        Ok(())
    }

    #[test]
    fn a_name_whose_accents_are_written_another_way_stays_as_it_is() -> Result<(), Box<dyn Error>> {
        let folder = tempfile::tempdir()?;
        fs::create_dir(folder.path().join("Ep\u{ed}logo"))?;
        fs::write(folder.path().join("Ep\u{ed}logo/Uno.md"), "uno")?;
        let space = Directory::open(folder.path())?;
        let to = "Epi\u{301}logo/uno.md";
        Store::default().relocate(&space, "Ep\u{ed}logo/Uno.md", to)?;
        assert_eq!(names(folder.path())?, ["Ep\u{ed}logo"]);
        assert_eq!(names(&folder.path().join("Ep\u{ed}logo"))?, ["uno.md"]);
        assert_eq!(space.read(Path::new(to))?, b"uno");
        Ok(())
    }

    #[test]
    fn a_name_that_cannot_be_changed_keeps_the_one_it_had() -> Result<(), Box<dyn Error>> {
        let folder = tempfile::tempdir()?;
        fs::write(folder.path().join("Uno.md"), "uno")?;
        let space = Directory::open(folder.path())?;
        fs::set_permissions(folder.path(), fs::Permissions::from_mode(0o555))?;
        let done = Store::default().relocate(&space, "Uno.md", "uno.md");
        fs::set_permissions(folder.path(), fs::Permissions::from_mode(0o755))?;
        assert!(done.is_err());
        assert_eq!(names(folder.path())?, ["Uno.md"]);
        assert_eq!(fs::read(folder.path().join("Uno.md"))?, b"uno");
        Ok(())
    }
}
