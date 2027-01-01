//! The single write path to the author's folder, and the reads that go with it.
//!
//! A file is written to a temporary neighbour, flushed, and put in the place of its target only after
//! the target has been moved aside and found to hold what the text was based on, so the author's
//! bytes never meet another program's in the same place. A new file is created without ever
//! replacing one.
//!
//! The temporary neighbour is always a file this module has just created, under a name nothing else
//! has: a file that already lies beside the target, whatever it is called, is not the store's to
//! replace or remove.
//!
//! The reads of the space's git history are here too, in [`history`], and its versions in [`versions`]: the
//! store owns git.

mod aside;
pub(crate) mod assets;
pub(crate) mod branch_records;
pub(crate) mod corrections;
pub(crate) mod creation;
pub(crate) mod decisions;
pub(crate) mod device;
mod directory;
pub(crate) mod git;
mod history;
pub(crate) mod index;
mod integrity;
mod interrupted;
#[cfg(test)]
mod join_tests;
pub(crate) mod layout;
mod library;
pub(crate) mod outcomes;
mod outside;
pub(crate) mod payload;
#[cfg(any(feature = "phone-git", test))]
pub(crate) mod phone_git;
pub(crate) mod places;
mod relocate;
pub(crate) mod remote;
mod reorder;
pub(crate) mod review;
mod root_move;
pub(crate) mod side;
mod space_settings;
pub(crate) mod spelling;
pub(crate) mod stamps;
pub(crate) mod undo;
pub(crate) mod version_names;
mod versions;
pub(crate) mod whole_tree;

pub(crate) use aside::{clear_aside, put_unreadable_aside, start_over};
pub(crate) use decisions::{Action, Decision, DraftAuthorship};
pub(crate) use directory::{Directory, EntryKind};
pub(crate) use git::Git;
#[cfg(test)]
pub(crate) use git::SKEW;
pub(crate) use history::{
    Authorship, Removed, Text, authorship, before_removal, before_removals, last_close, last_saved,
    removed_under,
};
pub(crate) use integrity::ReviewIntegrity;
pub(crate) use interrupted::{restore_interrupted_saves, restore_space_files};
pub(crate) use library::is_markdown;
pub(crate) use outside::{
    LastVersion, Own, TextStamp, Texts, text_stamp, texts_in_versions, texts_now,
};
pub(crate) use relocate::clear_emptied;
pub(crate) use reorder::{Change, follow_on, managed_path, recover as recover_branch_move};
#[cfg(test)]
pub(crate) use root_move::stop_after_the_root;
pub(crate) use side::use_phone_side;
pub(crate) use space_settings::{read_setting, write_setting};
pub(crate) use versions::cloud::{Theirs, record_join};
#[cfg(test)]
pub(crate) use versions::cut_a_version;
pub(crate) use versions::files::{A_FOLDER, holds, landed};
pub(crate) use versions::files::{
    AI_QUEUE, LEFT_OUT, NOTE_CONFLICTS, NOTES_BASE, OFFER, RECORDS, SPACE_ID, TREE_DRAFTS,
    TREE_RECORDS, phone_file, phone_record, phone_record_anew, set_phone_file,
};
pub(crate) use versions::files::{
    Base as PhoneBase, Held, Unsent, ai_queue, base as phone_base, held, keep_text, kept_text,
    mark_sent, set_ai_queue, set_base as set_phone_base, set_base_and_note, set_held, size_of,
    unsent,
};
pub(crate) use versions::files::{set_tree_drafts, tree_drafts};
pub(crate) use versions::files::{set_tree_records, tree_records};
pub(crate) use versions::ledger::{Ledger, Past, Planned};
pub(crate) use versions::phone::{
    Bytes, Held as HeldHistory, Intake, Taken, hold as hold_history, knows_commit, left_behind,
    record_intake, text_known,
};
pub(crate) use versions::{
    CheckedOut, Outcome, Recovery, SavedFile, is_snapshot, record_snapshot, record_together,
    recover_history,
};

use std::collections::{BTreeMap, BTreeSet, HashSet};
use std::fs::{self, File};
use std::io::{self, Write};
use std::os::fd::{AsFd, BorrowedFd};
use std::path::{Path, PathBuf};
use std::process;
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, OnceLock, PoisonError, Weak};
use std::time::{Instant, SystemTime, UNIX_EPOCH};

use rustix::fs::{
    AtFlags, CWD, Mode, OFlags, RenameFlags, linkat, openat, renameat, renameat_with, statat,
    unlinkat,
};
use rustix::io::Errno;
use sha2::{Digest, Sha256};

use crate::base::error::EngineError;
use crate::base::trouble_log::{Line, Why};
use crate::store::spelling::NAME_MOST;

/// Takes the whole space to `destination`, which does not exist yet.
pub(crate) fn move_space(root: &Path, destination: &Path) -> io::Result<()> {
    fs::rename(root, destination)
}

/// Gives the file at `path` the time it was last changed where it came from; without it the file is as good.
pub(crate) fn keep_the_time(path: &Path, modified: SystemTime) {
    if let Ok(file) = File::options().write(true).open(path) {
        let _ = file.set_modified(modified);
    }
}

/// Git on the space, for the copy in the cloud.
pub(crate) fn cloud_git(root: &Path) -> Git {
    Git::new(root)
}

/// The versions that changed `file`, newest first, from the history the space uses.
pub(crate) fn list(root: &Path, file: &Path) -> Option<Vec<versions::Version>> {
    side::side(root).list(root, file)
}

/// What a version holds of `file`.
pub(crate) fn bytes_of(root: &Path, id: &str, file: &Path) -> Option<Vec<u8>> {
    side::side(root).bytes_of(root, id, file)
}

