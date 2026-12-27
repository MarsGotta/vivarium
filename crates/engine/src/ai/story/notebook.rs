//! `read_notebook`: the work's working memory, kind by kind: what the author decided, the notes on their
//! revisions and whatever the kit keeps beside them. Read-only, capped and in the author's words.

use serde_json::{Value, json};

use super::{Ctx, clip};
use crate::notebook::NotebookEntry;

/// The most entries of each kind when all the kinds are asked for, and of one kind when it is.
const MAX_ENTRIES: usize = 20;
const MAX_OF_A_KIND: usize = 400;
const TEXT_CHARS: usize = 400;
const NOTE: &str = "The notebook is the work's working memory, not what the text names. Its entries are the author's; propose changes, never assume them. A note is a loose idea, never something decided or true in the work, and one with savedFromChat keeps what an AI answered in a chat (the author's questions are the quoted lines). A retired phrase of any entry is one no run may write or keep.";

pub(super) fn read(ctx: &Ctx<'_>, kind: Option<&str>, id: Option<&str>) -> Result<Value, String> {
    if kind.is_some() && id.is_some() {
        return Err("read_notebook takes a kind or the id of one entry, not both".to_owned());
    }
    let Some(config) = crate::kit::decisions(&ctx.server.kit) else {
        return Ok(json!({ "kinds": [] }));
    };
    let known = config.kinds();
    if let Some(kind) = kind
        && !known.iter().any(|known| known.id == kind)
    {
        let names = known
            .iter()
            .map(|known| known.id.as_str())
            .collect::<Vec<_>>();
        return Err(format!(
            "read_notebook takes one of these kinds, or none: {}",
            names.join(", ")
        ));
    }
    let mut entries = crate::notebook::read_entries(ctx.work, &config);
    entries.retain(|entry| !ctx.never.contains(&entry.id));
    if let Some(id) = id {
        return entries
            .iter()
            .find(|entry| entry.id == id)
            .map(|entry| json!({ "kind": entry.kind, "entry": entry_json(entry, usize::MAX), "note": NOTE }))
            .ok_or_else(|| format!("there is no entry called {id} in the notebook"));
    }
    let most = kind.map_or(MAX_ENTRIES, |_| MAX_OF_A_KIND);
    let kinds = known
        .iter()
        .filter(|known| kind.is_none_or(|kind| kind == known.id))
        .map(|known| {
            let mine: Vec<_> = entries
                .iter()
                .filter(|entry| entry.kind == known.id)
                .collect();
            json!({
                "kind": known.id,
                "label": known.label,
                "total": mine.len(),
                "truncated": mine.len() > most,
                "entries": mine.iter().take(most).map(|entry| entry_json(entry, TEXT_CHARS)).collect::<Vec<_>>(),
            })
        })
        .collect::<Vec<_>>();
    Ok(json!({ "kinds": kinds, "note": NOTE }))
}

/// One entry, with up to `limit` characters of its text; one that is cut says so.
fn entry_json(entry: &NotebookEntry, limit: usize) -> Value {
    let (text, cut) = clip(&entry.text, limit);
    json!({
        "id": entry.id, "title": entry.title, "date": entry.date,
        "branch": entry.about, "decidedBy": entry.decided_by, "who": entry.who, "until": entry.until,
        "decision": entry.decision, "replaces": entry.replaces,
        "retiredPhrases": entry.phrases, "state": entry.state,
        "text": text, "textCut": cut,
        "savedFromChat": entry.conversation.is_some(),
    })
}
