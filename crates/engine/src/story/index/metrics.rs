//! Queries over the appearance and branch text indexes.

mod board;

pub use board::{
    BoardColumn, BoardPart, BoardRow, ColumnGroup, LevelStretch, MetricsBoard, NamedRoot,
    PartParagraph, PartWord, Question, QuestionKind, SharedMention, SharedName,
};

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use board::{PartRead, Sound, Walked};
use serde::{Deserialize, Serialize};
use ts_rs::TS;
use vivarium_core::{Document, Kit, NodeType};

use super::{Mentions, lineage};
use crate::roots::payload::RootCatalogue;
use crate::store;
use crate::store::index::Cache;
use crate::story::metrics_aside;
use crate::text::payload::BlockEdit;
use crate::tree::payload::BranchStatus;
use crate::tree::{self, Node, nodes};

/// Unsaved editor changes evaluated over the branch revision they came from.
#[derive(Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct MetricsDraft {
    pub(crate) branch_id: String,
    pub(crate) base: String,
    pub(crate) edits: Vec<BlockEdit>,
}

/// The two views of the work's indexed measurements.
#[derive(Clone, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct WorkMetrics {
    pub(crate) roots: Vec<RootMetrics>,
    pub(crate) parts: Vec<CraftRow>,
    pub(crate) groups: Vec<String>,
    pub(crate) group_label: String,
    /// The first and the last of the groups, by number, and what they sit in.
    pub(crate) group_span: Option<GroupSpan>,
    pub(crate) part_label: String,
    pub(crate) types: Vec<MetricType>,
    pub(crate) pairs: Vec<RootPair>,
    /// The words and phrases the author tracks, as chosen in the space.
    pub(crate) crutch_words: Vec<String>,
    /// Métricas as the page draws it.
    pub(crate) board: MetricsBoard,
}

/// Where the strip of the roots starts and ends, by number: «1 a 14», and «Ep. 1 a 3» for what holds them.
#[derive(Clone, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct GroupSpan {
    /// What the type of the groups calls one of them: «Capítulo», for a span of one group.
    label: String,
    /// The number of the first group, as it is written: «1».
    first: String,
    /// The number of the last group: «14».
    last: String,
    /// What the first group sits in, as a location names it: «Ep. 1»; none when it sits in nothing numbered.
    within: Option<String>,
    /// The number of what the last group sits in, when that is another one: «3».
    within_last: Option<String>,
}

impl GroupSpan {
    /// The span of the groups at `first` and `last`, when their types number them.
    fn of(nodes: &[Node], first: usize, last: usize) -> Option<Self> {
        let container = |at: usize| {
            nodes[at]
                .parent
                .filter(|&parent| nodes[parent].number.is_some())
        };
        let (start, end) = (container(first), container(last));
        Some(Self {
            label: nodes[first].level.label.clone(),
            first: nodes[first].number_text()?,
            last: nodes[last].number_text()?,
            within: start.map(|at| nodes[at].compact_label()),
            within_last: end
                .filter(|&at| Some(at) != start)
                .and_then(|at| nodes[at].number_text()),
        })
    }
}

/// Two roots that a relationship joins, and in how many scenes they are together (the unit the relationship's own
/// page counts in). The last pair of the list may share none: two of the most named roots that never meet.
#[derive(Clone, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct RootPair {
    first_id: String,
    first_name: String,
    second_id: String,
    second_name: String,
    count: usize,
}

/// A metric's root type as labelled by the kit.
#[derive(Clone, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct MetricType {
    id: String,
    singular: String,
    plural: String,
    /// Whether the roots of this type are relationships: the metrics list people and things, and count the
    /// relationships in scenes instead.
    relation: bool,
}

/// A root's name and alias appearances in branch order.
#[derive(Clone, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct RootMetrics {
    pub(crate) id: String,
    pub(crate) type_id: String,
    pub(crate) name: String,
    pub(crate) icon: Option<String>,
    pub(crate) count: usize,
    pub(crate) presence: Vec<Presence>,
    pub(crate) latest: Option<String>,
    pub(crate) planted_at: Option<String>,
    /// The first part that names it, by its full name; what `planted_at` says.
    #[serde(skip)]
    #[ts(skip)]
    pub(crate) earliest: Option<String>,
}

