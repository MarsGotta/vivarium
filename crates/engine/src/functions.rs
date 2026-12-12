//! What each character moves, part by part: the strip of a character, the arcs the story announces
//! and the warnings that come from them. Everything is read from the author's files (the parts' front
//! matter, the scenes, the roots, the outline); nothing is cached and nothing is written here. What
//! the author accepts at the close is written by the close, through the store.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use serde::Serialize;
use ts_rs::TS;
use vivarium_core::{
    Kit, MentionNames, Move, PartFacts, RootHeader, normalize_name, quiet_runs, read_moves,
    same_name, split, stalled_arcs,
};

use crate::kit::{FunctionsConfig, StoryConfig, functions as kit_functions, story};
use crate::roots::{RootNames, root_sources};
use crate::scenes::{PartRecord, read_parts};
use crate::store::Directory;
use crate::tree;

/// What a character does in one part.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub enum CellState {
    /// The character does not appear.
    Absent,
    /// It appears and the author has not looked at what it moves in this part.
    Unseen,
    /// It appears and moves nothing.
    Quiet,
    /// It moves something.
    Moved,
}

/// What a character moves, as the author wrote it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct MoveView {
    /// The arc's root id, when the move names an arc the work has.
    pub arc_id: Option<String>,
    /// The arc, by the name the author wrote.
    pub arc: Option<String>,
    /// What it moves.
    pub text: String,
}

/// One cell of a character's strip: the character in one part.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct FunctionCell {
    pub state: CellState,
    pub moves: Vec<MoveView>,
}

/// A character and what it moves in every part.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct CharacterFunction {
    pub id: String,
    pub name: String,
    /// One cell for each part, in the order the parts are told.
    pub cells: Vec<FunctionCell>,
}

/// An arc, where it was announced and the parts that advanced it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct ArcFunction {
    pub id: String,
    pub name: String,
    /// The outline, a plan or the arc itself says it was announced.
    pub announced: bool,
    /// The author closed it or gave it up, so nothing is owed.
    pub finished: bool,
    /// The parts that advanced it, as positions in the parts.
    pub advanced_in: Vec<usize>,
}

/// A part, in the order the work is told.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct FunctionPart {
    pub id: String,
    pub label: String,
    pub draft: bool,
    /// The author has looked at what the characters move in it.
    pub recorded: bool,
}

/// What is worth saying, in the words of the check: where, with a quote, and what to do.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(
    tag = "kind",
    rename_all = "camelCase",
    rename_all_fields = "camelCase"
)]
pub enum FunctionWarning {
    /// A character appears in several parts in a row and moves nothing in them.
    QuietCharacter {
        root_id: String,
        name: String,
        /// The first and the last part of the run, by label.
        first: String,
        last: String,
        /// The last part of the run, as a branch.
        branch_id: String,
        parts: u32,
        /// A sentence where the character appears in the first part of the run.
        quote: Option<String>,
    },
    /// An arc the story announced and no part has advanced for several parts.
    StalledArc {
        root_id: String,
        name: String,
        /// The part where it last advanced, by label; none when it never has.
        since: Option<String>,
        parts: u32,
        /// Where it was announced, in the author's words or the outline's sentence.
        quote: Option<String>,
        /// Where: «Escaleta», the arc itself, or a plan.
        place: String,
    },
}

/// A move whose character the work does not know, kept as the author wrote it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct UnknownMove {
    pub part: String,
    pub line: String,
}

/// The function of the characters over the whole work.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct StoryFunctions {
    /// Whether the work's kit follows character function at all.
    pub supported: bool,
    /// How many parts in a row a character may appear in and move nothing.
    pub quiet_after: u32,
    /// How many parts an announced arc may go without advancing.
    pub stalled_after: u32,
    pub parts: Vec<FunctionPart>,
    pub characters: Vec<CharacterFunction>,
    pub arcs: Vec<ArcFunction>,
    pub warnings: Vec<FunctionWarning>,
    pub unknown: Vec<UnknownMove>,
}

impl StoryFunctions {
    fn unsupported() -> Self {
        Self {
            supported: false,
            quiet_after: 0,
            stalled_after: 0,
            parts: Vec::new(),
            characters: Vec::new(),
            arcs: Vec::new(),
            warnings: Vec::new(),
            unknown: Vec::new(),
        }
    }
}

