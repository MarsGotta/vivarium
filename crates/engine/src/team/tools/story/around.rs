//! What the work's roots and working notes say around one part: who and what it names, how those people
//! stand to each other, what any root tells of this very part, and the author's notes on it. The facts
//! of a work live once, in the root or the note they belong to; this is how they reach a task.

use std::collections::{BTreeMap, BTreeSet};
use std::ops::Range;

use serde_json::{Value, json};
use vivarium_core::{
    Document, link_spans, markdown_links, markdown_prose, says_more_than_its_links, split,
    with_inline_links,
};

use crate::kit;
use crate::notebook::{self, NOTE, NotebookEntry};
use crate::roots::{self, RootGraph};
use crate::team::tools::story::documents::notes_path;
use crate::team::tools::story::facts::BranchFact;
use crate::team::tools::story::naming::Naming;
use crate::team::tools::story::{self, Ctx, clip};

const MAX_NAMED: usize = 12;
const MAX_TIES: usize = 10;
const MAX_TOLD: usize = 28;
const TOLD_CHARS: usize = 420;
const NOTES_CHARS: usize = 3_500;
const MAX_LINKED: usize = 8;
const LINKED_CHARS: usize = 300;
/// A sentence with more links than this to the branches is a list of places, and tells nothing of one.
const LINKS_OF_A_LIST: usize = 3;

/// The roots the branch at `at` names, the relationships between them and what the roots tell of the
/// branch or of the one it sits in.
pub(crate) fn roots_of(ctx: &Ctx<'_>, facts: &[BranchFact], at: usize) -> Value {
    let body = story::pack::body_of(ctx, &facts[at].node.id).unwrap_or_default();
    let (members, label) = kit::preparation(&ctx.server.kit)
        .map(|config| (config.relationship_members, config.relationship_label))
        .unwrap_or_default();
    let label = Some(label.as_str()).filter(|key| !key.is_empty());
    let Some(graph) = story::read_graph(
        ctx.work,
        &ctx.server.kit,
        (&ctx.host.root_types, label),
        &markdown_prose(&body),
        Some(facts[at].node.id.clone()),
    ) else {
        return json!({ "named": [] });
    };
    let named: Vec<Value> = graph
        .mentioned()
        .iter()
        .filter_map(|id| graph.root(id))
        .map(|root| json!({ "id": root.id, "name": root.name, "is": root.summary }))
        .collect();
    let between = ties(&graph, &members);
    let told = told_of(ctx, facts, at);
    json!({
        "named": named.iter().take(MAX_NAMED).collect::<Vec<_>>(),
        "namedTotal": named.len(),
        "between": between.iter().take(MAX_TIES).collect::<Vec<_>>(),
        "betweenTotal": between.len(),
        "tellOfThisPart": shared_out(&told, MAX_TOLD),
        "tellOfThisPartTotal": told.len(),
        "note": "One line each. read_root gives a root whole: read those you write about before you write.",
    })
}

/// The most characters the properties of those named take in a message.
const HELD_CHARS: usize = 9_000;

/// Puts in the roots piece what each root it names holds at the branch, as far as `room` goes, and
/// says how many did not fit: what is there already is never put out for it.
pub(crate) fn add_held(ctx: &Ctx<'_>, branch: &str, piece: &mut Value, room: usize) {
    let ids: Vec<String> = piece["named"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|root| root["id"].as_str().map(str::to_owned))
        .collect();
    let pages = roots::Pages::read(ctx.work, &ctx.server.kit, Some(branch.to_owned()));
    let room = room.min(HELD_CHARS);
    let mut told = String::new();
    let mut left = 0;
    for id in ids {
        let Some(block) = held_block(ctx, &pages, &id) else {
            continue;
        };
        if told.len() + block.len() <= room {
            told.push_str(&block);
        } else {
            left += 1;
        }
    }
    if !told.is_empty() {
        piece["whatTheyHold"] = json!(told);
    }
    if left > 0 {
        piece["whatTheyHoldLeftOut"] = json!(format!(
            "{left} more with properties that did not fit: read_root gives each"
        ));
    }
}

