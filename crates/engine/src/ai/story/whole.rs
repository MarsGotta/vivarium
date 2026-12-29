//! What the app shows beyond the prose and the roots: how the tree is set up, the discoveries, the
//! comments and proposals that wait, and what the app marks by itself. Read, never written.

use std::path::Path;

use schemars::JsonSchema;
use serde::Deserialize;
use serde_json::{Value, json};
use vivarium_core::{Document, check as norm_check};

use super::facts::branch_facts;
use super::{Ctx, clip, state};
use crate::agent::Layers;
use crate::ai::tools::can_read;
use crate::engine::{Engine, discoveries_of};
use crate::roots::{self, RootNames};
use crate::{language, style, tree};

const QUOTE_CHARS: usize = 240;
const MAX_MARKS: usize = 40;

/// `read_tree`: what the tree is made of.
pub(super) fn tree(ctx: &Ctx<'_>) -> Result<Value, String> {
    let work = ctx.work.path();
    let species = Engine::species_of(work, ctx.work, &ctx.server.kit);
    let templates = Engine::templates_of(ctx.space.clone(), work.to_path_buf())
        .map_err(|error| error.to_string())?;
    let templates: Vec<Value> = templates
        .iter()
        .map(|template| {
            json!({
                "name": template.title, "id": template.id, "roots": template.uses,
                "properties": template.properties.iter().map(property).collect::<Vec<_>>(),
            })
        })
        .collect();
    Ok(json!({
        "species": species.title,
        "levels": species.levels.iter().map(|level| json!({
            "one": level.singular, "several": level.plural, "numbered": level.numbered,
        })).collect::<Vec<_>>(),
        "comesOut": species.released,
        "numbers": species.numbers,
        "orderIsCalled": species.outline_name,
        "sourceMaterialIsCalled": species.material_name,
        "zeedQuestions": species.zeed,
        "toneDials": species.tone,
        "templates": templates,
        "where": "read_work_document gives the outline, the Zeed's answers and the Tone; read_canon the material.",
    }))
}

fn property(property: &crate::templates::TemplatePropertyView) -> Value {
    let mut told = json!({ "name": property.name, "holds": property.holds });
    if !property.options.is_empty() {
        told["options"] = json!(property.options);
    }
    if !property.accepts.is_empty() {
        told["takes"] = json!(property.accepts);
    }
    told
}

/// `read_discoveries`: who finds out what and where, as the app's view tells it.
pub(super) fn discoveries(ctx: &Ctx<'_>) -> Result<Value, String> {
    let types = &ctx.host.root_types;
    let names = roots::catalogue(ctx.work.path(), types)
        .map(RootNames::new)
        .map_err(|error| error.to_string())?;
    let found = discoveries_of(ctx.work, &ctx.server.kit, types, names.into())
        .map_err(|error| error.to_string())?;
    Ok(super::discovered::told(ctx, &found))
}

/// What `read_comments` takes.
#[derive(Debug, Default, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub(super) struct Comments {
    /// A part, by its id, to read its comments. Without it: what waits in the tray, and how many
    /// comments each part has open.
    branch: Option<String>,
}

pub(super) fn comments(ctx: &Ctx<'_>, asked: &Comments) -> Result<Value, String> {
    let Some(branch) = asked.branch.as_deref() else {
        return waiting(ctx);
    };
    if !can_read(ctx.server, ctx.work, branch) {
        return Err(format!("the branch cannot be read in this run: {branch}"));
    }
    let leaves = state::sidecar(ctx, branch, "leaves");
    let all = leaves["comments"].as_array().cloned().unwrap_or_default();
    let (notes, shown): (Vec<&Value>, Vec<&Value>) = all.iter().partition(|one| is_note(one));
    let shown: Vec<Value> = shown
        .into_iter()
        .filter(|one| {
            one["root"]
                .as_str()
                .is_none_or(|root| !ctx.never.contains(root))
        })
        .map(comment)
        .collect();
    Ok(json!({
        "branch": branch, "comments": shown,
        "privateNotesNotShown": notes.len(),
    }))
}

/// A note she keeps for herself on a passage: hers, of taste, and never answered.
fn is_note(comment: &Value) -> bool {
    comment["author"] == "author"
        && comment["label"] == "gusto"
        && comment["proposal"].is_null()
        && comment["thread"].as_array().is_none_or(Vec::is_empty)
}

