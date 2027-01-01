//! The lines under the Recorrido's stations: one per root of the kit's line types (threads and characters in a serial,
//! motifs in a book of poems). A line appears at a station where the outline's section about it or its own plan names
//! the root (a strong mark), or where only the text of its units does (a light one); what the outline keeps for the
//! end about a root is a key at the last station, and a turning point a reading rule names is a key at its part's station.

use std::collections::BTreeSet;

use vivarium_core::{KeptLine, MentionNames, ThreadEntry, TurningLine, ViewBlock};

use super::stations::Tree;
use super::{OutlineLine, OutlineMark};
use crate::kit::OutlineConfig;
use crate::roots::payload::RootCatalogue;

/// How many lines are drawn until the author chooses others (DocEscaleta: «Hilos que se ven · 4»).
const SHOWN: usize = 4;

/// The kit's word for «every root type»: a tree whose roots are its own says so.
const EVERY: &str = "*";

/// What the lines are read from.
pub(super) struct LineSource<'a> {
    pub(super) catalogue: &'a RootCatalogue,
    pub(super) config: &'a OutlineConfig,
    pub(super) names: &'a MentionNames,
    pub(super) blocks: &'a [ViewBlock],
    pub(super) section_of: &'a [Option<usize>],
    pub(super) kept: &'a [KeptLine],
    pub(super) turns: &'a [TurningLine],
    pub(super) threads: &'a [ThreadEntry],
    /// What the outline says each station tells, for the key moment of a thread.
    pub(super) summaries: &'a dyn Fn(usize) -> String,
    pub(super) tree: &'a Tree,
    pub(super) stations: &'a [usize],
    pub(super) units: &'a [Vec<usize>],
    /// The roots each unit's line in the outline names.
    pub(super) unit_roots: &'a dyn Fn(usize) -> Vec<String>,
}

/// The lines, in the order the outline first names them, and where each appears at every station.
pub(super) fn read(source: &LineSource<'_>) -> (Vec<OutlineLine>, Vec<Vec<OutlineMark>>) {
    let roots = ordered(source);
    let mut marks: Vec<Vec<OutlineMark>> = source
        .stations
        .iter()
        .enumerate()
        .map(|(at, &station)| station_marks(source, &roots, at, station))
        .collect();
    keys(source, &roots, &mut marks);
    turning_keys(source, &roots, &mut marks);
    let placed = placed(source, &roots, &mut marks);
    let appears = |line: usize| {
        marks
            .iter()
            .flatten()
            .any(|mark| mark.line as usize == line)
    };
    let mut shown = 0;
    let lines = roots
        .iter()
        .enumerate()
        .map(|(at, (root, name, kind))| {
            let drawn = (shown < SHOWN && appears(at)) || placed.contains(&at);
            shown += usize::from(drawn);
            OutlineLine {
                root: root.clone(),
                name: name.clone(),
                kind: kind.clone(),
                tone: tone(at),
                shown: drawn,
            }
        })
        .collect();
    (lines, marks)
}

fn tone(at: usize) -> u8 {
    u8::try_from(at % 4 + 1).unwrap_or(1)
}

/// The roots of the line types, those the outline names first, in the order it names them.
fn ordered(source: &LineSource<'_>) -> Vec<(String, String, String)> {
    let every = source.config.line_types.iter().any(|kind| kind == EVERY);
    let kinds: Vec<(&str, String)> = source
        .catalogue
        .types
        .iter()
        .filter(|kind| every || source.config.line_types.contains(&kind.id))
        .map(|kind| (kind.id.as_str(), kind.label.to_lowercase()))
        .collect();
    let mut roots: Vec<(String, String, String)> = source
        .catalogue
        .roots
        .iter()
        .filter(|root| !root.malformed && !root.deprecated)
        .filter_map(|root| {
            let kind = kinds.iter().find(|(id, _)| *id == root.type_id)?;
            Some((root.id.clone(), root.name.clone(), kind.1.clone()))
        })
        .collect();
    let mut named: Vec<String> = Vec::new();
    for block in source.blocks {
        for root in named_in(source.names, &block.text) {
            if !named.contains(&root) {
                named.push(root);
            }
        }
    }
    let place = |id: &str| {
        named
            .iter()
            .position(|root| root == id)
            .unwrap_or(usize::MAX)
    };
    roots.sort_by_key(|(id, _, _)| place(id));
    roots
}

fn named_in(names: &MentionNames, text: &str) -> Vec<String> {
    let mut found: Vec<String> = Vec::new();
    for hit in names.appearances(text) {
        if !found.iter().any(|root| root == hit.root) {
            found.push(hit.root.to_owned());
        }
    }
    found
}