/// The lines of one root under its id; nothing when it holds nothing here.
fn held_block(ctx: &Ctx<'_>, pages: &roots::Pages<'_>, id: &str) -> Option<String> {
    let source = roots::root_sources(ctx.work)
        .into_iter()
        .find(|root| root.id == id)?
        .source;
    let told = roots::for_the_model(&roots::for_the_team(ctx.work, id, &source));
    let lines = pages.held(id, &told);
    (!lines.is_empty()).then(|| format!("{id}\n{}\n", lines.join("\n")))
}

/// The relationships whose people the part names, two of them at least.
fn ties(graph: &RootGraph, members: &str) -> Vec<Value> {
    if members.is_empty() {
        return Vec::new();
    }
    let joins = |id: &str| {
        graph
            .links
            .iter()
            .filter(|link| link.from == id && link.is(members))
            .filter(|link| graph.mentioned().contains(&link.to))
            .count()
    };
    graph
        .roots
        .iter()
        .filter(|root| !root.deprecated && joins(&root.id) > 1)
        .map(|root| json!({ "id": root.id, "name": root.name, "says": root.says, "is": root.summary }))
        .collect()
}

/// What a root says of a branch.
struct Told {
    /// It speaks of the branch the open one sits in, and not of the open one.
    of_the_one_around: bool,
    root: String,
    line: Value,
}

/// The `room` lines that go when there are more: the kinds of root take turns, and in each kind so do its roots, so
/// that the one kind with most to say does not leave the others out. They stay in the order they came in.
fn shared_out(told: &[Told], room: usize) -> Vec<&Value> {
    let mut said: BTreeMap<&str, usize> = BTreeMap::new();
    let mut by_root: Vec<(bool, usize, usize)> = Vec::new();
    for (at, line) in told.iter().enumerate() {
        let before = said.entry(&line.root).or_default();
        by_root.push((line.of_the_one_around, *before, at));
        *before += 1;
    }
    by_root.sort_unstable();
    let mut taken: BTreeMap<(bool, &str), usize> = BTreeMap::new();
    let mut by_kind: Vec<(bool, usize, usize)> = Vec::new();
    for (around, _, at) in by_root {
        let turn = taken.entry((around, kind_of(&told[at].root))).or_default();
        by_kind.push((around, *turn, at));
        *turn += 1;
    }
    by_kind.sort_unstable();
    let mut chosen: Vec<usize> = by_kind.into_iter().map(|(.., at)| at).take(room).collect();
    chosen.sort_unstable();
    chosen.into_iter().map(|at| &told[at].line).collect()
}

/// The folder of a root's kind, whatever folders the author groups its roots in; none for a loose root.
fn kind_of(root: &str) -> &str {
    let inside = root.split_once('/').map_or(root, |(_, inside)| inside);
    inside.split_once('/').map_or("", |(kind, _)| kind)
}

/// What each root says of the branch, or of the one it sits in: the sentences beside its link to it.
fn told_of(ctx: &Ctx<'_>, facts: &[BranchFact], at: usize) -> Vec<Told> {
    let own = facts[at].node.id.as_str();
    let around = facts[at]
        .node
        .parent
        .and_then(|parent| facts.get(parent))
        .filter(|parent| !parent.plan_only())
        .map(|parent| parent.node.id.as_str());
    let mut found: Vec<Told> = Vec::new();
    for root in roots::root_sources(ctx.work) {
        if ctx.never.contains(&root.id) {
            continue;
        }
        let source = roots::for_the_model(&root.source);
        let document = Document::parse(with_inline_links(split(&source).body));
        for block in document.blocks() {
            let paragraph = document.text_of(block);
            for wanted in std::iter::once(own).chain(around) {
                if let Some(text) = beside_the_link(&root.id, paragraph, wanted) {
                    found.push(Told {
                        of_the_one_around: wanted != own,
                        line: json!({ "root": root.id, "name": root.name, "text": text }),
                        root: root.id.clone(),
                    });
                    break;
                }
            }
        }
    }
    found.sort_by_key(|told| told.of_the_one_around);
    found
}

