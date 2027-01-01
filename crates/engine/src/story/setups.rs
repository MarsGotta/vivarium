//! Setups and payoffs: where the story plants a thread, an object or a promise and where it pays it
//! back, with the quote and the place of the scene a gap stands in. Read from the roots that track
//! return and the scenes of the parts; nothing is cached and nothing is written.

use std::collections::BTreeSet;

use serde::Serialize;
use ts_rs::TS;
use vivarium_core::{
    RootHeader, SetupFinding, SetupGap, SetupSpot, Standing, normalize_name, setup_findings, split,
};

use crate::kit::payload::RootType;
use crate::kit::{StoryConfig, story};
use crate::roots::payload::RootSummary;
use crate::roots::{RootNames, root_sources};
use crate::store::Directory;
use crate::text::scenes::{PartRecord, read_parts};
use crate::tree::opened::OpenedWork;

/// What is wrong with a setup or a payoff.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub enum SetupKind {
    /// It pays off in a scene and nothing planted it before.
    PaidWithoutSetup,
    /// It was planted in a scene and has not come back, with parts told after it.
    PlantedNotPaid,
}

/// One gap, with the scene it stands in.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct SetupItem {
    pub kind: SetupKind,
    /// The thread, object or promise.
    pub root_id: String,
    pub name: String,
    pub type_id: String,
    /// The part and the scene it stands in.
    pub branch_id: String,
    pub part_label: String,
    pub scene_index: u32,
    pub scene_id: Option<String>,
    /// Where the scene happens, as the author said.
    pub place: Option<String>,
    /// The sentence where the root is named in that scene.
    pub quote: String,
}

/// The setups and payoffs of the work that are worth saying.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct StorySetups {
    /// Whether the work's kit tracks what the story plants.
    pub supported: bool,
    pub items: Vec<SetupItem>,
}

pub(crate) fn declarations(config: &ts_rs::Config) -> [String; 3] {
    [
        SetupKind::decl(config),
        SetupItem::decl(config),
        StorySetups::decl(config),
    ]
}

fn standing(state: Option<&str>, config: &StoryConfig) -> Standing {
    let Some(state) = state.map(normalize_name) else {
        return Standing::Open;
    };
    let says = |words: &[String]| words.iter().any(|word| normalize_name(word) == state);
    if says(&config.states.closed) {
        Standing::Paid
    } else if says(&config.states.abandoned) {
        Standing::Abandoned
    } else {
        Standing::Open
    }
}

/// A root that tracks return.
struct Tracked {
    /// Where the author says it stands.
    standing: Standing,
    root: RootSummary,
    /// The files its own text links to.
    linked: BTreeSet<String>,
}

impl Tracked {
    /// Whether its own text links a part other than `spot`: the author says it is told there too, with other words.
    fn told_beyond(&self, spot: &SetupSpot, records: &[PartRecord]) -> bool {
        records
            .iter()
            .enumerate()
            .any(|(part, record)| part != spot.part && self.linked.contains(&record.branch_id))
    }
}

/// The roots that track return.
fn tracked_roots(work: &Directory, config: &StoryConfig, types: &[RootType]) -> Vec<Tracked> {
    let tracked: Vec<&str> = types
        .iter()
        .filter(|kind| kind.tracks_return)
        .map(|kind| kind.id.as_str())
        .collect();
    root_sources(work)
        .into_iter()
        .filter_map(|source| {
            let header = RootHeader::read(split(source.seen()).front)?;
            let summary = source.summary(&header);
            let wanted = !summary.deprecated
                && !summary.malformed
                && tracked.contains(&summary.type_id.as_str());
            let state = header.text(&config.thread_state).map(str::trim);
            wanted.then(|| Tracked {
                standing: standing(state, config),
                root: summary,
                linked: source.linked_files(),
            })
        })
        .collect()
}

/// Where each root is named: the scenes of the parts, in the order they are told.
fn spots_of(records: &[PartRecord], names: &RootNames, roots: &[Tracked]) -> Vec<Vec<SetupSpot>> {
    let mut spots: Vec<Vec<SetupSpot>> = vec![Vec::new(); roots.len()];
    for (part, record) in records.iter().enumerate() {
        for (scene, record_scene) in record.scenes.iter().enumerate() {
            for hit in names.appearances(&record_scene.text) {
                if let Some(at) = roots.iter().position(|tracked| tracked.root.id == hit.root) {
                    spots[at].push(SetupSpot { part, scene });
                }
            }
        }
    }
    spots
}

/// A finding with the quote and the place of its scene; none when the scene is no longer there.
fn item_of(
    finding: &SetupFinding,
    root: &RootSummary,
    records: &[PartRecord],
    names: &RootNames,
) -> Option<SetupItem> {
    let record = records.get(finding.at.part)?;
    let scene = record.scenes.get(finding.at.scene)?;
    let quote = names
        .appearances(&scene.text)
        .into_iter()
        .find(|hit| hit.root == root.id)
        .map(|hit| hit.sentence.to_owned())?;
    Some(SetupItem {
        kind: match finding.gap {
            SetupGap::PaidWithoutSetup => SetupKind::PaidWithoutSetup,
            SetupGap::PlantedNotPaid => SetupKind::PlantedNotPaid,
        },
        root_id: root.id.clone(),
        name: root.name.clone(),
        type_id: root.type_id.clone(),
        branch_id: record.branch_id.clone(),
        part_label: record.label.clone(),
        scene_index: scene.info.index,
        scene_id: scene.info.id.clone(),
        place: scene.info.place.clone(),
        quote,
    })
}

/// What the work plants and does not pay, and pays without planting.
#[must_use]
pub(crate) fn read(work: &OpenedWork<'_>, types: &[RootType]) -> StorySetups {
    let Some(config) = story(work.kit()) else {
        return StorySetups {
            supported: false,
            items: Vec::new(),
        };
    };
    let roots = tracked_roots(work.directory(), &config, types);
    let names = RootNames::from_roots(roots.iter().map(|tracked| tracked.root.clone()).collect());
    let records = read_parts(work);
    let tracked: Vec<_> = roots
        .iter()
        .zip(spots_of(&records, &names, &roots))
        .map(|(tracked, spots)| (tracked.standing, spots))
        .collect();
    let items = setup_findings(&tracked, records.len())
        .iter()
        .filter(|finding| !roots[finding.root].told_beyond(&finding.at, &records))
        .filter_map(|finding| item_of(finding, &roots[finding.root].root, &records, &names))
        .collect();
    StorySetups {
        supported: true,
        items,
    }
}
