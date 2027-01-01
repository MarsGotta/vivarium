//! The two layers of the author's own on disk: the space's `.vivarium/agent/` and the open work's.
//! Every read goes through an opened [`Directory`], so no link is followed and no path is built from
//! what a tool, the UI or a file says.

use std::ffi::OsString;
use std::fs::File;
use std::io::{self, Read};
use std::path::{Path, PathBuf};

use crate::store::Directory;
use crate::store::outcomes::FOLDER;
use crate::store::review::{self, Sidecar};
use crate::team::memory::entries::AgentLayer;

pub(crate) const MEMORY_FOLDER: &str = ".vivarium/agent/memory";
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
pub(crate) struct Unreadable;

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
    pub(crate) fn text(&self, layer: AgentLayer, name: &str) -> Result<Option<String>, Unreadable> {
        self.read(layer, &Path::new(FOLDER).join(name))
    }

    /// The text of a file of a layer, or nothing when it is not there. One being saved is waited for: her memory panel and
    /// the tray save with the work's lock, and Settings with the space's.
    pub(crate) fn read(
        &self,
        layer: AgentLayer,
        relative: &Path,
    ) -> Result<Option<String>, Unreadable> {
        let Some(directory) = self.directory(layer) else {
            return Ok(None);
        };
        text_in(review::open_whole(directory, relative, &self.writers()))
    }

    /// A record of a layer, or nothing when it cannot be read. One being saved is waited for, as a text is.
    pub(crate) fn record(&self, layer: AgentLayer, relative: PathBuf) -> Option<Sidecar> {
        let directory = self.directory(layer)?;
        review::read_among(directory, relative, &self.writers()).ok()
    }

    /// What a folder of a layer holds, with none of its files left out for being saved.
    pub(crate) fn list(&self, layer: AgentLayer, relative: &Path) -> Vec<(OsString, bool)> {
        self.directory(layer)
            .and_then(|directory| review::list_whole(directory, relative, &self.writers()).ok())
            .unwrap_or_default()
    }

    /// The folders whose locks the writers of a layer take, in the order they are taken.
    fn writers(&self) -> Vec<&Directory> {
        self.work.iter().chain([&self.space]).collect()
    }
}

/// A plain UTF-8 file below `directory`, or nothing when there is no such file, for who holds the folder's lock to write it.
pub(crate) fn read_text(
    directory: &Directory,
    relative: &Path,
) -> Result<Option<String>, Unreadable> {
    text_in(directory.open_regular(relative))
}

fn text_in(opened: io::Result<File>) -> Result<Option<String>, Unreadable> {
    let file = match opened {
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::store::review::lock_at;
    use crate::store::{Store, hash, read_mid_save};

    type Tested = Result<(), Box<dyn std::error::Error>>;

    /// What a run reads of a profile at the moment a save under the lock of `writers` has it out of its place.
    fn read_as_it_is_saved(
        layers: &Layers,
        layer: AgentLayer,
        writers: AgentLayer,
    ) -> Result<Option<String>, Box<dyn std::error::Error>> {
        let profile = Path::new(FOLDER).join("profile.md");
        let folder = layers.directory(layer).ok_or("no layer")?;
        std::fs::write(folder.path().join(&profile), "Nora\n")?;
        let lock = layers.directory(writers).ok_or("no layer")?;
        let reader = layers.clone();
        read_mid_save(
            move || reader.text(layer, "profile.md").ok().flatten(),
            || {
                let _files = lock_at(lock)?;
                let base = hash(b"Nora\n");
                Store::default().write_inside(folder, &profile, b"Iris\n", &base)?;
                Ok(())
            },
        )
    }

    #[test]
    fn a_file_of_a_layer_read_while_it_is_saved_is_never_taken_for_absent() -> Tested {
        let space = tempfile::tempdir()?;
        std::fs::create_dir_all(space.path().join("tidewater/.vivarium/agent"))?;
        std::fs::create_dir_all(space.path().join(".vivarium/agent"))?;
        let layers = Layers::open(&Directory::open(&space.path().join("tidewater"))?)?;

        // Her memory panel saves under the work's lock, and Settings under the space's.
        for (layer, writers) in [
            (AgentLayer::Work, AgentLayer::Work),
            (AgentLayer::Space, AgentLayer::Work),
            (AgentLayer::Space, AgentLayer::Space),
        ] {
            let read = read_as_it_is_saved(&layers, layer, writers)?;
            assert_eq!(read.as_deref(), Some("Iris\n"), "{layer:?} {writers:?}");
        }
        Ok(())
    }
}
