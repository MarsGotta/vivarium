use std::collections::{BTreeMap, BTreeSet};

use vivarium_core::{RootHeader, split};

use super::graph::mentions_in;
use super::{RootSource, reference_path, root_sources};
use crate::kit::PreparationConfig;
use crate::roots::{Telling, knowers};
use crate::store::Directory;
use crate::tree::payload::PreparationRoot;
use crate::tree::{Locations, Node};

pub(crate) fn preparation_roots(
    work: &Directory,
    plan: Option<&str>,
    mentions: &BTreeSet<String>,
    nodes: &[Node],
    at: usize,
    config: &PreparationConfig,
    locations: &Locations,
) -> Vec<PreparationRoot> {
    let roots = root_sources(work);
    let planned = plan.map_or_else(BTreeSet::new, |text| mentions_in(&roots, text));
    let mut selected: BTreeMap<_, _> = roots
        .iter()
        .filter_map(|root| {
            let planned = planned.contains(&root.id);
            let mentioned = mentions.contains(&root.id);
            (planned || mentioned).then(|| {
                (
                    root.id.as_str(),
                    PreparationRoot {
                        name: root.name.clone(),
                        planned,
                        mentioned,
                        relationships: Vec::new(),
                        knows: Vec::new(),
                        unaware: Vec::new(),
                    },
                )
            })
        })
        .collect();
    let seen: BTreeSet<_> = nodes
        .iter()
        .take(at + 1)
        .map(|node| node.id.as_str())
        .collect();
    let telling = Telling::new(nodes, locations, at);
    for root in &roots {
        let front = telling.seen(&root.id, split(&root.source).front);
        if let Some(header) = RootHeader::read(&front) {
            add_relationships(&mut selected, root, &header, config);
            add_knowledge(&mut selected, root, &header, config, &seen, locations);
        }
    }
    let mut selected: Vec<_> = selected.into_values().collect();
    for root in &mut selected {
        root.aware_overrides_unaware();
        for facts in [&mut root.relationships, &mut root.knows, &mut root.unaware] {
            facts.sort();
            facts.dedup();
        }
    }
    selected.sort_by(|a, b| b.planned.cmp(&a.planned).then_with(|| a.name.cmp(&b.name)));
    selected
}

impl PreparationRoot {
    fn aware_overrides_unaware(&mut self) {
        self.unaware.retain(|fact| !self.knows.contains(fact));
    }
}

fn add_relationships(
    selected: &mut BTreeMap<&str, PreparationRoot>,
    root: &RootSource,
    header: &RootHeader<'_>,
    config: &PreparationConfig,
) {
    for member in header.values(&config.relationship_members) {
        if let Some(entry) = entry_for(selected, &root.id, &member) {
            let label = header
                .text(&config.relationship_label)
                .unwrap_or(&root.name);
            entry.relationships.push(label.to_owned());
        }
    }
}

fn add_knowledge(
    selected: &mut BTreeMap<&str, PreparationRoot>,
    root: &RootSource,
    header: &RootHeader<'_>,
    config: &PreparationConfig,
    seen: &BTreeSet<&str>,
    locations: &Locations,
) {
    for line in knowers::entries(header, &config.knowledge) {
        let known_now = match line.since {
            Some(since) => reference_path(&root.id, since)
                .as_deref()
                .and_then(|path| path.to_str())
                .is_some_and(|id| seen.contains(locations.current(id))),
            None => true,
        };
        // A suspicion is not knowing.
        if known_now
            && !line.suspects
            && let Some(entry) = entry_for(selected, &root.id, line.who)
        {
            entry.knows.push(root.name.clone());
        }
    }
    for member in header.values(&config.unaware) {
        if let Some(entry) = entry_for(selected, &root.id, &member) {
            entry.unaware.push(root.name.clone());
        }
    }
}

fn entry_for<'a>(
    selected: &'a mut BTreeMap<&str, PreparationRoot>,
    root: &str,
    reference: &str,
) -> Option<&'a mut PreparationRoot> {
    selected.get_mut(reference_path(root, reference)?.to_str()?)
}
