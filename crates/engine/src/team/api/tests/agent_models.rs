//! The model of each kind of task on a real author space: what every launch asks for once the space's
//! and the work's settings are laid over the app's, and what the author's choice in Settings writes.

use std::fs;
use std::path::Path;

use crate::base::assistants::Model;
use crate::base::error::EngineError;
use crate::store::Directory;
use crate::team::api::tests::tool_server::{Run, Test, WORK, opened};
use crate::team::assistants::{Effort, Task};

const FILE: &str = ".vivarium/agent/settings.json";

fn put(root: &Path, relative: &str, text: &str) -> Test {
    let file = root.join(relative);
    if let Some(parent) = file.parent() {
        fs::create_dir_all(parent)?;
    }
    fs::write(file, text)?;
    Ok(())
}

fn flags(words: &[&str]) -> Vec<String> {
    words.iter().map(|word| (*word).to_owned()).collect()
}

#[test]
fn every_task_asks_for_the_flags_of_its_duty_from_the_layers_on_disk() -> Test {
    let run = opened()?;
    let work = Directory::open(&run.space.path().join(WORK))?;
    let tuned = |model, task| {
        run.engine
            .assistant_for(model, &work)
            .tuning_for(task, model)
    };
    // Nothing set: the judging tasks ask for nothing and the light ones for the fast model at low effort.
    for task in [Task::Chat, Task::Review, Task::Consistency, Task::Close] {
        assert!(tuned(Model::Claude, task).is_empty(), "{task:?}");
        assert!(tuned(Model::Codex, task).is_empty(), "{task:?}");
    }
    let fast = [
        "--model",
        "haiku",
        "--fallback-model",
        "sonnet",
        "--effort",
        "low",
    ];
    for task in [Task::Presence, Task::Light] {
        assert_eq!(tuned(Model::Claude, task), flags(&fast), "{task:?}");
        let codex = flags(&["-c", r#"model_reasoning_effort="low""#]);
        assert_eq!(tuned(Model::Codex, task), codex, "{task:?}");
    }
    put(
        run.space.path(),
        FILE,
        r#"{"version":1,"models":{"chat":"opus","review":{"model":"sonnet","effort":"medium"},"close":{"effort":"high"}}}"#,
    )?;
    put(
        run.space.path(),
        &format!("{WORK}/{FILE}"),
        r#"{"version":1,"models":{"chat":{"effort":"high"},"light":"sonnet"}}"#,
    )?;
    let chat = flags(&["--model", "opus", "--effort", "high"]);
    assert_eq!(
        tuned(Model::Claude, Task::Chat),
        chat,
        "the work's effort over the space's model"
    );
    let review = flags(&["--model", "sonnet", "--effort", "medium"]);
    assert_eq!(tuned(Model::Claude, Task::Review), review);
    assert_eq!(
        tuned(Model::Claude, Task::Close),
        flags(&["--effort", "high"])
    );
    // The default fallback is the model itself now, so it is left out.
    let light = flags(&["--model", "sonnet", "--effort", "low"]);
    assert_eq!(tuned(Model::Claude, Task::Light), light);
    Ok(())
}

#[test]
fn a_settings_file_that_does_not_validate_leaves_every_task_on_its_defaults() -> Test {
    let run = opened()?;
    let work = Directory::open(&run.space.path().join(WORK))?;
    put(
        run.space.path(),
        FILE,
        r#"{"version":1,"models":{"chat":{"effort":"huge"}}}"#,
    )?;
    let chat = run
        .engine
        .assistant_for(Model::Claude, &work)
        .tuning_for(Task::Chat, Model::Claude);
    assert!(chat.is_empty());
    Ok(())
}

#[test]
fn the_authors_choice_is_kept_in_the_spaces_file_and_read_back() -> Test {
    let run = opened()?;
    assert_eq!(run.engine.agent_models(false)?.len(), 8);
    let rows = run.engine.choose_agent_model(
        Task::Presence,
        Some("sonnet".to_owned()),
        Some(Effort::Medium),
        false,
    )?;
    let presence = rows.iter().find(|row| row.task == Task::Presence);
    assert_eq!(
        presence.and_then(|row| row.chosen.model.as_deref()),
        Some("sonnet")
    );
    assert_eq!(
        presence.and_then(|row| row.default.model.as_deref()),
        Some("haiku")
    );
    let kept = fs::read_to_string(run.space.path().join(FILE))?;
    assert!(
        kept.contains(r#""presence""#) && kept.contains(r#""sonnet""#),
        "{kept}"
    );
    let refused =
        run.engine
            .choose_agent_model(Task::Chat, Some("not a model".to_owned()), None, false);
    assert!(refused.is_err());
    Ok(())
}

#[test]
fn a_choice_in_settings_keeps_the_order_of_the_keys_of_her_file() -> Test {
    let run = opened()?;
    put(
        run.space.path(),
        FILE,
        r#"{"version":1,"models":{"scene":"opus","review":"sonnet","chat":{"model":"opus","effort":"high"}}}"#,
    )?;
    run.engine
        .choose_agent_model(Task::Review, Some("haiku".to_owned()), None, false)?;
    run.engine.choose_agent_model(
        Task::Close,
        Some("sonnet".to_owned()),
        Some(Effort::Low),
        false,
    )?;
    let kept = fs::read_to_string(run.space.path().join(FILE))?;
    let at = |needle: &str| kept.find(needle).unwrap_or(usize::MAX);
    assert!(at("\"version\"") < at("\"models\""), "{kept}");
    assert!(at("\"scene\"") < at("\"review\""), "{kept}");
    assert!(at("\"review\"") < at("\"chat\""), "{kept}");
    assert!(
        at("\"chat\"") < at("\"close\""),
        "a new task goes last: {kept}"
    );
    assert!(kept.contains(r#""model": "haiku""#), "{kept}");
    Ok(())
}

#[test]
fn who_runs_each_task_is_the_one_the_author_set_in_the_same_file() -> Test {
    let run = opened()?;
    assert_eq!(run.engine.model_for(Task::Chat)?, Model::Claude);
    run.engine
        .choose_agent_model(Task::Chat, Some("codex".to_owned()), None, true)?;
    assert_eq!(run.engine.model_for(Task::Chat)?, Model::Codex);
    assert_eq!(
        run.engine.model_for(Task::Draft)?,
        Model::Claude,
        "the draft has a row of its own"
    );
    let kept = fs::read_to_string(run.space.path().join(FILE))?;
    assert!(kept.contains(r#""model": "codex""#), "{kept}");
    let rows = run.engine.agent_models(true)?;
    let chat = rows.iter().find(|row| row.task == Task::Chat);
    assert_eq!(
        chat.and_then(|row| row.chosen.model.as_deref()),
        Some("codex")
    );
    Ok(())
}

#[test]
fn the_background_passes_run_where_their_row_says_with_its_effort() -> Test {
    let run = opened()?;
    run.engine.choose_agent_model(
        Task::Light,
        Some("codex".to_owned()),
        Some(Effort::Medium),
        true,
    )?;
    assert_eq!(run.engine.model_for(Task::Light)?, Model::Codex);
    assert_eq!(run.engine.model_for(Task::Presence)?, Model::Claude);
    let work = Directory::open(&run.space.path().join(WORK))?;
    let assistant = run.engine.assistant_for(Model::Codex, &work);
    assert!(assistant.tuning_for(Task::Chat, Model::Codex).is_empty());
    assert_eq!(
        assistant.tuning_for(Task::Light, Model::Codex),
        flags(&["-c", r#"model_reasoning_effort="medium""#]),
        "the word is no model: only the effort goes"
    );
    Ok(())
}

#[test]
fn codex_is_refused_for_every_task_while_it_is_away() -> Test {
    let run = opened()?;
    for task in [Task::Close, Task::Migration, Task::Review] {
        for name in ["codex", "gpt-5"] {
            let refused = run
                .engine
                .choose_agent_model(task, Some(name.to_owned()), None, false);
            assert!(refused.is_err(), "{task:?} {name}");
        }
    }
    assert!(!run.space.path().join(FILE).exists());
    // A Codex chosen while it was there stays while it is away, and its effort can still change.
    run.engine
        .choose_agent_model(Task::Review, Some("codex".to_owned()), None, true)?;
    let rows = run.engine.choose_agent_model(
        Task::Review,
        Some("codex".to_owned()),
        Some(Effort::High),
        false,
    )?;
    let review = rows.iter().find(|row| row.task == Task::Review);
    assert_eq!(review.map(|row| row.away), Some(true));
    assert_eq!(review.and_then(|row| row.chosen.effort), Some(Effort::High));
    Ok(())
}

#[test]
fn the_models_chosen_before_move_to_the_agent_settings_once_and_keep_running_the_same() -> Test {
    let run = opened()?;
    put(
        run.space.path(),
        ".vivarium/space.json",
        r#"{"models":{"review":"codex","consistency":"claude"}}"#,
    )?;
    assert_eq!(
        run.engine.model_for(Task::Review)?,
        Model::Codex,
        "read where it was"
    );
    let rows = run.engine.agent_models(true)?;
    let review = rows.iter().find(|row| row.task == Task::Review);
    assert_eq!(
        review.and_then(|row| row.chosen.model.as_deref()),
        Some("codex")
    );
    let scene = rows.iter().find(|row| row.task == Task::Consistency);
    assert_eq!(
        scene.and_then(|row| row.chosen.model.as_deref()),
        Some("claude")
    );
    let left = fs::read_to_string(run.space.path().join(".vivarium/space.json"))?;
    assert!(!left.contains("models"), "{left}");
    assert_eq!(run.engine.model_for(Task::Review)?, Model::Codex);
    assert_eq!(run.engine.model_for(Task::Consistency)?, Model::Claude);
    Ok(())
}

#[test]
fn a_works_own_settings_move_a_task_between_claude_and_codex_over_the_spaces() -> Test {
    let run = opened()?;
    let work = Directory::open(&run.space.path().join(WORK))?;
    // The space sends the chat to Codex; the work does not say.
    run.engine
        .choose_agent_model(Task::Chat, Some("codex".to_owned()), None, true)?;
    assert_eq!(run.engine.model_for_work(Task::Chat, &work)?, Model::Codex);
    // The work sends it back to Claude, and sends the review to Codex; the space is not touched.
    put(
        run.space.path(),
        &format!("{WORK}/.vivarium/agent/settings.json"),
        r#"{"version":1,"models":{"chat":"claude","review":"codex"}}"#,
    )?;
    assert_eq!(run.engine.model_for_work(Task::Chat, &work)?, Model::Claude);
    assert_eq!(
        run.engine.model_for_work(Task::Review, &work)?,
        Model::Codex
    );
    assert_eq!(
        run.engine.model_for(Task::Chat)?,
        Model::Codex,
        "the space alone still says Codex"
    );
    assert_eq!(run.engine.model_for(Task::Review)?, Model::Claude);
    Ok(())
}

#[test]
fn the_screens_are_told_who_does_a_task_in_the_work_that_is_open() -> Test {
    let run = opened()?;
    run.engine
        .choose_agent_model(Task::Chat, Some("codex".to_owned()), None, true)?;
    put(
        run.space.path(),
        &format!("{WORK}/.vivarium/agent/settings.json"),
        r#"{"version":1,"models":{"chat":"claude","review":"codex"}}"#,
    )?;
    let shown = |work: Option<&str>, codex: bool| -> Result<Vec<Model>, EngineError> {
        let settings = run.engine.models(work, true, codex)?;
        let of = |task| settings.tasks.iter().find(|row| row.task == task);
        let rows = [Task::Chat, Task::Review].into_iter().filter_map(of);
        Ok(rows.map(|row| row.model).collect())
    };
    assert_eq!(shown(Some(WORK), true)?, [Model::Claude, Model::Codex]);
    assert_eq!(shown(None, true)?, [Model::Codex, Model::Claude]);
    assert_eq!(
        shown(Some(WORK), false)?,
        [Model::Claude, Model::Claude],
        "while Codex is away its tasks are Claude's"
    );
    Ok(())
}

#[test]
fn the_close_and_the_bring_in_are_claudes_until_the_author_gives_them_to_codex() -> Test {
    let run = opened()?;
    let work = Directory::open(&run.space.path().join(WORK))?;
    let tasks = [Task::Close, Task::Migration];
    for task in tasks {
        assert_eq!(run.engine.model_for_work(task, &work)?, Model::Claude);
    }
    put(
        run.space.path(),
        &format!("{WORK}/.vivarium/agent/settings.json"),
        r#"{"version":1,"models":{"close":"codex","migration":"codex"}}"#,
    )?;
    for task in tasks {
        assert_eq!(run.engine.model_for_work(task, &work)?, Model::Codex);
    }
    Ok(())
}

#[test]
fn the_eight_tasks_are_one_list_and_consistency_keeps_its_name_in_the_file() -> Test {
    assert_eq!(Task::ALL.len(), 8);
    assert_eq!(Task::Consistency.file_key(), "scene");
    let run = opened()?;
    run.engine
        .choose_agent_model(Task::Consistency, Some("haiku".to_owned()), None, true)?;
    let kept = fs::read_to_string(run.space.path().join(FILE))?;
    assert!(kept.contains(r#""scene""#), "{kept}");
    assert!(!kept.contains("consistency"), "{kept}");
    Ok(())
}

/// A `claude` that only says which models it has: one with four levels and one with none.
const LISTING: &str = r#"#!/bin/sh
[ "$1" = -p ] || exit 1
read -r _
echo '{"type":"control_response","response":{"request_id":"vivarium-models","response":{"models":[{"value":"claude-opus-4-6","displayName":"Opus 4.6","supportsEffort":true,"supportedEffortLevels":["low","medium","high","max"]},{"value":"claude-haiku-4-5","displayName":"Haiku 4.5"}]}}}'
"#;

/// Puts the listing `claude` where the run looks for it, and has its list asked.
fn listed(run: &Run) -> Result<tempfile::TempDir, Box<dyn std::error::Error>> {
    use std::os::unix::fs::PermissionsExt;

    let tools = tempfile::tempdir()?;
    for name in ["claude", "codex"] {
        fs::write(tools.path().join(name), LISTING)?;
        let allowed = fs::Permissions::from_mode(0o755);
        fs::set_permissions(tools.path().join(name), allowed)?;
    }
    run.engine.programs.claude_found_in(tools.path());
    run.engine.programs.codex_found_in(tools.path());
    tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()?
        .block_on(run.engine.model_catalogue());
    Ok(tools)
}

/// What Settings keeps for «Cierre de ciclo» when she chooses `model` (none for empty) at `effort`.
fn kept_effort(run: &Run, model: &str, effort: Effort) -> Result<Option<Effort>, EngineError> {
    let model = (!model.is_empty()).then(|| model.to_owned());
    let rows = run
        .engine
        .choose_agent_model(Task::Close, model, Some(effort), true)?;
    Ok(rows
        .into_iter()
        .find(|row| row.task == Task::Close)
        .and_then(|row| row.chosen.effort))
}

#[test]
fn before_a_list_the_tool_says_how_far_a_kept_effort_goes() -> Test {
    let run = opened()?;
    assert_eq!(kept_effort(&run, "opus", Effort::Ultra)?, Some(Effort::Max));
    let codex = kept_effort(&run, "codex", Effort::Max)?;
    assert_eq!(codex, Some(Effort::Xhigh));
    Ok(())
}

#[test]
fn a_change_of_model_takes_the_kept_effort_to_one_the_new_model_admits() -> Test {
    let run = opened()?;
    let _tools = listed(&run)?;
    let opus = kept_effort(&run, "claude-opus-4-6", Effort::Xhigh)?;
    assert_eq!(opus, Some(Effort::High));
    let haiku = kept_effort(&run, "claude-haiku-4-5", Effort::High)?;
    assert_eq!(haiku, None);
    assert_eq!(kept_effort(&run, "", Effort::Ultra)?, Some(Effort::Max));
    Ok(())
}

#[test]
fn an_effort_written_by_hand_is_fitted_at_launch_by_the_list_known() -> Test {
    let run = opened()?;
    let _tools = listed(&run)?;
    put(
        run.space.path(),
        FILE,
        r#"{"version":1,"models":{"close":{"model":"claude-opus-4-6","effort":"ultra"}}}"#,
    )?;
    let work = Directory::open(&run.space.path().join(WORK))?;
    let assistant = run.engine.assistant_for(Model::Claude, &work);
    let expected = flags(&["--model", "claude-opus-4-6", "--effort", "max"]);
    assert_eq!(assistant.tuning_for(Task::Close, Model::Claude), expected);
    Ok(())
}
