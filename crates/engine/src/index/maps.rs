use std::{
    collections::{BTreeMap, BTreeSet},
    path::Path,
    sync::Arc,
};

use serde::{Deserialize, Serialize};
use ts_rs::TS;
use vivarium_core::{Kit, Knowledge, Status, knowledge_at, split};

use super::Mentions;
use crate::{
    EngineError, LevelInfo, RootSummary, RootType,
    kit::matches_kit,
    roots::RootNames,
    store::{Directory, index::Cache},
    tree::{Node, scan_package, trail},
};

mod declared;
mod knowledge;
mod timeline;
use declared::{Declared, read_declared};
pub(crate) use declared::{alias_lines, known_lines};
pub(crate) use knowledge::read_knowledge;
pub use timeline::{Placement, ThreadState, Timeline, TimelineEvent, TimelinePart, TimelineThread};
pub(crate) use timeline::{declarations as timeline_declarations, read_timeline};

/// A map scope supplied by the work's kit and tree.
#[derive(Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct MapGroup {
    pub id: String,
    pub label: String,
    pub trail: String,
    /// The label of the branch this scope sits in (its episode), when it sits in one.
    pub parent_label: Option<String>,
    /// Whether some branch in the scope is not published.
    pub draft: bool,
    /// Whether any root is mentioned in the scope, so that its map would show something.
    pub has_mentions: bool,
}

/// One root or fact as the knowledge of a root lists it.
#[derive(Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct KnowledgeFact {
    pub root_id: String,
    pub name: String,
    pub type_id: String,
    /// Whether it is known only through a branch that is not published.
    pub draft: bool,
}

/// What a root knows, or who knows it, at the end of one scope of the work.
#[derive(Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct RootKnowledge {
    pub group_id: String,
    pub label: String,
    pub parent_label: Option<String>,
    /// Whether the root is itself what others know, so that the lists say who knows it.
    pub declares: bool,
    pub knows: Vec<KnowledgeFact>,
    pub unaware: Vec<KnowledgeFact>,
}

/// A named fact and where it stands at the end of the scope.
#[derive(Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct MapFact {
    pub root_id: String,
    pub name: String,
    pub type_id: String,
    pub state: MapKnowledge,
}

#[derive(Clone, Copy, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub enum MapKnowledge {
    Unknown,
    Draft,
    Known,
}

impl From<Knowledge> for MapKnowledge {
    fn from(value: Knowledge) -> Self {
        match value {
            Knowledge::Unknown => Self::Unknown,
            Knowledge::Draft => Self::Draft,
            Knowledge::Known => Self::Known,
        }
    }
}

/// A root shown in the map, with its derived appearances and knowledge.
#[derive(Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct MapNode {
    pub root: RootSummary,
    pub facts: Vec<MapFact>,
    pub mentions: usize,
    pub groups: usize,
}

/// One visible line between two roots.
#[derive(Clone, PartialEq, Eq, PartialOrd, Ord, Deserialize, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct MapEdge {
    pub from: String,
    pub to: String,
    pub kind: MapEdgeKind,
    pub label: Option<String>,
    pub type_id: Option<String>,
    pub relationship_id: Option<String>,
}

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Deserialize, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub enum MapEdgeKind {
    Link,
    Relationship,
    Draft,
}

impl MapEdge {
    fn between(from: &str, to: &str, kind: MapEdgeKind) -> Self {
        let (from, to) = if from < to { (from, to) } else { (to, from) };
        Self {
            from: from.to_owned(),
            to: to.to_owned(),
            kind,
            label: None,
            type_id: None,
            relationship_id: None,
        }
    }
}

/// The graph and map controls for the work or one grouping branch.
#[derive(Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct MapView {
    pub nodes: Vec<MapNode>,
    pub edges: Vec<MapEdge>,
    pub types: Vec<RootType>,
    pub groups: Vec<MapGroup>,
    pub group_id: Option<String>,
    pub suggested_group: Option<String>,
    pub group_level: Option<LevelInfo>,
}

pub(crate) fn declarations(config: &ts_rs::Config) -> [String; 9] {
    [
        KnowledgeFact::decl(config),
        RootKnowledge::decl(config),
        MapGroup::decl(config),
        MapKnowledge::decl(config),
        MapFact::decl(config),
        MapNode::decl(config),
        MapEdgeKind::decl(config),
        MapEdge::decl(config),
        MapView::decl(config),
    ]
}

pub(crate) fn read_map(
    space: &Path,
    work: &Path,
    kit: &Kit,
    types: &[RootType],
    group_id: Option<&str>,
    current: Option<&str>,
) -> Result<MapView, EngineError> {
    let directory = Directory::open(work)?;
    let kit = directory
        .read(Path::new("index.md"))
        .ok()
        .and_then(|bytes| String::from_utf8(bytes).ok())
        .is_some_and(|source| matches_kit(split(&source).front, kit))
        .then_some(kit);
    let cache = Cache::open(space, &directory);
    let declared = read_declared(&directory, cache.as_ref());
    let branches = scan_package(&directory, kit);
    let scope = Scope::new(&branches, kit, group_id, current)?;
    let appearances = Appearances::read(directory.clone(), cache.as_ref(), &declared, &scope)?;
    let (nodes, edges) = declared.project(&scope, &appearances);
    if !directory.is_current() {
        return Err(EngineError::NotFound(work.display().to_string()));
    }
    Ok(MapView {
        nodes,
        edges,
        types: kit.map_or_else(Vec::new, |_| types.to_vec()),
        groups: scope.options(&appearances.owners),
        group_id: group_id.map(str::to_owned),
        suggested_group: scope.suggested(),
        group_level: scope.level.map(LevelInfo::from),
    })
}

