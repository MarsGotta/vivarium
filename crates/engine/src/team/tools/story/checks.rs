//! `read_scene_checks`, and the scene side of `read_knowledge`: the scenes in story order with the
//! warnings Revisar shows about their times and about who knows what, and the ledger at one scene.
//! Everything is computed by Vivarium from the author's files; what the assistants conclude from it stays
//! a proposal.

use serde_json::{Value, json};
use vivarium_core::{FactRule, Scale, Spot, normalize_name, says};

use crate::story::story_scenes::{
    Book, SceneRef, StoryWarning, StoryWarningKind, Study, book, study,
};
use crate::team::tools::calls::can_read;
use crate::team::tools::story::{Ctx, clip};
use crate::tree::opened::OpenedWork;

const MAX_ORDER: usize = 80;
const MAX_WARNINGS: usize = 60;
const MAX_FACTS: usize = 20;
const QUOTE_CHARS: usize = 240;

fn readable(ctx: &Ctx<'_>, branch: &str) -> bool {
    can_read(ctx.server, ctx.work, branch)
}

fn reference(ctx: &Ctx<'_>, scene: &SceneRef) -> Option<Value> {
    readable(ctx, &scene.branch_id).then(|| {
        json!({
            "branch": scene.branch_id, "label": scene.part_label, "index": scene.scene,
            "when": scene.when, "place": scene.place,
        })
    })
}

fn warning(ctx: &Ctx<'_>, found: &StoryWarning) -> Value {
    let (problem, advice) = match found.kind {
        StoryWarningKind::OutOfOrder => (
            "told after a scene it happens before, and it does not say it looks back",
            "fix the scene's time, move the scene, or make its opening say it is a memory",
        ),
        StoryWarningKind::CueContradicts => (
            "opens by saying it comes after the previous scene, and its own time does not agree",
            "fix the scene's time or reword the opening",
        ),
        StoryWarningKind::OutsideSpan => (
            "happens outside the days its episode covers",
            "fix the scene's time or the days the episode covers",
        ),
        StoryWarningKind::RestrictedAlias => (
            "a character says a nickname only others use",
            "give the line another name for the person, or add the speaker to who uses the nickname",
        ),
        StoryWarningKind::UnknownFact => (
            "a character refers to something before the scene where they learn it, or nobody told them",
            "move the learning scene earlier, reword the line, or fix the root's known-by",
        ),
    };
    json!({
        "kind": found.kind,
        "branch": found.at.branch_id, "label": found.at.part_label, "index": found.at.scene,
        "sceneId": found.scene_id,
        "quote": clip(&found.quote, QUOTE_CHARS).0,
        "problem": problem, "proposedFix": advice,
        "when": found.at.when, "place": found.at.place,
        "comparedWith": found.other.as_ref().and_then(|other| reference(ctx, other)),
        "cue": found.cue,
        "episodeCoversDays": found.span_days, "episodeFrom": found.span_from, "episodeTo": found.span_to,
        "root": found.root_id, "rootName": found.root_name,
        "speaker": found.speaker_id, "speakerName": found.speaker_name,
        "word": found.word,
    })
}

/// The roots' lines as rules, without what the author keeps from the team.
fn book_of(ctx: &Ctx<'_>, study: &Study) -> Book {
    let goes = |id: &str| !ctx.never.contains(id);
    let mut book = book(ctx.work, study, &ctx.host.root_types);
    book.facts.retain(|fact| goes(&fact.fact));
    for fact in &mut book.facts {
        fact.knows.retain(|known| goes(&known.who));
        fact.unaware.retain(|who| goes(who));
    }
    book.aliases.retain(|rule| goes(&rule.owner));
    for rule in &mut book.aliases {
        rule.users.retain(|user| goes(&user.who));
    }
    book
}

