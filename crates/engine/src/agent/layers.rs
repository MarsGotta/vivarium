//! The two layers of the author's own on disk: the space's `.vivarium/agent/` and the open work's.
//! Every read goes through an opened [`Directory`], so no link is followed and no path is built from
//! what a tool, the UI or a file says.

use std::io::{self, Read};
use std::path::Path;

use super::memory::AgentLayer;
use crate::store::Directory;

/// Where each layer keeps the agent's files, below its folder.
pub(super) const FOLDER: &str = ".vivarium/agent";
pub(super) const MEMORY_FOLDER: &str = ".vivarium/agent/memory";
/// The largest file of a layer that is read at all.
const FILE_LIMIT: u64 = 1024 * 1024;

/// The author space and, when one is open, the work inside it.
#[derive(Clone)]
pub(crate) struct Layers {
    space: Directory,
    work: Option<Directory>,
}

/// A file that is there but cannot be read as plain text.
#[derive(Debug)]
pub(super) struct Unreadable;

impl Layers {
    /// The layers around `work`, which sits directly inside its author space.
    pub(crate) fn open(work: &Directory) -> io::Result<Self> {
        let space = work
            .path()
            .parent()
            .ok_or_else(|| io::Error::other("the work has no author space"))?;
        Ok(Self {
            space: Directory::open(space)?,
            work: Some(work.clone()),
        })
    }

    /// The author space alone, for Settings, where no work is open.
    pub(crate) fn space_only(space: &Path) -> io::Result<Self> {
        Ok(Self {
            space: Directory::open(space)?,
            work: None,
        })
    }

    /// The folder of a layer; the work's is not there when no work is open.
    pub(crate) fn directory(&self, layer: AgentLayer) -> Option<&Directory> {
        match layer {
            AgentLayer::Space => Some(&self.space),
            AgentLayer::Work => self.work.as_ref(),
        }
    }

    /// The folder whose lock serializes the author's writes: the work's, or the space's alone.
    pub(crate) fn lock_directory(&self) -> &Directory {
        self.work.as_ref().unwrap_or(&self.space)
    }

    /// The text of a file of a layer's agent folder, or nothing when it is not there.
    pub(super) fn text(&self, layer: AgentLayer, name: &str) -> Result<Option<String>, Unreadable> {
        match self.directory(layer) {
            Some(directory) => read_text(directory, &Path::new(FOLDER).join(name)),
            None => Ok(None),
        }
    }
}

/// A plain UTF-8 file below `directory`, or nothing when there is no such file.
pub(super) fn read_text(
    directory: &Directory,
    relative: &Path,
) -> Result<Option<String>, Unreadable> {
    let file = match directory.open_regular(relative) {
        Ok(file) => file,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(None),
        Err(_) => return Err(Unreadable),
    };
    let mut bytes = Vec::new();
    file.take(FILE_LIMIT + 1)
        .read_to_end(&mut bytes)
        .map_err(|_| Unreadable)?;
    if u64::try_from(bytes.len()).is_ok_and(|length| length > FILE_LIMIT) {
        return Err(Unreadable);
    }
    String::from_utf8(bytes)
        .ok()
        .filter(|text| !text.contains('\0'))
        .map(Some)
        .ok_or(Unreadable)
}