pub(crate) fn declarations(config: &ts_rs::Config) -> [String; 9] {
    [
        CellState::decl(config),
        MoveView::decl(config),
        FunctionCell::decl(config),
        CharacterFunction::decl(config),
        ArcFunction::decl(config),
        FunctionPart::decl(config),
        FunctionWarning::decl(config),
        UnknownMove::decl(config),
        StoryFunctions::decl(config),
    ]
}

/// A root of the work the check follows.
struct Followed {
    id: String,
    name: String,
    aliases: Vec<String>,
    /// For an arc: what it says about where it was announced.
    announced: Option<String>,
    finished: bool,
}

impl Followed {
    fn answers_to(&self, name: &str) -> bool {
        std::iter::once(&self.name)
            .chain(&self.aliases)
            .any(|own| same_name(own, name))
    }
}

/// Whether a state the author wrote says the root is closed, paid or given up.
pub(crate) fn finished(state: Option<&str>, config: &StoryConfig) -> bool {
    state.map(normalize_name).is_some_and(|state| {
        config
            .states
            .closed
            .iter()
            .chain(&config.states.abandoned)
            .any(|word| normalize_name(word) == state)
    })
}

fn followed(
    work: &Directory,
    config: &FunctionsConfig,
    story: &StoryConfig,
) -> (Vec<Followed>, Vec<Followed>) {
    let mut characters = Vec::new();
    let mut arcs = Vec::new();
    for source in root_sources(work) {
        let Some(header) = RootHeader::read(split(&source.source).front) else {
            continue;
        };
        let summary = source.summary(&header);
        if summary.deprecated || summary.malformed {
            continue;
        }
        let text = |key: &str| {
            header
                .text(key)
                .map(str::trim)
                .filter(|text| !text.is_empty())
                .map(str::to_owned)
        };
        let root = Followed {
            id: summary.id.clone(),
            name: summary.name.clone(),
            aliases: summary.aliases.clone(),
            announced: text(&config.announced),
            finished: finished(text(&story.thread_state).as_deref(), story),
        };
        if config.character_types.contains(&summary.type_id) {
            characters.push(root);
        } else if summary.type_id == config.arc_type {
            arcs.push(root);
        }
    }
    (characters, arcs)
}

/// The words of the outline and of the plans, where an arc may be announced.
fn announcements(work: &Directory, kit: &Kit) -> Vec<(String, String)> {
    let mut documents = Vec::new();
    let body = |path: &str| -> Option<String> {
        let source = String::from_utf8(work.read(Path::new(path)).ok()?).ok()?;
        Some(split(&source).body.to_owned())
    };
    if let Some(text) = body("outline.md") {
        documents.push(("outline.md".to_owned(), text));
    }
    if let Some(plan) = crate::kit::preparation(kit).map(|prep| prep.plan_level) {
        for node in tree::scan_open(work, kit) {
            if node.level.id == plan
                && let Some(text) = body(&node.id)
            {
                documents.push((node.label, text));
            }
        }
    }
    documents
}

/// What the work says about its characters' function, from its files.
#[must_use]
pub(crate) fn read(work: &Directory, kit: &Kit) -> StoryFunctions {
    let config = kit_functions(kit);
    let Some(story) = story(kit) else {
        return StoryFunctions::unsupported();
    };
    if config.character_types.is_empty() {
        return StoryFunctions::unsupported();
    }
    let (characters, arcs) = followed(work, &config, &story);
    let records = read_parts(work, kit);
    let names = RootNames::from_roots(characters.iter().map(summary_of).collect());
    let told = tell(work, &records, &characters, &arcs, &names);
    let documents = announcements(work, kit);
    let arcs = arc_rows(&arcs, &told.facts, &documents);
    let found = Found {
        config: &config,
        characters: &characters,
        arcs: &arcs,
        told: &told,
        records: &records,
        names: &names,
    };
    let warnings = found.warnings();
    StoryFunctions {
        supported: true,
        quiet_after: u32::try_from(config.quiet_parts).unwrap_or(u32::MAX),
        stalled_after: u32::try_from(config.stalled_parts).unwrap_or(u32::MAX),
        characters: strips(&characters, &told.facts, &told.moved),
        arcs: arcs.into_iter().map(|(row, _)| row).collect(),
        parts: told.parts,
        warnings,
        unknown: told.unknown,
    }
}

fn summary_of(root: &Followed) -> crate::RootSummary {
    crate::RootSummary {
        id: root.id.clone(),
        revision: String::new(),
        type_id: String::new(),
        name: root.name.clone(),
        aliases: root.aliases.clone(),
        former_names: Vec::new(),
        group_id: None,
        order: None,
        malformed: false,
        deprecated: false,
    }
}

