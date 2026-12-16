//! The outline's view of the work: the tree in reading order, section by section, and the words of the
//! outline that name a branch. Nothing is written: the links are for showing, and the outline's own
//! text stays as the author wrote it.

use std::path::Path;

use serde::Serialize;
use ts_rs::TS;
use vivarium_core::{
    Kit, NumberingMode, OutlineNode, Status, outline_links, person_links, plan_excerpt, split,
    word_count,
};

use super::Engine;
use crate::error::EngineError;
use crate::kit::for_work;
use crate::payload::{NodeStatus, TypeInfo};
use crate::point_of_view::Narrators;
use crate::roots;
use crate::store::Directory;
use crate::tree::{self, Node};

/// One branch of a section, as a compact row.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct OutlineRow {
    /// The branch's identifier: what opens it.
    pub id: String,
    /// How many branches of the section it sits inside.
    pub depth: u32,
    /// Its label, as the navigator shows it.
    pub label: String,
    /// Its number as it is written, when its type numbers: the quiet prefix of its title.
    pub number_text: Option<String>,
    /// The title the author gave it.
    pub title: Option<String>,
    /// Its type.
    pub level: TypeInfo,
    /// Whether it has a type of its own.
    pub typed: bool,
    /// Its status, as the navigator shows it.
    pub status: Option<NodeStatus>,
    /// The day it was published, or the day it is planned for, as `YYYY-MM-DD`.
    pub day: Option<String>,
    /// The name of the character who tells it, when its own file says one.
    pub point_of_view: Option<String>,
    /// The words of its prose; for a branch that holds others, the words of what it holds.
    pub words: Option<u32>,
    /// Whether it holds other branches.
    pub container: bool,
    /// Whether it is where the author resumes.
    pub resume: bool,
}

/// A part of the work, with the rows below it: an episode, or whatever holds a plan.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct OutlineSection {
    /// The branch whose own document is the section's: none for the texts that stand at the top of the work.
    pub id: Option<String>,
    /// Its label, as the navigator shows it; empty for the texts that stand at the top of the work.
    pub label: String,
    /// Its number as it is written.
    pub number_text: Option<String>,
    /// The title the author gave it.
    pub title: Option<String>,
    /// Its type, when it is a branch.
    pub level: Option<TypeInfo>,
    /// Its status, as the navigator shows it.
    pub status: Option<NodeStatus>,
    /// The day it was published, or the day it is planned for.
    pub day: Option<String>,
    /// The first lines of its plan, when its type holds one and its text says something.
    pub plan: Option<String>,
    /// Whether everything it holds that is published is published.
    pub published: bool,
    /// Whether it holds where the author resumes.
    pub resume: bool,
    /// The branches below it, down to the publishable units, in reading order.
    pub rows: Vec<OutlineRow>,
}

/// The work as the outline reads it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct OutlineStructure {
    /// Its sections, in reading order.
    pub sections: Vec<OutlineSection>,
}

/// The stretch of an outline's text that names a branch, in UTF-16 code units of that text.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct OutlineReference {
    /// Where the stretch starts.
    pub start: u32,
    /// Where it ends.
    pub end: u32,
    /// The branch it names.
    pub branch_id: String,
}

/// The stretch of a cell of the outline's table that names a known person, in UTF-16 code units of the cell.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct OutlinePerson {
    /// Where the stretch starts.
    pub start: u32,
    /// Where it ends.
    pub end: u32,
    /// The root it names.
    pub root_id: String,
}

impl Engine {
    /// The names of the people a table cell of the outline lists, such as «Maddie y Leo»: each stands for a
    /// character of the work by its name or an alias, and is only drawn as a link, never written.
    ///
    /// # Errors
    /// When the work is not there.
    pub fn outline_people(
        &self,
        work_id: &str,
        texts: &[String],
    ) -> Result<Vec<Vec<OutlinePerson>>, EngineError> {
        let work = self.work(work_id)?;
        let Ok(catalogue) = roots::catalogue(&work, self.root_types_for(&work)) else {
            return Ok(vec![Vec::new(); texts.len()]);
        };
        let kinds: Vec<&str> = catalogue
            .types
            .iter()
            .filter(|kind| kind.relation_member)
            .map(|kind| kind.id.as_str())
            .collect();
        let people: Vec<_> = catalogue
            .roots
            .iter()
            .filter(|root| {
                !root.malformed && !root.deprecated && kinds.contains(&root.type_id.as_str())
            })
            .collect();
        let names: Vec<Vec<String>> = people
            .iter()
            .map(|root| {
                std::iter::once(root.name.clone())
                    .chain(root.aliases.clone())
                    .collect()
            })
            .collect();
        Ok(texts
            .iter()
            .map(|text| {
                person_links(text, &names)
                    .into_iter()
                    .filter_map(|link| {
                        Some(OutlinePerson {
                            start: u32::try_from(link.start).ok()?,
                            end: u32::try_from(link.end).ok()?,
                            root_id: people.get(link.person)?.id.clone(),
                        })
                    })
                    .collect()
            })
            .collect())
    }

