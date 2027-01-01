use std::collections::BTreeMap;
use std::fs::File;
use std::io::{self, Read, Write};
use std::os::unix::fs::MetadataExt;
use std::path::Path;
use std::sync::{Mutex, PoisonError};

use rustix::fs::{FlockOperation, Mode, OFlags, flock, mkdirat, open, openat};
use rustix::io::Errno;
use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::SavedFile;
use crate::base::who::CommentAuthor;

static APPENDS: Mutex<()> = Mutex::new(());

pub(super) const LOG: &str = ".vivarium/decisions.jsonl";

#[derive(Deserialize, Serialize)]
pub(crate) struct DraftAuthorship {
    pub(crate) text: String,
    pub(crate) rewritten: bool,
}

#[derive(Serialize)]
pub(crate) struct Decision<'a> {
    pub(crate) date: &'a str,
    pub(crate) branch: &'a str,
    #[serde(flatten)]
    pub(crate) action: Action<'a>,
}

#[derive(Serialize)]
#[serde(
    tag = "kind",
    rename_all = "camelCase",
    rename_all_fields = "camelCase"
)]
pub(crate) enum Action<'a> {
    Copy,
    AcceptComment {
        comment_id: &'a str,
        quote: &'a str,
        proposal: &'a str,
        proposed_by: CommentAuthor,
        decided_by: CommentAuthor,
    },
    RejectComment {
        comment_id: &'a str,
        quote: &'a str,
        reason: Option<CommentReason>,
        decided_by: CommentAuthor,
    },
    /// The author took back an accepted proposal: the file holds what it held before.
    UndoProposal {
        proposal_id: &'a str,
        target: &'a str,
        decided_by: CommentAuthor,
    },
    /// The author closed a comment without applying or rejecting it.
    ResolveComment {
        comment_id: &'a str,
        quote: &'a str,
        decided_by: CommentAuthor,
    },
    /// The author removed a comment's record. The prose was never touched.
    DeleteComment {
        comment_id: &'a str,
        quote: &'a str,
        decided_by: CommentAuthor,
    },
    AcceptChatProposal {
        proposal_id: &'a str,
        quote: &'a str,
        proposed: &'a str,
        accepted: &'a str,
        rewritten: bool,
        proposed_by: CommentAuthor,
        decided_by: CommentAuthor,
    },
    RejectChatProposal {
        proposal_id: &'a str,
        quote: &'a str,
        proposed: &'a str,
        decided_by: CommentAuthor,
        /// Why the author set it aside, when she said.
        #[serde(skip_serializing_if = "Option::is_none")]
        reason: Option<&'a str>,
    },
    AcceptClose {
        proposal_id: &'a str,
        target: &'a str,
        quote: &'a str,
        proposal: &'a str,
        #[serde(skip_serializing_if = "Option::is_none")]
        original_proposal: Option<&'a str>,
        proposed_by: CommentAuthor,
        provider: &'static str,
        decided_by: CommentAuthor,
        edited: bool,
    },
    RejectClose {
        proposal_id: &'a str,
        target: &'a str,
        quote: &'a str,
        proposal: &'a str,
        proposed_by: CommentAuthor,
        provider: &'static str,
        decided_by: CommentAuthor,
        reason: Option<&'a str>,
    },
    Draft {
        decision_id: &'a str,
        draft_id: &'a str,
    },
    /// The author accepted a paragraph the AI proposed for a document: only that block changed.
    AcceptParagraph {
        proposal_id: &'a str,
        block: u32,
        before: &'a str,
        proposed: &'a str,
        proposed_by: CommentAuthor,
        decided_by: CommentAuthor,
    },
    /// The author set aside a paragraph the AI proposed for a document. The document was not touched.
    RejectParagraph {
        proposal_id: &'a str,
        block: u32,
        before: &'a str,
        proposed: &'a str,
        proposed_by: CommentAuthor,
        decided_by: CommentAuthor,
    },
    AcceptDraft {
        decision_id: &'a str,
        draft_id: &'a str,
        paragraphs: &'a [DraftAuthorship],
    },
    DiscardDraft {
        decision_id: &'a str,
        draft_id: &'a str,
    },
    Check {
        norm_warnings: usize,
        consistency: bool,
    },
    /// A whole part was read by one of the kit's readings (P8). `at` is when it ended, `paragraphs` a short
    /// mark of each paragraph it read, to tell later how many have changed.
    Reading {
        reading: &'a str,
        /// The tool that read, as `claude` or `codex`; older lines have none.
        tool: &'static str,
        at: &'a str,
        comments: u32,
        paragraphs: &'a [String],
    },
    /// The author unlocked the approved, scheduled or published text of a part to edit it.
    Unlock {
        state: &'static str,
    },
    /// The HTML and the PDF of a part were written to the author's outputs folder.
    Outputs {
        files: &'a [String],
    },
    /// The independent second reading of a part ran, or did not and why. `revision` is the text it is about.
    SecondReading {
        outcome: &'static str,
        trigger: &'static str,
        reader: Option<&'static str>,
        writer: Option<&'static str>,
        same_model: bool,
        comments: u32,
        reason: Option<&'static str>,
        revision: &'a str,
    },
}

