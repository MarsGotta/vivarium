//! What a save that was cut short left behind, put back before the folder it is in is read.

use std::ffi::OsString;
use std::fs::File;
use std::os::fd::AsFd;
use std::os::unix::ffi::OsStrExt;
use std::path::Path;

use rustix::fs::{AtFlags, CWD, FileType, statat, unlinkat};
use rustix::io::Errno;

use crate::base::trouble_log::Heeded;
use crate::store::{aside_target, directory, move_if_absent};

/// A file left under an aside name by a save that stopped before it put its text in place.
struct Backup {
    /// The name the file goes back to.
    target: String,
    /// The name it is under now, in the folder that was being read.
    name: OsString,
    /// Content modification time, with the backup name breaking ties.
    order: (i64, i64, OsString),
}

impl Backup {
    /// Whether an entry of a folder is a backup this module made: an ordinary file, with one name,
    /// under exactly the name `aside_name` gives, never a link and never a folder.
    fn of(name: &std::ffi::OsStr, stat: &rustix::fs::Stat) -> Option<Backup> {
        if FileType::from_raw_mode(stat.st_mode) != FileType::RegularFile || stat.st_nlink != 1 {
            return None;
        }
        let target = aside_target(name.to_str()?)?.to_owned();
        Some(Backup {
            target,
            name: name.to_owned(),
            order: (stat.st_mtime, stat.st_mtime_nsec, name.to_owned()),
        })
    }
}

/// How deep the recovery goes below the folder it starts in: no real work is nearer this than a loop is.
const RECOVERY_DEPTH: usize = 64;

/// Restores files left by interrupted saves in a work, or in another folder of the space, before anything there is read: of each
/// name, the backup with the newest content goes back to that name when nothing is there, and the older ones stay where they are.
/// Nothing is ever put over a file that is there.
///
/// Only ordinary files are recovered, and only those under the names a save gives its backups. Every folder is opened from the one
/// above it without following a link, and every move is made inside the folder that was opened, so a folder that is swapped for a
/// link while the recovery runs is not entered. Symbolic links, unreadable folders and what git keeps are skipped.
pub(crate) fn restore_interrupted_saves(dir: &Path) {
    if let Ok(folder) = directory::open_directory(CWD, dir) {
        restore_folder(&folder, 0);
    }
}

/// The same for the space's own files: the ones in the space folder itself and everything in its `.vivarium` folder.
pub(crate) fn restore_space_files(space: &Path) {
    let Ok(folder) = directory::open_directory(CWD, space) else {
        return;
    };
    restore_files(&folder);
    if let Ok(own) = directory::open_directory(folder.as_fd(), Path::new(".vivarium")) {
        restore_folder(&own, 1);
    }
}

/// What the recovery looks at in an opened folder, with what each is, not following links: its folders, and the hidden names, as every
/// one a save gives is.
fn folder_entries(folder: &File) -> Vec<(OsString, rustix::fs::Stat)> {
    let Ok(entries) = rustix::fs::Dir::read_from(folder) else {
        return Vec::new();
    };
    entries
        .filter_map(Result::ok)
        .filter_map(|item| {
            let name = std::ffi::OsStr::from_bytes(item.file_name().to_bytes());
            let hidden = name.as_bytes().starts_with(b".");
            if name == "." || name == ".." {
                return None;
            }
            if !hidden && item.file_type() == FileType::RegularFile {
                return None;
            }
            let stat = statat(folder, Path::new(name), AtFlags::SYMLINK_NOFOLLOW).ok()?;
            Some((name.to_owned(), stat))
        })
        .collect()
}

fn restore_folder(folder: &File, depth: usize) {
    for name in restore_files(folder) {
        if depth < RECOVERY_DEPTH
            && name != ".git"
            && let Ok(inner) = directory::open_directory(folder.as_fd(), Path::new(&name))
        {
            restore_folder(&inner, depth + 1);
        }
    }
}

/// Recovers the files of one folder, and says which folders it has.
fn restore_files(folder: &File) -> Vec<OsString> {
    let mut backups = Vec::new();
    let mut folders = Vec::new();
    for (name, stat) in folder_entries(folder) {
        if FileType::from_raw_mode(stat.st_mode) == FileType::Directory {
            folders.push(name);
        } else {
            drop_second_name(folder, &name, &stat);
            backups.extend(Backup::of(&name, &stat));
        }
    }
    restore_newest_first(folder, backups);
    folders
}

/// A new file is made by moving its scratch copy to its name; an older version of the store linked
/// it instead, and a crash between the link and the removal of the scratch name left the file with
/// two names, which the store will not read. When the scratch name and the file's own name are the
/// same file, the scratch name goes.
fn drop_second_name(folder: &File, name: &std::ffi::OsStr, stat: &rustix::fs::Stat) {
    let Some(target) = name.to_str().and_then(scratch_target) else {
        return;
    };
    if FileType::from_raw_mode(stat.st_mode) != FileType::RegularFile || stat.st_nlink != 2 {
        return;
    }
    let same = statat(folder, Path::new(target), AtFlags::SYMLINK_NOFOLLOW)
        .is_ok_and(|other| (other.st_dev, other.st_ino) == (stat.st_dev, stat.st_ino));
    if same {
        let _ = unlinkat(folder, Path::new(name), AtFlags::empty());
    }
}

/// The name a scratch copy was made for: `.<name>.vivarium-tmp-<process>-<count>`.
fn scratch_target(name: &str) -> Option<&str> {
    let (target, suffix) = name.strip_prefix('.')?.rsplit_once(".vivarium-tmp-")?;
    let (process, count) = suffix.split_once('-')?;
    let digits = |text: &str| !text.is_empty() && text.bytes().all(|byte| byte.is_ascii_digit());
    (!target.is_empty() && digits(process) && digits(count)).then_some(target)
}

fn restore_newest_first(folder: &File, mut backups: Vec<Backup>) {
    backups.sort_unstable_by(|a, b| b.order.cmp(&a.order));
    for backup in backups {
        let (name, target) = (Path::new(&backup.name), Path::new(&backup.target));
        let moved = match move_if_absent(folder.as_fd(), name, target) {
            // The volume decides which spellings refer to the same target.
            Err(Errno::EXIST) => Ok(()),
            other => other,
        };
        // Leave the remaining backups in this folder in place if a newer one could not move.
        if moved.noted("work", "file-not-put-back").is_none() {
            break;
        }
    }
}