/// What `read_scene_checks` answers.
pub(crate) fn read(ctx: &Ctx<'_>, branch: Option<&str>) -> Result<Value, String> {
    if let Some(id) = branch
        && !readable(ctx, id)
    {
        return Err(format!("there is no part called {id} in this work"));
    }
    let study = study(&OpenedWork::with_kit(ctx.work.clone(), &ctx.server.kit));
    if let Some(id) = branch
        && !study.parts.iter().any(|part| part.branch_id == id)
    {
        return Err(format!("there is no part called {id} in this work"));
    }
    let book = book_of(ctx, &study);
    let mut found = study.time_warnings();
    found.extend(book.warnings(&study));
    found
        .retain(|w| readable(ctx, &w.at.branch_id) && branch.is_none_or(|id| w.at.branch_id == id));
    let order = story_order(ctx, &study, branch);
    let total = found.len();
    Ok(json!({
        "storyOrder": order.0,
        "storyOrderTotal": order.1,
        "scenesWithoutReadableTime": order.2,
        "warnings": found.iter().take(MAX_WARNINGS).map(|w| warning(ctx, w)).collect::<Vec<_>>(),
        "warningsTotal": total,
        "truncated": total > MAX_WARNINGS || order.1 > MAX_ORDER,
        "note": "Deterministic: times are what the author wrote in each scene's marker; speakers come from the dash dialogue's tags. A warning is a question for the author, never an error to fix in the text. Use propose_comment with the exact quote only when you agree.",
    }))
}

/// The scenes whose time can be read, earliest first, each scale on its own: calendar dates, then the
/// story's own words. Also how many there are and how many scenes have no readable time.
fn story_order(ctx: &Ctx<'_>, study: &Study, branch: Option<&str>) -> (Vec<Value>, usize, usize) {
    let mut placed = Vec::new();
    let mut without = 0;
    for (pi, part) in study.parts.iter().enumerate() {
        if !readable(ctx, &part.branch_id) || branch.is_some_and(|id| part.branch_id != id) {
            continue;
        }
        for (si, scene) in part.scenes.iter().enumerate() {
            let Some(moment) = study.moments[pi][si] else {
                without += 1;
                continue;
            };
            let scale = match moment.scale() {
                Scale::Calendar => 0,
                Scale::Told => 1,
            };
            placed.push((
                (scale, moment.at(), pi, si),
                json!({
                    "branch": part.branch_id, "label": part.label, "index": scene.info.index,
                    "id": scene.info.id, "when": scene.info.when, "place": scene.info.place,
                    "present": scene.info.present, "kind": scene.info.kind,
                    "scale": if scale == 0 { "calendar" } else { "storyWords" },
                }),
            ));
        }
    }
    placed.sort_by_key(|(key, _)| *key);
    let total = placed.len();
    (
        placed
            .into_iter()
            .take(MAX_ORDER)
            .map(|(_, value)| value)
            .collect(),
        total,
        without,
    )
}

/// The scene a read names: by its id, or by its part and place in it.
fn locate(
    study: &Study,
    scene: Option<&str>,
    branch: Option<&str>,
    index: Option<u32>,
) -> Result<Spot, String> {
    match (scene, branch, index) {
        (Some(id), None, None) => study
            .find_scene(id)
            .ok_or_else(|| format!("there is no scene with the id {id}")),
        (None, Some(branch), Some(index)) => {
            let pi = study
                .parts
                .iter()
                .position(|part| part.branch_id == branch)
                .ok_or_else(|| format!("there is no part called {branch} in this work"))?;
            let si = study.parts[pi]
                .scenes
                .iter()
                .position(|scene| scene.info.index == index)
                .ok_or_else(|| format!("{branch} has no scene {index}"))?;
            Ok((pi, si))
        }
        _ => Err("read_knowledge takes a scene id, or a branch and a scene index".to_owned()),
    }
}

