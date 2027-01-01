//! The space a phone has before anything is brought: its mark and nothing of hers. The one of the copy takes its place, and what was
//! there is kept beside the phone's own things.

use std::fs;
use std::io;
use std::os::fd::AsFd as _;
use std::path::Path;

use crate::store::{Directory, WriteError, hash, side, write_stamped};

const MARK: &str = "vivarium.yml";
const KEPT: &str = ".vivarium/phone/before-copy";
/// What such a space may hold.
const OWN: [&str; 3] = [MARK, ".git", ".vivarium"];

/// Whether `root` is a phone's space with nothing of the author's in it.
pub(super) fn is_one(root: &Path) -> io::Result<bool> {
    if !side::on_phone(root) || !root.join(MARK).is_file() {
        return Ok(false);
    }
    for entry in fs::read_dir(root)? {
        let name = entry?.file_name();
        if !OWN.iter().any(|own| name == *own) {
            return Ok(false);
        }
    }
    Ok(true)
}

/// Keeps its mark and its versions aside, so that the history of the copy starts clean.
pub(super) fn set_aside(root: &Path) -> io::Result<()> {
    let kept = root.join(KEPT);
    fs::create_dir_all(&kept)?;
    fs::copy(root.join(MARK), kept.join(MARK))?;
    let repository = root.join(".git");
    if repository.exists() {
        fs::rename(repository, kept.join("git"))?;
    }
    Ok(())
}

/// Puts the copy's mark where the empty space's was, when that one is still as it was kept. Any other stays.
pub(crate) fn replace_the_mark(space: &Directory, content: &[u8]) -> io::Result<()> {
    let relative = Path::new(MARK);
    let was = space.read(relative)?;
    let kept = space.read(&Path::new(KEPT).join(MARK)).ok();
    if kept.as_ref() != Some(&was) {
        return Ok(());
    }
    let parent = space.parent_of(relative, false)?;
    write_stamped(parent.as_fd(), relative, content, &hash(&was))
        .map(drop)
        .map_err(|error| match error {
            WriteError::Changed => io::Error::other("the mark changed"),
            WriteError::Io(error) => error,
        })
}