/// Makes the versions a recovery needs, running git and writing no file: `Store::put_back` puts it in its file.
pub(crate) fn ready_to_recover(
    root: &Path,
    current: SavedFile,
    selected: Vec<u8>,
) -> Result<Recovery, WriteError> {
    side::side(root).recover(root, current, selected)
}

/// Records the saved bytes that waited, in the history the space uses.
pub(crate) fn record_batch(root: &Path, files: &[SavedFile], expected: bool) -> (Outcome, bool) {
    side::side(root).record_batch(root, files, expected)
}

/// Like `record_batch`, without saying whether some were left out.
pub(crate) fn record(root: &Path, files: &[SavedFile], expected: bool) -> Outcome {
    record_batch(root, files, expected).0
}

/// Records `branch` of `work` (or `bytes`) as a version called `subject`.
pub(crate) fn record_with(
    root: &Path,
    work: &Directory,
    branch: &Path,
    subject: &str,
    date: &str,
    bytes: Option<Vec<u8>>,
) -> Option<String> {
    side::side(root).record_with(root, work, branch, subject, date, bytes)
}

/// One version with all these files of the work, listed for each; see `History::record_files`.
pub(crate) fn record_files(
    root: &Path,
    work: &Directory,
    files: &[(PathBuf, Vec<u8>)],
    named: (&str, &str),
    key: Option<&str>,
) -> Option<String> {
    side::side(root).record_files(root, work, files, named, key)
}

/// Whether the version kept once for `key` is there.
pub(crate) fn holds_once(root: &Path, key: &str) -> bool {
    side::side(root).holds_once(root, key)
}

/// Records `bytes` as `branch` in a version the author named.
pub(crate) fn record_named(
    root: &Path,
    work: &Directory,
    branch: &Path,
    (name, date): (&str, &str),
    bytes: Vec<u8>,
) -> Option<String> {
    let subject = format!("{}{name}", version_names::NAMED_PREFIX);
    record_with(root, work, branch, &subject, date, Some(bytes))
}

/// Records the close of a part.
pub(crate) fn record_close(
    root: &Path,
    work: &Directory,
    subject: &str,
    branch: &str,
    id: &str,
    date: &str,
    paths: &[&Path],
) -> Option<bool> {
    let close = side::Close {
        subject,
        branch,
        id,
        date,
        paths,
    };
    side::side(root).record_close(root, work, &close)
}

/// Whether the close with this id was recorded.
pub(crate) fn close_saved(root: &Path, id: &str) -> bool {
    side::side(root).close_saved(root, id)
}

/// When the files that are waiting may be put into a version.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Moment {
    AfterPause,
    Now,
}

/// The files git would track inside `scope` (folders of the space): tracked or not yet tracked, and not
/// ignored by the space's own rules. None when git refused or the space keeps no versions.
pub(crate) fn tracked_files(root: &Path, scope: &[&str]) -> Option<Vec<String>> {
    let out = git::Git::new(root).read(&["ls-files", "-co", "--exclude-standard", "-z"], scope)?;
    Some(
        String::from_utf8_lossy(&out)
            .split('\0')
            .filter(|path| !path.is_empty())
            .map(str::to_owned)
            .collect(),
    )
}

/// Packs what the versions of the space have left loose, when that is much. Whoever calls this records no version meanwhile.
pub(crate) fn pack(root: &Path) {
    Git::new(root).pack_loose();
}

/// Whether the space keeps versions that Vivarium can record in.
pub(crate) fn keeps(root: &Path) -> bool {
    side::side(root).keeps(root)
}

/// The write path for an open space and the saved bytes waiting for its next version.
#[derive(Default)]
pub(crate) struct Store {
    /// The saved bytes waiting for a version, by file and by the branch that was checked out when they
    /// were saved: a branch switch before the pause keeps both texts.
    pending: BTreeMap<(PathBuf, CheckedOut), SavedFile>,
    saved_at: Option<Instant>,
    expects_repository: bool,
    review_writes: Weak<ReviewIntegrity>,
    /// The `index.md` files Vivarium wrote since the app started.
    made: BTreeSet<PathBuf>,
    own: outside::OwnTexts,
    /// Whether saved text was left out of the versions because its branch could not take it safely.
    left_out: bool,
    /// Since when git has refused the versions, while it does.
    refused_since: Option<Instant>,
    /// When the editor last said the author was typing, saved or not.
    typed_at: Option<Instant>,
}

impl Store {
    /// Checks availability for the work's view and remembers a repository that may need a retry.
    pub(crate) fn keeps_versions(&mut self, root: &Path) -> bool {
        let git = git::Git::new(root);
        self.expects_repository |= git.keeps() || git.unavailable();
        keeps(root)
    }

    pub(crate) fn write(
        &mut self,
        path: &Path,
        bytes: &[u8],
        base: &str,
    ) -> Result<(), WriteError> {
        let proof = self.review_write(path);
        write_stamped(CWD, path, bytes, base)?;
        self.remember_write(SavedFile::new(path, bytes.to_vec()), proof);
        Ok(())
    }

    pub(crate) fn write_in(
        &mut self,
        directory: &Directory,
        relative: &Path,
        bytes: &[u8],
        base: &str,
    ) -> Result<(), WriteError> {
        let path = directory.path().join(relative);
        let proof = self.review_write(&path);
        let parent = directory.parent_of(relative, false)?;
        let name = relative
            .file_name()
            .ok_or_else(|| io::Error::other("missing document name"))?;
        if !directory.is_current() {
            return Err(WriteError::Changed);
        }
        write_stamped(parent.as_fd(), Path::new(name), bytes, base)?;
        self.remember_write(SavedFile::new(&path, bytes.to_vec()), proof);
        Ok(())
    }

