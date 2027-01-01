//! What the maps and the presence check ask of the same reading: the scenes two roots share, and
//! the scenes each root is present in.

use std::collections::BTreeSet;
use std::path::Path;

use vivarium_core::{Kit, Scene, scenes_together};

use super::Relation;
use super::evidence::{Pairs, Reading, evidence, hits, lists_who_is_there, may_be_together};
use crate::store::index::Cache;
use crate::story::index::{Edge, Mentions, revised};
use crate::tree::opened::OpenedWork;
use crate::tree::{self, Node};
use crate::writing::point_of_view::Narrators;

/// For a saved part, one entry for each scene where a root other than a character is named and a
/// character is present, as (root, character). The character is present for the reasons the core
/// joins (the scene's list, the names, the dialogue, the point of view, what the author said). The
/// root is named in the prose, whatever the scene lists: a place does not need a name in a list.
pub(in crate::story::index) fn scene_coincidences(
    mentions: &Mentions,
    pairs: &Pairs,
    (index, branch, revision): (usize, &Node, &str),
    edges: &[Edge],
    (characters, others): (&BTreeSet<&str>, &BTreeSet<&str>),
) -> Vec<(String, String)> {
    let named: BTreeSet<&str> = edges
        .iter()
        .filter(|edge| edge.former_name.is_none() && others.contains(edge.root.as_str()))
        .map(|edge| edge.root.as_str())
        .collect();
    let Some((read, source)) = mentions
        .branch_source(&branch.id)
        .filter(|_| !named.is_empty())
    else {
        return Vec::new();
    };
    if read != revision {
        return Vec::new();
    }
    let document = branch.document(source);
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
        (first, second): (
            &crate::story::index::maps::EdgeEnd,
            &crate::story::index::maps::EdgeEnd,
        ),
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
            let Some((revision, edges)) = self.branch_edges(cache.as_ref(), node, None) else {
                continue;
            };
            count += scene_coincidences(
                self,
                &pairs,
                (index, node, &revision),
                &edges,
                (&characters, &others),
            )
            .len();
        }
        Some(count)
    }

    /// Where each of `roots` is present in every part, in their order, for the reasons the deterministic
    /// code knows: the same reading a relationship's scenes use, for one member. Each part is the text the
    /// command has read already, however many roots are asked about.
    pub(crate) fn present_in(
        &self,
        space: &Path,
        work: &OpenedWork<'_>,
        roots: &[String],
        only: Option<&[String]>,
    ) -> Vec<Vec<PresentIn>> {
        let nodes = work.nodes();
        let relations: Vec<Relation> = roots
            .iter()
            .map(|root| Relation {
                id: root.clone(),
                members: vec![root.clone()],
            })
            .collect();
        let narrators = Narrators::opened(work);
        let pairs = Pairs::new(Vec::new(), self, Some(work.kit()), narrators);
        let cache = (!self.names.entries().is_empty())
            .then(|| Cache::open(space, &self.directory))
            .flatten();
        let mut parts: Vec<Vec<PresentIn>> = relations.iter().map(|_| Vec::new()).collect();
        for (index, node) in nodes.iter().enumerate() {
            if nodes.iter().any(|other| other.parent == Some(index))
                || only.is_some_and(|only| !only.contains(&node.id))
            {
                continue;
            }
            let Some(source) = work.text(&node.id) else {
                continue;
            };
            let held = || Some(revised(source.to_owned()));
            let Some((_, edges)) = self.edges_of(cache.as_ref(), node, None, held) else {
                continue;
            };
            let document = node.document(source.to_owned());
            let reading = Reading::new(&document);
            let listed = lists_who_is_there(document.source());
            for (relation, found) in relations.iter().zip(&mut parts) {
                let present = if listed || may_be_together(&pairs, index, relation, &edges) {
                    hits(self, &pairs, index, relation, &edges, &reading, false)
                        .into_iter()
                        .map(|hit| hit.scene)
                        .collect()
                } else {
                    Vec::new()
                };
                found.push(PresentIn {
                    branch_id: node.id.clone(),
                    present,
                });
            }
        }
        parts
    }
}

/// The scenes of one part where a root is present, whatever the reason: the scenes' place in the part.
pub(crate) struct PresentIn {
    /// The part's branch.
    pub(crate) branch_id: String,
    /// The scenes the root is present in, from 0.
    pub(crate) present: Vec<usize>,
}