type Views = BTreeMap<String, Vec<MoveView>>;

/// The parts in the order they are told, with what the checks need to know about each.
struct Told {
    parts: Vec<FunctionPart>,
    facts: Vec<PartFacts>,
    /// What each part says its characters move, by character root id.
    moved: Vec<Views>,
    unknown: Vec<UnknownMove>,
}

fn tell(
    work: &Directory,
    records: &[PartRecord],
    characters: &[Followed],
    arcs: &[Followed],
    names: &RootNames,
) -> Told {
    let mut told = Told {
        parts: Vec::new(),
        facts: Vec::new(),
        moved: Vec::new(),
        unknown: Vec::new(),
    };
    for record in records {
        let source = work
            .read(Path::new(&record.branch_id))
            .ok()
            .and_then(|bytes| String::from_utf8(bytes).ok());
        let moves = source.as_deref().and_then(read_moves);
        let (present, views, loose) =
            part_reading(record, moves.as_deref(), characters, arcs, names);
        told.unknown
            .extend(loose.into_iter().map(|line| UnknownMove {
                part: record.label.clone(),
                line,
            }));
        told.parts.push(FunctionPart {
            id: record.branch_id.clone(),
            label: record.label.clone(),
            draft: record.draft,
            recorded: moves.is_some(),
        });
        told.facts.push(PartFacts {
            present,
            moves: moves.map(|_| arcs_moved(&views)),
        });
        told.moved.push(views);
    }
    told
}

/// The arcs each character moves, by character root id.
fn arcs_moved(views: &Views) -> BTreeMap<String, BTreeSet<String>> {
    views
        .iter()
        .map(|(who, list)| {
            (
                who.clone(),
                list.iter().filter_map(|view| view.arc_id.clone()).collect(),
            )
        })
        .collect()
}

/// Who appears in a part, what the author wrote it moves, and the lines naming nobody the work knows.
fn part_reading(
    record: &PartRecord,
    moves: Option<&[Move]>,
    characters: &[Followed],
    arcs: &[Followed],
    names: &RootNames,
) -> (BTreeSet<String>, Views, Vec<String>) {
    let mut present = BTreeSet::new();
    for scene in &record.scenes {
        for appearance in names.appearances(&scene.text) {
            present.insert(appearance.root.to_owned());
        }
        for name in &scene.info.present {
            if let Some(root) = characters.iter().find(|root| root.answers_to(name)) {
                present.insert(root.id.clone());
            }
        }
    }
    let mut views = Views::new();
    let mut loose = Vec::new();
    for entry in moves.unwrap_or_default() {
        let Some(who) = characters.iter().find(|root| root.answers_to(&entry.who)) else {
            loose.push(entry.line());
            continue;
        };
        present.insert(who.id.clone());
        let arc = entry
            .arc
            .as_deref()
            .and_then(|name| arcs.iter().find(|root| root.answers_to(name)));
        views.entry(who.id.clone()).or_default().push(MoveView {
            arc_id: arc.map(|root| root.id.clone()),
            arc: entry.arc.clone(),
            text: entry.text.clone(),
        });
    }
    (present, views, loose)
}

fn strips(characters: &[Followed], facts: &[PartFacts], moved: &[Views]) -> Vec<CharacterFunction> {
    characters
        .iter()
        .filter(|root| facts.iter().any(|part| part.present.contains(&root.id)))
        .map(|root| CharacterFunction {
            id: root.id.clone(),
            name: root.name.clone(),
            cells: facts
                .iter()
                .zip(moved)
                .map(|(part, views)| cell(&root.id, part, views))
                .collect(),
        })
        .collect()
}

fn cell(root: &str, part: &PartFacts, views: &Views) -> FunctionCell {
    let moves = views.get(root).cloned().unwrap_or_default();
    let state = if !part.present.contains(root) {
        CellState::Absent
    } else if part.moves.is_none() {
        CellState::Unseen
    } else if moves.is_empty() {
        CellState::Quiet
    } else {
        CellState::Moved
    };
    FunctionCell { state, moves }
}

/// An arc row, with where the outline or a plan announced it (the document, and the sentence).
type ArcRow = (ArcFunction, Option<(String, String)>);

