//! Métricas as the author reads it: the grid of who appears in each written part, the questions the grid raises, the names
//! two roots share and how each written part sounds. Deterministic, and in the kit's own labels and numbers.

use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};
use ts_rs::TS;
use vivarium_core::{PartSound, level_stretches, longest_silence};

use super::super::Edge;
use super::MetricType;
use crate::roots::payload::RootCatalogue;
use crate::story::metrics_aside::Aside;
use crate::tree::Node;
use crate::tree::payload::BranchStatus;

/// The written parts it takes before Métricas asks anything.
const QUESTIONS_FROM: usize = 5;
/// How many written parts a root has to be gone for to be asked about.
const GONE_AFTER: usize = 4;
/// How many of the people who appear most are looked at for two who never share a scene.
const APART_AMONG: usize = 4;
/// How many repeated words one part lists, besides the ones the author watches.
const REPEATS: usize = 3;

/// One paragraph of a part, as its bar says it.
#[derive(Debug, Clone, Deserialize, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct PartParagraph {
    pub(crate) block: usize,
    /// The words of its sentences, on average.
    pub(crate) words: usize,
    /// How many of its sentences are longer than forty words.
    pub(crate) long: usize,
    pub(crate) spoken: bool,
    pub(crate) opening: String,
}

/// A word, or a watched phrase, of a part and the paragraphs it falls in.
#[derive(Debug, Clone, Deserialize, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct PartWord {
    pub(crate) word: String,
    pub(crate) count: usize,
    pub(crate) paragraphs: Vec<usize>,
    pub(crate) tracked: bool,
}

/// What the index keeps of how a part sounds.
#[derive(Debug, Clone, Default, Deserialize, Serialize)]
pub(crate) struct Sound {
    pub(crate) paragraphs: Vec<PartParagraph>,
    pub(crate) words: Vec<PartWord>,
    pub(crate) breaks: Vec<usize>,
}

impl From<PartSound> for Sound {
    fn from(sound: PartSound) -> Self {
        Self {
            paragraphs: sound
                .paragraphs
                .into_iter()
                .map(|found| PartParagraph {
                    block: found.block,
                    words: found.words,
                    long: found.long,
                    spoken: found.spoken,
                    opening: found.opening,
                })
                .collect(),
            words: sound
                .words
                .into_iter()
                .map(|used| PartWord {
                    word: used.word,
                    count: used.count,
                    paragraphs: used.paragraphs,
                    tracked: used.tracked,
                })
                .collect(),
            breaks: sound.breaks,
        }
    }
}

/// Métricas of one work.
#[derive(Clone, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct MetricsBoard {
    /// The parts that have text, in reading order.
    pub(crate) columns: Vec<BoardColumn>,
    /// What the columns sit in, in order, each over as many columns as it holds. Empty when they sit in nothing.
    pub(crate) groups: Vec<ColumnGroup>,
    /// The roots the text names, the people first, the most named first within each type.
    pub(crate) rows: Vec<BoardRow>,
    pub(crate) questions: Vec<Question>,
    /// How many questions the author set aside that would still be asked.
    pub(crate) set_aside: usize,
    /// The names two roots share whose mentions are counted for neither until the author says whose they are.
    pub(crate) shared_names: Vec<SharedName>,
    /// The parts that could not be read.
    pub(crate) unread: Vec<BoardPart>,
    /// The parts with no text yet, in reading order.
    pub(crate) unwritten: Vec<BoardPart>,
}

/// A part named everywhere Métricas names it. A file that cannot be read has no number of its own: its `place` is empty and
/// its `name` is what holds it.
#[derive(Clone, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct BoardPart {
    pub(crate) id: String,
    /// The head of its column: «V», «8 III».
    pub(crate) short: String,
    /// How a sentence names it: «8 (III)», «Víspera · Theo».
    pub(crate) place: String,
    /// Its full name, with whose it is: «7 (II) · Iris».
    pub(crate) name: String,
    /// The day it is planned for, when it has one.
    pub(crate) planned: Option<String>,
}

/// One written part.
#[derive(Clone, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct BoardColumn {
    pub(crate) part: BoardPart,
    pub(crate) status: Option<BranchStatus>,
    /// Whether what it says is settled: published, or approved where the work comes out together.
    pub(crate) firm: bool,
    pub(crate) minutes: usize,
    pub(crate) paragraphs: Vec<PartParagraph>,
    /// The stretches of paragraphs that sound the same, as positions from 0 in `paragraphs`.
    pub(crate) level: Vec<LevelStretch>,
    /// Whether the author said the even pace of this part is on purpose.
    pub(crate) level_kept: bool,
    /// The percentage of paragraphs in which someone speaks.
    pub(crate) spoken_share: usize,
    /// The most paragraphs in a row in which nobody speaks.
    pub(crate) silence: usize,
    /// The watched phrases that appear and the most repeated words, without the ones not to count.
    pub(crate) words: Vec<PartWord>,
}