/// The strongest appearance in one grouping branch.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub enum Presence {
    /// No name or alias matched.
    Absent,
    /// Only unpublished text matched.
    Draft,
    /// Published text matched.
    Published,
}

/// The craft measurements for one publishable branch.
#[derive(Clone, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct CraftRow {
    pub(crate) id: String,
    pub(crate) label: String,
    pub(crate) status: Option<BranchStatus>,
    /// Whether what it says is settled; only the engine's tools ask.
    #[serde(skip)]
    pub(crate) firm: bool,
    pub(crate) craft: IndexedCraft,
}

/// Indexed measurements keyed by the saved branch revision.
#[derive(Debug, Clone, Deserialize, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct IndexedCraft {
    pub(crate) minutes: usize,
    pub(crate) rhythm: Vec<Vec<usize>>,
    pub(crate) dialogue: usize,
    pub(crate) repeats: Vec<RepeatedWord>,
    /// Stretches of consecutive sentences of nearly the same length.
    #[serde(default)]
    pub(crate) flat: Vec<FlatStretch>,
    /// How often each tracked word or phrase appears; only those that do appear.
    #[serde(default)]
    pub(crate) crutch: Vec<RepeatedWord>,
    /// How it sounds paragraph by paragraph, measured for Métricas only.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(skip)]
    pub(crate) sound: Option<Sound>,
}

/// A flat stretch of prose, placed by block and by paragraph number.
#[derive(Debug, Clone, Deserialize, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct FlatStretch {
    pub(crate) block: usize,
    pub(crate) first: usize,
    pub(crate) last: usize,
    pub(crate) sentences: usize,
}

/// A word that appears more than once.
#[derive(Debug, Clone, Deserialize, Serialize, TS)]
pub struct RepeatedWord {
    pub(crate) word: String,
    pub(crate) count: usize,
}

impl From<&Document> for IndexedCraft {
    fn from(document: &Document) -> Self {
        Self::measure(document, &[])
    }
}

impl IndexedCraft {
    /// Measures a branch, counting the tracked words and phrases too.
    pub(crate) fn measure(document: &Document, tracked: &[String]) -> Self {
        let craft = document.craft_with(tracked);
        Self {
            flat: craft
                .flat
                .into_iter()
                .map(|run| FlatStretch {
                    block: run.block,
                    first: run.first,
                    last: run.last,
                    sentences: run.sentences,
                })
                .collect(),
            crutch: craft
                .crutch
                .into_iter()
                .map(|(word, count)| RepeatedWord { word, count })
                .collect(),
            sound: None,
            minutes: craft.minutes,
            rhythm: craft.rhythm,
            dialogue: craft.dialogue,
            repeats: craft
                .repeats
                .into_iter()
                .map(|(word, count)| RepeatedWord { word, count })
                .collect(),
        }
    }
}

impl Mentions {
    pub(crate) fn metrics(
        &self,
        space: &Path,
        kit: &Kit,
        catalogue: RootCatalogue,
        draft: Option<(&str, &str, &Document)>,
        tracked: &[String],
    ) -> WorkMetrics {
        let nodes = tree::scan_open(&self.directory, kit);
        let aside = metrics_aside::read(&self.directory);
        let groups = Groups::new(&nodes);
        let pairs = self.work_pairs(kit, &catalogue.types, &nodes);
        let mut roots = metric_roots(&catalogue, groups.labels.len());
        let mut together = Together::new(&pairs, &positions_of(&roots));
        let types = metric_types(&catalogue);
        let names = written_names(&catalogue);
        let walk = Walk {
            mentions: self,
            cache: Cache::open(space, &self.directory),
            nodes: &nodes,
            tracked,
            names: &names,
            pairs: &pairs,
            kit,
        };
        let mut read = walk.run(draft, &mut roots, &groups, &mut together);
        read.unread
            .extend(board::unreadable(&self.directory, &nodes));
        let board = board::board(
            Walked {
                nodes: &nodes,
                catalogue: &catalogue,
                types: &types,
                parts: read.parts,
                unread: read.unread,
                met: met_by_relation(&roots, &together),
            },
            &aside,
        );
        let pairs = most_together(&roots, together);
        WorkMetrics {
            roots: roots
                .into_iter()
                .map(|entry| entry.finish(&groups))
                .collect(),
            pairs,
            parts: read.rows,
            groups: groups.labels,
            group_span: groups.span,
            group_label: level_text(tree::grouping_type(&nodes), |level| &level.plural),
            part_label: level_text(kit.publishable_type(), |level| &level.label),
            types,
            crutch_words: tracked.to_vec(),
            board,
        }
    }
}

