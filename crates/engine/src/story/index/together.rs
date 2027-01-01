//! Where a relationship happens: the scenes where both of its members are present.
//!
//! A relationship root is a pair of roots. Its own name («Aida y Edith») is seldom written in the
//! prose, so the places it is named say little. The pair happens in a scene when each member is
//! present in it, and a member is present for the reasons `vivarium_core::presence` joins: the scene's
//! own list of who is there (the author's word, when it has one), the member's name or alias in the
//! prose (the same matching the member's own mentions use, dismissals included), and the dialogue the
//! scene ledger can attribute to them (as the speaker, or named as the one spoken to). A part with no
//! scene break is one scene. A member only referred to by a pronoun is not seen: all of it is
//! deterministic and knows only names.

mod evidence;
mod shared;

pub(crate) use evidence::Pairs;
pub(crate) use shared::PresentIn;
pub(super) use shared::scene_coincidences;

use std::collections::BTreeSet;
use std::path::Path;

use evidence::{Hit, Reading, hits, lists_who_is_there, may_be_together};
use serde::Serialize;
use ts_rs::TS;
use vivarium_core::{Document, Kit, Scene, Why};

use super::{Edge, MentionRow, Mentions, lineage, location, row};
use crate::kit;
use crate::kit::payload::RootType;
use crate::roots;
use crate::store::Directory;
use crate::store::index::Cache;
use crate::tree::{self, Node};

/// A relationship root and the two roots it joins, as live root ids.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Relation {
    pub(crate) id: String,
    pub(crate) members: Vec<String>,
}

impl Relation {
    /// The relationship, when it joins exactly two different roots.
    pub(crate) fn new(id: &str, members: &[String]) -> Option<Self> {
        let members: BTreeSet<&String> = members.iter().filter(|member| *member != id).collect();
        (members.len() == 2).then(|| Self {
            id: id.to_owned(),
            members: members.into_iter().cloned().collect(),
        })
    }

    fn members(&self) -> Vec<&str> {
        self.members.iter().map(String::as_str).collect()
    }
}

/// One scene where the pair happens, and the first place in it where a member is named.
#[derive(Debug, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct TogetherScene {
    /// The scene's number in its part, from 1.
    pub number: u32,
    /// Where to open the part: the first name of either member in the scene, or its first paragraph.
    pub row: MentionRow,
    /// Why each member is taken to be there.
    pub reasons: Vec<TogetherReason>,
    /// One of them speaks to the other in the scene.
    pub talk: bool,
    /// The author said a member is not in the scene, so the scene does not count.
    pub set_aside: bool,
    /// What names the scene: its heading, or its first words.
    pub title: Option<String>,
    /// Who tells the part, by name, when its own file or its chapter's says one.
    pub narrator: Option<String>,
}

/// Why a member is taken to be present in a scene.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub enum TogetherWhy {
    /// The scene's marker lists them as present.
    Listed,
    /// The prose names them, by name or alias.
    Named,
    /// A line of dialogue is theirs.
    Speaks,
    /// A line of dialogue is said to them.
    Addressed,
    /// They are the point of view of the part, so they are in every scene of it.
    Narrates,
    /// The AI proposed it, with a quote, and the author accepted.
    Aided,
    /// The author said so for this scene.
    Confirmed,
    /// The author said they are not in this scene (kept only to show what she said).
    Excluded,
}

impl From<Why> for TogetherWhy {
    fn from(why: Why) -> Self {
        match why {
            Why::Listed => Self::Listed,
            Why::Named => Self::Named,
            Why::Speaks => Self::Speaks,
            Why::Addressed => Self::Addressed,
            Why::Narrates => Self::Narrates,
            Why::Aided => Self::Aided,
            Why::Confirmed => Self::Confirmed,
            Why::Excluded => Self::Excluded,
        }
    }
}

/// The reasons one member is present in a scene.
#[derive(Debug, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct TogetherReason {
    /// The member's root.
    pub member: String,
    /// The reasons, in a fixed order.
    pub why: Vec<TogetherWhy>,
    /// What the author said about the member in this scene: they are there, they are not, or nothing.
    pub said: Option<bool>,
}