    /// Writes a file the author asked for outside her prose, such as an output of a part: a new one
    /// is created, and one an earlier run left is replaced only over the bytes it holds now. It is
    /// not text of hers, so no version records it.
    pub(crate) fn write_output(path: &Path, bytes: &[u8]) -> Result<(), WriteError> {
        match fs::read(path) {
            Ok(held) => write_stamped(CWD, path, bytes, &hash(&held)).map(|_| ()),
            Err(error) if error.kind() == io::ErrorKind::NotFound => {
                create_new(CWD, path, bytes).map_err(WriteError::from)
            }
            Err(error) => Err(error.into()),
        }
    }

    pub(crate) fn create(&mut self, path: &Path, bytes: &[u8]) -> io::Result<()> {
        let proof = self.review_write(path);
        create_new(CWD, path, bytes)?;
        self.remember_write(SavedFile::new(path, bytes.to_vec()), proof);
        Ok(())
    }

    pub(crate) fn write_inside(
        &mut self,
        work: &Directory,
        relative: &Path,
        bytes: &[u8],
        base: &str,
    ) -> Result<(), WriteError> {
        let (parent, name) = destination(work, relative, false)?;
        let path = work.path().join(relative);
        let proof = self.review_write(&path);
        write_stamped(parent.as_fd(), name, bytes, base)?;
        self.remember_write(SavedFile::new(&path, bytes.to_vec()), proof);
        Ok(())
    }

    pub(crate) fn create_inside(
        &mut self,
        work: &Directory,
        relative: &Path,
        bytes: &[u8],
        parents: bool,
    ) -> io::Result<()> {
        let (parent, name) = destination(work, relative, parents)?;
        let path = work.path().join(relative);
        let proof = self.review_write(&path);
        create_new(parent.as_fd(), name, bytes)?;
        self.remember_write(SavedFile::new(&path, bytes.to_vec()), proof);
        Ok(())
    }

    /// Applies a root or state splice relative to the held work directory.
    pub(crate) fn write_proposal(
        &mut self,
        work: &Directory,
        relative: &Path,
        bytes: &[u8],
        base: Option<&str>,
    ) -> Result<(), WriteError> {
        if !work.is_current() {
            return Err(WriteError::Changed);
        }
        let parent = work.parent_of(relative, false)?;
        let name = relative
            .file_name()
            .ok_or_else(|| io::Error::other("missing file name"))?;
        let path = work.path().join(relative);
        let proof = self.review_write(&path);
        if let Some(base) = base {
            write_stamped(parent.as_fd(), Path::new(name), bytes, base)?;
        } else {
            create_new(parent.as_fd(), Path::new(name), bytes).map_err(|error| {
                if error.kind() == io::ErrorKind::AlreadyExists {
                    WriteError::Changed
                } else {
                    WriteError::Io(error)
                }
            })?;
        }
        // The named version captures this accepted text along with its publication and log.
        // Keep it out of an automatic version until the author finishes the close.
        if let Some(proof) = proof {
            proof.record(Some(&SavedFile::new(&path, bytes.to_vec())));
        }
        self.forget(&path);
        self.own.wrote(&path, bytes);
        Ok(())
    }

    /// Moves a file to a place where nothing is yet, making the folders above it, without ever
    /// replacing anything: the bytes that were at `from` are the bytes at `to`.
    pub(crate) fn archive(&mut self, from: &Path, to: &Path) -> io::Result<()> {
        let proof = self.review_move(from, to);
        if let Some(parent) = to.parent() {
            create_dir(parent)?;
        }
        move_if_absent(CWD, from, to).map_err(io::Error::from)?;
        self.remember_move(from, to, proof);
        Ok(())
    }

    /// Moves a file of a work to a place of it where nothing is yet, both folders opened from the work
    /// without following a link, so nothing leaves it or comes in from outside. Nothing is replaced.
    pub(crate) fn move_inside(
        &mut self,
        work: &Directory,
        from: &Path,
        to: &Path,
    ) -> io::Result<()> {
        let whole = (work.path().join(from), work.path().join(to));
        let proof = self.review_move(&whole.0, &whole.1);
        let (source, name) = destination(work, from, false)?;
        let (target, new) = destination(work, to, true)?;
        renameat_with(
            source.as_fd(),
            name,
            target.as_fd(),
            new,
            RenameFlags::NOREPLACE,
        )?;
        self.remember_move(&whole.0, &whole.1, proof);
        Ok(())
    }

    /// Removes a file of a work that Vivarium has just made there, only while it holds those bytes.
    pub(crate) fn discard_inside(
        &mut self,
        work: &Directory,
        relative: &Path,
        base: &str,
    ) -> Result<(), WriteError> {
        let path = work.path().join(relative);
        let proof = self.review_write(&path);
        let (parent, name) = destination(work, relative, false)?;
        discard_written(parent.as_fd(), name, base)?;
        self.remember_gone(&path, proof);
        Ok(())
    }

    /// Removes a file, only when it holds the bytes whose hash is `base`: what another program put there
    /// meanwhile stays where it is.
    pub(crate) fn remove(&mut self, path: &Path, base: &str) -> Result<(), WriteError> {
        let proof = self.review_write(path);
        let aside = move_aside(CWD, path)?;
        match directory::read_file(CWD, &aside) {
            Ok(held) if hash(&held) == base => {
                after_aside_read(&aside);
                // A program that kept the file open may have appended since it was read.
                if still_holds(CWD, &aside, base).is_err() {
                    return put_back(CWD, path, &aside).and(Err(WriteError::Changed));
                }
                unlinkat(CWD, &aside, AtFlags::empty()).map_err(failed)?;
                self.remember_gone(path, proof);
                Ok(())
            }
            Ok(_) => put_back(CWD, path, &aside).and(Err(WriteError::Changed)),
            Err(error) => put_back(CWD, path, &aside).and(Err(WriteError::Io(error))),
        }
    }

