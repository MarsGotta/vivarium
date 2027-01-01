//! `read_work_document`: the documents the author keeps beside the branches.

use std::path::Path;

use schemars::JsonSchema;
use serde::Deserialize;
use serde_json::{Map, Value, json};
use vivarium_core::split;

use crate::kit;
use crate::team::tools::calls::can_read;
use crate::team::tools::story::facts::branch_facts;
use crate::team::tools::story::{Ctx, clip, run_branch};
use crate::tree::NOTES;

/// How much of each document an answer with all of them quotes.
const DOCUMENT_CHARS: usize = 8_000;
/// How much of the one asked for: whole, in pages.
const WHOLE_CHARS: usize = 200_000;

#[derive(Deserialize, JsonSchema, PartialEq)]
#[serde(rename_all = "lowercase")]
pub(crate) enum DocumentName {
    Tone,
    Seed,
    Outline,
    Plan,
    Notes,
}

const OUTLINE: &str = "outline.md";

#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub(crate) struct WorkDocument {
    /// tone, seed (the Semilla or Zeed), outline (the Escaleta), plan (the plan around a branch) or
    /// notes (the author's working notes kept beside that plan). With one, it comes whole. Leave it out
    /// to read the beginning of all of them.
    document: Option<DocumentName>,
    /// For the plan and the notes, a branch identifier from list_branches: the ones around it. Leave
    /// it out for those of the current part.
    branch: Option<String>,
}

pub(crate) fn read(ctx: &Ctx<'_>, asked: &WorkDocument) -> Result<Value, String> {
    let which = asked.document.as_ref();
    let branch = asked.branch.as_deref();
    if let Some(branch) = branch
        && !can_read(ctx.server, ctx.work, branch)
    {
        return Err(format!("there is no branch called {branch} in this work"));
    }
    let limit = which.map_or(DOCUMENT_CHARS, |_| WHOLE_CHARS);
    let all = [
        ("tone", DocumentName::Tone),
        ("seed", DocumentName::Seed),
        ("outline", DocumentName::Outline),
        ("plan", DocumentName::Plan),
        ("notes", DocumentName::Notes),
    ];
    let mut found = Map::new();
    for (name, name_of) in &all {
        if which.is_none_or(|asked| asked == name_of) {
            found.insert(
                (*name).to_owned(),
                self::document(ctx, name_of, branch, limit),
            );
        }
    }
    // The outline read whole is the file a card on it is made from.
    let whole = |found: &Value| found["truncated"] == false;
    if which == Some(&DocumentName::Outline) && found.get("outline").is_some_and(whole) {
        note_outline(ctx);
    }
    Ok(Value::Object(found))
}

fn note_outline(ctx: &Ctx<'_>) {
    let source = ctx.work.read(Path::new(OUTLINE)).ok();
    if let Some(source) = source.and_then(|bytes| String::from_utf8(bytes).ok()) {
        ctx.server.note_file(OUTLINE, &source);
    }
}

/// One of the documents, up to `limit` characters; the plan and the notes, those around `branch`.
pub(crate) fn document(
    ctx: &Ctx<'_>,
    document: &DocumentName,
    branch: Option<&str>,
    limit: usize,
) -> Value {
    let (path, note) = match document {
        DocumentName::Tone => (Some("tone.md".to_owned()), None),
        DocumentName::Seed => (Some("zeed.md".to_owned()), None),
        DocumentName::Outline => (Some(OUTLINE.to_owned()), None),
        DocumentName::Plan => (
            plan_path(ctx, branch),
            Some("the plan around the current branch"),
        ),
        DocumentName::Notes => {
            let plan = plan_path(ctx, branch);
            // They tell of every part of the plan, drafts too: who may not read it is given those of its
            // own part and no others.
            if plan
                .as_deref()
                .is_some_and(|plan| !can_read(ctx.server, ctx.work, plan))
            {
                return json!({ "exists": true, "withheld": true });
            }
            (
                plan.as_deref().and_then(notes_path),
                Some("the working notes beside the plan around the current branch"),
            )
        }
    };
    let Some(path) = path else {
        return json!({ "exists": false, "note": note });
    };
    match body(ctx, &path) {
        Some(text) => {
            let dials = (*document == DocumentName::Tone).then(|| dials(ctx, &text));
            let (text, truncated) = clip(text.trim(), limit);
            let mut found =
                json!({ "exists": true, "path": path, "text": text, "truncated": truncated });
            if let (Some(dials), Some(object)) = (dials, found.as_object_mut()) {
                object.insert("dials".to_owned(), dials);
            }
            found
        }
        None => json!({ "exists": false, "path": path }),
    }
}

/// The tone's dials as its view reads them (P19, DocTono): each dial whose paragraph writes a position, «(3 de 10)»,
/// with its two ends, so that what the AI proposes keeps to them. A dial the text gives no position is left out.
fn dials(ctx: &Ctx<'_>, text: &str) -> Value {
    let words = kit::view_words(&ctx.server.kit);
    let document = vivarium_core::Document::parse(text.to_owned());
    let names = vivarium_core::MentionNames::default();
    let blocks = vivarium_core::view_blocks(&document, &words, &names);
    let parts = vivarium_core::tone_parts(&document, &blocks, &words, &[]);
    let read: Vec<Value> = parts
        .dials
        .iter()
        .filter_map(|dial| {
            let named = words.tone.dials.get(dial.dial)?;
            let value = dial.value?;
            Some(json!({
                "name": named.name,
                "value": value,
                "scale": vivarium_core::DIAL_SCALE,
                "from": named.low,
                "to": named.high,
            }))
        })
        .collect();
    Value::Array(read)
}

fn body(ctx: &Ctx<'_>, path: &str) -> Option<String> {
    let bytes = ctx.work.read(Path::new(path)).ok()?;
    Some(split(&String::from_utf8(bytes).ok()?).body.to_owned())
}

/// The working notes kept beside the plan `plan`.
pub(crate) fn notes_path(plan: &str) -> Option<String> {
    let (folder, _) = plan.rsplit_once('/')?;
    Some(format!("{folder}/{}", NOTES))
}

/// The plan around `branch`, or around the one the run is working in; with neither, that of the next draft.
fn plan_path(ctx: &Ctx<'_>, branch: Option<&str>) -> Option<String> {
    let facts = branch_facts(ctx.work, &ctx.server.kit);
    let asked = branch.map(str::to_owned).or_else(|| run_branch(ctx.server));
    let around = facts
        .iter()
        .find(|fact| asked.as_deref() == Some(fact.node.id.as_str()));
    if let Some(plan) = around.filter(|fact| fact.plan_only()) {
        return Some(plan.node.id.clone());
    }
    around
        .or_else(|| {
            facts
                .iter()
                .find(|fact| !fact.published() && fact.plan.is_some())
        })
        .and_then(|fact| fact.plan.clone())
}
