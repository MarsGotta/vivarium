//! What a version holds while it is made: the author's index, taken with the lock git itself uses, and a private index of its own.
//!
//! Git's lock is a file, and one left by an app that was killed would stop every version after it. So the lock has a second name in
//! the repository, its owner, which whoever made it holds while it lives: an owner nobody holds proves that the lock is Vivarium's and
//! that nobody will give it back. A lock with no owner is another program's, left to it until nobody has touched it for so long that
//! it is nobody's: an earlier Vivarium left such locks, and so does one on a volume that gives a file no second name.

use std::fs::{self, File};
use std::io;
use std::os::unix::fs::MetadataExt;
use std::path::{Path, PathBuf};
use std::process;
use std::sync::atomic::{AtomicU32, Ordering};
use std::time::{Duration, Instant};

use rustix::fs::{FlockOperation, flock};
use rustix::io::Errno;
use rustix::process::{Pid, test_kill_process};

use super::named;
use crate::base::trouble_log::{Heeded, Level, Line, note};
use crate::store::git::Git;

/// The owner of the lock, whatever holds it but a close, which has its own (`CLOSE_OWNER`).
const OWNER: &str = "vivarium-sync-index";

/// How the owner of a close starts: what follows tells which close it is.
pub(super) const CLOSE_OWNER: &str = "vivarium-close-index-";

/// How the folder of a private index starts: what follows is the process that made it and a count.
const PRIVATE: &str = "vivarium-index-";

/// How many times the index is put in place before the failure is reported.
const INSTALL_TRIES: usize = 3;

/// How long a version the author asked for waits for the one being kept, and how often it looks.
const PATIENCE: Duration = Duration::from_secs(5);
const LOOK_AGAIN: Duration = Duration::from_millis(20);

/// How long a lock with no owner goes untouched before it is nobody's. Git writes one in moments, and leaves it written while an
/// editor is open for the words of a commit, so an empty one is given up much sooner.
const EMPTY_AND_FORGOTTEN: Duration = Duration::from_secs(10 * 60);
const FORGOTTEN: Duration = Duration::from_secs(24 * 60 * 60);

/// Takes the lock when whoever has it lets go. An automatic version gives way instead and is kept
/// after the next pause, but what the author asked for has no next time.
pub(super) fn in_turn(mut take: impl FnMut() -> Option<IndexLock>) -> Option<IndexLock> {
    let until = Instant::now() + PATIENCE;
    loop {
        let taken = take();
        if taken.is_some() || Instant::now() >= until {
            return taken;
        }
        std::thread::sleep(LOOK_AGAIN);
    }
}

pub(super) struct IndexLock {
    path: PathBuf,
    index: PathBuf,
    owner: PathBuf,
    /// The lock and its owner, which are one file. Let go last: while it is held nobody takes them for what a dead process left.
    file: File,
    installed: bool,
}

impl IndexLock {
    /// Holds the author's index; nothing when somebody else does.
    pub(super) fn new(git: &Git) -> Option<Self> {
        Self::named(git, git.dir().join(OWNER))
    }

    /// Holds it under an owner of its own. What a process that ended left held is given back first.
    pub(super) fn named(git: &Git, owner: PathBuf) -> Option<Self> {
        Self::take(git, &owner).or_else(|| {
            give_back(git);
            Self::take(git, &owner)
        })
    }

    fn take(git: &Git, owner: &Path) -> Option<Self> {
        let path = git.dir().join("index.lock");
        Some(Self {
            file: hold(git, owner, &path)?,
            path,
            index: git.dir().join("index"),
            owner: owner.to_path_buf(),
            installed: false,
        })
    }

    pub(super) fn copy_index(&self, copy: &Path) -> io::Result<()> {
        fs::remove_file(copy)?;
        match fs::symlink_metadata(&self.index) {
            Ok(meta) if meta.is_file() => fs::copy(&self.index, copy).map(|_| ()),
            Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(()),
            _ => Err(io::Error::other("the author's index is not a regular file")),
        }
    }

    pub(super) fn fill(&mut self, copy: &Path) -> io::Result<()> {
        let mut updated = File::open(copy)?;
        self.file
            .set_permissions(updated.metadata()?.permissions())?;
        io::copy(&mut updated, &mut self.file)?;
        self.file.sync_all()
    }