/// How the roots' lines about one fact stand at a spot: who knows it by then, who learns it later and
/// who the author says never does. `None` when the scene has nothing to do with it.
fn fact_at(
    ctx: &Ctx<'_>,
    study: &Study,
    book: &Book,
    fact: &FactRule,
    spot: Spot,
) -> Option<Value> {
    let here = &study.parts[spot.0].scenes[spot.1];
    let name_of = |id: &str| book.name(id).unwrap_or(id).to_owned();
    let named = fact.names.iter().any(|name| says(&here.text, name));
    let involved = fact
        .knows
        .iter()
        .map(|known| &known.who)
        .chain(&fact.unaware)
        .any(|who| {
            let who = normalize_name(&name_of(who));
            here.info
                .present
                .iter()
                .any(|name| normalize_name(name) == who)
        });
    if !(named || involved) {
        return None;
    }
    let knows_now: Vec<String> = fact
        .knows
        .iter()
        .filter(|known| known.since.is_none_or(|since| spot >= since))
        .map(|known| name_of(&known.who))
        .collect();
    let learns_later: Vec<Value> = fact
        .knows
        .iter()
        .filter_map(|known| {
            known
                .since
                .filter(|since| spot < *since)
                .map(|since| (known, since))
        })
        .map(|(known, since)| json!({ "name": name_of(&known.who), "at": seen(ctx, study, since) }))
        .collect();
    Some(json!({
        "id": fact.fact, "name": name_of(&fact.fact), "namedInThisScene": named,
        "knowsByNow": knows_now, "learnsLater": learns_later,
        "notKnownBy": fact.unaware.iter().map(|who| name_of(who)).collect::<Vec<_>>(),
    }))
}

fn seen(ctx: &Ctx<'_>, study: &Study, spot: Spot) -> Value {
    reference(ctx, &study.at(spot)).unwrap_or(json!({ "unreadable": true }))
}

/// Who may say each restricted nickname at a spot.
fn nicknames_at(ctx: &Ctx<'_>, study: &Study, book: &Book, spot: Spot) -> Vec<Value> {
    let here = &study.parts[spot.0].scenes[spot.1];
    let name_of = |id: &str| book.name(id).unwrap_or(id).to_owned();
    book.aliases
        .iter()
        .map(|rule| {
            json!({
                "alias": rule.alias, "owner": name_of(&rule.owner),
                "usedInThisScene": says(&here.text, &rule.alias),
                "onlyUsedBy": rule.users.iter().map(|user| json!({
                    "name": name_of(&user.who),
                    "since": user.since.map(|since| seen(ctx, study, since)),
                    "allowedNow": user.since.is_none_or(|since| spot >= since),
                })).collect::<Vec<_>>(),
            })
        })
        .collect()
}

/// Who knows what, and which nicknames are whose, at one scene.
pub(crate) fn ledger_at(
    ctx: &Ctx<'_>,
    scene: Option<&str>,
    branch: Option<&str>,
    index: Option<u32>,
) -> Result<Value, String> {
    let study = study(&OpenedWork::with_kit(ctx.work.clone(), &ctx.server.kit));
    let spot = locate(&study, scene, branch, index)?;
    let part = &study.parts[spot.0];
    if !readable(ctx, &part.branch_id) {
        return Err("there is no such scene in this work".to_owned());
    }
    let book = book_of(ctx, &study);
    let here = &part.scenes[spot.1];
    let facts: Vec<Value> = book
        .facts
        .iter()
        .filter_map(|fact| fact_at(ctx, &study, &book, fact, spot))
        .collect();
    let mut mine = book.warnings(&study);
    mine.retain(|w| w.at.branch_id == part.branch_id && w.at.scene == here.info.index);
    let total = facts.len();
    Ok(json!({
        "scene": {
            "branch": part.branch_id, "label": part.label, "index": here.info.index,
            "id": here.info.id, "when": here.info.when, "place": here.info.place,
            "present": here.info.present, "kind": here.info.kind,
        },
        "facts": facts.into_iter().take(MAX_FACTS).collect::<Vec<_>>(),
        "factsTotal": total,
        "restrictedNicknames": nicknames_at(ctx, &study, &book, spot),
        "warnings": mine.iter().map(|w| warning(ctx, w)).collect::<Vec<_>>(),
        "note": "Computed from the roots' known-by and alias-used-by lines and the scenes' order in the telling; an entry that only suspects counts as not knowing. An indirect use (a character acting on what they could not know, without naming it) is yours to judge; propose a comment only with the exact quote.",
    }))
}
