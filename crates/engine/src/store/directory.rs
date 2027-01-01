//! Operations below an opened directory. Each component is opened without following links.

use std::ffi::OsString;
use std::fs::{self, File};
use std::io::{self, Read};
use std::os::fd::{AsFd, BorrowedFd};
use std::os::unix::ffi::OsStrExt;
use std::os::unix::fs::MetadataExt;
use std::path::{Component, Path, PathBuf};
use std::sync::Arc;

use rustix::fs::{AtFlags, CWD, Dir, FileType, Mode, OFlags, mkdirat, openat, statat};
use rustix::io::Errno;
use vivarium_core::normalize_name;

use crate::base::reads;

/// How many times a file that is replaced over and over is opened before giving up.
const REPLACED_TRIES: usize = 100;

/// What an entry of a directory is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum EntryKind {
    Directory,
    File,
    /// A link, or anything else that is neither.
    Other,
}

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
        Ok(self
            .read_entries(path)?
            .filter_map(Result::ok)
            .filter_map(|(name, kind)| match kind {
                EntryKind::Directory => Some((name, true)),
                EntryKind::File => Some((name, false)),
                EntryKind::Other => None,
            })
            .collect())
    }

    /// Whether `path` cannot be a new name: it is there already, or something in its folder has the same name but for case or accents.
    /// An iPhone's disk keeps both, a Mac's cannot, and the two would be mixed as soon as they met.
    pub(crate) fn has_name(&self, path: &Path) -> io::Result<bool> {
        let (Some(parent), Some(name)) = (path.parent(), path.file_name()) else {
            return Ok(false);
        };
        match self.descend(parent, false) {
            Ok(folder) => holds_name(&folder, Path::new(name)),
            Err(error) if error.kind() == io::ErrorKind::NotFound => self.has_name(parent),
            Err(error) => Err(error),
        }
    }

    /// Lists everything below one opened directory, or fails: what it does not name is not there.
    pub(crate) fn listing(&self, path: &Path) -> io::Result<Vec<(OsString, EntryKind)>> {
        self.read_entries(path)?.collect()
    }

    fn read_entries(
        &self,
        path: &Path,
    ) -> io::Result<impl Iterator<Item = io::Result<(OsString, EntryKind)>>> {
        let folder = self.descend(path, false)?;
        Ok(Dir::read_from(&folder)?.filter_map(move |entry| {
            let entry = match entry {
                Ok(entry) => entry,
                Err(error) => return Some(Err(error.into())),
            };
            let name = entry.file_name();
            if matches!(name.to_bytes(), b"." | b"..") {
                return None;
            }
            let kind = match entry.file_type() {
                FileType::Unknown => match statat(&folder, name, AtFlags::SYMLINK_NOFOLLOW) {
                    Ok(stat) => FileType::from_raw_mode(stat.st_mode),
                    Err(Errno::NOENT) => return None,
                    Err(error) => return Some(Err(error.into())),
                },
                kind => kind,
            };
            let kind = match kind {
                FileType::Directory => EntryKind::Directory,
                FileType::RegularFile => EntryKind::File,
                _ => EntryKind::Other,
            };
            let name = std::ffi::OsStr::from_bytes(name.to_bytes()).to_owned();
            Some(Ok((name, kind)))
        }))
    }

    /// Opens a file that has this name and no other. One replaced between opening it and looking at
    /// it has no name left: what has the name now is opened instead.
    pub(crate) fn open_regular(&self, relative: &Path) -> io::Result<File> {
        let name = relative.file_name().ok_or_else(invalid_path)?;
        let folder = self.parent_of(relative, false)?;
        for _ in 0..REPLACED_TRIES {
            let file = open_file(folder.as_fd(), Path::new(name))?;
            match file.metadata()?.nlink() {
                0 => {}
                1 => return Ok(file),
                _ => break,
            }
        }
        Err(io::Error::other("expected a file with one directory entry"))
    }

    pub(crate) fn read(&self, relative: &Path) -> io::Result<Vec<u8>> {
        reads::note_file(&self.path.join(relative));
        let mut bytes = Vec::new();
        self.open_regular(relative)?.read_to_end(&mut bytes)?;
        Ok(bytes)
    }
}

fn invalid_path() -> io::Error {
    io::Error::other("invalid path inside the work")
}

/// Whether something in the folder has this name, whatever its case or accents.
pub(super) fn holds_name(folder: &File, name: &Path) -> io::Result<bool> {
    let wanted = normalize_name(&name.to_string_lossy());
    for entry in Dir::read_from(folder)? {
        let entry = entry?;
        if normalize_name(&entry.file_name().to_string_lossy()) == wanted {
            return Ok(true);
        }
    }
    Ok(false)
}

