//! What the author decides on a comment: accepting it and taking that back, rejecting it, and the log of decisions that keeps
//! it even when it cannot be written yet. The text changes only as she accepted.

use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};

use vivarium_core::Document;

use crate::base::error::EngineError;
use crate::engine::Engine;
use crate::store::decisions::CommentReason;
use crate::store::{self, Store};
use crate::team::api::tests::tool_server::{Test, WORK};
use crate::writing::api::tests::support::{
    BRANCH, COMMENT_ID, ORIGINAL, ask_in, branch_with_comment, first_version, offered_ranges,
};
use crate::writing::comments::{
    self, CommentAction, CommentEditState, CommentReceipt, CommentStatus,
};
use crate::writing::open_part::editor_edits;
use crate::writing::payload::{BranchView, SaveReceipt};

#[test]
fn comment_acceptance_and_undo_preserve_exact_bytes_and_record_authorship() -> Test {
    let original = ORIGINAL.replace("marea", "**marea**").replace('\n', "\r\n");
    let (space, engine, path, shown) = branch_with_comment(&original, "** subía.")?;
    let accepted = engine.comment_action(
        WORK,
        BRANCH,
        &shown.revision,
        CommentAction::Accept {
            id: COMMENT_ID.to_owned(),
            ranges: offered_ranges(&shown),
            quote: "marea".to_owned(),
            proposal: "niebla".to_owned(),
            replacement: None,
        },
    )?;
    assert!(accepted.recorded);
    assert_eq!(
        fs::read_to_string(&path)?,
        original.replace("marea", "niebla")
    );
    assert_eq!(accepted.cards[0].comment.status, CommentStatus::Accepted);
    let log = fs::read_to_string(space.path().join(WORK).join(".vivarium/decisions.jsonl"))?;
    let decision: serde_json::Value = serde_json::from_str(&log)?;
    assert_eq!(decision["quote"], "marea");
    assert_eq!(decision["proposedBy"], "ai");
    assert_eq!(decision["decidedBy"], "author");

    let undo = editor_edits(&Document::parse(original.clone()));
    engine.save_branch(
        WORK,
        BRANCH,
        undo,
        &accepted.revision,
        false,
        Some(CommentEditState {
            placements: vec![],
            checkpoint: Some(shown.revision),
        }),
    )?;
    assert_eq!(fs::read_to_string(path)?, original);
    Ok(())
}

#[test]
fn two_acceptances_can_be_undone_before_one_save_without_losing_an_escape() -> Test {
    let original = ORIGINAL.replace("subía.", r"subía\!");
    let (space, engine, path, _) = branch_with_comment(&original, " subía!")?;
    add_punctuation_comment(&space.path().join(WORK), &path)?;

    let shown = engine.open_branch(WORK, BRANCH)?;
    let cards = shown.comments.as_deref().ok_or("missing cards")?;
    let first = accept_card(&engine, &shown.revision, &cards[1])?;
    let second = accept_card(&engine, &first.revision, &first.cards[0])?;
    assert_eq!(
        fs::read_to_string(&path)?,
        original.replace(r"\!", "?").replace("marea", "niebla")
    );
    engine.save_branch(
        WORK,
        BRANCH,
        editor_edits(&Document::parse(original.clone())),
        &second.revision,
        false,
        Some(CommentEditState {
            placements: vec![],
            checkpoint: Some(shown.revision),
        }),
    )?;
    assert_eq!(fs::read_to_string(path)?, original);
    Ok(())
}

fn add_punctuation_comment(work: &Path, path: &Path) -> Test {
    let mut leaves = store::review::leaves(&store::Directory::open(work)?, path)?;
    let mut data = leaves
        .decode::<serde_json::Value>()?
        .ok_or("missing leaves")?;
    let comments = data["comments"].as_array_mut().ok_or("missing comments")?;
    let mut punctuation = comments[0].clone();
    punctuation["id"] = "punctuation".into();
    punctuation["quote"] = "!".into();
    punctuation["prefix"] = "La marea subía".into();
    punctuation["suffix"] = "".into();
    punctuation["proposal"] = "?".into();
    comments.push(punctuation);
    leaves
        .save(&mut Store::default(), &data)
        .map_err(EngineError::from)?;
    Ok(())
}