/// The names and aliases of every root, former titles too: what is never a repeated word.
fn written_names(catalogue: &RootCatalogue) -> Vec<String> {
    catalogue
        .roots
        .iter()
        .flat_map(|root| {
            std::iter::once(&root.name)
                .chain(&root.aliases)
                .chain(&root.former_names)
        })
        .cloned()
        .collect()
}

/// The pairs a relationship has put in one scene, by root id.
fn met_by_relation(roots: &[RootTally], together: &Together) -> BTreeSet<(String, String)> {
    together
        .scenes
        .keys()
        .map(|&(first, second)| board::pair_of(&roots[first].row.id, &roots[second].row.id))
        .collect()
}

/// One pass over the branches of the work.
struct Walk<'a> {
    mentions: &'a Mentions,
    cache: Option<Cache>,
    nodes: &'a [Node],
    tracked: &'a [String],
    names: &'a [String],
    pairs: &'a super::Pairs,
    kit: &'a Kit,
}

/// What the pass gathered of the parts: their rows, what the board needs, and the ones that would not be read.
#[derive(Default)]
struct Gathered {
    rows: Vec<CraftRow>,
    parts: Vec<PartRead>,
    unread: Vec<board::BoardPart>,
}

impl Walk<'_> {
    fn run(
        &self,
        draft: Option<(&str, &str, &Document)>,
        roots: &mut [RootTally],
        groups: &Groups,
        together: &mut Together,
    ) -> Gathered {
        let positions = positions_of(roots);
        let mut gathered = Gathered::default();
        for (index, node) in self.nodes.iter().enumerate() {
            let trail = lineage(self.nodes, index);
            let publishable = self.kit.is_publishable(&node.level.id);
            let query = BranchMetrics {
                mentions: self.mentions,
                cache: self.cache.as_ref(),
                trail: &trail,
                tracked: self.tracked,
                names: self.names,
                pairs: self.pairs,
                index,
                publishable,
            };
            let Some((edges, scenes, craft)) = query.read(draft) else {
                gathered
                    .unread
                    .extend(publishable.then(|| board::named(self.nodes, index)));
                continue;
            };
            if let Some(mut row) = craft {
                gathered.parts.push(PartRead {
                    index,
                    status: row.status,
                    minutes: row.craft.minutes,
                    edges: edges.clone(),
                    sound: row.craft.sound.take().unwrap_or_default(),
                });
                gathered.rows.push(row);
            }
            tally(
                roots,
                &positions,
                (edges, &scenes),
                &trail,
                groups,
                together,
            );
        }
        gathered.rows.reverse();
        gathered
    }
}

/// Where each root sits in the list of metric rows, by id.
fn positions_of(roots: &[RootTally]) -> BTreeMap<String, usize> {
    roots
        .iter()
        .enumerate()
        .map(|(i, row)| (row.row.id.clone(), i))
        .collect()
}

/// One of a level's words, or nothing when the kit has no such level.
fn level_text(level: Option<&NodeType>, word: fn(&NodeType) -> &String) -> String {
    level.map_or_else(String::new, |level| word(level).clone())
}

