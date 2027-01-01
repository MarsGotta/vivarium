//! The second reading on a real author space: the setting, which model reads after which, what the
//! part's history says of it and that it never reaches the author's text.

use std::fs;

use serde_json::{Value, json};

use crate::base::assistants::{Connected, Model};
use crate::base::error::EngineError;
use crate::team::api::tests::tool_server::{PART_1, PART_2, Run, Test, WORK, opened};
use crate::team::review::{
    SecondReadingOutcome, SecondReadingRequest, SecondReadingSkip, SecondReadingTrigger,
};
use crate::text::payload::{Block, BlockEdit};
use crate::writing::payload::BranchView;

fn connected(claude: bool, codex: bool) -> Connected {
    Connected { claude, codex }
}

fn log(run: &Run) -> Vec<Value> {
    fs::read_to_string(
        run.space
            .path()
            .join(WORK)
            .join(".vivarium/decisions.jsonl"),
    )
    .unwrap_or_default()
    .lines()
    .filter_map(|line| serde_json::from_str(line).ok())
    .filter(|entry: &Value| entry["kind"] == "secondReading")
    .collect()
}

/// What the editor holds for the part, with a sentence added to the first paragraph.
fn with_a_word(view: &BranchView) -> Vec<BlockEdit> {
    let mut done = false;
    view.blocks
        .iter()
        .map(|block| match block {
            Block::Paragraph { id, runs } => {
                let mut runs = runs.clone();
                if !std::mem::replace(&mut done, true) {
                    runs[0].text.push_str(" Y se fue.");
                }
                BlockEdit::Paragraph {
                    id: Some(id.clone()),
                    runs,
                }
            }
            other => other.clone().unchanged_edit(),
        })
        .collect()
}

fn asked(trigger: SecondReadingTrigger) -> SecondReadingRequest {
    SecondReadingRequest {
        trigger,
        model: None,
    }
}

fn ready() -> Result<Run, Box<dyn std::error::Error>> {
    let run = opened()?;
    run.engine.open_branch(WORK, PART_2)?;
    Ok(run)
}

#[test]
fn the_reading_is_on_with_two_models_until_the_author_says_otherwise() -> Test {
    let run = ready()?;
    let both = connected(true, true);
    assert!(run.engine.second_reading_setting(None, both)?);
    for alone in [
        connected(true, false),
        connected(false, true),
        connected(false, false),
    ] {
        assert!(!run.engine.second_reading_setting(None, alone)?);
    }
    assert!(!run.engine.second_reading_setting(Some(false), both)?);
    assert!(
        !run.engine.second_reading_setting(None, both)?,
        "it is kept"
    );
    assert!(
        !run.engine
            .second_reading_state(WORK, PART_2, connected(true, true))?
            .enabled
    );
    assert!(run.engine.second_reading_setting(Some(true), both)?);
    let alone = run
        .engine
        .second_reading_state(WORK, PART_2, connected(true, false))?;
    assert!(alone.enabled, "what she chose holds with one model too");
    assert_eq!(alone.connected, [Model::Claude]);
    Ok(())
}

#[test]
fn the_state_names_the_model_that_would_read() -> Test {
    let run = ready()?;
    let both = run
        .engine
        .second_reading_state(WORK, PART_2, connected(true, true))?;
    assert_eq!(
        (both.reader, both.writer, both.same_model),
        (Some(Model::Claude), None, false)
    );
    let only_codex = run
        .engine
        .second_reading_state(WORK, PART_2, connected(false, true))?;
    assert_eq!(only_codex.reader, Some(Model::Codex));
    let none = run
        .engine
        .second_reading_state(WORK, PART_2, connected(false, false))?;
    assert_eq!(none.reader, None);
    assert!(none.record.is_none());
    Ok(())
}

