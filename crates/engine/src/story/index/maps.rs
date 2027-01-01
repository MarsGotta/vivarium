mod declared;
mod edges;
mod knowledge;
mod timeline;
mod timeline_dates;
mod timeline_days;

pub(crate) use declared::{alias_lines, known_lines};
pub(crate) use edges::read_edge;
pub use edges::{EdgeEnd, EdgeOrigin, EdgeOriginKind, MapEdgeDetail};
pub(crate) use knowledge::{read_knowledge, read_knowledge_sides};
pub use timeline::{
    Placement, ScaleMarks, ThreadState, TimeScale, Timeline, TimelineEpisode, TimelineEvent,
    TimelinePart, TimelineThread,
};
pub(crate) use timeline::{
    declarations as timeline_declarations, moment_of, placed, read_timeline,
};
pub(crate) use timeline_days::first_dated;

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;
use std::sync::Arc;

use declared::{Declared, Root, read_declared, read_declared_at};
use serde::{Deserialize, Serialize};
use ts_rs::TS;
use vivarium_core::{Kit, Knowledge, knowledge_at};

use super::together::{scene_coincidences, together_in};
use super::{Edge, Mentions, Pairs};
use crate::base::error::EngineError;
use crate::kit;
use crate::kit::payload::{RootType, TypeInfo};
use crate::roots::payload::RootSummary;
use crate::roots::{RootNames, Telling};
use crate::store::Directory;
use crate::store::index::Cache;
use crate::tree::{self, Locations, Node, scan_package, trail};
use crate::writing::point_of_view::Narrators;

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
    /// Who only suspects it (or what the root only suspects): not knowing.
    pub suspects: Vec<KnowledgeFact>,
}

/// A named fact and where it stands at the end of the scope.
#[derive(Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct MapFact {
    pub root_id: String,
    pub name: String,
    pub type_id: String,
    pub state: MapKnowledge,
    /// Whether the root only suspects it: `state` then says whether the suspicion is firm or in a draft.
    pub suspects: bool,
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
    /// The parts that name it, in reading order, so that a card can say where it is named as the root's own page does.
    pub branches: Vec<String>,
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
    /// For a suggestion, how many scenes the two roots share.
    pub count: Option<u32>,
}

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Deserialize, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub enum MapEdgeKind {
    Link,
    Relationship,
    Draft,
    /// A line the author drew herself, with the words she put on it.
    Labelled,
    /// A line the scenes suggest and the author has not accepted.
    Suggested,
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
            count: None,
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
    pub group_level: Option<TypeInfo>,
    /// The root that tells the group.
    pub narrator: Option<String>,
}

pub(crate) fn declarations(config: &ts_rs::Config) -> [String; 13] {
    let [origin, detail, end, edge] = edges::declarations(config);
    [
        origin,
        detail,
        end,
        edge,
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

/// The kit a work is read with: none for a work that names none Vivarium knows, whose branches are only what their files say.
fn known_kit<'a>(work: &Path, kit: &'a Kit) -> Option<&'a Kit> {
    kit::of_work(work).map(|_| kit)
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
    let kit = known_kit(work, kit);
    let cache = Cache::open(space, &directory);
    let branches = scan_package(&directory, kit);
    let scope = Scope::new(&branches, kit, group_id, current)?;
    let declared = match group_id {
        Some(_) => {
            let locations = Locations::read(&directory)?;
            let telling = Telling::new(&branches, &locations, scope.through);
            read_declared_at(&directory, &telling)
        }
        None => read_declared(&directory, cache.as_ref()),
    };
    let appearances = Appearances::read(
        directory.clone(),
        cache.as_ref(),
        &declared,
        &scope,
        (kit, types),
    )?;
    let (nodes, edges) = declared.project(&scope, &appearances);
    let narrator = scope.narrator(&directory);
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
        group_level: scope.level.map(TypeInfo::from),
        narrator,
    })
}

struct Scope<'a> {
    branches: &'a [Node],
    level: Option<&'a vivarium_core::NodeType>,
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
        let level = kit.and_then(|_| tree::grouping_type(branches));
        let positions: BTreeMap<_, _> = branches
            .iter()
            .enumerate()
            .map(|(index, node)| (node.id.as_str(), index))
            .collect();
        let owners = tree::group_owners(branches);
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

    /// Whether no branch sits inside the one at `index`, so that its own text is what is read.
    fn is_leaf(&self, index: usize) -> bool {
        !self
            .branches
            .iter()
            .any(|other| other.parent == Some(index))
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
                    self.owners[at] == Some(index) && branch.saved_status.is_some() && !branch.firm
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

    /// Who tells the group: the root it names, or the one most of its parts do.
    fn narrator(&self, work: &Directory) -> Option<String> {
        let group = self.group?;
        let told = Narrators::read(work, self.branches);
        if let Some((root, _)) = told.of(group) {
            return Some(root.to_owned());
        }
        let parts = (0..self.branches.len()).filter(|&at| self.includes(at) && self.is_leaf(at));
        let half = parts.clone().count() / 2;
        let mut tells = BTreeMap::<&str, usize>::new();
        for (root, _) in parts.filter_map(|at| told.of(at)) {
            *tells.entry(root).or_default() += 1;
        }
        let (root, _) = tells.into_iter().find(|(_, parts)| *parts > half)?;
        Some(root.to_owned())
    }
}