    /// The work in reading order, section by section: each branch that holds a plan, and each other
    /// branch at the top, with the rows below it down to what is published.
    ///
    /// # Errors
    /// When the work is not there.
    pub fn outline_structure(&self, work_id: &str) -> Result<OutlineStructure, EngineError> {
        let work = self.work(work_id)?;
        let directory = Directory::open(&work)?;
        let kit = for_work(&self.kit, &work);
        let nodes = tree::scan_open(&directory, &kit);
        let names = self.narrators(&work, &directory, &nodes);
        let resume = tree::last_changed(&work, &nodes, &kit).map(|(at, _)| at);
        let shape = Shape::of(&nodes, &kit);
        let words = leaf_words(&directory, &nodes);
        let row = |index: usize, depth: u32| {
            let node = &nodes[index];
            OutlineRow {
                id: node.id.clone(),
                depth,
                label: node.label.clone(),
                number_text: node.number_text(),
                title: node.title.clone(),
                level: TypeInfo::from(&node.level),
                typed: node.typed,
                status: node.shown,
                day: day_of(node, &kit),
                point_of_view: names.get(index).cloned().flatten(),
                words: shape.sum(index, &words),
                container: node.dir.is_some(),
                resume: resume == Some(index),
            }
        };
        let mut sections = Vec::new();
        for part in shape.sections(&nodes) {
            let indices = match &part {
                Part::Branch(at) => shape.rows_of(*at),
                Part::Loose(leaves) => leaves.iter().map(|&index| (index, 0)).collect(),
            };
            let published = shape.published(&indices, &nodes);
            let rows = indices
                .iter()
                .map(|&(index, depth)| row(index, depth))
                .collect();
            sections.push(section(&directory, &nodes, &kit, &part, rows, published));
        }
        Ok(OutlineStructure { sections })
    }

    /// The name of the character who tells each branch, when its own file says one.
    fn narrators(&self, work: &Path, directory: &Directory, nodes: &[Node]) -> Vec<Option<String>> {
        let told = Narrators::read(directory, nodes);
        let catalogue = roots::catalogue(work, self.root_types_for(work)).ok();
        (0..nodes.len())
            .map(|index| {
                let id = told.own(index)?;
                let found = catalogue
                    .as_ref()
                    .and_then(|found| found.roots.iter().find(|root| root.id == id));
                Some(found.map_or_else(|| id.to_owned(), |root| root.name.clone()))
            })
            .collect()
    }

    /// The words of each text that name a branch of the work: «capítulo 12», «7 (II)», a title between quotes.
    ///
    /// # Errors
    /// When the work is not there.
    pub fn outline_references(
        &self,
        work_id: &str,
        texts: &[String],
    ) -> Result<Vec<Vec<OutlineReference>>, EngineError> {
        let work = self.work(work_id)?;
        let directory = Directory::open(&work)?;
        let nodes = tree::scan_open(&directory, &for_work(&self.kit, &work));
        let known = known(&nodes);
        Ok(texts
            .iter()
            .map(|text| {
                outline_links(text, &known)
                    .into_iter()
                    .filter_map(|link| {
                        Some(OutlineReference {
                            start: u32::try_from(link.start).ok()?,
                            end: u32::try_from(link.end).ok()?,
                            branch_id: nodes.get(link.target)?.id.clone(),
                        })
                    })
                    .collect()
            })
            .collect())
    }
}

fn section(
    directory: &Directory,
    nodes: &[Node],
    kit: &Kit,
    part: &Part,
    rows: Vec<OutlineRow>,
    published: bool,
) -> OutlineSection {
    let resume = rows.iter().any(|row| row.resume);
    let Part::Branch(at) = part else {
        return OutlineSection {
            id: None,
            label: String::new(),
            number_text: None,
            title: None,
            level: None,
            status: None,
            day: None,
            plan: None,
            published,
            resume,
            rows,
        };
    };
    let node = &nodes[*at];
    OutlineSection {
        id: Some(node.id.clone()),
        label: node.label.clone(),
        number_text: node.number_text(),
        title: node.title.clone(),
        level: Some(TypeInfo::from(&node.level)),
        status: node.shown,
        day: day_of(node, kit),
        plan: node
            .level
            .holds_plan
            .then(|| plan_of(directory, &node.id))
            .flatten(),
        published,
        resume,
        rows,
    }
}

/// What the outline's reader needs of each branch.
pub(crate) fn known(nodes: &[Node]) -> Vec<OutlineNode> {
    nodes
        .iter()
        .map(|node| OutlineNode {
            noun: node.level.noun.clone(),
            number: node.number,
            by_siblings: node.level.numbering.mode == NumberingMode::Siblings,
            title: node.title.clone(),
            parent: node.parent,
        })
        .collect()
}

fn day_of(node: &Node, kit: &Kit) -> Option<String> {
    if node.saved_status == Some(Status::Stable) {
        return node.published_on.clone();
    }
    node.planned
        .clone()
        .filter(|_| kit.is_publishable(&node.level.id))
}

