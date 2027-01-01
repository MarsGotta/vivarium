//! What Ajustes reads: the Mac's models of the tasks (`TaskRoute[]`) with a choice kept, with Codex connected, and with a Codex
//! the file asks for that is away; the Mac's spelling settings after her changes (`SpellingSettings`); and the phone's requests
//! that wait for the Mac (`Queued`). No Mac is asked and no process is started.

use serde_json::{Value, json};
use vivarium_engine::{Effort, Engine, SpellingEdit, Task};
use vivarium_mobile::Space;

use super::new_tree::empty_space;
use super::{Made, path_of};

fn mac(space: &std::path::Path) -> Result<Engine, Box<dyn std::error::Error>> {
    let (events, inbox) = std::sync::mpsc::channel();
    std::thread::spawn(move || for _ in inbox {});
    let engine = Engine::start(events, || "2026-12-15T09:41:00Z".to_owned())?;
    engine.open_space(space);
    Ok(engine)
}

fn value(
    name: &str,
    value: &impl serde::Serialize,
) -> Result<(String, Value), Box<dyn std::error::Error>> {
    Ok((name.to_owned(), serde_json::to_value(value)?))
}

/// The Mac's routes: Cierre on Opus and «Alto», then with Codex connected and Consistencia on Codex, then with Codex away.
fn models(engine: &Engine) -> Made {
    let opus = Some("opus".to_owned());
    engine.choose_agent_model(Task::Close, opus, Some(Effort::High), false)?;
    let chosen = value("settings/models.json", &engine.agent_models(false)?)?;
    engine.choose_agent_model(Task::Consistency, Some("codex".to_owned()), None, true)?;
    Ok(vec![
        chosen,
        value("settings/models-codex.json", &engine.agent_models(true)?)?,
        value("settings/models-away.json", &engine.agent_models(false)?)?,
    ])
}

fn spelling(engine: &Engine) -> Result<(String, Value), Box<dyn std::error::Error>> {
    let add = |word: &str| SpellingEdit::Add {
        word: word.to_owned(),
    };
    let quotes = SpellingEdit::NormRule {
        rule: serde_json::from_value(json!("quotes"))?,
        enabled: false,
    };
    for edit in [add("Tidewater"), add("Ciénaga"), quotes] {
        engine.spelling_settings(Some(edit))?;
    }
    value("settings/spelling.json", &engine.spelling_settings(None)?)
}

/// Her choice of a model and a change of her dictionary, waiting for the Mac, with the fixed ids and times the tests know them by.
fn queued(phone: &Space) -> Result<(String, Value), Box<dyn std::error::Error>> {
    let call = json!({"type": "models", "id": "", "choice": {"task": "chat", "model": "sonnet", "effort": "low"}});
    let mut models: Value =
        serde_json::from_str(&phone.ai_enqueue(call.to_string(), String::new())?)?;
    phone.change_spelling(json!({"kind": "add", "word": "Ondarreta"}).to_string())?;
    let all: Vec<Value> = serde_json::from_str(&phone.ai_queue()?)?;
    let spelling = all.into_iter().find(|item| item["kind"] == "spelling");
    let mut spelling = spelling.ok_or("no spelling request")?;
    for (item, id) in [
        (&mut models, "queued-models"),
        (&mut spelling, "queued-spelling"),
    ] {
        item["id"] = json!(id);
        item["call"]["id"] = json!(id);
        item["at"] = json!("2026-12-15T09:41:00Z");
    }
    value("settings/queued.json", &json!([models, spelling]))
}

pub(super) fn samples() -> Made {
    let (of_the_mac, of_the_phone) = (empty_space()?, empty_space()?);
    let engine = mac(of_the_mac.path())?;
    let mut made = models(&engine)?;
    made.push(spelling(&engine)?);
    made.push(queued(&Space::open(path_of(&of_the_phone))?)?);
    Ok(made)
}
