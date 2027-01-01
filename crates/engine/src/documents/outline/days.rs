//! The story's own days, as the text says them: a station's «Cuándo.» line, in its own file or under the outline's
//! heading that names it, or else the first sentence of that section; a unit's own «Cuándo.». And whether a move keeps
//! them in order.

use vivarium_core::{
    ChronologyBreak, Landing, StorySpan, ViewWords, chronology_break, story_days, when_line,
};

use super::stations::{Tree, code};
use super::{OutlineBreak, OutlineMoveCheck};

/// The days a text says a branch happens on: its own «Cuándo.» line, else the «Cuándo.» of the outline's section about
/// it, else what the first paragraph of that section opens with. `before` is the last day read before, for a day
/// written without its year.
pub(crate) fn story_days_of(
    own: Option<&str>,
    section: &[&str],
    words: &ViewWords,
    before: Option<&str>,
) -> Vec<String> {
    let said = |text: &str| story_days(text, &words.months, before);
    let line = |text| when_line(text, words.outline.when_word());
    if let Some(days) = own.and_then(line).map(said).filter(|days| !days.is_empty()) {
        return days;
    }
    if let Some(days) = section
        .iter()
        .find_map(|text| line(text))
        .map(said)
        .filter(|days| !days.is_empty())
    {
        return days;
    }
    section.first().map(|first| said(first)).unwrap_or_default()
}

/// The days of every station, in reading order, each read after the one before it.
pub(super) fn station_days(
    tree: &Tree,
    stations: &[usize],
    sections: &[Vec<&str>],
    words: &ViewWords,
) -> Vec<Option<StorySpan>> {
    let mut last: Option<String> = None;
    stations
        .iter()
        .zip(sections)
        .map(|(&station, section)| {
            let days = story_days_of(
                tree.bodies[station].as_deref(),
                section,
                words,
                last.as_deref(),
            );
            if let Some(day) = days.last() {
                last = Some(day.clone());
            }
            StorySpan::of(&days)
        })
        .collect()
}

/// The days a unit says of itself, in its own «Cuándo.» line.
pub(super) fn own_days(
    tree: &Tree,
    unit: usize,
    words: &ViewWords,
    before: Option<&str>,
) -> Option<StorySpan> {
    let line = |text| when_line(text, words.outline.when_word());
    match tree.bodies[unit].as_deref().and_then(line) {
        Some(when) => StorySpan::of(&story_days(when, &words.months, before)),
        None => {
            let day = tree.starts[unit].clone()?;
            StorySpan::of(&[day])
        }
    }
}

/// Where a moved unit lands, in the tree's terms: the branch it goes into (none at the top) and its place among
/// what that branch holds, counted without it.
pub(crate) struct Placed {
    pub(crate) parent: Option<usize>,
    pub(crate) position: usize,
}

/// What a move says about the chronology, before it is made.
pub(crate) fn landing_check(
    tree: &Tree,
    stations: &[usize],
    spans: &[Option<StorySpan>],
    words: &ViewWords,
    moved: usize,
    placed: &Placed,
) -> OutlineMoveCheck {
    let group = tree.nodes[moved].parent;
    let source = tree.station_of(moved, stations);
    let own = own_days(
        tree,
        moved,
        words,
        source
            .and_then(|at| spans[at].as_ref())
            .map(|span| span.from.as_str()),
    );
    let inherited = source.and_then(|at| lasting(spans, at));
    let days = own.clone().or(inherited);
    let target = placed
        .parent
        .and_then(|parent| tree.station_of(parent, stations));
    let lasts = target.and_then(|at| lasting(spans, at));
    let within = lasts.as_ref();
    let place = target.and_then(|at| spans[at].as_ref());
    let at = insertion(tree, moved, placed);
    let (before, after) = if own.is_some() {
        neighbours(tree, moved, at, words)
    } else {
        (None, None)
    };
    let breaks = chronology_break(Landing {
        moved: days.as_ref(),
        within,
        before: before.as_ref().map(|(_, day)| day.as_str()),
        after: after.as_ref().map(|(_, day)| day.as_str()),
    });
    let neighbour = match breaks {
        Some(ChronologyBreak::BeforePrevious) => before,
        Some(ChronologyBreak::AfterNext) => after,
        _ => None,
    };
    OutlineMoveCheck {
        breaks: breaks.map(said),
        part: code(tree, moved, group),
        from: days.as_ref().map(|span| span.from.clone()),
        to: days.as_ref().map(|span| span.to.clone()),
        place: target.map(|at| tree.nodes[stations[at]].label.clone()),
        place_from: place.map(|span| span.from.clone()),
        place_to: place
            .filter(|span| span.to != span.from)
            .map(|span| span.to.clone()),
        neighbour_day: neighbour.as_ref().map(|(_, day)| day.clone()),
        neighbour: neighbour.map(|(unit, _)| code(tree, unit, tree.nodes[unit].parent)),
    }
}

/// The days a station lasts: the run its text says, or, when it says only the day it starts («desde el domingo 28»),
/// until the next station starts, and with no end for the last one.
fn lasting(spans: &[Option<StorySpan>], at: usize) -> Option<StorySpan> {
    let span = spans.get(at)?.as_ref()?;
    if span.to != span.from {
        return Some(span.clone());
    }
    let next = spans[at + 1..].iter().flatten().next();
    Some(StorySpan {
        from: span.from.clone(),
        to: next.map_or_else(|| LAST_DAY.to_owned(), |next| next.from.clone()),
    })
}

/// A day after every story's: the end of a last station that says only when it starts.
const LAST_DAY: &str = "9999-12-31";

fn said(breaks: ChronologyBreak) -> OutlineBreak {
    match breaks {
        ChronologyBreak::BeforePlace => OutlineBreak::BeforePlace,
        ChronologyBreak::AfterPlace => OutlineBreak::AfterPlace,
        ChronologyBreak::BeforePrevious => OutlineBreak::BeforePrevious,
        ChronologyBreak::AfterNext => OutlineBreak::AfterNext,
    }
}

/// The branch index the moved unit is read just before, in the tree's order, once it lands.
fn insertion(tree: &Tree, moved: usize, placed: &Placed) -> usize {
    let siblings: Vec<usize> = (0..tree.nodes.len())
        .filter(|&at| at != moved && tree.nodes[at].parent == placed.parent)
        .collect();
    if let Some(&next) = siblings.get(placed.position) {
        return next;
    }
    match placed.parent {
        Some(parent) => (parent + 1..tree.nodes.len())
            .find(|&at| !tree.inside(at, parent))
            .unwrap_or(tree.nodes.len()),
        None => tree.nodes.len(),
    }
}

/// A unit with a day of its own, and that day.
type Dated = Option<(usize, String)>;

/// The nearest units before and after `at` that say a day of their own, with the day that touches the moved one.
fn neighbours(tree: &Tree, moved: usize, at: usize, words: &ViewWords) -> (Dated, Dated) {
    let dated = |unit: usize| unit != moved && tree.unit[unit];
    let before = (0..at)
        .rev()
        .filter(|&unit| dated(unit))
        .find_map(|unit| Some((unit, own_days(tree, unit, words, None)?.to)));
    let after = (at..tree.nodes.len())
        .filter(|&unit| dated(unit))
        .find_map(|unit| Some((unit, own_days(tree, unit, words, None)?.from)));
    (before, after)
}