fn metric_types(catalogue: &RootCatalogue) -> Vec<MetricType> {
    let mut types = catalogue.types.clone();
    // The relationships come after every other type, and the page leaves them out (relations-10): the AI's lists
    // still count their scenes.
    // Before them, the people (the types relationships are between), then each type by the rank its kit gives it for the
    // page (secrets, objects, places), then the rest in the kit's order: the sort keeps the order of equal keys.
    types.sort_by_key(|kind| {
        (
            kind.relation,
            !kind.relation_member,
            kind.metrics_rank.unwrap_or(u32::MAX),
        )
    });
    types
        .into_iter()
        .map(|kind| MetricType {
            id: kind.id,
            singular: kind.label,
            plural: kind.plural,
            relation: kind.relation,
        })
        .collect()
}

struct BranchMetrics<'a> {
    mentions: &'a Mentions,
    cache: Option<&'a Cache>,
    trail: &'a [&'a Node],
    tracked: &'a [String],
    names: &'a [String],
    pairs: &'a super::Pairs,
    /// The branch's place among the work's nodes.
    index: usize,
    publishable: bool,
}

/// The branch's edges, one edge for each scene where a relationship happens, and its craft.
type BranchRead = (Vec<super::Edge>, Vec<super::Edge>, Option<CraftRow>);

impl BranchMetrics<'_> {
    /// What the branch holds; none when its file cannot be read.
    fn read(&self, draft: Option<(&str, &str, &Document)>) -> Option<BranchRead> {
        let node = self.trail.last()?;
        let id = &node.id;
        let (revision, source) = self.mentions.branch_source(id)?;
        if let Some((_, _, draft)) =
            draft.filter(|(branch, base, _)| branch == id && base == &revision)
        {
            let edges = self.mentions.document_edges(id, draft);
            let scenes = self.scenes(&edges, draft.source(), || draft);
            let craft = self.publishable.then(|| {
                let mut craft = IndexedCraft::measure(draft, self.tracked);
                craft.sound = Some(draft.part_sound(self.names, self.tracked).into());
                craft_row(node, self.trail, craft)
            });
            return Some((edges, scenes, craft));
        }
        let document = std::cell::LazyCell::new(|| node.document(source.clone()));
        let document = || &*document;
        let edges = self
            .mentions
            .cached_edges(self.cache, node, &revision, document);
        let scenes = self.scenes(&edges, &source, document);
        let craft = self.publishable.then(|| {
            craft_row(
                node,
                self.trail,
                self.indexed_craft(node, &revision, document),
            )
        });
        Some((edges, scenes, craft))
    }

    fn scenes<'a>(
        &self,
        edges: &[super::Edge],
        source: &str,
        document: impl Fn() -> &'a Document,
    ) -> Vec<super::Edge> {
        super::together::together_edges_marked(
            self.mentions,
            self.pairs,
            self.index,
            edges,
            source,
            document,
            true,
        )
    }

    fn indexed_craft<'a>(
        &self,
        node: &Node,
        revision: &str,
        document: impl FnOnce() -> &'a Document,
    ) -> IndexedCraft {
        let fingerprint = format!(
            "{}:{revision}:{}:{}{}",
            vivarium_core::craft_rules(),
            store::hash(self.tracked.join("\n").as_bytes()),
            store::hash(self.names.join("\n").as_bytes()),
            super::read_as(node)
        );
        self.cache
            .and_then(|cache| cache.read_craft(&node.id, &fingerprint))
            .unwrap_or_else(|| {
                let document = document();
                let mut craft = IndexedCraft::measure(document, self.tracked);
                craft.sound = Some(document.part_sound(self.names, self.tracked).into());
                if let Some(cache) = self.cache {
                    cache.replace_craft(&node.id, &fingerprint, &craft);
                }
                craft
            })
    }
}

fn craft_row(node: &Node, trail: &[&Node], craft: IndexedCraft) -> CraftRow {
    let label = if let Some(parent) = trail.iter().rev().nth(1) {
        format!("{} · {}", parent.compact_label(), node.label)
    } else {
        node.label.clone()
    };
    CraftRow {
        id: node.id.clone(),
        label,
        status: node.saved_status.map(nodes::branch_status),
        firm: node.firm,
        craft,
    }
}