fn plan_of(directory: &Directory, id: &str) -> Option<String> {
    let source = String::from_utf8(directory.read(Path::new(id)).ok()?).ok()?;
    plan_excerpt(split(&source).body)
}

/// The words of each branch that is a text.
fn leaf_words(directory: &Directory, nodes: &[Node]) -> Vec<Option<u32>> {
    nodes
        .iter()
        .map(|node| {
            if node.dir.is_some() {
                return None;
            }
            let source = String::from_utf8(directory.read(Path::new(&node.id)).ok()?).ok()?;
            Some(word_count(split(&source).body))
        })
        .collect()
}

/// A section: a branch with its rows, or the texts that stand at the top of the work with no branch around them.
enum Part {
    Branch(usize),
    Loose(Vec<usize>),
}

/// How the tree divides into sections and rows, by what each type says and never by depth.
struct Shape {
    children: Vec<Vec<usize>>,
    parent: Vec<Option<usize>>,
    /// Whether the branch is what gets published (or, when nothing is, a text).
    unit: Vec<bool>,
    /// Whether the branch is a unit or holds one.
    reaches_unit: Vec<bool>,
    /// Whether the branch holds a plan.
    plan: Vec<bool>,
    container: Vec<bool>,
}

impl Shape {
    fn of(nodes: &[Node], kit: &Kit) -> Self {
        let mut children = vec![Vec::new(); nodes.len()];
        for (index, node) in nodes.iter().enumerate() {
            if let Some(parent) = node.parent {
                children[parent].push(index);
            }
        }
        let publishes = nodes.iter().any(|node| kit.is_publishable(&node.level.id));
        let unit: Vec<bool> = nodes
            .iter()
            .map(|node| {
                if publishes {
                    kit.is_publishable(&node.level.id)
                } else {
                    node.dir.is_none()
                }
            })
            .collect();
        let mut reaches_unit = unit.clone();
        for index in (0..nodes.len()).rev() {
            if children[index].iter().any(|&child| reaches_unit[child]) {
                reaches_unit[index] = true;
            }
        }
        Self {
            children,
            parent: nodes.iter().map(|node| node.parent).collect(),
            unit,
            reaches_unit,
            plan: nodes.iter().map(|node| node.level.holds_plan).collect(),
            container: nodes.iter().map(|node| node.dir.is_some()).collect(),
        }
    }

    /// Whether a branch holds a plan, or holds one that does.
    fn plan_within(&self, index: usize) -> bool {
        self.plan[index]
            || self.children[index]
                .iter()
                .any(|&child| self.plan_within(child))
    }

    /// The sections, in reading order: each branch that holds a plan; each branch at the top that holds none
    /// and has none that does below it; and, in one section, the texts that stand at the top.
    fn sections(&self, nodes: &[Node]) -> Vec<Part> {
        let mut parts = Vec::new();
        let mut loose: Vec<usize> = Vec::new();
        for index in 0..nodes.len() {
            let top = self.parent[index].is_none();
            if self.plan[index] || (top && self.container[index] && !self.plan_within(index)) {
                parts.push(Part::Branch(index));
            } else if top && !self.container[index] {
                if loose.is_empty() {
                    parts.push(Part::Loose(Vec::new()));
                }
                loose.push(index);
            }
        }
        if let Some(Part::Loose(texts)) =
            parts.iter_mut().find(|part| matches!(part, Part::Loose(_)))
        {
            *texts = loose;
        }
        parts
    }

    /// The rows below a section's branch with how deep each sits: what is a unit or leads to one, and not
    /// what another section holds.
    fn rows_of(&self, at: usize) -> Vec<(usize, u32)> {
        let mut rows = Vec::new();
        self.collect(at, 0, &mut rows);
        rows
    }

    fn collect(&self, at: usize, depth: u32, rows: &mut Vec<(usize, u32)>) {
        for &child in &self.children[at] {
            if self.plan[child] || !self.reaches_unit[child] {
                continue;
            }
            rows.push((child, depth));
            if !self.unit[child] {
                self.collect(child, depth + 1, rows);
            }
        }
    }

    /// The words of a branch: its own for a text, and those of the texts below it for one that holds others.
    fn sum(&self, index: usize, words: &[Option<u32>]) -> Option<u32> {
        if !self.container[index] {
            return words[index];
        }
        let below: Vec<u32> = self.children[index]
            .iter()
            .filter_map(|&child| self.sum(child, words))
            .collect();
        (!below.is_empty()).then(|| below.iter().sum())
    }

    /// Whether the section holds units and every one of them is published.
    fn published(&self, rows: &[(usize, u32)], nodes: &[Node]) -> bool {
        let mut units = rows
            .iter()
            .map(|&(index, _)| index)
            .filter(|&index| self.unit[index])
            .peekable();
        units.peek().is_some()
            && units.all(|index| nodes[index].saved_status == Some(Status::Stable))
    }
}
