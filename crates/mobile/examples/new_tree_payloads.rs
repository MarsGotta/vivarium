//! Writes what the bridge reads for «Nuevo árbol», as JSON files, so that the app's tests map real payloads and not hand-written ones:
//! the kits and the conversations kept (`NewTreeOptions`), a conversation after the engine took a reply into it (`TreeDraft`, with the
//! reply the repo's fake Claude Code gives the first turn) and a turn waiting for the Mac (`Queued`).
//!
//! `new_tree_payloads <empty-space> <out-folder>` opens the folder (an author space with no works, which it writes the phone's own
//! files into) and writes the files into the other. No Mac is asked and nothing else is written.

use std::path::Path;
use std::process::ExitCode;

use serde_json::{Value, json};
use vivarium_engine::{TreeDraft, TreeReply};
use vivarium_mobile::Space;

/// The fixed id the tests know the conversation by.
const ID: &str = "0f6a7c1e-3d2b-4c5a-9e8f-1a2b3c4d5e6f";

/// The fake Claude Code's reply to the idea, as `tests/whole/support/fake-claude.mjs` gives it.
fn fake_reply() -> Value {
    json!({
        "answer": "¿Qué está dispuesta a dejar la nieta?",
        "zeed": { "premise": "Una farera se niega a dejar el faro automatizado.", "centralProblem": "Qué está dispuesta a dejar la nieta.", "intention": "" },
        "roots": [
            { "typeId": "Character", "name": "La abuela", "description": "Farera jubilada." },
            { "typeId": "Character", "name": "La nieta", "description": "Viene a llevársela y acaba quedándose." },
        ],
    })
}

fn draft() -> Value {
    json!({
        "id": ID,
        "details": { "name": "Las noches largas", "kitId": "long-form-narrative", "form": "serial" },
        "zeed": { "premise": "", "centralProblem": "", "intention": "" },
        "turns": [], "authored": [], "roots": [],
    })
}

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

/// The conversation after the engine took the fake's reply to the idea into it.
fn answered() -> Result<TreeDraft, Box<dyn std::error::Error>> {
    let mut answered: TreeDraft = serde_json::from_value(draft())?;
    let reply: TreeReply = serde_json::from_value(fake_reply())?;
    answered.take_reply("Una farera se queda en el faro.", reply);
    Ok(answered)
}

/// A second turn kept for the Mac, with the fixed id and time the tests know it by.
fn queued(space: &Space, answered: &TreeDraft) -> Result<Value, Box<dyn std::error::Error>> {
    let call = json!({ "type": "discussTree", "id": "", "draft": answered, "question": "¿Y si la nieta no quiere quedarse?" });
    let mut queued: Value =
        serde_json::from_str(&space.ai_enqueue(call.to_string(), String::new())?)?;
    queued["id"] = json!("queued-1");
    queued["at"] = json!("2026-12-15T09:41:00Z");
    Ok(queued)
}

fn run(args: &[String]) -> Result<(), Box<dyn std::error::Error>> {
    let [space, out] = args else {
        return Err("usage: new_tree_payloads <empty-space> <out-folder>".into());
    };
    let space = Space::open(space.clone())?;
    let out = Path::new(out);
    std::fs::create_dir_all(out)?;
    let mut options: Value = serde_json::from_str(&space.new_tree_options()?)?;
    options["newDraftId"] = json!(ID);
    write(out, "options.json", &options)?;
    let answered = answered()?;
    write(out, "answered.json", &answered)?;
    write(out, "queued.json", &queued(&space, &answered)?)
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