struct Groups {
    labels: Vec<String>,
    positions: BTreeMap<String, usize>,
    span: Option<GroupSpan>,
}

impl Groups {
    fn new(nodes: &[Node]) -> Self {
        let mut labels = Vec::new();
        let mut positions = BTreeMap::new();
        let is_group = tree::groups_of(nodes);
        for (index, node) in nodes
            .iter()
            .enumerate()
            .filter(|(index, _)| is_group[*index])
        {
            positions.insert(node.id.clone(), labels.len());
            labels.push(super::location(&lineage(nodes, index)));
        }
        let first = is_group.iter().position(|&group| group);
        let last = is_group.iter().rposition(|&group| group);
        let span = first
            .zip(last)
            .and_then(|(first, last)| GroupSpan::of(nodes, first, last));
        Self {
            labels,
            positions,
            span,
        }
    }

    fn containing(&self, trail: &[&Node]) -> Option<usize> {
        trail
            .iter()
            .rev()
            .find_map(|node| self.positions.get(&node.id).copied())
    }
}

struct RootTally {
    row: RootMetrics,
    tracks_return: bool,
}

impl RootTally {
    fn finish(mut self, groups: &Groups) -> RootMetrics {
        let mut appearances = self
            .row
            .presence
            .iter()
            .enumerate()
            .filter(|&(_, presence)| *presence != Presence::Absent);
        if self.tracks_return
            && let Some((group, _)) = appearances.next()
            && appearances.next().is_none()
            && group + 1 < groups.labels.len()
        {
            self.row.planted_at = self
                .row
                .earliest
                .clone()
                .or_else(|| Some(groups.labels[group].clone()));
        }
        self.row
    }

    fn record(&mut self, location: &str, group: Option<usize>, status: Presence) {
        self.row.count += 1;
        self.row.latest = Some(location.to_owned());
        if let Some(group) = group {
            self.row.earliest.get_or_insert_with(|| location.to_owned());
            self.row.presence[group] = self.row.presence[group].max(status);
        }
    }
}

fn metric_roots(catalogue: &RootCatalogue, groups: usize) -> Vec<RootTally> {
    catalogue
        .roots
        .iter()
        .filter(|root| !root.malformed && !root.deprecated)
        .map(|root| {
            let kind = catalogue.types.iter().find(|kind| kind.id == root.type_id);
            RootTally {
                row: RootMetrics {
                    id: root.id.clone(),
                    type_id: root.type_id.clone(),
                    name: root.name.clone(),
                    icon: kind.map(|kind| kind.icon.clone()),
                    count: 0,
                    presence: vec![Presence::Absent; groups],
                    latest: None,
                    planted_at: None,
                    earliest: None,
                },
                tracks_return: kind.is_some_and(|kind| kind.tracks_return),
            }
        })
        .collect()
}

/// What the work says about two roots meeting.
#[derive(Default)]
struct Together {
    /// In how many branch files two roots of one type are named in the same one: what tells two that never meet.
    files: BTreeMap<(usize, usize), usize>,
    /// In how many scenes a relationship between two roots happens, the count its own page gives.
    scenes: BTreeMap<(usize, usize), usize>,
    /// The two members of each relationship, by its id.
    members: BTreeMap<String, (usize, usize)>,
}

impl Together {
    fn new(pairs: &super::Pairs, positions: &BTreeMap<String, usize>) -> Self {
        let members = pairs
            .relations()
            .iter()
            .filter_map(|relation| {
                let at = |member: &String| positions.get(member).copied();
                let (first, second) = (
                    at(relation.members.first()?)?,
                    at(relation.members.get(1)?)?,
                );
                Some((relation.id.clone(), (first.min(second), first.max(second))))
            })
            .collect();
        Self {
            members,
            ..Self::default()
        }
    }

    fn meet(&self, key: &(usize, usize)) -> bool {
        self.files.contains_key(key) || self.scenes.contains_key(key)
    }
}