    pub(crate) fn versioned_paths(&mut self, work: &Path, paths: &[&Path]) {
        for path in paths {
            self.forget(&work.join(path));
        }
    }

    /// Drops what waited for a version at `path` when it is what one was just made of with the state free: what was saved
    /// since still waits.
    pub(crate) fn versioned_as(&mut self, path: &Path, bytes: &[u8]) {
        self.pending
            .retain(|(waiting, _), file| waiting != path || file.held() != Some(bytes));
    }

    pub(crate) fn append_decision(
        &mut self,
        work: &Path,
        decision: &Decision<'_>,
    ) -> io::Result<()> {
        self.append_log(work, decision, None)
    }

    /// Completes a review decision even if an earlier attempt already appended its entry.
    pub(crate) fn append_review_decision(
        &mut self,
        work: &Path,
        decision: &Decision<'_>,
        comment_id: &str,
    ) -> io::Result<()> {
        self.append_log(work, decision, Some(comment_id))
    }

    /// Appends lines the engine composed for the work's decision log, unless the log already holds them (lines carried from the
    /// phone a second time). Says whether it wrote them.
    pub(crate) fn append_decision_lines(&mut self, work: &Path, lines: &str) -> io::Result<bool> {
        let proof = self.review_write(&work.join(decisions::LOG));
        let Some((file, before)) = decisions::append_once(work, lines)? else {
            return Ok(false);
        };
        if let Some(proof) = proof {
            proof.appended(&file, before);
        }
        self.remember(file);
        Ok(true)
    }

    fn append_log(
        &mut self,
        work: &Path,
        decision: &Decision<'_>,
        comment_id: Option<&str>,
    ) -> io::Result<()> {
        let proof = self.review_write(&work.join(decisions::LOG));
        let (file, before) = decisions::append(work, decision, comment_id)?;
        if let Some(proof) = proof {
            proof.appended(&file, before);
        }
        self.remember(file);
        Ok(())
    }

    /// Observes writes only for the open work and while its review is active.
    pub(crate) fn review_integrity(&mut self, work: Directory) -> Arc<ReviewIntegrity> {
        let audit = Arc::new(ReviewIntegrity::new(work));
        self.review_writes = Arc::downgrade(&audit);
        audit
    }

    fn review_write(&self, path: &Path) -> Option<integrity::ReviewWrite> {
        self.review_writes.upgrade()?.writing(path)
    }

    fn review_move(&self, from: &Path, to: &Path) -> Option<integrity::ReviewMove> {
        self.review_writes.upgrade()?.moving(from, to)
    }

    fn remember_move(&mut self, from: &Path, to: &Path, proof: Option<integrity::ReviewMove>) {
        if let Some(proof) = proof {
            proof.done();
        }
        self.forget(from);
        self.own.moved(from, to);
    }

    fn remember_gone(&mut self, path: &Path, proof: Option<integrity::ReviewWrite>) {
        if let Some(proof) = proof {
            proof.record(None);
        }
        self.forget(path);
        self.own.gone(path);
    }

    fn remember_write(&mut self, file: SavedFile, proof: Option<integrity::ReviewWrite>) {
        if let Some(proof) = proof {
            proof.record(Some(&file));
        }
        self.remember(file);
    }

    fn remember(&mut self, file: SavedFile) {
        if file.path.ends_with("index.md") {
            self.made.insert(file.path.clone());
        }
        self.own.saved(&file);
        self.wait_for_version(file);
    }

    /// Has the next version hold this file, whoever wrote it.
    fn wait_for_version(&mut self, file: SavedFile) {
        let on = CheckedOut::of(&file.path);
        let file = file.saved_on(on);
        self.pending
            .insert((file.path.clone(), file.checked_out().clone()), file);
        self.saved_at = Some(Instant::now());
    }

    /// Whether Vivarium itself wrote this work's `index.md` since the app started: made it, brought it in or was sent it.
    pub(crate) fn made_work(&self, root: &Path, id: &str) -> bool {
        self.made.contains(&root.join(id).join("index.md"))
    }

    /// Drops what waited for a version at `path`, whatever branch it was saved on.
    fn forget(&mut self, path: &Path) {
        self.pending.retain(|(waiting, _), _| waiting != path);
    }

    /// The author is typing: the pause that groups what she saved counts from now, not from her last save.
    /// Nothing waiting means nothing to defer.
    pub(crate) fn typing(&mut self) {
        self.typed_at = Some(Instant::now());
        if !self.pending.is_empty() {
            self.saved_at = Some(Instant::now());
        }
    }

    /// Whether the editor said the author was typing within `lately`: what she typed may not be saved yet.
    pub(crate) fn typed_within(&self, lately: std::time::Duration) -> bool {
        self.typed_at.is_some_and(|at| at.elapsed() < lately)
    }

    /// Git took a batch of saved text. What was left out of the versions is noted, until a version is recorded.
    pub(crate) fn answered(&mut self, recorded: bool, left_out: bool) {
        self.refused_since = None;
        if recorded || left_out {
            self.left_out = left_out;
        }
    }

    /// Whether git has refused the versions for longer than a pause: a program that holds the history for a moment is no news.
    pub(crate) fn refused(&self) -> bool {
        self.refused_since
            .is_some_and(|since| since.elapsed() >= versions::pause())
    }

    /// Whether some saved text is in no version because its branch could not take it safely.
    pub(crate) fn left_out(&self) -> bool {
        self.left_out
    }

    /// Takes the saved bytes so the next writes can proceed while git records this batch.
    pub(crate) fn take(&mut self, moment: Moment) -> Option<(Vec<SavedFile>, bool)> {
        let pausing = self
            .saved_at
            .is_some_and(|saved| saved.elapsed() < versions::pause());
        if self.pending.is_empty() || (moment == Moment::AfterPause && pausing) {
            return None;
        }
        self.saved_at = None;
        let files = std::mem::take(&mut self.pending).into_values().collect();
        Some((files, self.expects_repository))
    }