/// The scenes of one part where the pair happens.
#[derive(Debug, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct TogetherPart {
    /// The part's branch.
    pub branch_id: String,
    /// Its compact location in the tree.
    pub location: String,
    /// How a line names it in short, as the page's other lists do: «8 · Aida (III)», «Víspera · Kelly».
    pub short: String,
    /// The scenes, in reading order.
    pub scenes: Vec<TogetherScene>,
}

/// A member of the relationship.
#[derive(Debug, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct TogetherMember {
    /// The root.
    pub id: String,
    /// Its name.
    pub name: String,
    /// Its picture, relative to the root file, when it has one.
    pub picture: Option<String>,
}

/// Where a relationship happens, part by part in reading order.
#[derive(Debug, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct RelationScenes {
    /// The two roots it joins.
    pub members: Vec<TogetherMember>,
    /// The parts where it happens, in reading order.
    pub parts: Vec<TogetherPart>,
    /// How many scenes in all.
    pub scenes: usize,
    /// How many grouping branches (chapters) they are in.
    pub groups: usize,
    /// Some scenes live outside the grouping level.
    pub ungrouped: bool,
    /// Singular name for the grouping level.
    pub noun: String,
    /// Plural name for the grouping level.
    pub plural: String,
}

impl RelationScenes {
    /// A relationship with no member to look for.
    pub(crate) fn empty(
        members: Vec<TogetherMember>,
        grouping: Option<&vivarium_core::NodeType>,
    ) -> Self {
        Self {
            members,
            parts: Vec::new(),
            scenes: 0,
            groups: 0,
            ungrouped: false,
            noun: grouping.map_or_else(String::new, |level| level.noun.clone()),
            plural: grouping.map_or_else(String::new, |level| level.plural.clone()),
        }
    }
}

/// The relationships of a work that join two roots.
pub(crate) fn relations_of(directory: &Directory, kit: &Kit, types: &[RootType]) -> Vec<Relation> {
    let Some(config) = kit::preparation(kit) else {
        return Vec::new();
    };
    roots::relation_pairs(directory, types, &config)
        .into_iter()
        .filter_map(|(id, members)| Relation::new(&id, &members))
        .collect()
}

/// One edge for the relationship in each scene where it happens, as if the relationship had been
/// named there, so that what counts a root's places counts these too. `source` is the part's text.
pub(super) fn together_edges<'a>(
    mentions: &Mentions,
    pairs: &Pairs,
    index: usize,
    edges: &[Edge],
    source: &str,
    document: impl Fn() -> &'a Document,
) -> Vec<Edge> {
    together_edges_marked(mentions, pairs, index, edges, source, document, false)
}

/// The marker a scene where the relationship's own name is written carries when it is kept (`keep_written`): the scene is one
/// the pair shares, though the name already counts as its appearance.
pub(super) const WRITTEN: &str = "\u{0}written";

/// Like [`together_edges`], and with `keep_written` the scenes where the relationship is named too, marked with [`WRITTEN`], so
/// that the scenes a pair shares are counted as the relationship's own page counts them.
pub(super) fn together_edges_marked<'a>(
    mentions: &Mentions,
    pairs: &Pairs,
    index: usize,
    edges: &[Edge],
    source: &str,
    document: impl Fn() -> &'a Document,
    keep_written: bool,
) -> Vec<Edge> {
    let listing = lists_who_is_there(source);
    let reading = std::cell::OnceCell::new();
    pairs
        .relations
        .iter()
        .filter(|relation| listing || may_be_together(pairs, index, relation, edges))
        .flat_map(|relation| {
            let reading = reading.get_or_init(|| Reading::new(document()));
            // A scene where the relationship's own name is written is already one appearance: counting its
            // two members as well would count the same scene twice.
            let written = |scene: usize| {
                edges.iter().any(|edge| {
                    edge.former_name.is_none()
                        && edge.root == relation.id
                        && Scene::containing(&reading.scenes, edge.paragraph) == scene
                })
            };
            hits(mentions, pairs, index, relation, edges, reading, false)
                .into_iter()
                .filter_map(|hit| {
                    let named = written(hit.scene);
                    (keep_written || !named).then(|| Edge {
                        root: relation.id.clone(),
                        former_name: named.then(|| WRITTEN.to_owned()),
                        ..hit.edge
                    })
                })
                .collect::<Vec<_>>()
        })
        .collect()
}