/// The most shared pairs, with at least two scenes in common, most first.
fn most_together(roots: &[RootTally], together: Together) -> Vec<RootPair> {
    let apart = apart(roots, &together);
    let mut pairs = together
        .scenes
        .into_iter()
        .filter(|&(_, count)| count >= 2)
        .map(|((first, second), count)| RootPair {
            first_id: roots[first].row.id.clone(),
            first_name: roots[first].row.name.clone(),
            second_id: roots[second].row.id.clone(),
            second_name: roots[second].row.name.clone(),
            count,
        })
        .collect::<Vec<_>>();
    pairs.sort_by(|a, b| {
        b.count
            .cmp(&a.count)
            .then_with(|| a.first_name.cmp(&b.first_name))
            .then_with(|| a.second_name.cmp(&b.second_name))
    });
    pairs.truncate(5);
    pairs.extend(apart);
    pairs
}

/// How many of the most named roots of one type are looked at for two that never meet.
const APART_AMONG: usize = 4;

/// Two of the most named roots of the most named type that are never named in the same branch, as a pair that
/// shares none: «Iris y Theo nunca coinciden». None when they all meet somewhere.
fn apart(roots: &[RootTally], together: &Together) -> Option<RootPair> {
    let mut named: Vec<usize> = (0..roots.len())
        .filter(|&at| roots[at].row.count > 0)
        .collect();
    named.sort_by(|&a, &b| roots[b].row.count.cmp(&roots[a].row.count).then(a.cmp(&b)));
    let kind = roots[*named.first()?].row.type_id.clone();
    let top: Vec<usize> = named
        .into_iter()
        .filter(|&at| roots[at].row.type_id == kind)
        .take(APART_AMONG)
        .collect();
    let (first, second) = top.iter().enumerate().find_map(|(at, &first)| {
        top[at + 1..]
            .iter()
            .find(|&&second| !together.meet(&(first.min(second), first.max(second))))
            .map(|&second| (first, second))
    })?;
    Some(RootPair {
        first_id: roots[first].row.id.clone(),
        first_name: roots[first].row.name.clone(),
        second_id: roots[second].row.id.clone(),
        second_name: roots[second].row.name.clone(),
        count: 0,
    })
}

/// Counts what a branch holds into the roots: the names written in it and the scenes where a
/// relationship happens.
fn tally(
    roots: &mut [RootTally],
    positions: &BTreeMap<String, usize>,
    (edges, scenes): (Vec<super::Edge>, &[super::Edge]),
    trail: &[&Node],
    groups: &Groups,
    together: &mut Together,
) {
    update_roots(roots, positions, edges, trail, groups, &mut together.files);
    record_together(roots, positions, scenes, trail, groups, together);
}

/// Counts each scene where a relationship happens as one place it appears, and as one scene its two members
/// share.
fn record_together(
    roots: &mut [RootTally],
    positions: &BTreeMap<String, usize>,
    scenes: &[super::Edge],
    trail: &[&Node],
    groups: &Groups,
    together: &mut Together,
) {
    if scenes.is_empty() {
        return;
    }
    let location = short_name(trail);
    let group = groups.containing(trail);
    let status = if trail.last().is_some_and(|node| node.firm) {
        Presence::Published
    } else {
        Presence::Draft
    };
    let plan = trail.last().is_some_and(|node| node.level.holds_plan);
    // Two relationships between the same two people find the same scene twice: the scene is one the pair shares.
    let mut shared = std::collections::BTreeSet::new();
    for edge in scenes {
        // A scene where the relationship is written is a scene its pair shares, though its name already counts there.
        let written = edge.former_name.as_deref() == Some(super::together::WRITTEN);
        if !written && let Some(&index) = positions.get(&edge.root) {
            roots[index].record(&location, group, status);
        }
        // An episode's plan names its people but holds no scene: the pair's scenes are counted as its own page counts them.
        if !plan
            && let Some(&pair) = together.members.get(&edge.root)
            && shared.insert((pair, edge.paragraph, edge.start))
        {
            *together.scenes.entry(pair).or_default() += 1;
        }
    }
}

