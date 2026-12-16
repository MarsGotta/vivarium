//! The model of each kind of task on a real author space: what every launch asks for once the space's
//! and the work's settings are laid over the app's, and what the author's choice in Settings writes.

use std::fs;
use std::path::Path;

use super::tool_server_tests::{Test, WORK, opened};
use crate::agent::{Duty, Effort};
use crate::settings::Model;
use crate::store::Directory;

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
    let tuned = |model, duty| run.engine.agent_for(model, &work).tuning(duty);
    // Nothing set: the judging tasks ask for nothing and the light ones for the fast model at low effort.
    for duty in [Duty::Chat, Duty::Review, Duty::Scene, Duty::Close] {
        assert!(tuned(Model::Claude, duty).is_empty(), "{duty:?}");
        assert!(tuned(Model::Codex, duty).is_empty(), "{duty:?}");
    }
    let fast = [
        "--model",
        "haiku",
        "--fallback-model",
        "sonnet",
        "--effort",
        "low",
    ];
    for duty in [Duty::Presence, Duty::Light] {
        assert_eq!(tuned(Model::Claude, duty), flags(&fast), "{duty:?}");
        let codex = flags(&["-c", r#"model_reasoning_effort="low""#]);
        assert_eq!(tuned(Model::Codex, duty), codex, "{duty:?}");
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
        tuned(Model::Claude, Duty::Chat),
        chat,
        "the work's effort over the space's model"
    );
    let review = flags(&["--model", "sonnet", "--effort", "medium"]);
    assert_eq!(tuned(Model::Claude, Duty::Review), review);
    assert_eq!(
        tuned(Model::Claude, Duty::Close),
        flags(&["--effort", "high"])
    );
    // The default fallback is the model itself now, so it is left out.
    let light = flags(&["--model", "sonnet", "--effort", "low"]);
    assert_eq!(tuned(Model::Claude, Duty::Light), light);
    Ok(())
}

#[test]
fn a_settings_file_that_does_not_validate_leaves_every_task_on_its_defaults() -> Test {
    let run = opened()?;
    let work = Directory::open(&run.space.path().join(WORK))?;
    put(
        run.space.path(),
        FILE,
        r#"{"version":1,"models":{"chat":{"effort":"max"}}}"#,
    )?;
    let chat = run
        .engine
        .agent_for(Model::Claude, &work)
        .tuning(Duty::Chat);
    assert!(chat.is_empty());
    Ok(())
}

#[test]
fn the_authors_choice_is_kept_in_the_spaces_file_and_read_back() -> Test {
    let run = opened()?;
    assert_eq!(run.engine.agent_models(false)?.len(), 8);
    let rows = run.engine.choose_agent_model(
        Duty::Presence,
        Some("sonnet".to_owned()),
        Some(Effort::Medium),
        false,
    )?;
    let presence = rows.iter().find(|row| row.duty == Duty::Presence);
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
            .choose_agent_model(Duty::Chat, Some("not a model".to_owned()), None, false);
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
        .choose_agent_model(Duty::Review, Some("haiku".to_owned()), None, false)?;
    run.engine.choose_agent_model(
        Duty::Close,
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
    use crate::settings::Task;
    let run = opened()?;
    assert_eq!(run.engine.model_for(Task::Chat)?, Model::Claude);
    run.engine
        .choose_agent_model(Duty::Chat, Some("codex".to_owned()), None, true)?;
    assert_eq!(run.engine.model_for(Task::Chat)?, Model::Codex);
    assert_eq!(
        run.engine.model_for(Task::Draft)?,
        Model::Claude,
        "the draft has a row of its own"
    );
    let kept = fs::read_to_string(run.space.path().join(FILE))?;
    assert!(kept.contains(r#""model": "codex""#), "{kept}");
    let rows = run.engine.agent_models(true)?;
    let chat = rows.iter().find(|row| row.duty == Duty::Chat);
    assert_eq!(
        chat.and_then(|row| row.chosen.model.as_deref()),
        Some("codex")
    );
    Ok(())
}

#[test]
fn the_background_passes_run_where_their_row_says_with_its_effort() -> Test {
    use crate::settings::Task;
    let run = opened()?;
    run.engine.choose_agent_model(
        Duty::Light,
        Some("codex".to_owned()),
        Some(Effort::Medium),
        true,
    )?;
    assert_eq!(run.engine.model_for(Task::Light)?, Model::Codex);
    assert_eq!(run.engine.model_for(Task::Presence)?, Model::Claude);
    let work = Directory::open(&run.space.path().join(WORK))?;
    let codex = run.engine.agent_for(Model::Codex, &work);
    assert!(codex.tuning(Duty::Chat).is_empty());
    assert_eq!(
        codex.tuning(Duty::Light),
        flags(&["-c", r#"model_reasoning_effort="medium""#]),
        "the word is no model: only the effort goes"
    );
    Ok(())
}

#[test]
fn codex_is_refused_for_a_task_it_cannot_do_or_while_it_is_away() -> Test {
    let run = opened()?;
    for (duty, connected) in [
        (Duty::Close, true),
        (Duty::Migration, true),
        (Duty::Review, false),
    ] {
        let refused =
            run.engine
                .choose_agent_model(duty, Some("codex".to_owned()), None, connected);
        assert!(refused.is_err(), "{duty:?}");
        let named = run
            .engine
            .choose_agent_model(duty, Some("gpt-5".to_owned()), None, connected);
        assert!(named.is_err(), "{duty:?}");
    }
    assert!(!run.space.path().join(FILE).exists());
    // A Codex chosen while it was there stays while it is away, and its effort can still change.
    run.engine
        .choose_agent_model(Duty::Review, Some("codex".to_owned()), None, true)?;
    let rows = run.engine.choose_agent_model(
        Duty::Review,
        Some("codex".to_owned()),
        Some(Effort::High),
        false,
    )?;
    let review = rows.iter().find(|row| row.duty == Duty::Review);
    assert_eq!(review.map(|row| row.away), Some(true));
    assert_eq!(review.and_then(|row| row.chosen.effort), Some(Effort::High));
    Ok(())
}

#[test]
fn the_models_chosen_before_move_to_the_agent_settings_once_and_keep_running_the_same() -> Test {
    use crate::settings::Task;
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
    let review = rows.iter().find(|row| row.duty == Duty::Review);
    assert_eq!(
        review.and_then(|row| row.chosen.model.as_deref()),
        Some("codex")
    );
    let scene = rows.iter().find(|row| row.duty == Duty::Scene);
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
