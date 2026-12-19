//! What the view recognises in the text of `where-we-are.md` (the note the last session closed with) and what
//! it leaves under «Notas», and the pending rows it reads from what the engine already keeps: the decisions
//! the text still contradicts and the threads the story has open.

use std::cmp::Reverse;
use std::path::Path;

use vivarium_core::{CalendarDay as Day, Document, Kit};

use super::{Clock, PendingDecisions, PendingThreads, Read};
use crate::decisions::{PlotDecision, RetiredHit, RetiredPlace};
use crate::index::{ThreadState, Timeline, TimelineThread};
use crate::store::Directory;

/// The file at the root of a work that says where the work stands.
const WHERE_WE_ARE: &str = "where-we-are.md";

/// The text of `where-we-are.md` as it is saved, when the work has one.
pub(super) fn saved(directory: &Directory) -> Option<Document> {
    let source = directory
        .read(Path::new(WHERE_WE_ARE))
        .ok()
        .and_then(|bytes| String::from_utf8(bytes).ok())?;
    Some(Document::parse(source))
}

/// Whether a document of the work is `where-we-are.md`.
pub(super) fn is_where_we_are(document_id: &str) -> bool {
    document_id == WHERE_WE_ARE
}

/// The note the last session closed with (its text after the bold opening, and the day the opening names)
/// and the place of every other block of the text, in order. The note is the newest paragraph that opens in
/// bold with a day, «**13 de diciembre, por la noche.** …», the first in the text when several share it; a
/// day written without its year is the latest that is not after today. An HTML comment is not shown.
pub(super) fn recognised(
    document: &Document,
    months: &[String],
    today: Day,
) -> (Option<(String, Day)>, Vec<usize>) {
    let blocks: Vec<&str> = document
        .blocks()
        .iter()
        .map(|block| document.text_of(block))
        .collect();
    let note = blocks
        .iter()
        .enumerate()
        .filter_map(|(at, text)| {
            let (month, day) = crate::space::lead_day(text.trim_start(), months)?;
            Some((today.latest_with(month, day)?, at, after_lead(text)?))
        })
        .max_by_key(|(day, at, _)| (*day, Reverse(*at)));
    let used = note.as_ref().map(|(_, at, _)| *at);
    let notes = blocks
        .iter()
        .enumerate()
        .filter(|(at, text)| Some(*at) != used && !is_comment(text))
        .map(|(at, _)| at)
        .collect();
    (note.map(|(day, _, text)| (text, day)), notes)
}

/// A paragraph after its bold opening, on one line.
fn after_lead(text: &str) -> Option<String> {
    let rest = text.trim_start().strip_prefix("**")?;
    let after = &rest[rest.find("**")? + 2..];
    let line = after.split_whitespace().collect::<Vec<_>>().join(" ");
    (!line.is_empty()).then_some(line)
}

fn is_comment(text: &str) -> bool {
    let text = text.trim();
    text.is_empty() || (text.starts_with("<!--") && text.ends_with("-->"))
}

/// «Decisiones por llevar al texto»: the decisions that are watched and whose old version some place of the
/// work still tells, the way the Cuaderno marks them «Por llevar al texto». The row names the newest of
/// them and the first place that still tells what it replaced.
pub(super) fn pending_decisions(
    directory: &Directory,
    kit: &Kit,
    clock: &Clock<'_>,
) -> Option<PendingDecisions> {
    let config = crate::kit::decisions(kit)?;
    let places = crate::decisions::everywhere(directory, kit, &config);
    let mut pending: Vec<(Option<Day>, &PlotDecision, RetiredPlace)> = Vec::new();
    let decisions = crate::decisions::plot_decisions(directory, &config);
    for decision in decisions
        .iter()
        .filter(|decision| !decision.retired && !decision.retired_phrases.is_empty())
    {
        if let Some(place) = telling(&places, decision).into_iter().next() {
            let day = decision.decided_on.as_deref().and_then(Day::from_iso);
            pending.push((day, decision, place));
        }
    }
    let count = u32::try_from(pending.len()).unwrap_or(u32::MAX);
    pending.sort_by_key(|entry| Reverse(entry.0));
    let (day, decision, place) = pending.into_iter().next()?;
    Some(PendingDecisions {
        count,
        decision_id: decision.id.clone(),
        place,
        decided: day.map(|day| clock.day(day)),
    })
}

/// The places that tell one of the decision's own phrases, with only those sentences; never its own file.
fn telling(places: &[RetiredPlace], decision: &PlotDecision) -> Vec<RetiredPlace> {
    let own: Vec<String> = decision
        .retired_phrases
        .iter()
        .map(|phrase| phrase.to_lowercase())
        .collect();
    places
        .iter()
        .filter(|place| place.id != decision.id)
        .filter_map(|place| {
            let hits: Vec<RetiredHit> = place
                .hits
                .iter()
                .filter(|hit| own.contains(&hit.phrase.to_lowercase()))
                .cloned()
                .collect();
            (!hits.is_empty()).then(|| RetiredPlace {
                hits,
                ..place.clone()
            })
        })
        .collect()
}

/// «Hilos que se abrieron»: how many threads the story has open, and the one planted last, with the part it was
/// planted in named in short («2 (I)»).
pub(super) fn newest_thread(timeline: &Timeline, read: &Read) -> Option<PendingThreads> {
    let open: Vec<&TimelineThread> = timeline
        .threads
        .iter()
        .filter(|thread| thread.state == ThreadState::Open)
        .collect();
    let (_, newest) = open
        .iter()
        .enumerate()
        .max_by_key(|(at, thread)| (thread.start, *at))?;
    let planted = newest
        .start
        .and_then(|at| timeline.parts.get(at))
        .and_then(|part| read.nodes.iter().position(|node| node.id == part.id))
        .map(|at| read.name(at));
    Some(PendingThreads {
        count: u32::try_from(open.len()).unwrap_or(u32::MAX),
        root_id: newest.root.id.clone(),
        name: newest.root.name.clone(),
        planted_in: planted.or_else(|| newest.planted_in.clone()),
    })
}