    /// Puts the filled index in place. The version is in its branch by now, so a refusal is tried
    /// again before it is given up: an index left holding the old bytes would show the version as a
    /// change waiting to be undone. A refusal that lasts leaves the version recorded all the same.
    pub(super) fn install(&mut self) -> io::Result<()> {
        let mut outcome = fs::rename(&self.path, &self.index);
        for _ in 1..INSTALL_TRIES {
            if outcome.is_ok() {
                break;
            }
            std::thread::sleep(Duration::from_millis(20));
            outcome = fs::rename(&self.path, &self.index);
        }
        self.installed = outcome.is_ok();
        outcome
    }
}

impl Drop for IndexLock {
    fn drop(&mut self) {
        if !self.installed {
            let _ = fs::remove_file(&self.path);
        }
        let _ = fs::remove_file(&self.owner);
    }
}

/// The lock at `path`, held, under both of its names. Where the volume or the system gives a file no second name, it is held as git
/// holds it: one left behind is then told only by how long nobody has touched it.
fn hold(git: &Git, owner: &Path, path: &Path) -> Option<File> {
    // Held before it has either of its names: an owner that nobody holds is never one that is being made.
    let making = Scratch::new(git)?;
    let made = making.index();
    let file = File::create_new(&made).ok()?;
    flock(&file, FlockOperation::NonBlockingLockExclusive).ok()?;
    match fs::hard_link(&made, owner) {
        Ok(()) if fs::hard_link(&made, path).is_ok() => Some(file),
        Ok(()) => {
            let _ = fs::remove_file(owner);
            None
        }
        Err(error) if refuses_links(&error) => File::create_new(path).ok(),
        Err(_) => None,
    }
}

fn refuses_links(error: &io::Error) -> bool {
    use io::ErrorKind::{PermissionDenied, Unsupported};
    matches!(error.kind(), PermissionDenied | Unsupported)
}

pub(super) struct Scratch(PathBuf);

impl Scratch {
    pub(super) fn new(git: &Git) -> Option<Self> {
        static NEXT: AtomicU32 = AtomicU32::new(0);
        let sequence = NEXT.fetch_add(1, Ordering::Relaxed);
        let path = git
            .dir()
            .join(format!("{PRIVATE}{}-{sequence}", process::id()));
        fs::create_dir(&path).ok()?;
        Some(Self(path))
    }