#[test]
fn the_other_model_reads_what_the_accepted_draft_was_written_by() -> Test {
    let run = ready()?;
    let work = run.space.path().join(WORK);
    fs::create_dir_all(work.join(".vivarium/drafts/branches/ep3-harvest-festival/ch-05-iris"))?;
    fs::write(
        work.join(format!(".vivarium/drafts/{PART_2}.json")),
        json!({"active": null, "entries": [{
            "id": "d1", "created_at": "2026-12-11", "direction": "", "anchor": {"revision": "r", "index": null, "paragraph": "", "offset": 0},
            "note": {"advances": "a", "invented": "b", "decided": "c"}, "original": [], "paragraphs": [],
            "discarded": false, "recorded": true, "model": "claude"
        }], "pending": null})
        .to_string(),
    )?;
    fs::write(
        work.join(".vivarium/decisions.jsonl"),
        format!(
            "{}\n",
            json!({"date": "2026-12-11", "branch": PART_2, "kind": "acceptDraft", "decisionId": "x", "draftId": "d1", "paragraphs": []})
        ),
    )?;
    let by_claude = run
        .engine
        .second_reading_state(WORK, PART_2, connected(true, true))?;
    assert_eq!(
        (by_claude.writer, by_claude.reader, by_claude.same_model),
        (Some(Model::Claude), Some(Model::Codex), false)
    );
    let alone = run
        .engine
        .second_reading_state(WORK, PART_2, connected(true, false))?;
    assert_eq!(
        (alone.reader, alone.same_model),
        (Some(Model::Claude), true),
        "the same model, in a run that shares nothing"
    );
    let text = fs::read_to_string(work.join(PART_2))?;
    run.engine
        .second_reading_state(WORK, PART_2, connected(true, true))?;
    assert_eq!(
        fs::read_to_string(work.join(PART_2))?,
        text,
        "the author's text is not touched"
    );
    Ok(())
}

#[test]
fn going_on_without_the_reading_is_written_to_the_history_once_and_until_the_text_changes() -> Test
{
    let run = ready()?;
    run.engine.skip_second_reading(
        WORK,
        PART_2,
        SecondReadingSkip::Off,
        SecondReadingTrigger::Approve,
    )?;
    run.engine.skip_second_reading(
        WORK,
        PART_2,
        SecondReadingSkip::Declined,
        SecondReadingTrigger::Approve,
    )?;
    let written = log(&run);
    assert_eq!(
        written.len(),
        1,
        "a text with a record in its history gets no second one"
    );
    assert_eq!(
        (
            written[0]["outcome"].as_str(),
            written[0]["reason"].as_str()
        ),
        (Some("skipped"), Some("off"))
    );

    let state = run
        .engine
        .second_reading_state(WORK, PART_2, connected(true, true))?;
    let record = state.record.ok_or("no record")?;
    assert_eq!(
        (record.outcome, record.reason),
        (SecondReadingOutcome::Skipped, Some(SecondReadingSkip::Off))
    );

    // The author edits: that record was about other text.
    let view = run.engine.open_branch(WORK, PART_2)?;
    let edits = with_a_word(&view);
    run.engine
        .save_branch(WORK, PART_2, edits, &view.revision, false, None)?;
    assert!(
        run.engine
            .second_reading_state(WORK, PART_2, connected(true, true))?
            .record
            .is_none()
    );
    Ok(())
}

#[test]
fn with_no_model_connected_nothing_starts_and_the_history_says_why() -> Test {
    let run = ready()?;
    let state = run.engine.start_second_reading(
        WORK,
        PART_2,
        asked(SecondReadingTrigger::Approve),
        connected(false, false),
    )?;
    let record = state.record.ok_or("no record")?;
    assert_eq!(record.reason, Some(SecondReadingSkip::NoModel));
    assert_eq!(record.trigger, Some(SecondReadingTrigger::Approve));
    assert_eq!(log(&run).len(), 1);
    assert!(run.engine.second_reading_run(WORK, PART_2)?.is_none());
    Ok(())
}

#[test]
fn only_the_open_part_is_read_and_a_path_that_leaves_the_work_is_refused() -> Test {
    let run = ready()?;
    for branch in ["../index.md", "/etc/passwd", PART_1, ""] {
        let state = run
            .engine
            .second_reading_state(WORK, branch, connected(true, true));
        assert_eq!(state.is_ok(), branch == PART_1, "{branch}");
        let skip = run.engine.skip_second_reading(
            WORK,
            branch,
            SecondReadingSkip::Off,
            SecondReadingTrigger::Approve,
        );
        assert!(matches!(skip, Err(EngineError::NotFound(_))), "{branch}");
        let start = run.engine.start_second_reading(
            WORK,
            branch,
            asked(SecondReadingTrigger::Approve),
            connected(true, true),
        );
        assert!(matches!(start, Err(EngineError::NotFound(_))), "{branch}");
    }
    assert!(log(&run).is_empty());
    Ok(())
}

#[test]
fn a_part_that_is_not_open_says_what_was_read_of_it_too() -> Test {
    let run = ready()?;
    run.engine.skip_second_reading(
        WORK,
        PART_2,
        SecondReadingSkip::Declined,
        SecondReadingTrigger::Approve,
    )?;
    run.engine.open_branch(WORK, PART_1)?;
    let state = run
        .engine
        .second_reading_state(WORK, PART_2, connected(true, true))?;
    assert_eq!(
        state.record.and_then(|record| record.reason),
        Some(SecondReadingSkip::Declined)
    );
    assert!(state.reader.is_some());
    Ok(())
}