    /// Retries after another pause, keeping any newer write to the same file.
    pub(crate) fn retry(&mut self, files: &[SavedFile]) {
        self.expects_repository = true;
        self.refused_since.get_or_insert_with(Instant::now);
        for file in files {
            self.pending
                .entry((file.path.clone(), file.checked_out().clone()))
                .or_insert_with(|| file.clone());
        }
        self.saved_at.get_or_insert_with(Instant::now);
    }

    #[cfg(test)]
    pub(crate) fn finish_pause(&mut self) {
        self.saved_at = Instant::now().checked_sub(versions::pause());
        self.refused_since = self.refused_since.and(self.saved_at);
    }
}

/// Makes a file of a cache, one that can be made again and that no version holds, where nothing is: the folders above it are made by
/// descending from the directory without following a link, and what is already there is never replaced.
pub(crate) fn create_cache_file(work: &Directory, relative: &Path, bytes: &[u8]) -> io::Result<()> {
    let (parent, name) = destination(work, relative, true)?;
    create_new(parent.as_fd(), name, bytes)
}

fn destination<'a>(
    work: &Directory,
    path: &'a Path,
    parents: bool,
) -> io::Result<(File, &'a Path)> {
    let name = path
        .file_name()
        .ok_or_else(|| io::Error::other("no file name"))?;
    if !work.is_current() {
        return Err(io::Error::other("the work's directory changed"));
    }
    Ok((work.parent_of(path, parents)?, Path::new(name)))
}

fn discard_written(dir: BorrowedFd<'_>, path: &Path, base: &str) -> Result<(), WriteError> {
    still_holds(dir, path, base)?;
    let aside = move_aside(dir, path)?;
    let mut held = still_holds(dir, &aside, base);
    if held.is_ok() {
        after_aside_read(&aside);
        held = still_holds(dir, &aside, base);
    }
    if held.is_err() {
        return put_back(dir, path, &aside).and(Err(WriteError::Changed));
    }
    unlinkat(dir, &aside, AtFlags::empty()).map_err(failed)
}

/// What a file looked like when it was read: enough to tell cheaply whether it may have changed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Stamp {
    len: u64,
    modified: Option<std::time::SystemTime>,
}

impl Stamp {
    pub(crate) fn of(path: &Path) -> io::Result<Stamp> {
        Ok(Self::of_metadata(&fs::metadata(path)?))
    }

    fn of_metadata(meta: &fs::Metadata) -> Self {
        Self {
            len: meta.len(),
            modified: meta.modified().ok(),
        }
    }

    /// When the file last changed, as the system says it, to compare two files by.
    pub(crate) fn modified(&self) -> Option<std::time::SystemTime> {
        self.modified
    }

    /// Seconds since 1970 of the last change, or zero when the system does not say.
    pub(crate) fn seconds(&self) -> u32 {
        let seconds = self
            .modified
            .and_then(|time| time.duration_since(UNIX_EPOCH).ok())
            .map_or(0, |d| d.as_secs());
        u32::try_from(seconds).unwrap_or(u32::MAX)
    }
}

/// The hexadecimal SHA-256 of some bytes.
pub(crate) fn hash(bytes: &[u8]) -> String {
    Sha256::digest(bytes)
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect()
}

/// Why a file was not written.
#[derive(Debug)]
pub(crate) enum WriteError {
    /// The file no longer holds the bytes the caller based its text on; nothing was written.
    Changed,
    /// The folder or the file would not let the bytes be written; nothing was written.
    Io(io::Error),
}

impl From<io::Error> for WriteError {
    fn from(error: io::Error) -> Self {
        WriteError::Io(error)
    }
}

impl From<WriteError> for EngineError {
    fn from(error: WriteError) -> Self {
        match error {
            WriteError::Changed => Self::ExternalEditConflict,
            WriteError::Io(error) => Self::SaveFailed(error.to_string()),
        }
    }
}

impl Why for WriteError {
    fn why(&self, line: Line) -> Option<Line> {
        match self {
            WriteError::Changed => Some(line.code("changed-outside")),
            WriteError::Io(error) => error.why(line),
        }
    }
}

/// How many names a scratch file may try before giving up.
const SCRATCH_TRIES: u32 = 64;

static SCRATCH_COUNT: AtomicU32 = AtomicU32::new(0);

/// Creates a scratch file beside `path`, under a name that was free: `create_new` fails when anything
/// is there, and the next name is tried. What is already there is never touched.
fn create_temp(dir: BorrowedFd<'_>, path: &Path) -> io::Result<(PathBuf, File)> {
    let name = path
        .file_name()
        .map(|name| name.to_string_lossy().into_owned())
        .unwrap_or_default();
    for _ in 0..SCRATCH_TRIES {
        let n = SCRATCH_COUNT.fetch_add(1, Ordering::Relaxed);
        let end = format!(".vivarium-tmp-{}-{n}", process::id());
        let temp = path.with_file_name(beside_name(&name, &end));
        let flags = OFlags::WRONLY | OFlags::CREATE | OFlags::EXCL | OFlags::CLOEXEC;
        match openat(dir, &temp, flags, Mode::from_bits_truncate(0o666)) {
            Err(Errno::EXIST) => {}
            Ok(file) => return Ok((temp, File::from(file))),
            Err(error) => return Err(error.into()),
        }
    }
    Err(io::Error::new(
        io::ErrorKind::AlreadyExists,
        "no free name for a scratch file",
    ))
}