/// Appends a complete record while holding the file lock shared by all Vivarium log writers.
pub(super) fn append(
    work_path: &Path,
    decision: &Decision<'_>,
    comment_id: Option<&str>,
) -> io::Result<(SavedFile, [u8; 32])> {
    let _append = APPENDS.lock().unwrap_or_else(PoisonError::into_inner);
    let mut file = open_log(work_path)?;
    lock_file(&file)?;
    let mut bytes = Vec::new();
    file.read_to_end(&mut bytes)?;
    let before = super::integrity::digest(&bytes);
    if !comment_id.is_some_and(|id| has_decision(&bytes, decision.branch, id)) {
        append_line(&mut file, &mut bytes, serde_json::to_vec(decision)?)?;
    }
    Ok((SavedFile::new(&work_path.join(LOG), bytes), before))
}

/// Appends whole lines the engine composed (`lines`, each ending in a line break) under the same locks, unless the log already
/// holds them, together and from the start of a line: lines carried twice are written once. None when nothing was written.
pub(super) fn append_once(
    work_path: &Path,
    lines: &str,
) -> io::Result<Option<(SavedFile, [u8; 32])>> {
    let block = lines.as_bytes();
    let Some(record) = block
        .strip_suffix(b"\n")
        .filter(|record| !record.is_empty())
    else {
        return Ok(None);
    };
    let _append = APPENDS.lock().unwrap_or_else(PoisonError::into_inner);
    let mut file = open_log(work_path)?;
    lock_file(&file)?;
    let mut bytes = Vec::new();
    file.read_to_end(&mut bytes)?;
    let held = bytes.starts_with(block)
        || bytes
            .windows(block.len() + 1)
            .any(|window| window[0] == b'\n' && &window[1..] == block);
    if held {
        return Ok(None);
    }
    let before = super::integrity::digest(&bytes);
    append_line(&mut file, &mut bytes, record.to_vec())?;
    Ok(Some((SavedFile::new(&work_path.join(LOG), bytes), before)))
}

fn open_log(work_path: &Path) -> io::Result<File> {
    let flags = OFlags::RDONLY | OFlags::DIRECTORY | OFlags::NOFOLLOW | OFlags::CLOEXEC;
    let work = open(work_path, flags, Mode::empty())?;
    match mkdirat(&work, ".vivarium", Mode::from_raw_mode(0o700)) {
        Ok(()) | Err(Errno::EXIST) => {}
        Err(error) => return Err(error.into()),
    }
    let dir = openat(&work, ".vivarium", flags, Mode::empty())?;
    let file_flags = OFlags::RDWR
        | OFlags::CREATE
        | OFlags::APPEND
        | OFlags::NOFOLLOW
        | OFlags::NONBLOCK
        | OFlags::CLOEXEC;
    let file = File::from(openat(
        &dir,
        "decisions.jsonl",
        file_flags,
        Mode::from_raw_mode(0o600),
    )?);
    let metadata = file.metadata()?;
    if !metadata.is_file() || metadata.nlink() != 1 {
        return Err(io::Error::other(
            "the decision log is not a regular file owned by the work",
        ));
    }
    Ok(file)
}

fn has_decision(bytes: &[u8], branch: &str, id: &str) -> bool {
    bytes.split(|byte| *byte == b'\n').any(|line| {
        serde_json::from_slice::<serde_json::Value>(line).is_ok_and(|value| {
            value["branch"] == branch
                && (value["commentId"] == id
                    || value["proposalId"] == id
                    || value["decisionId"] == id)
        })
    })
}

pub(super) fn lock_file(file: &File) -> io::Result<()> {
    loop {
        // Wait for other processes using the same advisory lock.
        match flock(file, FlockOperation::LockExclusive) {
            Ok(()) => return Ok(()),
            Err(Errno::INTR) => {}
            Err(error) => return Err(error.into()),
        }
    }
}

