//! What goes aside, whole and in one rename. A phone's author space makes way for an empty one and is deleted from there: were it
//! emptied where it is, a cut in the middle would leave what the phone remembers of its Mac beside files that are not there any more,
//! and the next sync would take them off the Mac too. And a file of the app's own that cannot be read makes way for a new one.

use std::ffi::OsStr;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use rustix::fs::{CWD, RenameFlags, renameat_with};
use rustix::io::Errno;

use super::Directory;
use super::creation::new_space;
use super::relocate::rename;

/// Moves a file of the app's own that cannot be read to a name of its own beside it, never over another: a new one can begin and
/// nothing of the old one is lost.
pub(crate) fn put_unreadable_aside(file: &Path) -> io::Result<()> {
    let name = file.file_name().and_then(OsStr::to_str);
    let name = name.ok_or_else(|| io::Error::other("the file has no name"))?;
    for count in 1..1000 {
        let aside = file.with_file_name(format!("{name}.unreadable-{count}"));
        match renameat_with(CWD, file, CWD, &aside, RenameFlags::NOREPLACE) {
            Err(Errno::EXIST) => {}
            moved => return Ok(moved?),
        }
    }
    Err(io::ErrorKind::AlreadyExists.into())
}

/// The folder a space is in, its name and the one it goes aside under.
fn names(root: &Path) -> io::Result<(&Path, &str, String)> {
    let named = root
        .parent()
        .zip(root.file_name().and_then(OsStr::to_str))
        .ok_or_else(|| io::Error::other("the space has no name"))?;
    Ok((named.0, named.1, format!(".{}.leaving", named.1)))
}

/// Puts an empty author space in the place of the one at `root`, which goes aside; `clear_aside` deletes it. When the empty one cannot
/// be made, the one that was there goes back to its place.
pub(crate) fn start_over(root: &Path) -> io::Result<()> {
    clear_aside(root)?;
    let (parent, name, aside) = names(root)?;
    let folder = Directory::open(parent)?.reopen()?;
    rename((&folder, name), (&folder, &aside))?;
    match new_space(parent, name, false) {
        Ok(_) => Ok(()),
        Err(error) => {
            rename((&folder, &aside), (&folder, name))?;
            Err(error)
        }
    }
}

/// Deletes the space that made way for the one at `root`, when there is one.
pub(crate) fn clear_aside(root: &Path) -> io::Result<()> {
    let (parent, _, aside) = names(root)?;
    let aside: PathBuf = parent.join(aside);
    match fs::symlink_metadata(&aside) {
        Ok(found) if found.is_dir() => fs::remove_dir_all(&aside),
        Ok(_) => Ok(()),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(()),
        Err(error) => Err(error),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    type Test = Result<(), Box<dyn std::error::Error>>;

    fn space() -> Result<(tempfile::TempDir, PathBuf), Box<dyn std::error::Error>> {
        let documents = tempfile::tempdir()?;
        let root = documents.path().join("Espacio");
        fs::create_dir_all(root.join("work"))?;
        fs::write(root.join("vivarium.yml"), "vivarium: 1\n")?;
        fs::write(root.join("work/index.md"), "suyo")?;
        Ok((documents, root))
    }

    fn names_in(folder: &Path) -> io::Result<Vec<String>> {
        let mut names = fs::read_dir(folder)?
            .map(|entry| Ok(entry?.file_name().to_string_lossy().into_owned()))
            .collect::<io::Result<Vec<_>>>()?;
        names.sort();
        Ok(names)
    }

    #[test]
    fn the_space_goes_aside_whole_and_an_empty_one_takes_its_place() -> Test {
        let (documents, root) = space()?;
        start_over(&root)?;
        assert_eq!(names_in(&root)?, ["vivarium.yml"]);
        let aside = documents.path().join(".Espacio.leaving");
        assert_eq!(fs::read_to_string(aside.join("work/index.md"))?, "suyo");
        clear_aside(&root)?;
        assert_eq!(names_in(documents.path())?, ["Espacio"]);
        clear_aside(&root)?;
        Ok(())
    }

    /// One left from an earlier time that was cut before it was deleted does not stop the next one.
    #[test]
    fn one_that_was_left_aside_makes_room_for_the_next() -> Test {
        let (documents, root) = space()?;
        start_over(&root)?;
        fs::write(root.join("nuevo.md"), "otro")?;
        start_over(&root)?;
        assert_eq!(names_in(&root)?, ["vivarium.yml"]);
        let aside = documents.path().join(".Espacio.leaving");
        assert_eq!(names_in(&aside)?, ["nuevo.md", "vivarium.yml"]);
        Ok(())
    }

    /// Nothing but the folder it made is deleted: a link or a file with that name is not followed nor touched.
    #[test]
    fn a_link_with_that_name_is_not_followed() -> Test {
        let (documents, root) = space()?;
        let other = tempfile::tempdir()?;
        fs::write(other.path().join("ajeno.md"), "ajeno")?;
        std::os::unix::fs::symlink(other.path(), documents.path().join(".Espacio.leaving"))?;
        clear_aside(&root)?;
        assert!(start_over(&root).is_err());
        assert_eq!(names_in(other.path())?, ["ajeno.md"]);
        assert_eq!(fs::read_to_string(root.join("work/index.md"))?, "suyo");
        Ok(())
    }

    /// The empty space cannot be made: hers is where it was.
    #[test]
    fn hers_goes_back_when_the_empty_one_cannot_be_made() -> Test {
        use std::os::unix::fs::PermissionsExt;
        let (documents, root) = space()?;
        // A folder where names can be neither added nor changed: the first rename fails, and nothing moved.
        fs::set_permissions(documents.path(), fs::Permissions::from_mode(0o555))?;
        let failed = start_over(&root).is_err();
        fs::set_permissions(documents.path(), fs::Permissions::from_mode(0o755))?;
        assert!(failed);
        assert_eq!(names_in(documents.path())?, ["Espacio"]);
        assert_eq!(fs::read_to_string(root.join("work/index.md"))?, "suyo");
        Ok(())
    }
}