/// A scratch file holding flushed bytes, with the original permissions when replacing a file.
fn fill(dir: BorrowedFd<'_>, path: &Path, bytes: &[u8], replace: bool) -> io::Result<PathBuf> {
    let (temp, mut file) = create_temp(dir, path)?;
    let written = file
        .write_all(bytes)
        .and_then(|()| file.sync_all())
        .and_then(|()| {
            if replace {
                file.set_permissions(directory::open_file(dir, path)?.metadata()?.permissions())?;
            }
            Ok(())
        });
    if let Err(error) = written {
        let _ = unlinkat(dir, &temp, AtFlags::empty());
        return Err(error);
    }
    Ok(temp)
}

/// Whether `path` still holds the bytes whose hash is `base`.
fn still_holds(dir: BorrowedFd<'_>, path: &Path, base: &str) -> Result<(), WriteError> {
    match directory::read_file(dir, path) {
        Ok(now) if hash(&now) == base => Ok(()),
        Ok(_) => Err(WriteError::Changed),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Err(WriteError::Changed),
        Err(error) => Err(WriteError::Io(error)),
    }
}

/// Exchanges what two paths hold in one step: the Mac's `renameatx_np` with `RENAME_SWAP`.
fn exchange(dir: BorrowedFd<'_>, first: &Path, second: &Path) -> Result<(), Errno> {
    renameat_with(dir, first, dir, second, RenameFlags::EXCHANGE)
}

/// Moves `from` to `to` in one step, only if nothing is at `to`: `RENAME_EXCL`, which never replaces.
fn move_if_absent(dir: BorrowedFd<'_>, from: &Path, to: &Path) -> Result<(), Errno> {
    renameat_with(dir, from, dir, to, RenameFlags::NOREPLACE)
}

/// Whether the folder's file system cannot exchange two files.
fn cannot_exchange(error: Errno) -> bool {
    matches!(error, Errno::NOTSUP | Errno::INVAL | Errno::NOSYS)
}

fn failed(error: Errno) -> WriteError {
    match io::Error::from(error) {
        error if error.kind() == io::ErrorKind::NotFound => WriteError::Changed,
        error => WriteError::Io(error),
    }
}

/// Why the folder cannot be saved in.
fn refused(error: Errno) -> WriteError {
    if cannot_exchange(error) {
        return WriteError::Io(io::Error::new(
            io::ErrorKind::Unsupported,
            "the folder's file system cannot exchange two files, so a save cannot be made safely",
        ));
    }
    failed(error)
}

/// The volumes, by device number, that have been found able to exchange two files: a save finds
/// that out once for each, and not at every pause of the author's typing.
static EXCHANGING_VOLUMES: OnceLock<Mutex<HashSet<rustix::fs::Dev>>> = OnceLock::new();

fn exchanging_volumes() -> MutexGuard<'static, HashSet<rustix::fs::Dev>> {
    EXCHANGING_VOLUMES
        .get_or_init(Mutex::default)
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
}

/// Finds out whether the folder of `path` can exchange two files, which only the Mac's own volumes
/// can do: it exchanges two scratch files and removes them. The author's file is not touched. A
/// volume that can is remembered; one that cannot is asked again, as nothing is saved there anyway.
fn can_exchange(dir: BorrowedFd<'_>, path: &Path) -> Result<(), WriteError> {
    let parent = path
        .parent()
        .filter(|parent| !parent.as_os_str().is_empty());
    let volume = statat(dir, parent.unwrap_or(Path::new(".")), AtFlags::empty())
        .ok()
        .map(|folder| folder.st_dev);
    if volume.is_some_and(|dev| exchanging_volumes().contains(&dev)) {
        return Ok(());
    }
    let (first, _) = create_temp(dir, path)?;
    let second = match create_temp(dir, path) {
        Ok((second, _)) => second,
        Err(error) => {
            let _ = unlinkat(dir, &first, AtFlags::empty());
            return Err(error.into());
        }
    };
    let swapped = exchange(dir, &first, &second);
    let _ = unlinkat(dir, &first, AtFlags::empty());
    let _ = unlinkat(dir, &second, AtFlags::empty());
    if let (Ok(()), Some(dev)) = (&swapped, volume) {
        exchanging_volumes().insert(dev);
    }
    swapped.map_err(refused)
}

#[cfg(test)]
pub(crate) type AsideHook = Box<dyn FnMut(&Path)>;

#[cfg(test)]
thread_local! {
    /// Lets a test act in the moment between reading what was moved aside and acting on it.
    static ASIDE_READ_HOOK: std::cell::RefCell<Option<AsideHook>> = const { std::cell::RefCell::new(None) };
}

/// Lets a test act in the moment between reading what a save moved aside and putting the new text in place.
#[cfg(test)]
pub(crate) fn on_aside_read(hook: Option<AsideHook>) {
    ASIDE_READ_HOOK.with(|held| *held.borrow_mut() = hook);
}

/// What another thread reads at the moment a save has the file moved aside, which is before the new one is in its place.
#[cfg(test)]
pub(crate) fn read_mid_save<T: Send + 'static>(
    read: impl FnOnce() -> T + Send + 'static,
    save: impl FnOnce() -> Result<(), EngineError>,
) -> Result<T, Box<dyn std::error::Error>> {
    let (said, heard) = std::sync::mpsc::channel();
    let mut read = Some((read, said));
    on_aside_read(Some(Box::new(move |_: &Path| {
        if let Some((read, said)) = read.take() {
            let (done, finished) = std::sync::mpsc::channel();
            std::thread::spawn(move || {
                let _ = said.send(read());
                let _ = done.send(());
            });
            // Long enough for a read that does not wait for the save.
            let _ = finished.recv_timeout(std::time::Duration::from_millis(200));
        }
    })));
    let saved = save();
    on_aside_read(None);
    saved?;
    Ok(heard.recv()?)
}

