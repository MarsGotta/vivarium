//! `read_style` and `read_preferences`: the author's caps, the work's dialect and what a part says
//! against them, and the author's rules for a kind of scene. Both are derived from the author's
//! Markdown files; neither writes.

use serde_json::{Value, json};
use vivarium_core::{Caps, rules_for};

use crate::kit;
use crate::roots;
use crate::team::tools::calls::can_read;
use crate::team::tools::story::{self, Ctx, clip};
use crate::tree::opened::OpenedWork;
use crate::voice::preferences::read_file as preferences_file;
use crate::voice::style::{ResourceCard, caps_of, report};

/// The most entries of each list one answer carries.
const MAX_ITEMS: usize = 30;
const TEXT_CHARS: usize = 240;

/// The caps as a run reads them; a work with no dialogue has no dialect of one.
pub(crate) fn caps_json(caps: &Caps, talks: bool) -> Value {
    let mut said = json!({
        "meanSentenceWordsMax": caps.sentence_mean,
        "comparisonsComoMax": caps.comparisons,
        "chainedYMax": caps.chained,
        "forbidden": caps.forbidden,
        "limitsPerPart": caps.limits.iter().map(|(word, most)| json!({ "word": word, "most": most })).collect::<Vec<_>>(),
        "traitsFollowed": caps.traits.iter().map(|item| json!({ "name": item.name, "terms": item.terms })).collect::<Vec<_>>(),
    });
    if talks {
        said["dialogueDialect"] = json!(caps.dialect.map(|dialect| dialect.id()));
    }
    said
}

pub(crate) fn read_style(ctx: &Ctx<'_>, branch: Option<String>) -> Result<Value, String> {
    let caps = caps_of(&ctx.space, ctx.work.path());
    let talks = kit::talks(&ctx.server.kit, ctx.work.path());
    let Some(branch) = branch else {
        return Ok(json!({ "caps": caps_json(&caps, talks) }));
    };
    if story::run_branch(ctx.server).is_some_and(|scoped| scoped != branch) {
        return Err("read_style reads the branch this run is about".to_owned());
    }
    let names: Vec<(String, String)> = roots::root_sources(ctx.work)
        .into_iter()
        .filter(|source| !ctx.never.contains(&source.id))
        .map(|source| (source.id, source.name))
        .collect();
    let opened = OpenedWork::with_kit(ctx.work.clone(), &ctx.server.kit);
    let found = report(&ctx.space, &opened, &names, &branch).map_err(|error| error.to_string())?;
    let mut said = json!({
        "caps": caps_json(&caps, talks),
        "pastTheCaps": listed(&found.cards, |card| json!({
            "cap": card.kind, "paragraph": card.paragraph, "quote": clip(&card.quote, TEXT_CHARS).0,
            "term": card.term, "count": card.count, "limit": card.limit })),
        "repeatedAcrossParts": listed(&found.resources, |item| resource_json(ctx, item)),
    });
    if talks {
        said["dialogueFormsOutsideTheDialect"] = listed(&found.dialect_slips, |slip| {
            json!({ "paragraph": slip.paragraph, "line": clip(&slip.quote, TEXT_CHARS).0,
                "form": slip.form, "family": slip.kind, "neutral": slip.suggestion })
        })
        .into();
    }
    Ok(said)
}

fn listed<T>(items: &[T], one: impl Fn(&T) -> Value) -> Vec<Value> {
    items.iter().take(MAX_ITEMS).map(one).collect()
}

/// A card with what this run may read of it: the parts and the quotes of the parts it cannot read are left out.
fn resource_json(ctx: &Ctx<'_>, item: &ResourceCard) -> Value {
    let may = |branch: &str| can_read(ctx.server, ctx.work, branch);
    json!({
        "kind": item.kind, "name": item.name,
        "parts": item.parts.iter().filter(|part| may(&part.branch_id)).map(|part| json!({ "part": part.label, "times": part.count })).collect::<Vec<_>>(),
        "partsTotal": item.parts.len(),
        "characters": item.holders.iter().filter(|holder| may(&holder.branch_id)).map(|holder| json!({
            "name": holder.name, "part": holder.label, "quote": clip(&holder.quote, TEXT_CHARS).0 })).collect::<Vec<_>>(),
    })
}

pub(crate) fn read_preferences(ctx: &Ctx<'_>, scene: Option<String>) -> Value {
    let file = preferences_file(&ctx.space);
    let rules: Vec<Value> = rules_for(&file, scene.as_deref())
        .into_iter()
        .take(MAX_ITEMS)
        .map(|rule| {
            json!({
                "rule": rule.rule, "scene": if rule.scene.is_empty() { Value::Null } else { json!(rule.scene) },
                "before": clip(&rule.before, TEXT_CHARS).0, "after": clip(&rule.after, TEXT_CHARS).0,
                "moreExamples": rule.more.iter().take(3).map(|(before, after)| json!({ "before": clip(before, TEXT_CHARS).0, "after": clip(after, TEXT_CHARS).0 })).collect::<Vec<_>>(),
                "corrections": rule.times,
            })
        })
        .collect();
    json!({ "scene": scene, "rules": rules })
}