    pub(super) fn index(&self) -> PathBuf {
        self.0.join("index")
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

/// What Vivarium has in the repository while it makes versions, by name.
fn own_names(git: &Git) -> Vec<String> {
    let entries = fs::read_dir(git.dir()).into_iter().flatten();
    entries
        .filter_map(|entry| entry.ok()?.file_name().into_string().ok())
        .filter(|name| name.starts_with("vivarium-"))
        .collect()
}

/// Gives back what the processes that ended while they made a version left held, as when the app is killed: the author's index, and
/// the private ones.
pub(crate) fn recover(root: &Path) {
    let git = Git::new(root);
    if !git.keeps() {
        return;
    }
    give_back(&git);
    for name in own_names(&git) {
        if made_by_the_dead(&name) {
            fs::remove_dir_all(git.dir().join(name)).noted("versions", "private-index-not-deleted");
        }
    }
}

/// Whether it is a private index whose process is not there any more.
fn made_by_the_dead(name: &str) -> bool {
    name.strip_prefix(PRIVATE)
        .and_then(|made| made.split_once('-')?.0.parse().ok())
        .and_then(Pid::from_raw)
        .is_some_and(|made_by| test_kill_process(made_by) == Err(Errno::SRCH))
}

/// Gives the author's index back when whoever held it is gone: somebody of Vivarium's, or whoever left a lock long forgotten.
pub(super) fn give_back(git: &Git) {
    for name in own_names(git) {
        let close = name.strip_prefix(CLOSE_OWNER);
        if close.is_none() && name != OWNER {
            continue;
        }
        let owner = git.dir().join(&name);
        let Some(held) = abandoned(&owner) else {
            continue;
        };
        // A close that reached its branch only had this left to do.
        let reached_head = close.map_or(Some(false), |key| named::reached_head(git, key));
        if let Some(reached_head) = reached_head {
            recover_index(git, (&owner, &held), reached_head)
                .noted("versions", "index-not-recovered");
        }
    }
    delete_forgotten(git).noted("versions", "forgotten-index-lock-not-deleted");
}

/// Deletes a lock that no owner names and nobody has touched for long. It is never put in place of the index: it may be half
/// written, and an index holds nothing of the author's words.
fn delete_forgotten(git: &Git) -> io::Result<()> {
    let lock = git.dir().join("index.lock");
    let found = fs::symlink_metadata(&lock)?;
    let owned = || {
        own_names(git)
            .iter()
            .any(|name| names(&git.dir().join(name), &found))
    };
    // One dated ahead of the clock has no age, and is left.
    let untouched = found.modified()?.elapsed().unwrap_or_default();
    let forgotten = untouched >= FORGOTTEN || found.len() == 0 && untouched >= EMPTY_AND_FORGOTTEN;
    // Looked at last: it may have been given back and taken again meanwhile.
    if found.is_file() && forgotten && !owned() && names(&lock, &found) {
        fs::remove_file(&lock)?;
        note(
            Level::Warn,
            Line::new("versions", "forgotten-index-lock-deleted").num("bytes", found.len() as i64),
        );
    }
    Ok(())
}

/// The owner of a lock, held, when nobody else holds it.
fn abandoned(owner: &Path) -> Option<File> {
    let file = File::open(owner).ok()?;
    flock(&file, FlockOperation::NonBlockingLockExclusive).ok()?;
    // Another may have given it back and taken the index since it was opened.
    names(owner, &file.metadata().ok()?).then_some(file)
}

/// Recovers only a surviving lock proven to be ours, by the owner that is held here.
fn recover_index(git: &Git, (owner, held): (&Path, &File), reached_head: bool) -> io::Result<()> {
    let ours = held.metadata()?;
    let lock = git.dir().join("index.lock");
    if names(&lock, &ours) {
        if reached_head && ours.len() > 0 {
            fs::rename(lock, git.dir().join("index"))?;
        } else {
            fs::remove_file(lock)?;
        }
    }
    fs::remove_file(owner)
}

/// Whether `path` is a name of the file these are the metadata of.
fn names(path: &Path, file: &fs::Metadata) -> bool {
    fs::symlink_metadata(path)
        .is_ok_and(|named| (named.dev(), named.ino()) == (file.dev(), file.ino()))
}

/// Leaves in the space what an app killed in the middle of a version leaves: the index held under `owner` by nobody, and the private
/// one of a process that ended.
#[cfg(test)]
pub(crate) fn cut_a_version(root: &Path, owner: Option<&str>) -> io::Result<()> {
    let git = Git::new(root);
    let owner = git.dir().join(owner.unwrap_or(OWNER));
    let lock = IndexLock::named(&git, owner).ok_or(io::ErrorKind::ResourceBusy)?;
    flock(&lock.file, FlockOperation::Unlock)?;
    std::mem::forget(lock);
    let mut ended = process::Command::new("true").spawn()?;
    ended.wait()?;
    fs::create_dir(git.dir().join(format!("{PRIVATE}{}-0", ended.id())))
}

#[cfg(test)]
mod tests {
    use std::os::unix::fs::PermissionsExt;
    use std::time::SystemTime;

    use super::*;
    use crate::store::versions::{Outcome, SavedFile, record};

    type Tested<T = ()> = Result<T, Box<dyn std::error::Error>>;

    /// A space that keeps versions, and a text of hers that is in none yet.
    fn space() -> Tested<(tempfile::TempDir, Git, SavedFile)> {
        let folder = tempfile::tempdir()?;
        Git::new(folder.path()).init()?;
        let part = folder.path().join("part.md");
        fs::write(&part, "Nora waits by the door.")?;
        let saved = SavedFile::new(&part, fs::read(&part)?);
        let git = Git::new(folder.path());
        Ok((folder, git, saved))
    }

    /// What is in the repository of a version that is being made.
    fn there(git: &Git) -> Vec<String> {
        let mut names = own_names(git);
        names.extend(
            git.dir()
                .join("index.lock")
                .exists()
                .then(|| "index.lock".to_owned()),
        );
        names
    }

    #[test]
    fn the_index_a_killed_process_held_does_not_stop_the_next_version() -> Tested {
        for owner in [None, Some("vivarium-close-index-ab12")] {
            let (folder, git, part) = space()?;
            cut_a_version(folder.path(), owner)?;

            let told = record(folder.path(), &[part], true);

            assert!(told.is_recorded(), "{owner:?}: {told:?}");
            assert!(!git.dir().join("index.lock").exists(), "{owner:?}");
        }
        Ok(())
    }

    /// Another Vivarium may be on the same space: what one fills would else be put in place empty by the other.
    #[test]
    fn whoever_takes_the_index_has_it_alone() -> Tested {
        let (folder, git, _) = space()?;
        let alone = || {
            let git = Git::new(folder.path());
            (0..100).filter_map(|_| IndexLock::new(&git)).all(|lock| {
                let ours = lock.file.metadata();
                ours.is_ok_and(|ours| names(&lock.path, &ours) && names(&lock.owner, &ours))
            })
        };

        std::thread::scope(|scope| {
            let all = [(); 8].map(|()| scope.spawn(alone));
            for one in all {
                assert_eq!(one.join().ok(), Some(true));
            }
        });

        assert!(there(&git).is_empty(), "{:?}", there(&git));
        assert!(IndexLock::new(&git).is_some());
        Ok(())
    }

    /// A volume or a phone's system may refuse a second name of a file: her words go into a version all the same.
    #[test]
    fn the_index_is_held_where_a_file_gets_no_second_name() -> Tested {
        let (_folder, git, _) = space()?;
        let refusing = git.dir().join("refusing");
        fs::create_dir(&refusing)?;
        fs::set_permissions(&refusing, fs::Permissions::from_mode(0o500))?;

        let lock = IndexLock::take(&git, &refusing.join(OWNER));

        assert!(lock.is_some());
        assert!(IndexLock::new(&git).is_none(), "held by one only");
        drop(lock);
        assert!(there(&git).is_empty(), "{:?}", there(&git));
        fs::set_permissions(&refusing, fs::Permissions::from_mode(0o700))?;
        Ok(())
    }

    /// Leaves the index locked by no name of Vivarium's, holding `held` and last touched at `when`.
    fn locked(git: &Git, held: &str, when: SystemTime) -> Tested<PathBuf> {
        let lock = git.dir().join("index.lock");
        fs::write(&lock, held)?;
        File::options()
            .write(true)
            .open(&lock)?
            .set_modified(when)?;
        Ok(lock)
    }

    fn ago(minutes: u64) -> SystemTime {
        SystemTime::now() - Duration::from_secs(minutes * 60)
    }

    /// What 0.4.0 held when it was killed has no owner: only how long nobody has touched it tells.
    #[test]
    fn a_lock_nobody_has_touched_for_long_does_not_stop_the_next_version() -> Tested {
        for (held, minutes) in [("", 11), ("half an index", 2 * 24 * 60)] {
            let (folder, git, part) = space()?;
            let lock = locked(&git, held, ago(minutes))?;

            let told = record(folder.path(), &[part], true);

            assert!(told.is_recorded(), "{held:?} {minutes}: {told:?}");
            assert!(!lock.exists(), "{held:?} {minutes}");
        }
        Ok(())
    }

    #[test]
    fn a_lock_another_program_may_be_using_is_left_to_it() -> Tested {
        let ahead = SystemTime::now() + Duration::from_secs(2 * 24 * 60 * 60);
        for (held, when) in [("", ago(1)), ("half an index", ago(60)), ("", ahead)] {
            let (folder, git, part) = space()?;
            let lock = locked(&git, held, when)?;

            recover(folder.path());
            let told = record(folder.path(), &[part], true);

            assert_eq!(told, Outcome::Failed, "{held:?} {when:?}");
            assert_eq!(fs::read_to_string(&lock)?, held, "{when:?}");
        }
        Ok(())
    }

    #[test]
    fn what_somebody_still_holds_is_left_to_them() -> Tested {
        let (folder, git, part) = space()?;
        let held = (IndexLock::new(&git), Scratch::new(&git));
        assert!(held.0.is_some() && held.1.is_some());
        // However long ago it was touched: its owner is held, so it is nobody's to delete.
        if let Some(lock) = &held.0 {
            lock.file.set_modified(ago(2 * 24 * 60))?;
        }
        let before = there(&git);

        recover(folder.path());
        let told = record(folder.path(), std::slice::from_ref(&part), true);

        assert_eq!(told, Outcome::Failed);
        assert_eq!(there(&git), before);
        drop(held);
        assert!(there(&git).is_empty());
        assert!(record(folder.path(), &[part], true).is_recorded());
        Ok(())
    }
}