#[cfg(test)]
fn after_aside_read(aside: &Path) {
    ASIDE_READ_HOOK.with(|hook| {
        if let Some(hook) = hook.borrow_mut().as_mut() {
            hook(aside);
        }
    });
}

#[cfg(not(test))]
fn after_aside_read(_aside: &Path) {}

const ASIDE_MARKER: &str = ".vivarium-old-";

/// A name beside `path` for the file the save moves aside, one that nothing is using.
fn aside_name(path: &Path) -> PathBuf {
    let name = path
        .file_name()
        .map(|name| name.to_string_lossy().into_owned())
        .unwrap_or_default();
    let n = SCRATCH_COUNT.fetch_add(1, Ordering::Relaxed);
    let end = format!("{ASIDE_MARKER}{}-{n}", process::id());
    path.with_file_name(beside_name(&name, &end))
}

/// The hidden name `.<name><end>`, with `name` cut short when the whole would not fit in a name: a file named as long as a disk
/// takes is saved like any other. One left behind by a save that stopped is then restored under the shorter name.
fn beside_name(name: &str, end: &str) -> String {
    let room = NAME_MOST - 1 - end.len();
    format!(".{}{end}", spelling::fit(name, room))
}

/// The name a backup goes back to: `.<name>.vivarium-old-<process>-<count>`, with both numbers
/// plain digits, exactly as [`aside_name`] makes it. Anything else is not the store's.
pub(crate) fn aside_target(name: &str) -> Option<&str> {
    let (target, suffix) = name.strip_prefix('.')?.rsplit_once(ASIDE_MARKER)?;
    let (process, count) = suffix.split_once('-')?;
    let digits = |text: &str| !text.is_empty() && text.bytes().all(|byte| byte.is_ascii_digit());
    (!matches!(target, "" | "." | "..") && digits(process) && digits(count)).then_some(target)
}

/// Replaces the bytes of an existing file atomically, but only if it holds the bytes with hash
/// `base` at the moment it is replaced. Nothing is left behind when it fails.
///
/// The file is first moved aside, in one step that takes whatever is there at that instant, and what
/// was moved aside is read. Only if it is the bytes the text was based on is the scratch copy put in
/// the file's place, and that step never replaces anything: if another program has made the file
/// again in the meantime, its file stays and the author is asked. If what was moved aside is not the
/// base, it is put back, and the caller is told that the file changed. So the author's bytes are
/// never at the file's path while another program's version is anywhere but there.
///
/// The file is missing from its path between the move and the put-back, the time it takes to read
/// one file. If the app stops then, opening the space restores the file from its aside name.
///
/// A file system that cannot exchange two files gets no save at all (see [`can_exchange`]).
pub(crate) fn write_stamped(
    dir: BorrowedFd<'_>,
    path: &Path,
    bytes: &[u8],
    base: &str,
) -> Result<Stamp, WriteError> {
    ScratchCopy::new(dir, path, bytes)?.replace(path, base)
}

/// New bytes for an existing file, flushed to a scratch file beside it on a folder found able to take
/// them, and not yet in the file's place: what can refuse the write has refused by the time it is made.
/// The scratch file goes when this does.
struct ScratchCopy<'a> {
    dir: BorrowedFd<'a>,
    temp: PathBuf,
    stamp: Stamp,
    written: String,
}

impl<'a> ScratchCopy<'a> {
    fn new(dir: BorrowedFd<'a>, path: &Path, bytes: &[u8]) -> Result<Self, WriteError> {
        // Made before anything can fail, so that the scratch file goes with it.
        let mut copy = Self {
            dir,
            temp: fill(dir, path, bytes, true)?,
            stamp: Stamp {
                len: 0,
                modified: None,
            },
            written: hash(bytes),
        };
        copy.stamp = Stamp::of_metadata(&directory::open_file(dir, &copy.temp)?.metadata()?);
        can_exchange(dir, path)?;
        Ok(copy)
    }

    /// Puts the bytes in the place of the file, only while it holds the bytes whose hash is `base`.
    fn replace(self, path: &Path, base: &str) -> Result<Stamp, WriteError> {
        still_holds(self.dir, path, base)?;
        replace_aside(self.dir, path, &self.temp, base, &self.written)?;
        Ok(self.stamp)
    }
}

impl Drop for ScratchCopy<'_> {
    fn drop(&mut self) {
        let _ = unlinkat(self.dir, &self.temp, AtFlags::empty());
    }
}

/// The moving aside, the reading of what was moved, and the putting in place or back.
fn replace_aside(
    dir: BorrowedFd<'_>,
    path: &Path,
    temp: &Path,
    base: &str,
    written: &str,
) -> Result<(), WriteError> {
    let aside = move_aside(dir, path)?;
    match directory::read_file(dir, &aside) {
        Ok(held) if hash(&held) == base => {
            after_aside_read(&aside);
            install(dir, path, temp, &aside, (base, written))
        }
        Ok(_) => put_back(dir, path, &aside).and(Err(WriteError::Changed)),
        Err(error) => put_back(dir, path, &aside).and(Err(WriteError::Io(error))),
    }
}

/// Moves the file to a name of its own, taking whatever is at `path` at that instant.
fn move_aside(dir: BorrowedFd<'_>, path: &Path) -> Result<PathBuf, WriteError> {
    for _ in 0..SCRATCH_TRIES {
        let aside = aside_name(path);
        match move_if_absent(dir, path, &aside) {
            Ok(()) => return Ok(aside),
            Err(Errno::EXIST) => {}
            Err(error) => return Err(failed(error)),
        }
    }
    Err(WriteError::Io(io::Error::new(
        io::ErrorKind::AlreadyExists,
        "no free name to move the file to",
    )))
}