/// How many times a record is written before the append is reported as failed.
const APPEND_TRIES: usize = 2;

/// Adds one line to the end of the log. A write that stops short, fails to reach the disk or leaves
/// the file a different length than it should be is undone, cutting the log back to what it was, and
/// tried once more; when it fails again the error is returned and the log is as it was, so a later
/// attempt records the line once.
fn append_line(file: &mut File, bytes: &mut Vec<u8>, mut line: Vec<u8>) -> io::Result<()> {
    if bytes.last().is_some_and(|last| *last != b'\n') {
        line.insert(0, b'\n');
    }
    line.push(b'\n');
    let start = file.metadata()?.len();
    let mut outcome = Ok(());
    for _ in 0..APPEND_TRIES {
        outcome = write_record(file, &line, start);
        if outcome.is_ok() {
            bytes.extend(line);
            return Ok(());
        }
        // The partial line is this process's own, under the log's lock: it is the only thing cut.
        file.set_len(start)?;
        file.sync_data()?;
    }
    outcome
}

/// Writes the line, flushes it and checks that the file now ends where the line does.
fn write_record(file: &mut File, line: &[u8], start: u64) -> io::Result<()> {
    put(file, line)?;
    file.sync_data()?;
    let length = file.metadata()?.len();
    if length == start + line.len() as u64 {
        Ok(())
    } else {
        Err(io::Error::other(
            "the decision log is not the length its entry makes it",
        ))
    }
}

#[cfg(not(test))]
fn put(file: &mut File, line: &[u8]) -> io::Result<()> {
    file.write_all(line)
}

#[cfg(test)]
thread_local! {
    /// How many of the next writes stop halfway and fail.
    static SHORT_WRITES: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

#[cfg(test)]
fn put(file: &mut File, line: &[u8]) -> io::Result<()> {
    if SHORT_WRITES.with(|left| left.replace(left.get().saturating_sub(1))) > 0 {
        file.write_all(&line[..line.len() / 2])?;
        return Err(io::Error::other("the disk is full"));
    }
    file.write_all(line)
}

#[derive(Deserialize)]
pub(super) struct CloseEntry {
    #[serde(flatten)]
    pub(super) action: CloseAction,
}

#[derive(Deserialize)]
#[serde(
    tag = "kind",
    rename_all = "camelCase",
    rename_all_fields = "camelCase"
)]
pub(super) enum CloseAction {
    AcceptClose {
        proposal_id: String,
        target: String,
        quote: String,
        proposal: String,
    },
    RejectClose {
        proposal_id: String,
    },
}

impl CloseEntry {
    pub(super) fn id(&self) -> &str {
        match &self.action {
            CloseAction::AcceptClose { proposal_id, .. }
            | CloseAction::RejectClose { proposal_id } => proposal_id,
        }
    }
}

/// Keep the parent's decisions and select new lines in the order they were written. A queued
/// automatic save can predate entries already in the parent, so keep those entries as well.
pub(super) fn version_bytes(
    parent: &[u8],
    source: &[u8],
    include: impl Fn(Option<&CloseEntry>) -> bool,
) -> Vec<u8> {
    let mut missing = BTreeMap::<_, usize>::new();
    for line in parent.split_inclusive(|byte| *byte == b'\n') {
        *missing
            .entry(line.strip_suffix(b"\n").unwrap_or(line))
            .or_default() += 1;
    }
    let mut ordered = Vec::new();
    let mut added = Vec::new();
    for line in source.split_inclusive(|byte| *byte == b'\n') {
        let content = line.strip_suffix(b"\n").unwrap_or(line);
        if let Some(count) = missing.get_mut(content).filter(|count| **count > 0) {
            *count -= 1;
        } else if include(serde_json::from_slice::<CloseEntry>(content).ok().as_ref()) {
            added.extend_from_slice(line);
        } else {
            continue;
        }
        ordered.extend_from_slice(line);
    }
    if missing.values().all(|count| *count == 0) {
        return ordered;
    }
    let mut version = parent.to_vec();
    if !added.is_empty() && parent.last().is_some_and(|last| *last != b'\n') {
        version.push(b'\n');
    }
    version.extend(added);
    version
}

/// A close proposal's state.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub enum CloseStatus {
    /// Waiting for the author's decision.
    Pending,
    /// Applied by the author.
    Accepted,
    /// Declined by the author.
    Rejected,
}