fn make_directory(parent: &File, name: &Path) -> io::Result<File> {
    if holds_name(parent, name)? {
        // It was made meanwhile, or it is there with another spelling, and a second one is not made beside it.
        return open_directory(parent.as_fd(), name).map_err(|error| match error.kind() {
            io::ErrorKind::NotFound => io::ErrorKind::AlreadyExists.into(),
            _ => error,
        });
    }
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
    reads::note_file(name);
    let mut bytes = Vec::new();
    open_file(dir, name)?.read_to_end(&mut bytes)?;
    Ok(bytes)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::store::{Store, WriteError};

    /// The names of a folder, in order.
    fn names(folder: &Path) -> io::Result<Vec<String>> {
        let entries = fs::read_dir(folder)?;
        let mut names = entries
            .map(|entry| Ok(entry?.file_name().to_string_lossy().into_owned()))
            .collect::<io::Result<Vec<String>>>()?;
        names.sort();
        Ok(names)
    }

    #[test]
    fn a_name_is_taken_whatever_its_case_or_accents() -> io::Result<()> {
        let root = tempfile::tempdir()?;
        fs::create_dir(root.path().join("Faro"))?;
        fs::write(root.path().join("Faro/Cap\u{ed}tulo.md"), "uno")?;
        let space = Directory::open(root.path())?;
        // Where the disk tells them apart, a folder with the other spelling is no place for a new file.
        let apart = fs::symlink_metadata(root.path().join("faro")).is_err();
        let names = [
            ("Faro/Cap\u{ed}tulo.md", true),
            ("Faro/capi\u{301}tulo.md", true),
            ("faro", true),
            ("Faro/otro.md", false),
            ("isla/Cap\u{ed}tulo.md", false),
            ("faro/otro.md", apart),
        ];
        for (name, taken) in names {
            assert_eq!(space.has_name(Path::new(name))?, taken, "{name}");
        }
        Ok(())
    }

    /// Writes the file anew many times, each one put in the place of the one before.
    fn replaces(folder: &Path, path: &Path) -> io::Result<()> {
        for turn in 0..400_u32 {
            let aside = folder.join("aside");
            fs::write(&aside, turn.to_string())?;
            fs::rename(&aside, path)?;
        }
        Ok(())
    }

    #[test]
    fn a_file_replaced_while_it_is_opened_is_read_as_it_is_now() -> Result<(), WriteError> {
        let root = tempfile::tempdir()?;
        let path = root.path().join("parte.md");
        fs::write(&path, "0")?;
        let space = Directory::open(root.path())?;
        std::thread::scope(|scope| {
            let writer = scope.spawn(|| replaces(root.path(), &path));
            while !writer.is_finished() {
                space.read(Path::new("parte.md"))?;
            }
            writer.join().map_err(|_| io::ErrorKind::Other)?
        })?;
        Ok(())
    }

    #[test]
    fn a_file_with_a_second_name_is_not_read() -> io::Result<()> {
        let root = tempfile::tempdir()?;
        fs::write(root.path().join("parte.md"), "uno")?;
        fs::hard_link(root.path().join("parte.md"), root.path().join("otra.md"))?;
        let space = Directory::open(root.path())?;
        assert!(space.read(Path::new("parte.md")).is_err());
        Ok(())
    }

    #[test]
    fn nothing_new_is_made_beside_its_own_name_in_another_case() -> Result<(), WriteError> {
        let root = tempfile::tempdir()?;
        fs::create_dir(root.path().join("Faro"))?;
        fs::write(root.path().join("Faro/Nora.md"), "Nora")?;
        let space = Directory::open(root.path())?;
        let mut store = Store::default();
        let same = store.create(&root.path().join("Faro/nora.md"), b"otra");
        assert_eq!(
            same.map_err(|e| e.kind()),
            Err(io::ErrorKind::AlreadyExists)
        );
        // On a disk that tells the two apart, neither the folder nor what goes in it.
        let _ = space.parent_of(Path::new("faro/x.md"), true);
        let work = store.create_work(
            root.path(),
            "faro",
            vec![("index.md".into(), String::new())],
        );
        assert_eq!(
            work.map(drop).map_err(|e| e.kind()),
            Err(io::ErrorKind::AlreadyExists)
        );
        assert_eq!(names(root.path())?, ["Faro"]);
        assert_eq!(names(&root.path().join("Faro"))?, ["Nora.md"]);
        assert_eq!(space.read(Path::new("Faro/Nora.md"))?, b"Nora");
        Ok(())
    }
}
