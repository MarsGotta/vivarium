use std::collections::BTreeMap;
use std::fs::File;
use std::io::{self, Read, Write};
use std::os::unix::fs::MetadataExt;
use std::path::Path;
use std::sync::{Mutex, PoisonError};

use rustix::fs::{FlockOperation, Mode, OFlags, flock, mkdirat, open, openat};
use rustix::io::Errno;
use serde::{Deserialize, Serialize};

use super::SavedFile;
use crate::comments::{CommentAuthor, CommentReason};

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

fn append_line(file: &mut File, bytes: &mut Vec<u8>, mut line: Vec<u8>) -> io::Result<()> {
    if bytes.last().is_some_and(|last| *last != b'\n') {
        line.insert(0, b'\n');
    }
    line.push(b'\n');
    file.write_all(&line)?;
    file.sync_data()?;
    bytes.extend(line);
    Ok(())
}

#[derive(Deserialize)]
pub(super) struct CloseEntry {
    pub(super) branch: String,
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
}