/// The sentence of `paragraph` that links to `wanted` and those after it, up to the next that goes on to
/// another branch. Links with no words around them tell nothing.
fn beside_the_link(root: &str, paragraph: &str, wanted: &str) -> Option<String> {
    let mut text: Vec<String> = Vec::new();
    let mut tells = false;
    for sentence in sentences(paragraph) {
        let branches = branches_in(root, sentence);
        if branches.len() > LINKS_OF_A_LIST {
            continue;
        }
        if branches.contains(wanted) || (!text.is_empty() && branches.is_empty()) {
            tells |= says_more_than_its_links(sentence);
            text.push(markdown_prose(sentence).trim().to_owned());
        } else if !text.is_empty() {
            break;
        }
    }
    tells.then(|| clip(&text.join(" "), TOLD_CHARS).0)
}

/// The sentences of a paragraph as it is written, with its links: one ends where a mark that closes it is
/// followed by a space, once any quotation is over and never inside a link, and keeps the reference in
/// brackets that follows it.
fn sentences(paragraph: &str) -> Vec<&str> {
    let links = link_spans(paragraph);
    let linked = |at: usize| links.iter().any(|link| link.contains(&at));
    let mut found: Vec<Range<usize>> = Vec::new();
    let mut start = 0;
    let mut closed = false;
    // The mark that ends the quotation under way.
    let mut quoted: Option<char> = None;
    for (at, character) in paragraph.char_indices() {
        if closed && quoted.is_none() && character.is_whitespace() && !linked(at) {
            keep(&mut found, paragraph, start..at);
            start = at;
        }
        quoted = match quoted {
            Some(end) => Some(end).filter(|end| *end != character),
            None => end_of_quotation(character)
                .filter(|end| paragraph[at + character.len_utf8()..].contains(*end)),
        };
        closed = match character {
            '.' | '!' | '?' | '…' => true,
            '»' | '”' | '"' | ')' | '*' => closed,
            _ => false,
        };
    }
    keep(&mut found, paragraph, start..paragraph.len());
    found
        .into_iter()
        .map(|sentence| &paragraph[sentence])
        .collect()
}

/// The mark that ends the quotation this one begins, if it begins any.
fn end_of_quotation(mark: char) -> Option<char> {
    match mark {
        '«' => Some('»'),
        '“' => Some('”'),
        '"' => Some('"'),
        _ => None,
    }
}

/// Adds a sentence, or joins it to the one before when all it holds is a reference in brackets.
fn keep(found: &mut Vec<Range<usize>>, paragraph: &str, sentence: Range<usize>) {
    let words = &paragraph[sentence.clone()];
    let reference = words.trim_start().starts_with('(') && !says_more_than_its_links(words);
    match found.last_mut() {
        Some(before) if reference => before.end = sentence.end,
        _ => found.push(sentence),
    }
}

/// The branches a sentence of a root links to.
fn branches_in(root: &str, sentence: &str) -> BTreeSet<String> {
    markdown_links(sentence)
        .filter_map(roots::link_path)
        .filter_map(|path| roots::reference_path(root, &path))
        .filter_map(|path| path.to_str().map(str::to_owned))
        .filter(|path| path.starts_with("branches/"))
        .collect()
}

/// The author's working notes on the branch at `at`: the sections about it of those kept beside the
/// plan, and the notebook's notes linked to it or to a branch around it, in what room those leave.
pub(crate) fn notes_on(ctx: &Ctx<'_>, facts: &[BranchFact], at: usize) -> Value {
    let mut found = beside_the_plan(ctx, facts, at);
    let taken = found["text"]
        .as_str()
        .map_or(0, |text| text.chars().count());
    let room = NOTES_CHARS.saturating_sub(taken);
    if let Some(object) = found.as_object_mut() {
        object.insert(
            "inTheNotebook".to_owned(),
            linked_notes(ctx, facts, at, room).into(),
        );
    }
    found
}