/// The edges for the relationships in a saved branch, reading the file only when a pair may be in it.
pub(super) fn together_in(
    mentions: &Mentions,
    pairs: &Pairs,
    index: usize,
    branch: &Node,
    revision: &str,
    edges: &[Edge],
) -> Vec<Edge> {
    let Some((read, source)) = mentions.branch_source(&branch.id) else {
        return Vec::new();
    };
    if read != revision {
        return Vec::new();
    }
    let document = std::cell::LazyCell::new(|| branch.document(source.clone()));
    together_edges(mentions, pairs, index, edges, &source, || &*document)
}

/// A scene of the report, with the place to open it at.
fn together_scene(
    node: &Node,
    revision: &str,
    place: &str,
    narrator: Option<String>,
    hit: Hit,
) -> TogetherScene {
    TogetherScene {
        title: hit.title,
        narrator,
        number: u32::try_from(hit.scene + 1).unwrap_or(u32::MAX),
        row: row(node, revision, place, hit.edge),
        reasons: hit
            .together
            .reasons
            .into_iter()
            .zip(hit.said)
            .map(|((member, why), said)| TogetherReason {
                member,
                why: why.into_iter().map(TogetherWhy::from).collect(),
                said,
            })
            .collect(),
        talk: hit.together.talk,
        set_aside: hit.set_aside,
    }
}

impl Mentions {
    /// The scenes of a saved part where the pair is together, reading the file only when it may be.
    fn hits_in(
        &self,
        pairs: &Pairs,
        index: usize,
        relation: &Relation,
        branch: &Node,
        revision: &str,
        edges: &[Edge],
    ) -> Vec<Hit> {
        let Some((read, source)) = self.branch_source(&branch.id) else {
            return Vec::new();
        };
        if read != revision
            || !(lists_who_is_there(&source) || may_be_together(pairs, index, relation, edges))
        {
            return Vec::new();
        }
        let document = branch.document(source);
        hits(
            self,
            pairs,
            index,
            relation,
            edges,
            &Reading::new(&document),
            true,
        )
    }

    /// The relationship's scenes in every part, in reading order.
    pub(crate) fn together(
        &self,
        space: &Path,
        kit: &Kit,
        relation: &Relation,
        members: Vec<TogetherMember>,
    ) -> RelationScenes {
        let nodes = tree::scan_open(&self.directory, kit);
        let grouping = tree::grouping_type(&nodes);
        let owners = tree::group_owners(&nodes);
        let mut report = RelationScenes::empty(members, grouping);
        let pairs = self.pairs(vec![relation.clone()], Some(kit), &nodes);
        let cache = (!self.names.entries().is_empty())
            .then(|| Cache::open(space, &self.directory))
            .flatten();
        let mut groups = BTreeSet::new();
        for (index, node) in nodes.iter().enumerate() {
            let Some((revision, edges)) = self.branch_edges(cache.as_ref(), node, None) else {
                continue;
            };
            let found = self.hits_in(&pairs, index, relation, node, &revision, &edges);
            if found.is_empty() {
                continue;
            }
            let trail = lineage(&nodes, index);
            let place = location(&trail);
            let counted = found.iter().filter(|hit| !hit.set_aside).count();
            if counted > 0 {
                if let Some(group) = owners[index] {
                    groups.insert(nodes[group].id.clone());
                } else {
                    report.ungrouped = true;
                }
            }
            let narrator = pairs
                .narrators
                .of(index)
                .and_then(|(root, _)| self.names.name_of(root))
                .map(str::to_owned);
            let scenes: Vec<_> = found
                .into_iter()
                .map(|hit| together_scene(node, &revision, &place, narrator.clone(), hit))
                .collect();
            report.scenes += counted;
            report.parts.push(TogetherPart {
                branch_id: node.id.clone(),
                location: place,
                short: tree::short_label(&nodes, index),
                scenes,
            });
        }
        report.groups = groups.len();
        report
    }
}
