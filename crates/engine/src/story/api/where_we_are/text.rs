//! What the view recognises in the text of `where-we-are.md` (the note the last session closed with) and what
//! it leaves under «Notas», and the pending rows it reads from what the engine already keeps: the decisions
//! the text still contradicts and the threads the story has open.

use std::cmp::Reverse;

use vivarium_core::{CalendarDay as Day, Kit};

use crate::notebook::decisions::{self, PlotDecision, Recorded, RetiredPlace};
use crate::store::Directory;
use crate::story::index::{ThreadState, Timeline, TimelineThread};
use crate::story::where_we_are::text::telling;
use crate::story::where_we_are::{Clock, PendingDecisions, PendingThreads, Read};

/// «Decisiones por llevar al texto»: the decisions that are watched and whose old version some place of the
/// work still tells, the way the Cuaderno marks them «Por llevar al texto». The row names the newest of
/// them and the first place that still tells what it replaced.
pub(super) fn pending_decisions(
    directory: &Directory,
    kit: &Kit,
    clock: &Clock<'_>,
    recorded: &Recorded,
) -> Option<PendingDecisions> {
    let places = decisions::everywhere(directory, kit, recorded);
    let mut pending: Vec<(Option<Day>, &PlotDecision, RetiredPlace)> = Vec::new();
    let decisions = recorded.decisions();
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
