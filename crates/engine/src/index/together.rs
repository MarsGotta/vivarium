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
//!
//! Another source, such as the part's point-of-view character, is one more reason in the core and one
//! more kind of evidence collected in `evidence`; the rest does not change.

use std::collections::BTreeSet;
use std::path::Path;

use serde::Serialize;
use ts_rs::TS;
use vivarium_core::{
    DialogueRules, Document, Evidence, Kit, MentionNames, Scene, Together, Why, dialogue,
    scene_title, scenes_together,
};

use crate::payload::RootType;
use crate::point_of_view::Narrators;
use crate::store::Directory;
use crate::store::index::Cache;
use crate::tree::{self, Node};

use super::{Edge, MentionParagraph, MentionRow, Mentions, lineage, location, paragraphs_of, row};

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
    let Some(config) = crate::kit::preparation(kit) else {
        return Vec::new();
    };
    crate::roots::relation_pairs(directory, types, &config)
        .into_iter()
        .filter_map(|(id, members)| Relation::new(&id, &members))
        .collect()
}

/// What the pairs need to read a part: the relationships, and the names and dialogue rules the
/// ledger reads speakers with.
pub(crate) struct Pairs {
    relations: Vec<Relation>,
    narrators: Narrators,
    speakers: MentionNames,
    rules: DialogueRules,
}

impl Pairs {
    /// The relationships whose scenes are looked for.
    pub(crate) fn relations(&self) -> &[Relation] {
        &self.relations
    }

    pub(crate) fn new(
        relations: Vec<Relation>,
        mentions: &Mentions,
        kit: Option<&Kit>,
        nodes: &[Node],
    ) -> Self {
        Self {
            relations,
            narrators: Narrators::read(&mentions.directory, nodes),
            speakers: MentionNames::new(
                mentions
                    .names
                    .entries()
                    .iter()
                    .map(|(id, name)| (id.as_str(), name.as_str())),
            ),
            rules: kit.map_or_else(DialogueRules::default, |kit| {
                crate::story_scenes::dialogue_rules(&crate::kit::scenes(kit))
            }),
        }
    }
}

/// Whether the text of a part has a scene that says who is there, in the author's own list or in what
/// she accepted from the AI.
fn lists_who_is_there(source: &str) -> bool {
    ["present:", "present-ai:", "present-yes:"]
        .iter()
        .any(|key| source.contains(key))
}

/// Whether the names of a branch and its point of view could put both members in a scene.
fn may_be_together(pairs: &Pairs, index: usize, relation: &Relation, edges: &[Edge]) -> bool {
    let narrator = pairs.narrators.of(index).map(|(root, _)| root);
    relation.members.iter().all(|member| {
        narrator == Some(member.as_str())
            || edges
                .iter()
                .any(|edge| edge.former_name.is_none() && edge.root == *member)
    })
}

/// A scene where the pair is together, with the place to open it at.
struct Hit {
    scene: usize,
    together: Together,
    edge: Edge,
    /// What the author said about each member in this scene: there, not there, or nothing.
    said: Vec<Option<bool>>,
    /// The pair would be here, but the author said a member is not: the scene does not count.
    set_aside: bool,
    /// What names the scene: its heading, or its first words.
    title: Option<String>,
}

/// What is read from a part once, whatever relationship is asked about: its scenes, its paragraphs and the
/// dialogue of each scene. A work has many relationships and a part is read for each of them, so what
/// does not depend on the pair is kept here instead of being worked out again.
pub(super) struct Reading<'d> {
    document: &'d Document,
    scenes: Vec<Scene>,
    paragraphs: std::cell::OnceCell<Vec<MentionParagraph>>,
    spoken: Vec<std::cell::OnceCell<Vec<Evidence>>>,
}

impl<'d> Reading<'d> {
    pub(super) fn new(document: &'d Document) -> Self {
        let scenes = document.scenes();
        let spoken = scenes.iter().map(|_| std::cell::OnceCell::new()).collect();
        Self {
            document,
            scenes,
            paragraphs: std::cell::OnceCell::new(),
            spoken,
        }
    }

    fn paragraphs(&self) -> &[MentionParagraph] {
        self.paragraphs.get_or_init(|| paragraphs_of(self.document))
    }

    /// The dialogue lines of scene `at` the ledger can attribute, read the first time they are asked.
    fn spoken(&self, pairs: &Pairs, at: usize) -> &[Evidence] {
        self.spoken[at]
            .get_or_init(|| spoken(pairs, at, self.document.scene_text(&self.scenes[at])))
    }
}

