//! Why a member of a pair counts as present in a scene, and the scenes of a part where both are.
//!
//! Another source, such as the part's point-of-view character, is one more reason in the core and one
//! more kind of evidence collected in `evidence`; the rest does not change.

use std::collections::BTreeSet;

use vivarium_core::{
    DialogueRules, Document, Evidence, Kit, MentionNames, Scene, Together, Why, dialogue,
    scene_title, scenes_together,
};

use super::{Relation, relations_of};
use crate::kit;
use crate::kit::payload::RootType;
use crate::story::index::{Edge, Mentions};
use crate::story::story_scenes;
use crate::text::paragraphs::{MentionParagraph, paragraphs_of};
use crate::tree::Node;
use crate::writing::point_of_view::Narrators;

/// What the pairs need to read a part: the relationships, and the names and dialogue rules the
/// ledger reads speakers with.
pub(crate) struct Pairs {
    pub(super) relations: Vec<Relation>,
    pub(super) narrators: Narrators,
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
        narrators: Narrators,
    ) -> Self {
        Self {
            relations,
            narrators,
            speakers: MentionNames::new(
                mentions
                    .names
                    .entries()
                    .iter()
                    .map(|(id, name)| (id.as_str(), name.as_str())),
            ),
            rules: kit.map_or_else(DialogueRules::default, |kit| {
                story_scenes::dialogue_rules(&kit::scenes(kit))
            }),
        }
    }
}

/// Whether the text of a part has a scene that says who is there, in the author's own list or in what
/// she accepted from the AI.
pub(super) fn lists_who_is_there(source: &str) -> bool {
    ["present:", "present-ai:", "present-yes:"]
        .iter()
        .any(|key| source.contains(key))
}

/// Whether the names of a branch and its point of view could put both members in a scene.
pub(super) fn may_be_together(
    pairs: &Pairs,
    index: usize,
    relation: &Relation,
    edges: &[Edge],
) -> bool {
    let narrator = pairs.narrators.of(index).map(|(root, _)| root);
    relation.members.iter().all(|member| {
        narrator == Some(member.as_str())
            || edges
                .iter()
                .any(|edge| edge.former_name.is_none() && edge.root == *member)
    })
}

/// A scene where the pair is together, with the place to open it at.
pub(super) struct Hit {
    pub(super) scene: usize,
    pub(super) together: Together,
    pub(super) edge: Edge,
    /// What the author said about each member in this scene: there, not there, or nothing.
    pub(super) said: Vec<Option<bool>>,
    /// The pair would be here, but the author said a member is not: the scene does not count.
    pub(super) set_aside: bool,
    /// What names the scene: its heading, or its first words.
    pub(super) title: Option<String>,
}

/// What is read from a part once, whatever relationship is asked about: its scenes, its paragraphs and the
/// dialogue of each scene. A work has many relationships and a part is read for each of them, so what
/// does not depend on the pair is kept here instead of being worked out again.
pub(super) struct Reading<'d> {
    document: &'d Document,
    pub(super) scenes: Vec<Scene>,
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
pub(super) fn evidence(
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
pub(super) fn hits(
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

impl Mentions {
    /// The pairs to look for in this work's parts.
    pub(crate) fn pairs(
        &self,
        relations: Vec<Relation>,
        kit: Option<&Kit>,
        nodes: &[Node],
    ) -> Pairs {
        let narrators = Narrators::read(&self.directory, nodes);
        Pairs::new(relations, self, kit, narrators)
    }

    /// The pairs to look for among a work's relationships.
    pub(crate) fn work_pairs(&self, kit: &Kit, types: &[RootType], nodes: &[Node]) -> Pairs {
        let relations = relations_of(&self.directory, kit, types);
        self.pairs(relations, Some(kit), nodes)
    }
}