/// Puts the scratch copy in the place of the file that was moved aside, if nothing is there.
///
/// `hashes` are the hash of the bytes that were moved aside and of the ones put in place.
fn install(
    dir: BorrowedFd<'_>,
    path: &Path,
    temp: &Path,
    aside: &Path,
    hashes: (&str, &str),
) -> Result<(), WriteError> {
    match move_if_absent(dir, temp, path) {
        Ok(()) => settle(dir, path, aside, hashes),
        // A program made the file again while it was away: its file stays, and what was moved aside goes
        // only if it still holds the base. If yet another program appended to it meanwhile, it is kept
        // under its hidden name, so those bytes are not lost.
        Err(Errno::EXIST) => {
            if still_holds(dir, aside, hashes.0).is_ok() {
                let _ = unlinkat(dir, aside, AtFlags::empty());
            }
            Err(WriteError::Changed)
        }
        Err(error) => put_back(dir, path, aside).and(Err(failed(error))),
    }
}

/// Removes what was moved aside once the new text is in place, but only if it still holds the bytes
/// that were read from it: a program that kept the file open for writing may have appended to it
/// since. Then the swap is undone, so the file with the appended bytes is at its path again for
/// the author to decide, and the save is reported as changed. The new text is dropped, not the other
/// program's bytes.
fn settle(
    dir: BorrowedFd<'_>,
    path: &Path,
    aside: &Path,
    (base, written): (&str, &str),
) -> Result<(), WriteError> {
    if still_holds(dir, aside, base).is_ok() {
        let _ = unlinkat(dir, aside, AtFlags::empty());
        return Ok(());
    }
    exchange(dir, path, aside).map_err(failed)?;
    // What is at the aside name now is what the save put in place, unless a third program replaced it.
    if still_holds(dir, aside, written).is_ok() {
        let _ = unlinkat(dir, aside, AtFlags::empty());
    }
    Err(WriteError::Changed)
}

/// Puts what was moved aside back at `path`. If a file is there by now, it stays and what was moved
/// aside, which is another program's earlier version, is kept under its name and not removed.
fn put_back(dir: BorrowedFd<'_>, path: &Path, aside: &Path) -> Result<(), WriteError> {
    match move_if_absent(dir, aside, path) {
        Ok(()) | Err(Errno::EXIST) => Ok(()),
        Err(error) => Err(failed(error)),
    }
}

/// Puts `bytes` at `path` in one step, over whatever is there: for what only Vivarium writes, which nobody else can have changed. At
/// no instant is there no file.
fn put_over(dir: BorrowedFd<'_>, path: &Path, bytes: &[u8]) -> io::Result<()> {
    let temp = fill(dir, path, bytes, false)?;
    let put = renameat(dir, &temp, dir, path);
    if put.is_err() {
        let _ = unlinkat(dir, &temp, AtFlags::empty());
    }
    Ok(put?)
}

/// Creates a file that does not exist yet, atomically; fails with `AlreadyExists` when anything is there, or has the same name there
/// but for case or accents.
///
/// The scratch copy is written and flushed, then moved to the name in one step that never replaces:
/// at no instant does the file have two names, so a crash cannot leave it unreadable (the store
/// reads only files with one name). A file system that cannot move without replacing links the
/// copy instead, and a copy left under its scratch name by a crash is cleaned up when the space opens.
fn create_new(dir: BorrowedFd<'_>, path: &Path, bytes: &[u8]) -> io::Result<()> {
    let folder = path
        .parent()
        .filter(|folder| !folder.as_os_str().is_empty());
    let folder = directory::open_directory(dir, folder.unwrap_or(Path::new(".")))?;
    let name = path.file_name().ok_or(io::ErrorKind::InvalidInput)?;
    if directory::holds_name(&folder, Path::new(name))? {
        return Err(io::ErrorKind::AlreadyExists.into());
    }
    let temp = fill(dir, path, bytes, false)?;
    let result = match move_if_absent(dir, &temp, path) {
        Err(error) if cannot_exchange(error) => {
            let linked = linkat(dir, &temp, dir, path, AtFlags::empty());
            let _ = unlinkat(dir, &temp, AtFlags::empty());
            linked
        }
        moved => moved,
    };
    if result.is_err() {
        let _ = unlinkat(dir, &temp, AtFlags::empty());
    }
    result.map_err(io::Error::from)
}

#[cfg(debug_assertions)]
pub(crate) fn signal_publish_hold(path: &Path) -> io::Result<()> {
    create_new(CWD, path, b"held")
}

/// Makes a file with these bytes when nothing is there; what is there is left as it is.
pub(crate) fn create_if_absent(path: &Path, bytes: &[u8]) -> io::Result<()> {
    match create_new(CWD, path, bytes) {
        Err(error) if error.kind() == io::ErrorKind::AlreadyExists => Ok(()),
        other => other,
    }
}

/// The same for a file of `directory`, whose folders are made and opened without following links.
pub(crate) fn create_in(directory: &Directory, relative: &Path, bytes: &[u8]) -> io::Result<()> {
    let (parent, name) = destination(directory, relative, true)?;
    match create_new(parent.as_fd(), name, bytes) {
        Err(error) if error.kind() == io::ErrorKind::AlreadyExists => Ok(()),
        other => other,
    }
}

/// Removes a folder when nothing is in it; a folder with anything inside stays.
pub(crate) fn remove_empty_dir(path: &Path) -> io::Result<bool> {
    match fs::remove_dir(path) {
        Ok(()) => Ok(true),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(false),
        Err(error) if error.kind() == io::ErrorKind::DirectoryNotEmpty => Ok(false),
        Err(error) => Err(error),
    }
}

/// Makes a folder, and the ones above it that are missing, when it is not there yet.
pub(crate) fn create_dir(path: &Path) -> io::Result<()> {
    fs::create_dir_all(path)
}

#[cfg(test)]
mod tests;