/// The notebook's entries linked to the branch or to one around it, those of the branch first and,
/// of each branch, the author's notes before the rest. The decisions and who knows what have a piece
/// of their own.
fn linked_notes(ctx: &Ctx<'_>, facts: &[BranchFact], at: usize, mut room: usize) -> Vec<Value> {
    let Some(config) = kit::decisions(&ctx.server.kit) else {
        return Vec::new();
    };
    let mut places = vec![facts[at].node.id.as_str()];
    let mut around = facts[at].node.parent;
    while let Some(fact) = around.and_then(|parent| facts.get(parent)) {
        places.push(fact.node.id.as_str());
        around = fact.node.parent;
    }
    let mut found: Vec<((usize, bool), NotebookEntry)> =
        notebook::read_team_entries(ctx.work, &config)
            .into_iter()
            .filter(|entry| !["decision", "knowledge"].contains(&entry.kind.as_str()))
            .filter_map(|entry| {
                let place = places
                    .iter()
                    .position(|place| entry.about.as_deref() == Some(*place))?;
                Some(((place, entry.kind != NOTE), entry))
            })
            .collect();
    found.sort_by_key(|(order, _)| *order);
    found
        .iter()
        .take(MAX_LINKED)
        .map(|(_, entry)| linked_note(entry, &mut room))
        .collect()
}

/// A note is where the author thinks the branch through, so it goes whole while there is room for it.
/// The other kinds, and the notes there is no room left for, say how they begin.
fn linked_note(entry: &NotebookEntry, room: &mut usize) -> Value {
    let text = entry.text.trim();
    if entry.kind == NOTE && *room >= LINKED_CHARS {
        let (text, truncated) = clip(text, *room);
        *room = room.saturating_sub(text.chars().count());
        return json!({ "id": entry.id, "title": entry.title, "text": text, "truncated": truncated });
    }
    let begins = story::shortened(markdown_prose(text).trim(), LINKED_CHARS);
    json!({ "id": entry.id, "title": entry.title, "begins": begins })
}

/// The working notes kept beside the plan: all of them when the branch at `at` is the plan, else the
/// sections about it.
fn beside_the_plan(ctx: &Ctx<'_>, facts: &[BranchFact], at: usize) -> Value {
    let own = facts[at].plan_only();
    let plan = own.then_some(&facts[at].node.id);
    let Some(path) = plan
        .or(facts[at].plan.as_ref())
        .and_then(|plan| notes_path(plan))
    else {
        return json!({ "exists": false });
    };
    let Some(text) = story::pack::body_of(ctx, &path) else {
        return json!({ "exists": false });
    };
    let kept = if own {
        text
    } else {
        sections_on(&Naming::of(facts, at), &text)
    };
    let (text, truncated) = clip(kept.trim(), NOTES_CHARS);
    json!({
        "exists": true, "path": path, "matched": !kept.is_empty(),
        "text": text, "truncated": truncated,
    })
}

/// The sections of `text` whose heading names the branch, each with the ones inside it.
fn sections_on(naming: &Naming, text: &str) -> String {
    let mut kept = Vec::new();
    let mut on_it: Option<usize> = None;
    for line in text.lines() {
        let title = line.trim_start_matches('#');
        let depth = line.len() - title.len();
        if depth > 0 && on_it.is_none_or(|section| depth <= section) {
            on_it = naming.is_in(title).then_some(depth);
        }
        if on_it.is_some() {
            kept.push(line);
        }
    }
    kept.join("\n")
}

#[cfg(test)]
mod tests {
    use super::*;

    const ROOT: &str = "roots/arcs/la-espera.md";
    const PART: &str = "branches/ep1/ch-2/part-1.md";

