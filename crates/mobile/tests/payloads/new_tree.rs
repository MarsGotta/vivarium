//! What «Nuevo árbol» reads: the kits and the conversations kept (`NewTreeOptions`), a conversation after the engine took a reply
//! into it (`TreeDraft`, with the reply the repo's fake Claude Code gives the first turn) and a turn waiting for the Mac (`Queued`).

use serde_json::{Value, json};
use vivarium_engine::{TreeDraft, TreeReply};
use vivarium_mobile::Space;

use super::{Made, path_of};

/// The fixed id the tests know the conversation by.
const ID: &str = "0f6a7c1e-3d2b-4c5a-9e8f-1a2b3c4d5e6f";

/// An author space with no works, which the phone writes its own files into.
pub(super) fn empty_space() -> Result<tempfile::TempDir, Box<dyn std::error::Error>> {
    let dir = tempfile::tempdir()?;
    let marker = "vivarium: 1\nkind: author-space\n";
    std::fs::write(dir.path().join("vivarium.yml"), marker)?;
    Ok(dir)
}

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
    queued["call"]["id"] = json!("queued-1");
    queued["at"] = json!("2026-12-15T09:41:00Z");
    Ok(queued)
}

pub(super) fn samples() -> Made {
    let dir = empty_space()?;
    let space = Space::open(path_of(&dir))?;
    let mut options: Value = serde_json::from_str(&space.new_tree_options()?)?;
    options["newDraftId"] = json!(ID);
    let answered = answered()?;
    Ok(vec![
        ("new-tree/options.json".to_owned(), options),
        (
            "new-tree/answered.json".to_owned(),
            serde_json::to_value(&answered)?,
        ),
        (
            "new-tree/queued.json".to_owned(),
            queued(&space, &answered)?,
        ),
    ])
}
