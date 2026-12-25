//! `read_notebook`: the work's working memory, kind by kind: what the author decided, the notes on their
//! revisions and whatever the kit keeps beside them. Read-only, capped and in the author's words.

use serde_json::{Value, json};

use super::{Ctx, clip};

const MAX_ENTRIES: usize = 30;
const TEXT_CHARS: usize = 400;

pub(super) fn read(ctx: &Ctx<'_>, kind: Option<&str>) -> Result<Value, String> {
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
                "truncated": mine.len() > MAX_ENTRIES,
                "entries": mine.iter().take(MAX_ENTRIES).map(|entry| json!({
                    "id": entry.id, "title": entry.title, "date": entry.date,
                    "branch": entry.about, "decidedBy": entry.decided_by,
                    "decision": entry.decision, "replaces": entry.replaces,
                    "retiredPhrases": entry.phrases, "state": entry.state,
                    "text": clip(&entry.text, TEXT_CHARS).0,
                    "savedFromChat": entry.conversation.is_some(),
                })).collect::<Vec<_>>(),
            })
        })
        .collect::<Vec<_>>();
    Ok(json!({
        "kinds": kinds,
        "note": "The notebook is the work's working memory, not what the text names. Its entries are the author's; propose changes, never assume them. A note is a loose idea, never something decided or true in the work, and one with savedFromChat keeps what an AI answered in a chat (the author's questions are the quoted lines). A retired phrase of any entry is one no run may write or keep.",
    }))
}