#[derive(Clone, Copy, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct LevelStretch {
    pub(crate) first: usize,
    pub(crate) last: usize,
}

#[derive(Clone, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct ColumnGroup {
    pub(crate) label: String,
    pub(crate) columns: usize,
}

/// A root's appearances in the written parts.
#[derive(Clone, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct BoardRow {
    pub(crate) id: String,
    pub(crate) type_id: String,
    pub(crate) name: String,
    /// Its name and aliases, to mark them in a sentence.
    pub(crate) names: Vec<String>,
    pub(crate) icon: Option<String>,
    /// Whether it is someone: a type relationships are between.
    pub(crate) person: bool,
    /// How many times it is named in each column.
    pub(crate) counts: Vec<usize>,
}

/// What a question is about.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub enum QuestionKind {
    /// Someone has not appeared for several parts.
    Gone,
    /// Something appeared in one part and never came back.
    Once,
    /// Two people have not shared a scene yet.
    Apart,
}

#[derive(Clone, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct NamedRoot {
    pub(crate) id: String,
    pub(crate) name: String,
}

/// A question the grid raises, with the fact it is about: set aside, it comes back only when the fact is another one.
#[derive(Clone, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct Question {
    pub(crate) key: String,
    pub(crate) fact: String,
    pub(crate) kind: QuestionKind,
    pub(crate) roots: Vec<NamedRoot>,
    /// The column of the last part it appeared in; none for two who never met.
    pub(crate) column: Option<usize>,
    /// How many written parts came after it.
    pub(crate) missed: usize,
}

/// One mention of a shared name.
#[derive(Clone, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct SharedMention {
    pub(crate) part_id: String,
    pub(crate) place: String,
    /// Its block, to open it in the text.
    pub(crate) block: usize,
    /// Its paragraph, counted from 1 among those with text.
    pub(crate) paragraph: usize,
    pub(crate) sentence: String,
}

#[derive(Clone, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct SharedName {
    /// The name as a root declares it.
    pub(crate) name: String,
    /// The name as it is compared: what is said to be someone's.
    pub(crate) key: String,
    pub(crate) roots: Vec<NamedRoot>,
    /// Whether all of them are people.
    pub(crate) people: bool,
    pub(crate) mentions: Vec<SharedMention>,
}

/// A written part as the walk of the work read it.
pub(crate) struct PartRead {
    pub(crate) index: usize,
    pub(crate) status: Option<BranchStatus>,
    pub(crate) minutes: usize,
    pub(crate) edges: Vec<Edge>,
    pub(crate) sound: Sound,
}

/// What the walk of the work hands to the board.
pub(crate) struct Walked<'a> {
    pub(crate) nodes: &'a [Node],
    pub(crate) catalogue: &'a RootCatalogue,
    /// The types in the order the page lists them.
    pub(crate) types: &'a [MetricType],
    pub(crate) parts: Vec<PartRead>,
    pub(crate) unread: Vec<BoardPart>,
    /// Pairs of roots a relationship has put in one scene.
    pub(crate) met: BTreeSet<(String, String)>,
}

pub(crate) fn board(mut walked: Walked<'_>, aside: &Aside) -> MetricsBoard {
    walked
        .parts
        .retain(|part| !part.sound.paragraphs.is_empty());
    let mut shared = shared::Shared::new(walked.catalogue, walked.types);
    shared.settle(&mut walked.parts, walked.nodes, aside);
    let rows = rows(&walked);
    let met = met(&walked, &rows);
    let (questions, set_aside) = questions(&walked, &rows, &met, aside);
    let columns: Vec<_> = walked
        .parts
        .into_iter()
        .map(|part| column(walked.nodes, part, aside))
        .collect();
    let written: BTreeSet<_> = columns
        .iter()
        .map(|column| column.part.id.clone())
        .collect();
    let unwritten = walked
        .nodes
        .iter()
        .enumerate()
        .filter(|(_, node)| {
            node.level.publishable
                && !written.contains(&node.id)
                && !walked.unread.iter().any(|part| part.id == node.id)
        })
        .map(|(at, _)| named(walked.nodes, at))
        .collect();
    MetricsBoard {
        groups: groups(walked.nodes, &columns),
        columns,
        rows,
        questions,
        set_aside,
        shared_names: shared.found(),
        unread: walked.unread,
        unwritten,
    }
}