/// Everything the sources say about who is in the scenes of a part, for the members of a relationship.
///
/// The marker's list is evidence for every root it names, and for the empty root when it names none we
/// know, so that a list the author filled stays their word even when it names no one.
fn evidence(
    mentions: &Mentions,
    pairs: &Pairs,
    relation: &Relation,
    edges: &[Edge],
    reading: &Reading<'_>,
    narrator: Option<&str>,
) -> Vec<Evidence> {
    let scenes = &reading.scenes;
    let mut all = named(relation, edges, scenes);
    for (at, scene) in scenes.iter().enumerate() {
        all.extend(narrator.map(|root| found(at, root, Why::Narrates, None)));
        all.extend(listed(mentions, at, scene));
        let named_here = all
            .iter()
            .any(|item| item.scene == at && item.why == Why::Named);
        if named_here {
            all.extend(reading.spoken(pairs, at).iter().cloned());
        }
    }
    all
}

fn found(scene: usize, root: &str, why: Why, with: Option<&str>) -> Evidence {
    Evidence {
        scene,
        root: root.to_owned(),
        why,
        with: with.map(str::to_owned),
    }
}

/// The names of the members the prose holds, by the scene each is in.
fn named(relation: &Relation, edges: &[Edge], scenes: &[Scene]) -> Vec<Evidence> {
    edges
        .iter()
        .filter(|edge| edge.former_name.is_none() && relation.members.contains(&edge.root))
        .map(|edge| {
            let scene = Scene::containing(scenes, edge.paragraph);
            found(scene, &edge.root, Why::Named, None)
        })
        .collect()
}

/// Who the scene's marker lists as present.
fn listed(mentions: &Mentions, at: usize, scene: &Scene) -> Vec<Evidence> {
    let filled = (!scene.meta.present.is_empty()).then(|| found(at, "", Why::Listed, None));
    let roots = scene
        .meta
        .present
        .iter()
        .flat_map(|name| mentions.names.appearances(name))
        .map(|hit| found(at, hit.root, Why::Listed, None));
    let accepted = scene
        .meta
        .ai_present()
        .iter()
        .flat_map(|name| mentions.names.appearances(name))
        .map(|hit| found(at, hit.root, Why::Aided, None))
        .collect::<Vec<_>>();
    let said = |names: Vec<String>, why: Why| {
        names
            .iter()
            .flat_map(|name| mentions.names.appearances(name))
            .map(|hit| found(at, hit.root, why, None))
            .collect::<Vec<_>>()
    };
    let confirmed = said(scene.meta.confirmed_present(), Why::Confirmed);
    let set_aside = said(scene.meta.set_aside_present(), Why::Excluded);
    filled
        .into_iter()
        .chain(roots)
        .chain(accepted)
        .chain(confirmed)
        .chain(set_aside)
        .collect()
}

/// The lines of dialogue the ledger can attribute: who speaks, and who is spoken to.
fn spoken(pairs: &Pairs, at: usize, text: &str) -> Vec<Evidence> {
    let mut all = Vec::new();
    for line in dialogue(text, &pairs.speakers, &pairs.rules) {
        let (speaker, addressee) = (line.speaker.as_deref(), line.addressee.as_deref());
        all.extend(speaker.map(|root| found(at, root, Why::Speaks, addressee)));
        all.extend(addressee.map(|root| found(at, root, Why::Addressed, speaker)));
    }
    all
}

/// The scenes of a part where both members are present, each with where to open it. With
/// `set_aside`, the scenes the pair would be in if the author had not said a member is not there come
/// too, marked, so that she can take it back.
fn hits(
    mentions: &Mentions,
    pairs: &Pairs,
    index: usize,
    relation: &Relation,
    edges: &[Edge],
    reading: &Reading<'_>,
    set_aside: bool,
) -> Vec<Hit> {
    let scenes = &reading.scenes;
    let narrator = pairs.narrators.of(index).map(|(root, _)| root);
    let all = evidence(mentions, pairs, relation, edges, reading, narrator);
    let paragraphs = reading.paragraphs();
    let members = relation.members();
    let mut found: Vec<(Together, bool)> = scenes_together(&all, &members)
        .into_iter()
        .map(|together| (together, false))
        .collect();
    if set_aside {
        let kept: Vec<_> = all
            .iter()
            .filter(|item| item.why != Why::Excluded)
            .cloned()
            .collect();
        let active: BTreeSet<usize> = found.iter().map(|(together, _)| together.scene).collect();
        found.extend(
            scenes_together(&kept, &members)
                .into_iter()
                .filter(|together| !active.contains(&together.scene))
                .map(|together| (together, true)),
        );
        found.sort_by_key(|(together, _)| together.scene);
    }
    found
        .into_iter()
        .filter_map(|(together, set_aside)| {
            let named = edges.iter().find(|edge| {
                edge.former_name.is_none()
                    && relation.members.contains(&edge.root)
                    && Scene::containing(scenes, edge.paragraph) == together.scene
            });
            let edge = named.cloned().or_else(|| {
                let first = paragraphs.iter().find(|paragraph| {
                    Scene::containing(scenes, paragraph.index) == together.scene
                })?;
                Some(opening(first, &relation.members[0]))
            })?;
            let said = said_about(mentions, relation, &scenes[together.scene]);
            let title = scene_title(reading.document.scene_text(&scenes[together.scene]));
            Some(Hit {
                scene: together.scene,
                together,
                edge,
                said,
                set_aside,
                title,
            })
        })
        .collect()
}

