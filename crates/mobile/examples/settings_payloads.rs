//! Writes what the bridge reads for Ajustes, as JSON files, so that the app's tests map real payloads and not hand-written ones: the
//! Mac's models of the tasks (`TaskRoute[]`) with a choice kept, with Codex connected, and with a Codex the file asks for that is away;
//! the Mac's spelling settings after her changes (`SpellingSettings`); and the phone's requests that wait for the Mac (`Queued`).
//!
//! `settings_payloads <mac-space> <phone-space> <out-folder>` opens the two folders (author spaces with no works: the Mac's settings and
//! the phone's queue are written into them) and writes the files into the third. No Mac is asked and no process is started.

use std::path::Path;
use std::process::ExitCode;

use serde_json::{Value, json};
use vivarium_engine::{Effort, Engine, SpellingEdit, Task};
use vivarium_mobile::Space;

fn write(
    out: &Path,
    name: &str,
    value: &impl serde::Serialize,
) -> Result<(), Box<dyn std::error::Error>> {
    Ok(std::fs::write(
        out.join(name),
        serde_json::to_string_pretty(value)?,
    )?)
}

fn mac(space: &str) -> Result<Engine, Box<dyn std::error::Error>> {
    let (events, inbox) = std::sync::mpsc::channel();
    std::thread::spawn(move || for _ in inbox {});
    let engine = Engine::start(events, || "2026-12-15T09:41:00Z".to_owned())?;
    engine.open_space(Path::new(space));
    Ok(engine)
}

/// The Mac's routes: Cierre on Opus and «Alto», then with Codex connected and Consistencia on Codex, then with Codex away.
fn models(engine: &Engine, out: &Path) -> Result<(), Box<dyn std::error::Error>> {
    engine.choose_agent_model(
        Task::Close,
        Some("opus".to_owned()),
        Some(Effort::High),
        false,
    )?;
    write(out, "models.json", &engine.agent_models(false)?)?;
    engine.choose_agent_model(Task::Consistency, Some("codex".to_owned()), None, true)?;
    write(out, "models-codex.json", &engine.agent_models(true)?)?;
    write(out, "models-away.json", &engine.agent_models(false)?)?;
    Ok(())
}

fn spelling(engine: &Engine, out: &Path) -> Result<(), Box<dyn std::error::Error>> {
    for edit in [
        SpellingEdit::Add {
            word: "Tidewater".to_owned(),
        },
        SpellingEdit::Add {
            word: "Ciénaga".to_owned(),
        },
        SpellingEdit::NormRule {
            rule: serde_json::from_value(json!("quotes"))?,
            enabled: false,
        },
    ] {
        engine.spelling_settings(Some(edit))?;
    }
    write(out, "spelling.json", &engine.spelling_settings(None)?)
}

/// Her choice of a model and a change of her dictionary, waiting for the Mac, with the fixed ids and times the tests know them by.
fn queued(phone: &Space, out: &Path) -> Result<(), Box<dyn std::error::Error>> {
    let call = json!({"type": "models", "id": "", "choice": {"task": "chat", "model": "sonnet", "effort": "low"}});
    let mut models: Value =
        serde_json::from_str(&phone.ai_enqueue(call.to_string(), String::new())?)?;
    phone.change_spelling(json!({"kind": "add", "word": "Ondarreta"}).to_string())?;
    let all: Vec<Value> = serde_json::from_str(&phone.ai_queue()?)?;
    let mut spelling = all
        .into_iter()
        .find(|item| item["kind"] == "spelling")
        .ok_or("no spelling request")?;
    for (item, id) in [
        (&mut models, "queued-models"),
        (&mut spelling, "queued-spelling"),
    ] {
        item["id"] = json!(id);
        item["call"]["id"] = json!(id);
        item["at"] = json!("2026-12-15T09:41:00Z");
    }
    write(out, "queued.json", &json!([models, spelling]))
}

fn run(args: &[String]) -> Result<(), Box<dyn std::error::Error>> {
    let [mac_space, phone_space, out] = args else {
        return Err("usage: settings_payloads <mac-space> <phone-space> <out-folder>".into());
    };
    let out = Path::new(out);
    std::fs::create_dir_all(out)?;
    let engine = mac(mac_space)?;
    models(&engine, out)?;
    spelling(&engine, out)?;
    queued(&Space::open(phone_space.clone())?, out)
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match run(&args) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("{error}");
            ExitCode::FAILURE
        }
    }
}
