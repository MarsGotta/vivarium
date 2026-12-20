//! Operations below an opened directory. Each component is opened without following links.

use std::ffi::OsString;
use std::fs::{self, File};
use std::io::{self, Read};
use std::os::fd::{AsFd, BorrowedFd};
use std::os::unix::{ffi::OsStrExt, fs::MetadataExt};
use std::path::{Component, Path, PathBuf};
use std::sync::Arc;

use rustix::fs::{AtFlags, CWD, Dir, FileType, Mode, OFlags, mkdirat, openat, statat};
use rustix::io::Errno;

#[derive(Clone)]
pub(crate) struct Directory {
    path: PathBuf,
    file: Arc<File>,
}

impl Directory {
    pub(crate) fn open(path: &Path) -> io::Result<Self> {
        Ok(Self {
            path: path.to_owned(),
            file: Arc::new(open_directory(CWD, path)?),
        })
    }

    pub(crate) fn path(&self) -> &Path {
        &self.path
    }

    pub(crate) fn reopen(&self) -> io::Result<File> {
        open_directory(self.file.as_fd(), Path::new("."))
    }

    pub(crate) fn is_current(&self) -> bool {
        fs::symlink_metadata(&self.path)
            .and_then(|named| self.file.metadata().map(|held| (named, held)))
            .is_ok_and(|(named, held)| {
                named.is_dir() && named.dev() == held.dev() && named.ino() == held.ino()
            })
    }

    pub(crate) fn parent_of(&self, relative: &Path, create: bool) -> io::Result<File> {
        self.descend(relative.parent().ok_or_else(invalid_path)?, create)
    }

    fn descend(&self, path: &Path, create: bool) -> io::Result<File> {
        let mut parent = self.file.try_clone()?;
        for component in path.components() {
            let Component::Normal(name) = component else {
                return Err(invalid_path());
            };
            let name = Path::new(name);
            parent = match open_directory(parent.as_fd(), name) {
                Err(error) if create && error.kind() == io::ErrorKind::NotFound => {
                    make_directory(&parent, name)?
                }
                next => next?,
            };
        }
        Ok(parent)
    }

    /// What the file system says of a real directory below this one, never following a link.
    pub(crate) fn directory_metadata(&self, path: &Path) -> io::Result<fs::Metadata> {
        self.descend(path, false)?.metadata()
    }

    /// Lists the regular files and real directories below one opened directory.
    pub(crate) fn entries(&self, path: &Path) -> io::Result<Vec<(OsString, bool)>> {
        let folder = self.descend(path, false)?;
        Ok(Dir::read_from(&folder)?
            .filter_map(Result::ok)
            .filter_map(|entry| {
                let name = entry.file_name();
                if matches!(name.to_bytes(), b"." | b"..") {
                    return None;
                }
                let kind = match entry.file_type() {
                    FileType::Unknown => FileType::from_raw_mode(
                        statat(&folder, name, AtFlags::SYMLINK_NOFOLLOW)
                            .ok()?
                            .st_mode,
                    ),
                    kind => kind,
                };
                let name = std::ffi::OsStr::from_bytes(name.to_bytes());
                match kind {
                    FileType::Directory => Some((name.to_owned(), true)),
                    FileType::RegularFile => Some((name.to_owned(), false)),
                    _ => None,
                }
            })
            .collect())
    }

    pub(crate) fn open_regular(&self, relative: &Path) -> io::Result<File> {
        let name = relative.file_name().ok_or_else(invalid_path)?;
        let file = open_file(self.parent_of(relative, false)?.as_fd(), Path::new(name))?;
        if file.metadata()?.nlink() != 1 {
            return Err(io::Error::other("expected a file with one directory entry"));
        }
        Ok(file)
    }

    pub(crate) fn read(&self, relative: &Path) -> io::Result<Vec<u8>> {
        let mut bytes = Vec::new();
        self.open_regular(relative)?.read_to_end(&mut bytes)?;
        Ok(bytes)
    }
}

fn invalid_path() -> io::Error {
    io::Error::other("invalid path inside the work")
}

fn make_directory(parent: &File, name: &Path) -> io::Result<File> {
    match mkdirat(parent, name, Mode::from_bits_truncate(0o777)) {
        Ok(()) | Err(Errno::EXIST) => open_directory(parent.as_fd(), name),
        Err(error) => Err(error.into()),
    }
}

pub(super) fn open_directory(parent: BorrowedFd<'_>, name: &Path) -> io::Result<File> {
    let flags = OFlags::RDONLY | OFlags::DIRECTORY | OFlags::NOFOLLOW | OFlags::CLOEXEC;
    openat(parent, name, flags, Mode::empty())
        .map(File::from)
        .map_err(|error| match error {
            Errno::LOOP | Errno::NOTDIR => {
                io::Error::other("expected a directory without symbolic links")
            }
            _ => error.into(),
        })
}

pub(super) fn open_file(dir: BorrowedFd<'_>, name: &Path) -> io::Result<File> {
    let flags = OFlags::RDONLY | OFlags::NOFOLLOW | OFlags::NONBLOCK | OFlags::CLOEXEC;
    let file = File::from(openat(dir, name, flags, Mode::empty())?);
    if !file.metadata()?.is_file() {
        return Err(io::Error::other("expected a regular file"));
    }
    Ok(file)
}

pub(super) fn read_file(dir: BorrowedFd<'_>, name: &Path) -> io::Result<Vec<u8>> {
    let mut bytes = Vec::new();
    open_file(dir, name)?.read_to_end(&mut bytes)?;
    Ok(bytes)
}