pub(super) fn named(nodes: &[Node], at: usize) -> BoardPart {
    let node = &nodes[at];
    let above = node.parent.map(|parent| &nodes[parent]);
    let bare = node.level.compact_label.as_deref() == Some("");
    let numbered = above.and_then(Node::number_text);
    let (short, place, name) = match (node.number_text(), numbered, &node.title) {
        (Some(own), Some(holder), None) if bare => {
            let place = format!("{holder} ({own})");
            let name = above
                .and_then(|above| above.title.as_ref())
                .map_or_else(|| place.clone(), |title| format!("{place} · {title}"));
            (format!("{holder} {own}"), place, name)
        }
        (Some(own), ..) => (own, node.label.clone(), node.label.clone()),
        (None, ..) => (initial(&node.label), node.label.clone(), node.label.clone()),
    };
    BoardPart {
        id: node.id.clone(),
        short,
        place,
        name,
        planned: node.planned.clone(),
    }
}

fn initial(label: &str) -> String {
    label
        .chars()
        .next()
        .map_or_else(String::new, |first| first.to_uppercase().collect())
}

fn column(nodes: &[Node], part: PartRead, aside: &Aside) -> BoardColumn {
    let part_of = named(nodes, part.index);
    let paragraphs = part.sound.paragraphs;
    let paces: Vec<_> = paragraphs.iter().map(|found| found.words).collect();
    let spoken: Vec<_> = paragraphs.iter().map(|found| found.spoken).collect();
    let speaking = spoken.iter().filter(|&&speaks| speaks).count();
    BoardColumn {
        level: level_stretches(&paces)
            .into_iter()
            .map(|(first, last)| LevelStretch { first, last })
            .collect(),
        level_kept: aside.level.contains(&part_of.id),
        spoken_share: (speaking * 100 + spoken.len() / 2)
            .checked_div(spoken.len())
            .unwrap_or(0),
        silence: longest_silence(&spoken),
        words: listed(part.sound.words, aside),
        part: part_of,
        status: part.status,
        firm: nodes[part.index].firm,
        minutes: part.minutes,
        paragraphs,
    }
}

/// The watched phrases, then the most repeated words, without the ones the author does not want counted.
fn listed(words: Vec<PartWord>, aside: &Aside) -> Vec<PartWord> {
    let (watched, repeated): (Vec<_>, Vec<_>) = words
        .into_iter()
        .filter(|used| !aside.words.contains(&used.word))
        .partition(|used| used.tracked);
    watched
        .into_iter()
        .chain(repeated.into_iter().take(REPEATS))
        .collect()
}

/// What the written parts sit in: the outermost branch above each.
fn groups(nodes: &[Node], columns: &[BoardColumn]) -> Vec<ColumnGroup> {
    let by_id: BTreeMap<_, _> = nodes
        .iter()
        .enumerate()
        .map(|(at, node)| (node.id.as_str(), at))
        .collect();
    let mut groups: Vec<(Option<usize>, ColumnGroup)> = Vec::new();
    for column in columns {
        let top = by_id.get(column.part.id.as_str()).and_then(|&at| {
            let mut above = nodes[at].parent?;
            while let Some(parent) = nodes[above].parent {
                above = parent;
            }
            Some(above)
        });
        match groups.last_mut() {
            Some((last, group)) if *last == top => group.columns += 1,
            _ => groups.push((
                top,
                ColumnGroup {
                    label: top.map_or_else(String::new, |at| nodes[at].label.clone()),
                    columns: 1,
                },
            )),
        }
    }
    if groups.iter().all(|(top, _)| top.is_none()) {
        return Vec::new();
    }
    groups.into_iter().map(|(_, group)| group).collect()
}

fn rows(walked: &Walked<'_>) -> Vec<BoardRow> {
    let listed: Vec<_> = walked.types.iter().filter(|kind| !kind.relation).collect();
    let mut rows: Vec<_> = walked
        .catalogue
        .roots
        .iter()
        .filter(|root| !root.malformed && !root.deprecated)
        .filter_map(|root| {
            let at = listed.iter().position(|kind| kind.id == root.type_id)?;
            let kind = walked
                .catalogue
                .types
                .iter()
                .find(|kind| kind.id == root.type_id)?;
            let counts: Vec<_> = walked
                .parts
                .iter()
                .map(|part| times(&part.edges, &root.id))
                .collect();
            let row = BoardRow {
                id: root.id.clone(),
                type_id: root.type_id.clone(),
                name: root.name.clone(),
                names: std::iter::once(root.name.clone())
                    .chain(root.aliases.iter().cloned())
                    .collect(),
                icon: Some(kind.icon.clone()),
                person: kind.relation_member,
                counts,
            };
            (total(&row) > 0).then_some((at, row))
        })
        .collect();
    rows.sort_by(|(a, one), (b, other)| {
        a.cmp(b)
            .then_with(|| total(other).cmp(&total(one)))
            .then_with(|| one.name.cmp(&other.name))
    });
    rows.into_iter().map(|(_, row)| row).collect()
}