fn accept_card(
    engine: &Engine,
    revision: &str,
    card: &comments::CommentCard,
) -> Result<CommentReceipt, EngineError> {
    engine.comment_action(
        WORK,
        BRANCH,
        revision,
        CommentAction::Accept {
            id: card.comment.id.clone(),
            ranges: card.ranges.clone(),
            quote: card.comment.quote.clone(),
            proposal: card
                .comment
                .proposal
                .clone()
                .ok_or(EngineError::StaleComment)?,
            replacement: None,
        },
    )
}

#[test]
fn acceptance_refuses_a_replacement_changed_after_the_card_was_read() -> Test {
    let (space, engine, path, shown) = branch_with_comment(ORIGINAL, " subía.")?;
    let mut leaves =
        store::review::leaves(&store::Directory::open(&space.path().join(WORK))?, &path)?;
    let mut data = leaves
        .decode::<serde_json::Value>()?
        .ok_or("missing leaves")?;
    data["comments"][0]["proposal"] = "mar".into();
    leaves
        .save(&mut Store::default(), &data)
        .map_err(EngineError::from)?;
    let cards = shown.comments.as_deref().ok_or("missing cards")?;
    assert!(matches!(
        accept_card(&engine, &shown.revision, &cards[0]),
        Err(EngineError::StaleComment)
    ));
    assert_eq!(fs::read_to_string(path)?, ORIGINAL);
    Ok(())
}

#[test]
fn a_pending_acceptance_allows_a_save_and_is_recorded_after_an_outside_revision() -> Test {
    let (space, engine, path, shown) = branch_with_comment(ORIGINAL, " subía.")?;
    let log = space.path().join(WORK).join(".vivarium/decisions.jsonl");
    fs::create_dir(&log)?;
    let cards = shown.comments.as_deref().ok_or("missing cards")?;
    let accepted = accept_card(&engine, &shown.revision, &cards[0])?;
    assert!(!accepted.recorded);
    let (edited, typed) = save_after_outside_edit(&engine, &path)?;
    fs::remove_dir(&log)?;
    save_test_prose(&engine, &edited.revision, &typed)?;
    assert_recovered_comment(&engine, &log)
}

/// comments-edges: an acceptance whose log entry cannot be written yet does not keep the author from
/// putting a version back; it is recorded once the log can be written again.
#[test]
fn an_unwritable_log_does_not_block_restoring_a_version_while_an_acceptance_waits() -> Test {
    let (space, engine, path, shown) = branch_with_comment(ORIGINAL, " subía.")?;
    first_version(space.path())?;
    let versions = engine.branch_versions(WORK, BRANCH)?.versions;
    let first = versions.first().ok_or("no first version")?.id.clone();
    let log = accepted_with_an_unwritable_log(&engine, space.path(), &shown)?;
    assert_ne!(fs::read_to_string(&path)?, ORIGINAL);

    engine.restore_version(WORK, BRANCH, &first)?;

    assert_eq!(fs::read_to_string(&path)?, ORIGINAL);
    recorded_on_opening(&engine, &log)
}

