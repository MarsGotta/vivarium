//! Versioned review metadata, using the store's checked writes for existing and new files.

use std::{
    fs::{self, File},
    io,
    path::{Component, Path, PathBuf},
};

use serde::{Serialize, de::DeserializeOwned};

use super::{Store, WriteError, create_dir, hash};

/// Serializes a branch write and its review records with other instances of Vivarium.
pub(crate) fn lock(work: &Path) -> io::Result<File> {
    let directory = File::open(work)?;
    super::decisions::lock_file(&directory)?;
    Ok(directory)
}

pub(crate) struct Sidecar {
    path: PathBuf,
    bytes: Option<Vec<u8>>,
}

impl Sidecar {
    pub(crate) fn exists(&self) -> bool {
        self.bytes.is_some()
    }

    pub(crate) fn clear(&mut self) -> io::Result<()> {
        if self.bytes.is_some() {
            fs::remove_file(&self.path)?;
            self.bytes = None;
        }
        Ok(())
    }

    pub(crate) fn decode<T: DeserializeOwned>(&self) -> io::Result<Option<T>> {
        self.bytes
            .as_deref()
            .map(serde_json::from_slice)
            .transpose()
            .map_err(io::Error::other)
    }

    pub(crate) fn save(
        &mut self,
        store: &mut Store,
        data: &impl Serialize,
    ) -> Result<(), WriteError> {
        let mut bytes = serde_json::to_vec(data).map_err(io::Error::other)?;
        bytes.push(b'\n');
        match &self.bytes {
            Some(old) if *old == bytes => return Ok(()),
            Some(old) => store.write(&self.path, &bytes, &hash(old))?,
            None => {
                if let Some(parent) = self.path.parent() {
                    create_dir(parent)?;
                }
                store.create(&self.path, &bytes)?;
            }
        }
        self.bytes = Some(bytes);
        Ok(())
    }
}

fn sidecar(work: &Path, branch: &Path, folder: &str) -> io::Result<Sidecar> {
    let relative = branch.strip_prefix(work).map_err(io::Error::other)?;
    let mut name = relative.as_os_str().to_os_string();
    name.push(".json");
    let relative = Path::new(".vivarium").join(folder).join(name);
    let path = checked_path(work, &relative)?;
    let bytes = match fs::read(&path) {
        Ok(source) => Some(source),
        Err(error) if error.kind() == io::ErrorKind::NotFound => None,
        Err(error) => return Err(error),
    };
    Ok(Sidecar { path, bytes })
}

fn checked_path(work: &Path, relative: &Path) -> io::Result<PathBuf> {
    let mut path = work.to_path_buf();
    for component in relative.components() {
        let Component::Normal(name) = component else {
            return Err(io::Error::other("invalid review path"));
        };
        path.push(name);
        match fs::symlink_metadata(&path) {
            Ok(meta) if meta.file_type().is_symlink() || !(meta.is_dir() || meta.is_file()) => {
                return Err(io::Error::other(
                    "review path is not a regular file or directory",
                ));
            }
            Ok(_) => {}
            Err(error) if error.kind() == io::ErrorKind::NotFound => {}
            Err(error) => return Err(error),
        }
    }
    Ok(path)
}

pub(crate) fn leaves(work: &Path, branch: &Path) -> io::Result<Sidecar> {
    sidecar(work, branch, "leaves")
}

pub(crate) fn tracking(work: &Path, branch: &Path) -> io::Result<Sidecar> {
    sidecar(work, branch, "comment-anchors")
}

pub(crate) fn pending(work: &Path, branch: &Path) -> io::Result<Sidecar> {
    sidecar(work, branch, "comment-decisions")
}