struct Scope<'a> {
    branches: &'a [Node],
    level: Option<&'a vivarium_core::Level>,
    group: Option<usize>,
    through: usize,
    current: Option<usize>,
    owners: Vec<Option<usize>>,
    positions: BTreeMap<&'a str, usize>,
}

impl<'a> Scope<'a> {
    fn new(
        branches: &'a [Node],
        kit: Option<&'a Kit>,
        group_id: Option<&str>,
        current: Option<&str>,
    ) -> Result<Self, EngineError> {
        let level = kit.and_then(super::grouping_level);
        let group_level = level
            .map(|level| level.id.as_str())
            .or_else(|| unconfigured_group_level(branches));
        let positions: BTreeMap<_, _> = branches
            .iter()
            .enumerate()
            .map(|(index, node)| (node.id.as_str(), index))
            .collect();
        let owners = group_owners(branches, group_level);
        let group = group_id
            .map(|id| {
                positions
                    .get(id)
                    .copied()
                    .filter(|&at| owners[at] == Some(at))
                    .ok_or_else(|| EngineError::NotFound(id.to_owned()))
            })
            .transpose()?;
        let through = group
            .and_then(|at| owners.iter().rposition(|owner| *owner == Some(at)))
            .unwrap_or_else(|| branches.len().saturating_sub(1));
        Ok(Self {
            branches,
            level,
            group,
            through,
            current: current.and_then(|id| positions.get(id).copied()),
            owners,
            positions,
        })
    }

    fn includes(&self, index: usize) -> bool {
        self.group.is_none() || self.owners[index] == self.group
    }

    fn options(&self, mentioned: &BTreeSet<usize>) -> Vec<MapGroup> {
        self.branches
            .iter()
            .enumerate()
            .filter(|(index, _)| self.owners[*index] == Some(*index))
            .map(|(index, node)| MapGroup {
                id: node.id.clone(),
                label: node.label.clone(),
                trail: trail(self.branches, index).join(" · "),
                parent_label: node.parent.map(|at| self.branches[at].label.clone()),
                draft: self.branches.iter().enumerate().any(|(at, branch)| {
                    self.owners[at] == Some(index)
                        && branch
                            .saved_status
                            .is_some_and(|status| !status.is_published())
                }),
                has_mentions: mentioned.contains(&index),
            })
            .collect()
    }

    fn suggested(&self) -> Option<String> {
        let at = self
            .group
            .or_else(|| self.current.and_then(|at| self.owners[at]))
            .or_else(|| self.owners.iter().rev().find_map(|owner| *owner))?;
        Some(self.branches[at].id.clone())
    }
}

fn unconfigured_group_level(branches: &[Node]) -> Option<&str> {
    branches
        .iter()
        .filter_map(|node| node.parent)
        .max_by_key(|&at| branches[at].depth)
        .map(|at| &branches[at])
        .or_else(|| branches.first())
        .map(|node| node.level.id.as_str())
}

fn group_owners(branches: &[Node], level: Option<&str>) -> Vec<Option<usize>> {
    let mut owners = Vec::with_capacity(branches.len());
    for (index, node) in branches.iter().enumerate() {
        let owner = if level == Some(node.level.id.as_str()) {
            Some(index)
        } else {
            node.parent.and_then(|at| owners[at])
        };
        owners.push(owner);
    }
    owners
}

#[derive(Default)]
struct Appearances {
    /// The scopes any root is mentioned in, whichever scope the map shows.
    owners: BTreeSet<usize>,
    counts: BTreeMap<String, usize>,
    groups: BTreeMap<String, BTreeSet<usize>>,
    first: BTreeMap<String, (usize, usize, u32)>,
}

impl Appearances {
    fn read(
        directory: Directory,
        cache: Option<&Cache>,
        declared: &Declared,
        scope: &Scope<'_>,
    ) -> Result<Self, EngineError> {
        let mut result = Self::default();
        if declared.roots.is_empty() {
            return Ok(result);
        }
        let names = declared
            .roots
            .iter()
            .map(|root| root.summary.clone())
            .collect();
        let mentions = Mentions::read_at(directory, Arc::new(RootNames::from_roots(names)))?;
        for (index, branch) in scope.branches.iter().enumerate() {
            let Some((_, edges)) = mentions.branch_edges(cache, &branch.id, None) else {
                continue;
            };
            let edges: Vec<_> = edges
                .into_iter()
                .filter(|edge| edge.former_name.is_none())
                .collect();
            if let (Some(owner), false) = (scope.owners[index], edges.is_empty()) {
                result.owners.insert(owner);
            }
            if !scope.includes(index) {
                continue;
            }
            for edge in edges {
                *result.counts.entry(edge.root.clone()).or_default() += 1;
                if let Some(owner) = scope.owners[index] {
                    result
                        .groups
                        .entry(edge.root.clone())
                        .or_default()
                        .insert(owner);
                }
                let position = (index, edge.paragraph, edge.start);
                let first = result.first.entry(edge.root).or_insert(position);
                *first = (*first).min(position);
            }
        }
        Ok(result)
    }
}