/// comments-edges: an acceptance written to the text and not yet to the log keeps its proof before the
/// text can change again, so a later save does not leave the applied proposal open.
#[test]
fn an_applied_acceptance_waiting_for_its_log_survives_the_next_save() -> Test {
    let (space, engine, path, shown) = branch_with_comment(ORIGINAL, " subía.")?;
    let journal = space
        .path()
        .join(WORK)
        .join(".vivarium/comment-decisions/branches");
    // The journal refuses to be marked as applied, as a crash just after the text was written leaves it.
    let log = stop_marking_applied(&journal, || {
        accepted_with_an_unwritable_log(&engine, space.path(), &shown)
    })??;
    let held = fs::read_to_string(journal.join("part-2.md.json"))?;
    assert!(
        held.contains(r#""applied":false"#),
        "the window is open: {held}"
    );

    let typed = fs::read_to_string(&path)?.replace("subía.", "subía despacio.");
    let saved = engine.open_branch(WORK, BRANCH)?;
    save_test_prose(&engine, &saved.revision, &typed)?;

    recorded_on_opening(&engine, &log)
}

/// The decision log made a folder, so that it cannot be written, and the comment accepted then: the log.
fn accepted_with_an_unwritable_log(
    engine: &Engine,
    space: &Path,
    shown: &BranchView,
) -> Result<PathBuf, Box<dyn std::error::Error>> {
    let log = space.join(WORK).join(".vivarium/decisions.jsonl");
    fs::create_dir(&log)?;
    let cards = shown.comments.as_deref().ok_or("missing cards")?;
    let accepted = accept_card(engine, &shown.revision, &cards[0])?;
    assert!(!accepted.recorded, "the log took the entry");
    Ok(log)
}

/// Lets the log be written again and opens the branch: the acceptance is in the log, once, and the
/// comment says it was accepted.
fn recorded_on_opening(engine: &Engine, log: &Path) -> Test {
    fs::remove_dir(log)?;
    let cards = engine
        .open_branch(WORK, BRANCH)?
        .comments
        .ok_or("missing cards")?;
    assert_eq!(cards[0].comment.status, CommentStatus::Accepted);
    let entry: serde_json::Value = serde_json::from_str(&fs::read_to_string(log)?)?;
    assert_eq!(entry["commentId"], COMMENT_ID);
    Ok(())
}

/// Runs `act` with the folder of the decision journal made read-only in the moment the part's new text
/// is about to go in place: the journal keeps what it held before the text was written.
fn stop_marking_applied<T>(
    journal: &Path,
    act: impl FnOnce() -> T,
) -> Result<T, Box<dyn std::error::Error>> {
    let folder = journal.to_path_buf();
    store::on_aside_read(Some(Box::new(move |aside: &Path| {
        let part = aside.file_name().is_some_and(|name| {
            name.to_string_lossy()
                .starts_with(".part-2.md.vivarium-old-")
        });
        if part {
            let _ = fs::set_permissions(&folder, fs::Permissions::from_mode(0o555));
        }
    })));
    let result = act();
    store::on_aside_read(None);
    fs::set_permissions(journal, fs::Permissions::from_mode(0o755))?;
    Ok(result)
}

fn save_after_outside_edit(
    engine: &Engine,
    path: &Path,
) -> Result<(SaveReceipt, String), Box<dyn std::error::Error>> {
    let outside = fs::read_to_string(path)? + "\n\nTexto de fuera.";
    fs::write(path, &outside)?;
    let reloaded = engine.open_branch(WORK, BRANCH)?;
    let typed = outside.replace("de fuera", "del autor");
    let edited = save_test_prose(engine, &reloaded.revision, &typed)?;
    assert_eq!(fs::read_to_string(path)?, typed);
    Ok((edited, typed))
}

fn assert_recovered_comment(engine: &Engine, log: &Path) -> Test {
    let entry: serde_json::Value = serde_json::from_str(&fs::read_to_string(log)?)?;
    assert_eq!(entry["commentId"], COMMENT_ID);
    let cards = engine
        .open_branch(WORK, BRANCH)?
        .comments
        .ok_or("missing cards")?;
    assert_eq!(cards[0].comment.status, CommentStatus::Accepted);
    Ok(())
}

fn save_test_prose(
    engine: &Engine,
    revision: &str,
    source: &str,
) -> Result<SaveReceipt, EngineError> {
    engine.save_branch(
        WORK,
        BRANCH,
        editor_edits(&Document::parse(source.to_owned())),
        revision,
        false,
        Some(CommentEditState {
            placements: vec![],
            checkpoint: None,
        }),
    )
}

#[test]
fn discuss_1_a_rejection_requires_the_proposal_the_author_saw() -> Test {
    let (space, engine, path, shown) = branch_with_comment(ORIGINAL, " subía.")?;
    let rejected = engine.comment_action(
        WORK,
        BRANCH,
        &shown.revision,
        CommentAction::Reject {
            id: COMMENT_ID.to_owned(),
            proposal: Some("bruma".to_owned()),
            reason: None,
        },
    );
    assert!(matches!(rejected, Err(EngineError::StaleComment)));
    assert_eq!(fs::read_to_string(path)?, ORIGINAL);
    assert!(
        !space
            .path()
            .join(WORK)
            .join(".vivarium/decisions.jsonl")
            .exists()
    );
    Ok(())
}

/// The outcomes line the engine writes down for a rejected comment.
fn assert_rejection_recorded(line: &str) {
    assert!(line.contains("\"outcome\":\"rejected\""), "{line}");
    assert!(line.contains(COMMENT_ID), "{line}");
}

#[test]
fn versioning_a_rejection_keeps_the_leaves_and_log_without_changing_prose() -> Test {
    let (space, engine, path, shown) = branch_with_comment(ORIGINAL, " subía.")?;
    let root = space.path();
    first_version(root)?;
    engine.comment_action(
        WORK,
        BRANCH,
        &shown.revision,
        CommentAction::Reject {
            id: COMMENT_ID.to_owned(),
            proposal: Some("niebla".to_owned()),
            reason: Some(CommentReason::Estilo),
        },
    )?;
    engine.close_work();

    let leaves = format!("{WORK}/.vivarium/leaves/{BRANCH}.json");
    let log = format!("{WORK}/.vivarium/decisions.jsonl");
    // The engine also writes down what became of the proposal, in the layer's outcomes, and, since
    // she gave a reason, the correction a later run may learn a preference from (owner decision of
    // 19 December, learn-from-every-correction).
    let outcomes = format!("{WORK}/.vivarium/agent/outcomes.jsonl");
    let corrections = format!("{WORK}/.vivarium/agent/corrections.jsonl");
    let changed = ask_in(
        root,
        &["diff-tree", "--no-commit-id", "--name-only", "-r", "HEAD"],
    )?;
    assert_eq!(
        changed.lines().collect::<Vec<_>>(),
        [&corrections, &outcomes, &log, &leaves]
    );
    assert_rejection_recorded(&fs::read_to_string(root.join(&outcomes))?);
    assert!(
        fs::read_to_string(root.join(&corrections))
            .unwrap_or_default()
            .contains("\"reason\":\"Es mi estilo\"")
    );
    for file in [&corrections, &outcomes, &log, &leaves] {
        assert_eq!(
            ask_in(root, &["show", &format!("HEAD:{file}")])?,
            fs::read_to_string(root.join(file))?,
        );
    }
    assert_eq!(fs::read_to_string(path)?, ORIGINAL);
    Ok(())
}

#[test]
fn a_proposal_cannot_write_over_an_outside_edit_before_the_watcher_fires() -> Test {
    let (space, engine, path, shown) = branch_with_comment(ORIGINAL, " subía.")?;
    let outside = ORIGINAL.replace("marea", "mar");
    fs::write(&path, &outside)?;
    let refused = engine.comment_action(
        WORK,
        BRANCH,
        &shown.revision,
        CommentAction::Accept {
            id: COMMENT_ID.to_owned(),
            ranges: offered_ranges(&shown),
            quote: "marea".to_owned(),
            proposal: "niebla".to_owned(),
            replacement: None,
        },
    );
    assert!(matches!(refused, Err(EngineError::ExternalEditConflict)));
    assert_eq!(fs::read_to_string(path)?, outside);
    assert!(
        !space
            .path()
            .join(WORK)
            .join(".vivarium/decisions.jsonl")
            .exists()
    );
    assert_eq!(
        engine
            .open_branch(WORK, BRANCH)?
            .comments
            .unwrap_or_default()[0]
            .comment
            .status,
        CommentStatus::Open
    );
    Ok(())
}