fn times(edges: &[Edge], root: &str) -> usize {
    edges
        .iter()
        .filter(|edge| edge.root == root && edge.former_name.is_none())
        .count()
}

fn total(row: &BoardRow) -> usize {
    row.counts.iter().sum()
}

/// The pairs of people who have shared a scene: named in it, or a relationship of theirs happens there.
fn met(walked: &Walked<'_>, rows: &[BoardRow]) -> BTreeSet<(String, String)> {
    let people: BTreeSet<_> = rows
        .iter()
        .filter(|row| row.person)
        .map(|row| row.id.as_str())
        .collect();
    let mut met = walked.met.clone();
    for part in &walked.parts {
        let mut scenes: BTreeMap<usize, BTreeSet<&str>> = BTreeMap::new();
        for edge in part.edges.iter().filter(|edge| edge.former_name.is_none()) {
            if people.contains(edge.root.as_str()) {
                let scene = part.sound.breaks.partition_point(|&at| at < edge.paragraph);
                scenes.entry(scene).or_default().insert(&edge.root);
            }
        }
        for present in scenes.into_values() {
            let present: Vec<_> = present.into_iter().collect();
            for (at, first) in present.iter().enumerate() {
                for second in &present[at + 1..] {
                    met.insert(pair_of(first, second));
                }
            }
        }
    }
    met
}

pub(super) fn pair_of(first: &str, second: &str) -> (String, String) {
    if first <= second {
        (first.to_owned(), second.to_owned())
    } else {
        (second.to_owned(), first.to_owned())
    }
}

/// The questions to ask, and how many of the ones that hold the author set aside.
fn questions(
    walked: &Walked<'_>,
    rows: &[BoardRow],
    met: &BTreeSet<(String, String)>,
    aside: &Aside,
) -> (Vec<Question>, usize) {
    if walked.parts.len() < QUESTIONS_FROM {
        return (Vec::new(), 0);
    }
    let parts: Vec<_> = walked
        .parts
        .iter()
        .map(|part| walked.nodes[part.index].id.as_str())
        .collect();
    let tracked: BTreeSet<_> = walked
        .catalogue
        .types
        .iter()
        .filter(|kind| kind.tracks_return)
        .map(|kind| kind.id.as_str())
        .collect();
    let mut asked: Vec<_> = rows
        .iter()
        .filter_map(|row| gone(row, &parts, tracked.contains(row.type_id.as_str())))
        .collect();
    asked.sort_by_key(|question| {
        (
            question.kind == QuestionKind::Once,
            usize::MAX - question.missed,
        )
    });
    asked.extend(apart(rows, met));
    let before = asked.len();
    asked.retain(|question| !aside.answered(&question.key, &question.fact));
    let set_aside = before - asked.len();
    (asked, set_aside)
}

/// Someone gone for a while, or a thing that appeared once and never came back.
fn gone(row: &BoardRow, parts: &[&str], tracked: bool) -> Option<Question> {
    let seen: Vec<_> = (0..row.counts.len())
        .filter(|&at| row.counts[at] > 0)
        .collect();
    let last = *seen.last()?;
    let missed = row.counts.len() - 1 - last;
    let kind = if missed < GONE_AFTER {
        return None;
    } else if row.person {
        QuestionKind::Gone
    } else if tracked && seen.len() == 1 {
        QuestionKind::Once
    } else {
        return None;
    };
    Some(Question {
        key: format!(
            "{}:{}",
            if kind == QuestionKind::Gone {
                "gone"
            } else {
                "once"
            },
            row.id
        ),
        fact: (*parts.get(last)?).to_owned(),
        kind,
        roots: vec![NamedRoot {
            id: row.id.clone(),
            name: row.name.clone(),
        }],
        column: Some(last),
        missed,
    })
}

/// Two of the people who appear most that have not shared a scene yet.
fn apart(rows: &[BoardRow], met: &BTreeSet<(String, String)>) -> Vec<Question> {
    let mut people: Vec<_> = rows.iter().filter(|row| row.person).collect();
    people.sort_by_key(|row| usize::MAX - total(row));
    people.truncate(APART_AMONG);
    let mut asked = Vec::new();
    for (at, first) in people.iter().enumerate() {
        for second in &people[at + 1..] {
            let key = pair_of(&first.id, &second.id);
            if met.contains(&key) {
                continue;
            }
            asked.push(Question {
                key: format!("apart:{}+{}", key.0, key.1),
                fact: "never".to_owned(),
                kind: QuestionKind::Apart,
                roots: [first, second]
                    .map(|row| NamedRoot {
                        id: row.id.clone(),
                        name: row.name.clone(),
                    })
                    .into(),
                column: None,
                missed: 0,
            });
        }
    }
    asked
}

mod shared;
mod unread;
pub(crate) use unread::unreadable;

#[cfg(test)]
mod tests;
