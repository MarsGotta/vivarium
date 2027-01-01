//! A name or alias two roots declare: its mentions are counted for neither until the author says whose they are.

use std::collections::{BTreeMap, BTreeSet};

use vivarium_core::normalize_name as fold;

use super::{NamedRoot, PartRead, SharedMention, SharedName, named};
use crate::roots::payload::RootCatalogue;
use crate::story::index::metrics::MetricType;
use crate::story::metrics_aside::Aside;
use crate::tree::Node;

pub(super) struct Shared {
    /// The shared names by how they are compared, each as it is written and with the roots that declare it.
    names: BTreeMap<String, (String, BTreeSet<String>)>,
    roots: BTreeMap<String, (String, bool)>,
    found: BTreeMap<String, SharedName>,
}

impl Shared {
    pub(super) fn new(catalogue: &RootCatalogue, types: &[MetricType]) -> Self {
        let mut declared: BTreeMap<String, (String, BTreeSet<String>)> = BTreeMap::new();
        let mut roots = BTreeMap::new();
        for root in catalogue
            .roots
            .iter()
            .filter(|root| !root.malformed && !root.deprecated)
            .filter(|root| {
                types
                    .iter()
                    .any(|kind| kind.id == root.type_id && !kind.relation)
            })
        {
            let person = catalogue
                .types
                .iter()
                .any(|kind| kind.id == root.type_id && kind.relation_member);
            roots.insert(root.id.clone(), (root.name.clone(), person));
            let counted = root
                .aliases
                .iter()
                .filter(|alias| !root.uncounted_aliases.contains(alias));
            for name in std::iter::once(&root.name).chain(counted) {
                declared
                    .entry(fold(name.trim()))
                    .or_insert_with(|| (name.trim().to_owned(), BTreeSet::new()))
                    .1
                    .insert(root.id.clone());
            }
        }
        declared.retain(|_, (_, roots)| roots.len() > 1);
        Self {
            names: declared,
            roots,
            found: BTreeMap::new(),
        }
    }

    /// Gives each mention of a shared name to the root the author chose, or takes it out of the counts.
    pub(super) fn settle(&mut self, parts: &mut [PartRead], nodes: &[Node], aside: &Aside) {
        if self.names.is_empty() {
            return;
        }
        for part in parts {
            let mut spans: BTreeMap<(usize, u32, u32), (String, BTreeSet<String>)> =
                BTreeMap::new();
            for edge in part.edges.iter().filter(|edge| edge.former_name.is_none()) {
                spans
                    .entry((edge.paragraph, edge.start, edge.end))
                    .or_insert_with(|| (fold(&edge.words), BTreeSet::new()))
                    .1
                    .insert(edge.root.clone());
            }
            let mut dropped = BTreeSet::new();
            for (span, (key, roots)) in spans {
                let Some((name, _)) = self.names.get(&key).filter(|(_, all)| *all == roots) else {
                    continue;
                };
                let name = name.clone();
                let owner = aside.names.get(&key).filter(|owner| roots.contains(*owner));
                for root in roots.iter().filter(|root| Some(*root) != owner) {
                    dropped.insert((span, root.clone()));
                }
                if owner.is_none() {
                    self.keep(part, nodes, (key, name), (&roots, span));
                }
            }
            part.edges.retain(|edge| {
                !dropped.contains(&((edge.paragraph, edge.start, edge.end), edge.root.clone()))
            });
        }
    }

    fn keep(
        &mut self,
        part: &PartRead,
        nodes: &[Node],
        (key, name): (String, String),
        (roots, span): (&BTreeSet<String>, (usize, u32, u32)),
    ) {
        let sentence = part
            .edges
            .iter()
            .find(|edge| (edge.paragraph, edge.start, edge.end) == span)
            .map(|edge| edge.sentence.clone())
            .unwrap_or_default();
        let people = roots
            .iter()
            .all(|root| self.roots.get(root).is_some_and(|(_, person)| *person));
        let listed: Vec<_> = roots
            .iter()
            .map(|root| NamedRoot {
                id: root.clone(),
                name: self
                    .roots
                    .get(root)
                    .map_or_else(String::new, |(name, _)| name.clone()),
            })
            .collect();
        let part_of = named(nodes, part.index);
        let paragraph = 1 + part
            .sound
            .paragraphs
            .iter()
            .take_while(|found| found.block < span.0)
            .count();
        self.found
            .entry(key.clone())
            .or_insert_with(|| SharedName {
                name,
                key,
                roots: listed,
                people,
                mentions: Vec::new(),
            })
            .mentions
            .push(SharedMention {
                part_id: part_of.id,
                place: part_of.place,
                block: span.0,
                paragraph,
                sentence,
            });
    }

    pub(super) fn found(self) -> Vec<SharedName> {
        self.found.into_values().collect()
    }
}