/// Where the lines appear at one station.
fn station_marks(
    source: &LineSource<'_>,
    roots: &[(String, String, String)],
    at: usize,
    station: usize,
) -> Vec<OutlineMark> {
    let mut strong: BTreeSet<String> = source
        .blocks
        .iter()
        .zip(source.section_of)
        .filter(|(_, section)| **section == Some(station))
        .flat_map(|(block, _)| named_in(source.names, &block.text))
        .collect();
    if let Some(body) = source.tree.bodies[station].as_deref() {
        strong.extend(named_in(source.names, body));
    }
    let mut light: BTreeSet<String> = BTreeSet::new();
    for &unit in &source.units[at] {
        light.extend((source.unit_roots)(unit));
        if let Some(body) = source.tree.bodies[unit].as_deref() {
            light.extend(named_in(source.names, body));
        }
    }
    if source.config.line_types.iter().any(|kind| kind == EVERY) {
        // The full mark is where the reader learns the root; anywhere else it only comes up.
        light.append(&mut strong);
        strong.extend(explained_in(source, station, at));
    }
    roots
        .iter()
        .enumerate()
        .filter_map(|(line, (root, _, _))| {
            let strength = if strong.contains(root) {
                2
            } else if light.contains(root) {
                1
            } else {
                return None;
            };
            Some(OutlineMark {
                line: u32::try_from(line).ok()?,
                strength,
                key: None,
                turning: false,
            })
        })
        .collect()
}

/// The roots the reader learns inside a station.
fn explained_in<'a>(
    source: &'a LineSource<'a>,
    station: usize,
    at: usize,
) -> impl Iterator<Item = String> + 'a {
    let inside = &source.units[at];
    source
        .tree
        .explained
        .iter()
        .filter(move |(_, branch)| *branch == station || inside.contains(branch))
        .map(|(root, _)| root.clone())
}

/// What the outline keeps for the end about a line's root: a key at the last station.
fn keys(
    source: &LineSource<'_>,
    roots: &[(String, String, String)],
    marks: &mut [Vec<OutlineMark>],
) {
    let Some(last) = marks.last_mut() else {
        return;
    };
    for kept in source.kept {
        for root in &kept.roots {
            let Some(line) = roots.iter().position(|(id, _, _)| id == root) else {
                continue;
            };
            let Ok(line) = u32::try_from(line) else {
                continue;
            };
            match last.iter_mut().find(|mark| mark.line == line) {
                Some(mark) => mark.key = Some(kept.text.clone()),
                None => last.push(OutlineMark {
                    line,
                    strength: 2,
                    key: Some(kept.text.clone()),
                    turning: false,
                }),
            }
        }
    }
    last.sort_by_key(|mark| mark.line);
}

/// What the author placed herself wins over what the text only mentions, at the stations she named. The lines she
/// placed, by their place.
fn placed(
    source: &LineSource<'_>,
    roots: &[(String, String, String)],
    marks: &mut [Vec<OutlineMark>],
) -> BTreeSet<usize> {
    let mut found = BTreeSet::new();
    for thread in source.threads {
        let Some(line) = roots.iter().position(|(_, name, _)| *name == thread.name) else {
            continue;
        };
        found.insert(line);
        for at in &thread.marks {
            let Some(station) = source.tree.station_of(at.target, source.stations) else {
                continue;
            };
            let (Some(cell), Ok(index)) = (marks.get_mut(station), u32::try_from(line)) else {
                continue;
            };
            let key = (at.strength == 3).then(|| (source.summaries)(source.stations[station]));
            let mark = OutlineMark {
                line: index,
                strength: at.strength.min(2),
                turning: key.is_some(),
                key,
            };
            cell.retain(|known| known.line != index);
            cell.push(mark);
            cell.sort_by_key(|mark| mark.line);
        }
    }
    found
}

/// A turning point a reading rule names: a key at the station of the part it names, for each line it is about. A cell
/// that already has a key for what is kept for the end keeps it.
fn turning_keys(
    source: &LineSource<'_>,
    roots: &[(String, String, String)],
    marks: &mut [Vec<OutlineMark>],
) {
    for turn in source.turns {
        let Some(at) = source.tree.station_of(turn.target, source.stations) else {
            continue;
        };
        let Some(station) = marks.get_mut(at) else {
            continue;
        };
        for root in &turn.roots {
            let Some(line) = roots
                .iter()
                .position(|(id, _, _)| id == root)
                .and_then(|line| u32::try_from(line).ok())
            else {
                continue;
            };
            match station.iter_mut().find(|mark| mark.line == line) {
                Some(mark) if mark.key.is_none() => {
                    mark.key = Some(turn.text.clone());
                    mark.turning = true;
                }
                Some(_) => {}
                None => station.push(OutlineMark {
                    line,
                    strength: 2,
                    key: Some(turn.text.clone()),
                    turning: true,
                }),
            }
        }
        station.sort_by_key(|mark| mark.line);
    }
}