#[derive(Default)]
struct Appearances {
    /// The scopes any root is mentioned in, whichever scope the map shows.
    owners: BTreeSet<usize>,
    counts: BTreeMap<String, usize>,
    groups: BTreeMap<String, BTreeSet<usize>>,
    /// The indexes of the parts each root is named in, inside the scope.
    named_in: BTreeMap<String, BTreeSet<usize>>,
    first: BTreeMap<String, (usize, usize, u32)>,
    /// For each place, object or other root and each character, in how many scenes of the work the
    /// root is named where the character is present.
    coincidences: BTreeMap<(String, String), usize>,
}

/// The characters of a work, and the roots a map may suggest a line to them from.
struct People<'a> {
    characters: BTreeSet<&'a str>,
    others: BTreeSet<&'a str>,
}

impl<'a> People<'a> {
    fn of(declared: &'a Declared, types: &[RootType], kit: bool) -> Self {
        let kind = |root: &Root| types.iter().find(|kind| kind.id == root.summary.type_id);
        let mut people = Self {
            characters: BTreeSet::new(),
            others: BTreeSet::new(),
        };
        for root in declared.roots.iter().filter(|_| kit) {
            let id = root.summary.id.as_str();
            match kind(root) {
                Some(kind) if kind.relation_member => people.characters.insert(id),
                Some(kind) if !kind.relation => people.others.insert(id),
                _ => false,
            };
        }
        people
    }
}

impl Appearances {
    /// The ids of the parts a root is named in, in reading order.
    fn branches_of(&self, id: &str, scope: &Scope<'_>) -> Vec<String> {
        self.named_in.get(id).map_or_else(Vec::new, |parts| {
            parts
                .iter()
                .map(|index| scope.branches[*index].id.clone())
                .collect()
        })
    }

    /// Counts the scenes of a part where a root other than a character is named and a character is there.
    fn add_coincidences(
        &mut self,
        mentions: &Mentions,
        pairs: &Pairs,
        (index, branch, revision): (usize, &Node, &str),
        edges: &[Edge],
        people: &People<'_>,
    ) {
        for pair in scene_coincidences(
            mentions,
            pairs,
            (index, branch, revision),
            edges,
            (&people.characters, &people.others),
        ) {
            *self.coincidences.entry(pair).or_default() += 1;
        }
    }

    /// Counts the appearances of each root in a part the map shows, and where each first appears.
    fn add_appearances(&mut self, scope: &Scope<'_>, index: usize, edges: Vec<Edge>) {
        for edge in edges {
            *self.counts.entry(edge.root.clone()).or_default() += 1;
            self.named_in
                .entry(edge.root.clone())
                .or_default()
                .insert(index);
            if let Some(owner) = scope.owners[index] {
                self.groups
                    .entry(edge.root.clone())
                    .or_default()
                    .insert(owner);
            }
            let position = (index, edge.paragraph, edge.start);
            let first = self.first.entry(edge.root).or_insert(position);
            *first = (*first).min(position);
        }
    }

    fn read(
        directory: Directory,
        cache: Option<&Cache>,
        declared: &Declared,
        scope: &Scope<'_>,
        (kit, types): (Option<&Kit>, &[RootType]),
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
        let pairs = mentions.pairs(
            declared.roots.iter().filter_map(Root::relation).collect(),
            kit,
            scope.branches,
        );
        let people = People::of(declared, types, kit.is_some());
        for (index, branch) in scope.branches.iter().enumerate() {
            let Some((revision, edges)) = mentions.branch_edges(cache, branch, None) else {
                continue;
            };
            let mut edges: Vec<_> = edges
                .into_iter()
                .filter(|edge| edge.former_name.is_none())
                .collect();
            // A relationship appears where both its members do, not only where its own name is written.
            let scenes = together_in(&mentions, &pairs, index, branch, &revision, &edges);
            edges.extend(scenes);
            if scope.is_leaf(index) {
                result.add_coincidences(
                    &mentions,
                    &pairs,
                    (index, branch, &revision),
                    &edges,
                    &people,
                );
            }
            if let (Some(owner), false) = (scope.owners[index], edges.is_empty()) {
                result.owners.insert(owner);
            }
            if scope.includes(index) {
                result.add_appearances(scope, index, edges);
            }
        }
        Ok(result)
    }
}