/// How the part is named everywhere («18 · Aida (III)»): its label, with the label of what it sits in when its own is bare.
fn short_name(trail: &[&Node]) -> String {
    let Some((node, above)) = trail.split_last() else {
        return String::new();
    };
    match (node.number, &node.title, above.last()) {
        (Some(_), None, Some(parent)) if node.level.compact_label.as_deref() == Some("") => {
            format!("{} {}", parent.label, node.compact_label())
        }
        _ => node.label.clone(),
    }
}

fn update_roots(
    roots: &mut [RootTally],
    positions: &BTreeMap<String, usize>,
    edges: Vec<super::Edge>,
    trail: &[&Node],
    groups: &Groups,
    together: &mut BTreeMap<(usize, usize), usize>,
) {
    if edges.is_empty() {
        return;
    }
    let location = short_name(trail);
    let group = groups.containing(trail);
    let status = if trail.last().is_some_and(|node| node.firm) {
        Presence::Published
    } else {
        Presence::Draft
    };
    let mut named = std::collections::BTreeSet::new();
    for edge in edges.into_iter().filter(|edge| edge.former_name.is_none()) {
        if let Some(&index) = positions.get(&edge.root) {
            roots[index].record(&location, group, status);
            named.insert(index);
        }
    }
    let named = named.into_iter().collect::<Vec<_>>();
    for (at, &first) in named.iter().enumerate() {
        for &second in &named[at + 1..] {
            if roots[first].row.type_id == roots[second].row.type_id {
                *together.entry((first, second)).or_default() += 1;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::kit;

    #[test]
    fn the_types_of_the_page_list_people_first_then_by_the_rank_their_kit_gives_them()
    -> Result<(), Box<dyn std::error::Error>> {
        let kit = kit::default_kit()?;
        let catalogue = RootCatalogue {
            types: kit.root_types,
            roots: Vec::new(),
            groups: Vec::new(),
        };
        let order: Vec<_> = metric_types(&catalogue)
            .into_iter()
            .map(|kind| kind.id)
            .collect();
        let at = |name: &str| order.iter().position(|id| id == name);
        assert_eq!(at("Character"), Some(0), "people first: {order:?}");
        assert!(
            at("Secret") < at("Object") && at("Object") < at("Place"),
            "secrets, objects, places: {order:?}"
        );
        assert!(
            at("Place") < at("Thread"),
            "the types with no rank follow, in the kit's order: {order:?}"
        );
        assert_eq!(
            order.last().map(String::as_str),
            Some("Relationship"),
            "the relationships come last: {order:?}"
        );
        Ok(())
    }

    #[test]
    fn two_of_the_most_named_roots_that_never_meet_are_told_apart() {
        let root = |id: &str, count: usize| RootTally {
            row: RootMetrics {
                id: id.to_owned(),
                type_id: "Character".to_owned(),
                name: id.to_owned(),
                icon: None,
                count,
                presence: Vec::new(),
                latest: None,
                planted_at: None,
                earliest: None,
            },
            tracks_return: false,
        };
        let roots = [root("Nora", 40), root("Iris", 30), root("Theo", 10)];
        let together = Together {
            scenes: BTreeMap::from([((0, 1), 11), ((0, 2), 3)]),
            ..Together::default()
        };
        let pairs = most_together(&roots, together);
        let last = pairs.last().ok_or("no pair");
        assert!(
            matches!(last, Ok(pair) if pair.count == 0 && pair.first_name == "Iris" && pair.second_name == "Theo")
        );
        let all = Together {
            scenes: BTreeMap::from([((0, 1), 11), ((0, 2), 3), ((1, 2), 2)]),
            ..Together::default()
        };
        assert!(most_together(&roots, all).iter().all(|pair| pair.count > 0));
        let named = Together {
            files: BTreeMap::from([((1, 2), 4)]),
            scenes: BTreeMap::from([((0, 1), 11), ((0, 2), 3)]),
            ..Together::default()
        };
        assert!(
            most_together(&roots, named)
                .iter()
                .all(|pair| pair.count > 0),
            "two named in one branch have met, whether or not a relationship counts scenes"
        );
    }

    #[test]
    fn the_span_of_the_groups_names_the_first_and_the_last_and_what_holds_them()
    -> Result<(), Box<dyn std::error::Error>> {
        let work = tempfile::tempdir()?;
        let branch = |level: &str, order: u32| {
            format!(
                "---\ntype: Branch\nx-vivarium-level: {level}\nstatus: draft\nx-vivarium-order: {order}\n---\n"
            )
        };
        for (folder, episode, chapter) in [
            ("ep1/ch-01", 1, 1),
            ("ep2/ch-02", 2, 1),
            ("ep2/ch-03", 2, 2),
        ] {
            let path = work.path().join("branches").join(folder);
            std::fs::create_dir_all(&path)?;
            let parent = path.parent().ok_or("the episode")?;
            std::fs::write(parent.join("branch.md"), branch("episode", episode))?;
            std::fs::write(path.join("branch.md"), branch("chapter", chapter))?;
            std::fs::write(path.join("part-1.md"), branch("part", 1))?;
        }
        let kit = kit::default_kit()?.kit;
        let nodes = tree::scan(work.path(), &kit);
        let span = Groups::new(&nodes).span.ok_or("no span")?;
        assert_eq!(
            (span.first.as_str(), span.last.as_str()),
            ("1", "3"),
            "chapters count across the work"
        );
        assert_eq!(span.label, "Capítulo");
        assert_eq!(span.within.as_deref(), Some("Ep. 1"));
        assert_eq!(span.within_last.as_deref(), Some("2"));
        Ok(())
    }

    #[test]
    fn ungrouped_mentions_neither_plant_nor_return_a_root() {
        let groups = Groups {
            labels: vec!["Earlier".to_owned(), "Later".to_owned()],
            positions: BTreeMap::new(),
            span: None,
        };
        let tally = |returns| {
            let mut tally = RootTally {
                row: RootMetrics {
                    id: "object".to_owned(),
                    type_id: "Object".to_owned(),
                    name: "Compass".to_owned(),
                    icon: None,
                    count: 0,
                    presence: vec![Presence::Absent; groups.labels.len()],
                    latest: None,
                    planted_at: None,
                    earliest: None,
                },
                tracks_return: true,
            };
            tally.record("Plan", None, Presence::Draft);
            tally.record("Earlier", Some(0), Presence::Published);
            tally.record("Next plan", None, Presence::Draft);
            if returns {
                tally.record("Later", Some(1), Presence::Draft);
            }
            tally.finish(&groups)
        };
        let planted = tally(false);
        assert_eq!(planted.planted_at.as_deref(), Some("Earlier"));
        assert_eq!(planted.count, 3);
        assert_eq!(tally(true).planted_at, None);
    }

    #[test]
    fn roots_together_in_two_scenes_or_more_are_paired_most_shared_first() {
        let tally = |id: &str, name: &str| RootTally {
            row: RootMetrics {
                id: id.to_owned(),
                type_id: "Character".to_owned(),
                name: name.to_owned(),
                icon: None,
                count: 0,
                presence: Vec::new(),
                latest: None,
                planted_at: None,
                earliest: None,
            },
            tracks_return: false,
        };
        let roots = [tally("a", "Nora"), tally("b", "Iris"), tally("c", "Theo")];
        let together = Together {
            scenes: BTreeMap::from([((0, 1), 3), ((0, 2), 1), ((1, 2), 2)]),
            ..Together::default()
        };
        let pairs = most_together(&roots, together);
        let names = pairs
            .iter()
            .map(|pair| {
                (
                    pair.first_name.as_str(),
                    pair.second_name.as_str(),
                    pair.count,
                )
            })
            .collect::<Vec<_>>();
        assert_eq!(names, [("Nora", "Iris", 3), ("Iris", "Theo", 2)]);
    }
}