    #[test]
    fn what_a_root_says_of_a_part_ends_where_it_goes_on_to_the_next() {
        let paragraph = "Nora espera. En la [parte 1](../../branches/ep1/ch-2/part-1.md) enciende el faro. No le dice nada a Iris. En la [2](../../branches/ep1/ch-2/part-2.md) lo apaga.";
        assert_eq!(
            beside_the_link(ROOT, paragraph, PART).as_deref(),
            Some("En la parte 1 enciende el faro. No le dice nada a Iris.")
        );
        assert_eq!(beside_the_link(ROOT, paragraph, "branches/ep9.md"), None);
    }

    #[test]
    fn a_quotation_is_never_cut_whatever_its_marks() {
        for (open, close) in [('"', '"'), ('“', '”'), ('«', '»')] {
            let paragraph = format!(
                "Llueve. Nora: {open}No espero más. Me voy{close} ([1](../../branches/ep1/ch-2/part-1.md)). Calla."
            );
            assert_eq!(
                beside_the_link(ROOT, &paragraph, PART),
                Some(format!(
                    "Nora: {open}No espero más. Me voy{close} (1). Calla."
                ))
            );
        }
        // A mark that nothing closes quotes nothing.
        let paragraph = "Mide 5\". Llueve. En la [1](../../branches/ep1/ch-2/part-1.md) no.";
        assert_eq!(
            beside_the_link(ROOT, paragraph, PART).as_deref(),
            Some("En la 1 no.")
        );
    }

    #[test]
    fn a_full_stop_in_the_words_of_a_link_ends_no_sentence() {
        let paragraph = "Nora espera. En [Cap. 2, parte 1](../../branches/ep1/ch-2/part-1.md) la toca Iris. Llueve.";
        assert_eq!(
            beside_the_link(ROOT, paragraph, PART).as_deref(),
            Some("En Cap. 2, parte 1 la toca Iris. Llueve.")
        );
    }

    #[test]
    fn the_kinds_take_turns_wherever_their_roots_are_kept() {
        let told = |root: String| Told {
            of_the_one_around: false,
            line: json!(root),
            root,
        };
        let mut all: Vec<Told> = (0..9)
            .map(|at| told(format!("roots/characters/grupo-{at}/nora.md")))
            .collect();
        all.push(told("roots/threads/la-espera.md".to_owned()));
        all.push(told("roots/suelta.md".to_owned()));
        assert_eq!(
            shared_out(&all, 3),
            [
                &json!("roots/characters/grupo-0/nora.md"),
                &json!("roots/threads/la-espera.md"),
                &json!("roots/suelta.md")
            ]
        );
    }

    #[test]
    fn a_quotation_is_never_cut_and_a_reference_goes_with_what_it_follows() {
        let paragraph = "Iris: «No espero más. Me voy» ([1](../../branches/ep1/ch-2/part-1.md)). Nora la mira. Enciende el faro. ([2](../../branches/ep1/ch-2/part-2.md)). Llueve.";
        assert_eq!(
            beside_the_link(ROOT, paragraph, PART).as_deref(),
            Some("Iris: «No espero más. Me voy» (1). Nora la mira.")
        );
        assert_eq!(
            beside_the_link(ROOT, paragraph, "branches/ep1/ch-2/part-2.md").as_deref(),
            Some("Enciende el faro. (2). Llueve.")
        );
    }

    #[test]
    fn a_link_alone_tells_nothing_unless_words_follow_it() {
        let alone = "- [Capítulo 2 (I) · Nora](../../branches/ep1/ch-2/part-1.md).";
        assert_eq!(beside_the_link(ROOT, alone, PART), None);
        let told = "**[2 (I)](../../branches/ep1/ch-2/part-1.md).** Nora espera.";
        assert_eq!(
            beside_the_link(ROOT, told, PART).as_deref(),
            Some("2 (I). Nora espera.")
        );
    }

    #[test]
    fn a_list_of_the_places_of_a_root_says_nothing_of_one() {
        let paragraph = "**Dónde.** [1](../../branches/a.md), [2](../../branches/b.md), [3](../../branches/c.md), [4](../../branches/ep1/ch-2/part-1.md).";
        assert_eq!(beside_the_link(ROOT, paragraph, PART), None);
    }
}