/// What the author said in a scene's marker about each member of the relationship.
fn said_about(mentions: &Mentions, relation: &Relation, scene: &Scene) -> Vec<Option<bool>> {
    let roots = |names: Vec<String>| -> BTreeSet<String> {
        names
            .iter()
            .flat_map(|name| mentions.names.appearances(name))
            .map(|hit| hit.root.to_owned())
            .collect()
    };
    let there = roots(scene.meta.confirmed_present());
    let not_there = roots(scene.meta.set_aside_present());
    relation
        .members
        .iter()
        .map(|member| {
            if not_there.contains(member) {
                Some(false)
            } else {
                there.contains(member).then_some(true)
            }
        })
        .collect()
}

/// An edge standing at the start of a paragraph, for a scene where nobody is named.
fn opening(paragraph: &MentionParagraph, root: &str) -> Edge {
    Edge {
        root: root.to_owned(),
        paragraph: paragraph.index,
        start: 0,
        end: 0,
        sentence: paragraph.text.chars().take(160).collect(),
        words: String::new(),
        former_name: None,
        excerpt: None,
    }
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
    branch: &str,
    revision: &str,
    edges: &[Edge],
) -> Vec<Edge> {
    let Some((read, source)) = mentions.branch_source(branch) else {
        return Vec::new();
    };
    if read != revision {
        return Vec::new();
    }
    let document = std::cell::LazyCell::new(|| Document::parse(source.clone()));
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
    /// The pairs to look for in this work's parts.
    pub(crate) fn pairs(
        &self,
        relations: Vec<Relation>,
        kit: Option<&Kit>,
        nodes: &[Node],
    ) -> Pairs {
        Pairs::new(relations, self, kit, nodes)
    }

    /// The pairs to look for among a work's relationships.
    pub(crate) fn work_pairs(&self, kit: &Kit, types: &[RootType], nodes: &[Node]) -> Pairs {
        let relations = relations_of(&self.directory, kit, types);
        self.pairs(relations, Some(kit), nodes)
    }

    /// The scenes of a saved part where the pair is together, reading the file only when it may be.
    fn hits_in(
        &self,
        pairs: &Pairs,
        index: usize,
        relation: &Relation,
        branch: &str,
        revision: &str,
        edges: &[Edge],
    ) -> Vec<Hit> {
        let Some((read, source)) = self.branch_source(branch) else {
            return Vec::new();
        };
        if read != revision
            || !(lists_who_is_there(&source) || may_be_together(pairs, index, relation, edges))
        {
            return Vec::new();
        }
        let document = Document::parse(source);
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
            let Some((revision, edges)) = self.branch_edges(cache.as_ref(), &node.id, None) else {
                continue;
            };
            let found = self.hits_in(&pairs, index, relation, &node.id, &revision, &edges);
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

/// For a saved part, one entry for each scene where a root other than a character is named and a
/// character is present, as (root, character). The character is present for the reasons the core
/// joins (the scene's list, the names, the dialogue, the point of view, what the author said). The
/// root is named in the prose, whatever the scene lists: a place does not need a name in a list.
pub(super) fn scene_coincidences(
    mentions: &Mentions,
    pairs: &Pairs,
    (index, branch, revision): (usize, &str, &str),
    edges: &[Edge],
    (characters, others): (&BTreeSet<&str>, &BTreeSet<&str>),
) -> Vec<(String, String)> {
    let named: BTreeSet<&str> = edges
        .iter()
        .filter(|edge| edge.former_name.is_none() && others.contains(edge.root.as_str()))
        .map(|edge| edge.root.as_str())
        .collect();
    let Some((read, source)) = mentions.branch_source(branch).filter(|_| !named.is_empty()) else {
        return Vec::new();
    };
    if read != revision {
        return Vec::new();
    }
    let document = Document::parse(source);
    let reading = Reading::new(&document);
    let narrator = pairs.narrators.of(index).map(|(root, _)| root);
    let listing = lists_who_is_there(document.source());
    let mut found = Vec::new();
    for person in characters.iter().filter(|person| {
        listing
            || narrator == Some(**person)
            || edges
                .iter()
                .any(|edge| edge.former_name.is_none() && edge.root == **person)
    }) {
        let relation = Relation {
            id: (*person).to_owned(),
            members: vec![(*person).to_owned()],
        };
        let all = evidence(mentions, pairs, &relation, edges, &reading, narrator);
        let present: BTreeSet<usize> = scenes_together(&all, &[*person])
            .into_iter()
            .map(|together| together.scene)
            .collect();
        for other in &named {
            let here = edges
                .iter()
                .filter(|edge| edge.former_name.is_none() && edge.root == *other)
                .map(|edge| Scene::containing(&reading.scenes, edge.paragraph))
                .collect::<BTreeSet<_>>();
            found.extend(
                here.intersection(&present)
                    .map(|_| ((*other).to_owned(), (*person).to_owned())),
            );
        }
    }
    found
}

impl Mentions {
    /// How many scenes two roots share: for two characters, the scenes both are present in; for a
    /// character and another root, the scenes where the root is named and the character is present.
    /// Two roots that are not characters have no count.
    pub(crate) fn shared_scenes(
        &self,
        space: &Path,
        kit: &Kit,
        (first, second): (&super::maps::EdgeEnd, &super::maps::EdgeEnd),
    ) -> Option<usize> {
        let (other, person) = match (first.person, second.person) {
            (true, true) => {
                let relation = Relation::new("", &[first.id.clone(), second.id.clone()])?;
                return Some(self.together(space, kit, &relation, Vec::new()).scenes);
            }
            (false, true) => (first, second),
            (true, false) => (second, first),
            (false, false) => return None,
        };
        let nodes = tree::scan_open(&self.directory, kit);
        let pairs = self.pairs(Vec::new(), Some(kit), &nodes);
        let cache = Cache::open(space, &self.directory);
        let (characters, others) = (
            BTreeSet::from([person.id.as_str()]),
            BTreeSet::from([other.id.as_str()]),
        );
        let mut count = 0;
        for (index, node) in nodes.iter().enumerate() {
            if nodes.iter().any(|child| child.parent == Some(index)) {
                continue;
            }
            let Some((revision, edges)) = self.branch_edges(cache.as_ref(), &node.id, None) else {
                continue;
            };
            count += scene_coincidences(
                self,
                &pairs,
                (index, &node.id, &revision),
                &edges,
                (&characters, &others),
            )
            .len();
        }
        Some(count)
    }
}

/// The scenes of one part where a root is present, whatever the reason: the scenes' place in the part.
pub(crate) struct PresentIn {
    /// The part's branch.
    pub(crate) branch_id: String,
    /// The scenes the root is present in, from 0.
    pub(crate) present: Vec<usize>,
}

impl Mentions {
    /// Where a root is present in every part, for the reasons the deterministic code knows: the same
    /// reading a relationship's scenes use, for one member.
    pub(crate) fn present_in(
        &self,
        space: &Path,
        kit: &Kit,
        root: &str,
        only: Option<&[String]>,
    ) -> Vec<PresentIn> {
        let nodes = tree::scan_open(&self.directory, kit);
        let relation = Relation {
            id: root.to_owned(),
            members: vec![root.to_owned()],
        };
        let pairs = self.pairs(vec![relation.clone()], Some(kit), &nodes);
        let cache = (!self.names.entries().is_empty())
            .then(|| Cache::open(space, &self.directory))
            .flatten();
        let mut parts = Vec::new();
        for (index, node) in nodes.iter().enumerate() {
            if nodes.iter().any(|other| other.parent == Some(index))
                || only.is_some_and(|only| !only.contains(&node.id))
            {
                continue;
            }
            let Some((revision, edges)) = self.branch_edges(cache.as_ref(), &node.id, None) else {
                continue;
            };
            let Some((read, source)) = self.branch_source(&node.id) else {
                continue;
            };
            if read != revision {
                continue;
            }
            let document = Document::parse(source);
            let present = if lists_who_is_there(document.source())
                || may_be_together(&pairs, index, &relation, &edges)
            {
                hits(
                    self,
                    &pairs,
                    index,
                    &relation,
                    &edges,
                    &Reading::new(&document),
                    false,
                )
                .into_iter()
                .map(|hit| hit.scene)
                .collect()
            } else {
                Vec::new()
            };
            parts.push(PresentIn {
                branch_id: node.id.clone(),
                present,
            });
        }
        parts
    }
}