/// Optional feedback on why a comment was rejected.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub enum CommentReason {
    /// The proposal is an error.
    Error,
    /// The original is the author's style.
    Estilo,
}

#[cfg(test)]
mod tests {
    use std::{fs, sync::Barrier, thread};

    use super::*;

    #[test]
    fn overlapping_checks_all_append_a_record() -> io::Result<()> {
        const CHECKS: usize = 8;
        let work = tempfile::tempdir()?;
        let ready = Barrier::new(CHECKS);
        thread::scope(|scope| {
            let writers = (0..CHECKS)
                .map(|norm_warnings| {
                    let (ready, path) = (&ready, work.path());
                    scope.spawn(move || {
                        ready.wait();
                        append(
                            path,
                            &Decision {
                                date: "2026-12-09",
                                branch: "branches/part-2.md",
                                action: Action::Check {
                                    norm_warnings,
                                    consistency: false,
                                },
                            },
                            None,
                        )
                    })
                })
                .collect::<Vec<_>>();
            for writer in writers {
                writer
                    .join()
                    .map_err(|_| io::Error::other("writer panicked"))??;
            }
            Ok::<_, io::Error>(())
        })?;
        let contents = fs::read_to_string(work.path().join(".vivarium/decisions.jsonl"))?;
        let mut counts = contents
            .lines()
            .map(|line| {
                Ok(serde_json::from_str::<serde_json::Value>(line)?["normWarnings"].clone())
            })
            .collect::<Result<Vec<_>, serde_json::Error>>()?;
        counts.sort_by_key(serde_json::Value::as_u64);
        assert_eq!(
            counts,
            (0..CHECKS).map(serde_json::Value::from).collect::<Vec<_>>()
        );
        Ok(())
    }

    fn decision() -> Decision<'static> {
        Decision {
            date: "2026-12-09",
            branch: "branches/part-2.md",
            action: Action::Copy,
        }
    }

    const CARRIED: &str = "{\"kind\":\"acceptNewRoot\"}\n{\"kind\":\"discardNewRoot\"}\n";

    #[test]
    fn lines_carried_twice_are_written_once_after_what_the_log_holds() -> io::Result<()> {
        let work = tempfile::tempdir()?;
        assert!(append_once(work.path(), CARRIED)?.is_some());
        assert!(append_once(work.path(), CARRIED)?.is_none());
        append(work.path(), &decision(), None)?;
        assert!(
            append_once(work.path(), CARRIED)?.is_none(),
            "held, not at the end"
        );
        assert!(append_once(work.path(), "")?.is_none());
        let log = fs::read_to_string(work.path().join(LOG))?;
        assert_eq!(log.lines().count(), 3);
        assert!(log.starts_with(CARRIED));
        Ok(())
    }

    #[test]
    fn a_line_that_only_ends_like_a_carried_one_is_another_line() -> io::Result<()> {
        let work = tempfile::tempdir()?;
        fs::create_dir(work.path().join(".vivarium"))?;
        fs::write(
            work.path().join(LOG),
            "{\"x\":1,\"kind\":\"acceptNewRoot\"}\n{\"kind\":\"discardNewRoot\"}\n",
        )?;
        assert!(append_once(work.path(), CARRIED)?.is_some());
        Ok(())
    }

    #[test]
    fn a_write_that_stops_short_is_cut_and_tried_again() -> io::Result<()> {
        let work = tempfile::tempdir()?;
        append(work.path(), &decision(), None)?;
        let log = work.path().join(LOG);
        let before = fs::read(&log)?;
        SHORT_WRITES.with(|left| left.set(1));

        append(work.path(), &decision(), None)?;

        let after = fs::read_to_string(&log)?;
        assert!(after.as_bytes().starts_with(&before));
        assert_eq!(after.lines().count(), 2);
        for line in after.lines() {
            serde_json::from_str::<serde_json::Value>(line)?;
        }
        Ok(())
    }

    #[test]
    fn an_append_that_keeps_failing_is_reported_and_leaves_the_log_as_it_was() -> io::Result<()> {
        let work = tempfile::tempdir()?;
        append(work.path(), &decision(), None)?;
        let log = work.path().join(LOG);
        let before = fs::read(&log)?;
        SHORT_WRITES.with(|left| left.set(APPEND_TRIES));

        assert!(append(work.path(), &decision(), None).is_err());
        assert_eq!(fs::read(&log)?, before);

        append(work.path(), &decision(), None)?;
        assert_eq!(fs::read_to_string(&log)?.lines().count(), 2);
        Ok(())
    }
}