fn comment(comment: &Value) -> Value {
    let mut told = json!({
        "id": comment["id"], "status": comment["status"], "by": comment["author"],
        "label": comment["label"], "quote": comment["quote"], "says": comment["rationale"],
        "made": comment["createdAt"],
    });
    for (from, to) in [("proposal", "proposes"), ("reason", "declinedBecause")] {
        if !comment[from].is_null() {
            told[to] = comment[from].clone();
        }
    }
    if let Some(thread) = comment["thread"].as_array().filter(|all| !all.is_empty()) {
        told["thread"] = thread
            .iter()
            .map(|message| json!({ "by": message["author"], "says": message["text"] }))
            .collect();
    }
    told
}

/// The proposals that wait in the tray, and the parts with comments open.
fn waiting(ctx: &Ctx<'_>) -> Result<Value, String> {
    let layers = Layers::open(ctx.work).map_err(|error| error.to_string())?;
    let tray: Vec<Value> = crate::agent::tray_list(&layers)
        .iter()
        .map(|item| {
            json!({
                "proposes": item.operation, "of": item.kind, "layer": item.layer,
                "target": item.target, "title": item.title, "text": item.text,
                "insteadOf": item.current, "outdated": item.stale,
            })
        })
        .collect();
    Ok(
        json!({ "tray": tray, "openComments": state::open_comments(ctx, &branch_facts(ctx.work, &ctx.server.kit)) }),
    )
}

/// What `read_marks` takes.
#[derive(Debug, Default, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub(super) struct Marks {
    /// A part, by its id, for what is marked in its text. Without it: the health of the work and
    /// her dictionary.
    branch: Option<String>,
}

pub(super) fn marks(ctx: &Ctx<'_>, asked: &Marks) -> Result<Value, String> {
    let (settings, crutches) =
        language::settings_read(&ctx.space).map_err(|error| error.to_string())?;
    let Some(branch) = asked.branch.as_deref() else {
        let ignored = language::ignored(ctx.work.path()).map_err(|error| error.to_string())?;
        return Ok(json!({
            "health": state::health(ctx),
            "dictionary": settings.words, "ignoredInThisTree": ignored,
            "languageRulesTurnedOff": settings.norm_disabled, "crutchWords": crutches,
            "spelling": "Misspellings are underlined by the Mac's own checker in the editor; they are not listed here.",
        }));
    };
    if !can_read(ctx.server, ctx.work, branch) {
        return Err(format!("the branch cannot be read in this run: {branch}"));
    }
    let source = ctx
        .server
        .branch_file(ctx.work, branch)
        .and_then(|_| ctx.work.read(Path::new(branch)).ok())
        .and_then(|bytes| String::from_utf8(bytes).ok())
        .ok_or_else(|| format!("there is no branch called {branch} in this work"))?;
    let verse = tree::is_verse(ctx.work.path(), branch);
    let document = Document::parse_as(source, verse);
    let language = language_slips(&document, &settings.norm_disabled);
    let names = roots::catalogue(ctx.work.path(), &ctx.host.root_types)
        .map(RootNames::new)
        .map_err(|error| error.to_string())?;
    let report = style::report(
        &ctx.space,
        ctx.work.path(),
        &ctx.server.kit,
        names.entries(),
        branch,
    )
    .map_err(|error| error.to_string())?;
    Ok(json!({
        "branch": branch,
        "language": language.iter().take(MAX_MARKS).collect::<Vec<_>>(),
        "languageTotal": language.len(),
        "pastHerCaps": report.cards.iter().take(MAX_MARKS).collect::<Vec<_>>(),
        "outsideTheDialect": report.dialect_slips.iter().take(MAX_MARKS).collect::<Vec<_>>(),
        "repeatedAcrossParts": report.resources.iter().take(MAX_MARKS).collect::<Vec<_>>(),
    }))
}

/// What the language rules mark, each with its paragraph and what would fix it.
fn language_slips(document: &Document, disabled: &[crate::NormKind]) -> Vec<Value> {
    let blocks = document.blocks();
    norm_check(document)
        .iter()
        .filter_map(|slip| {
            let kind = crate::engine::norm_kind(slip);
            let at = blocks.iter().position(|block| block.id == slip.block_id)?;
            (!disabled.contains(&kind)).then(|| {
                json!({
                    "rule": kind, "paragraph": at,
                    "text": clip(document.text_of(&blocks[at]), QUOTE_CHARS).0,
                    "fix": slip.pieces.iter().map(|piece| piece.replacement.clone()).collect::<Vec<_>>(),
                })
            })
        })
        .collect()
}
