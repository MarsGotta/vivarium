//! `read_work_document`: the documents the author keeps beside the branches.

use std::path::Path;

use serde_json::{Map, Value, json};
use vivarium_core::split;

use super::facts::branch_facts;
use super::{Ctx, DocumentName, clip, run_branch};

/// The longest document the tool quotes whole.
const DOCUMENT_CHARS: usize = 8_000;

pub(super) fn read(ctx: &Ctx<'_>, which: Option<&DocumentName>) -> Result<Value, String> {
    let all = [
        ("tone", DocumentName::Tone),
        ("seed", DocumentName::Seed),
        ("outline", DocumentName::Outline),
        ("plan", DocumentName::Plan),
    ];
    let mut found = Map::new();
    for (name, document) in &all {
        if which.is_none_or(|asked| asked == document) {
            found.insert((*name).to_owned(), document_of(ctx, document));
        }
    }
    Ok(Value::Object(found))
}

fn document_of(ctx: &Ctx<'_>, document: &DocumentName) -> Value {
    let (path, note) = match document {
        DocumentName::Tone => (Some("tone.md".to_owned()), None),
        DocumentName::Seed => (Some("zeed.md".to_owned()), None),
        DocumentName::Outline => (Some("outline.md".to_owned()), None),
        DocumentName::Plan => (plan_path(ctx), Some("the plan around the current branch")),
    };
    let Some(path) = path else {
        return json!({ "exists": false, "note": note });
    };
    match body(ctx, &path) {
        Some(text) => {
            let (text, truncated) = clip(text.trim(), DOCUMENT_CHARS);
            json!({ "exists": true, "path": path, "text": text, "truncated": truncated })
        }
        None => json!({ "exists": false, "path": path }),
    }
}

fn body(ctx: &Ctx<'_>, path: &str) -> Option<String> {
    let bytes = ctx.work.read(Path::new(path)).ok()?;
    Some(split(&String::from_utf8(bytes).ok()?).body.to_owned())
}

/// The plan around the branch the run is working in; with no branch, that of the next draft.
fn plan_path(ctx: &Ctx<'_>) -> Option<String> {
    let facts = branch_facts(ctx.work, &ctx.server.kit);
    let asked = run_branch(ctx.server);
    facts
        .iter()
        .find(|fact| asked.as_deref() == Some(fact.node.id.as_str()))
        .or_else(|| {
            facts
                .iter()
                .find(|fact| !fact.published() && fact.plan.is_some())
        })
        .and_then(|fact| fact.plan.clone())
}
