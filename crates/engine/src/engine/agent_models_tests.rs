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
    assert_eq!(run.engine.agent_models()?.len(), 6);
    let rows = run.engine.choose_agent_model(
        Duty::Presence,
        Some("sonnet".to_owned()),
        Some(Effort::Medium),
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
    let refused = run
        .engine
        .choose_agent_model(Duty::Chat, Some("not a model".to_owned()), None);
    assert!(refused.is_err());
    Ok(())
}