/// The arcs with whether they were announced, and where.
fn arc_rows(arcs: &[Followed], facts: &[PartFacts], documents: &[(String, String)]) -> Vec<ArcRow> {
    arcs.iter()
        .map(|root| {
            let found = announced_in(root, documents);
            let advanced_in = facts
                .iter()
                .enumerate()
                .filter(|(_, part)| {
                    part.moves
                        .as_ref()
                        .is_some_and(|moves| moves.values().any(|arcs| arcs.contains(&root.id)))
                })
                .map(|(at, _)| at)
                .collect();
            let row = ArcFunction {
                id: root.id.clone(),
                name: root.name.clone(),
                announced: root.announced.is_some() || found.is_some(),
                finished: root.finished,
                advanced_in,
            };
            (row, found)
        })
        .collect()
}

/// The first document that names the arc, and the sentence that does.
fn announced_in(root: &Followed, documents: &[(String, String)]) -> Option<(String, String)> {
    let names = MentionNames::new(
        std::iter::once(&root.name)
            .chain(&root.aliases)
            .map(|name| (root.id.as_str(), name.as_str())),
    );
    documents.iter().find_map(|(place, text)| {
        text.split("\n\n").find_map(|paragraph| {
            names
                .appearances(paragraph)
                .first()
                .map(|hit| (place.clone(), hit.sentence.to_owned()))
        })
    })
}

/// What the warnings are made from.
struct Found<'a> {
    config: &'a FunctionsConfig,
    characters: &'a [Followed],
    arcs: &'a [ArcRow],
    told: &'a Told,
    records: &'a [PartRecord],
    names: &'a RootNames,
}

impl Found<'_> {
    fn warnings(&self) -> Vec<FunctionWarning> {
        let mut found = self.quiet();
        found.extend(self.stalled());
        found
    }

    fn quiet(&self) -> Vec<FunctionWarning> {
        let parts = &self.told.parts;
        quiet_runs(&self.told.facts, self.config.quiet_parts)
            .into_iter()
            .filter_map(|run| {
                let root = self.characters.iter().find(|root| root.id == run.who)?;
                Some(FunctionWarning::QuietCharacter {
                    root_id: root.id.clone(),
                    name: root.name.clone(),
                    first: parts[run.first].label.clone(),
                    last: parts[run.last].label.clone(),
                    branch_id: parts[run.last].id.clone(),
                    parts: u32::try_from(run.parts()).unwrap_or(u32::MAX),
                    quote: first_sentence(&self.records[run.first], &run.who, self.names),
                })
            })
            .collect()
    }

    fn stalled(&self) -> Vec<FunctionWarning> {
        let announced: BTreeSet<String> = self
            .arcs
            .iter()
            .filter(|(arc, _)| arc.announced && !arc.finished)
            .map(|(arc, _)| arc.id.clone())
            .collect();
        stalled_arcs(&self.told.facts, &announced, self.config.stalled_parts)
            .into_iter()
            .filter_map(|stalled| {
                let (arc, found_in) = self.arcs.iter().find(|(arc, _)| arc.id == stalled.arc)?;
                let (place, quote) = match found_in {
                    Some((place, sentence)) => (place.clone(), Some(sentence.clone())),
                    None => (arc.name.clone(), None),
                };
                Some(FunctionWarning::StalledArc {
                    root_id: arc.id.clone(),
                    name: arc.name.clone(),
                    since: stalled.since.map(|at| self.told.parts[at].label.clone()),
                    parts: u32::try_from(stalled.parts).unwrap_or(u32::MAX),
                    quote,
                    place,
                })
            })
            .collect()
    }
}

fn first_sentence(record: &PartRecord, root: &str, names: &RootNames) -> Option<String> {
    record.scenes.iter().find_map(|scene| {
        names
            .appearances(&scene.text)
            .into_iter()
            .find(|hit| hit.root == root)
            .map(|hit| hit.sentence.to_owned())
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::error::EngineError;

    #[test]
    fn a_state_the_author_wrote_finishes_a_root_only_when_it_says_closed_or_given_up()
    -> Result<(), EngineError> {
        let data = crate::kit::default_kit()?;
        let story = story(&data.kit)
            .ok_or_else(|| EngineError::Invalid("the kit tells no story".to_owned()))?;
        assert!(finished(Some("Cerrado"), &story));
        assert!(finished(Some("cumplida"), &story));
        assert!(finished(Some("abandonado"), &story));
        assert!(!finished(Some("abierto"), &story));
        assert!(!finished(None, &story));
        Ok(())
    }
}
