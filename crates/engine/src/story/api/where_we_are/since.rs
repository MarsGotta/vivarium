//! «Desde el miércoles 9»: what came out and what was decided in the week that ends today, newest first. A
//! part's day is the one its own file says it was published; a decision's is the one its entry says.

use std::collections::BTreeMap;
use std::ops::RangeInclusive;

use serde::Serialize;
use ts_rs::TS;
use vivarium_core::{CalendarDay as Day, Told};

use super::Since;
use crate::kit::payload::TypeInfo;
use crate::notebook::decisions::PlotDecision;
use crate::story::where_we_are::{Clock, Read, WhereDay};
use crate::tree;

/// A branch that holds a plan, as a line names it: «el episodio 4».
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct Opening {
    pub level: TypeInfo,
    /// Its number as written, when its type numbers.
    pub number: Option<String>,
    /// The title the author gave it.
    pub title: Option<String>,
}

/// One line of the week, with its day.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(
    tag = "kind",
    rename_all = "camelCase",
    rename_all_fields = "camelCase"
)]
pub enum SinceItem {
    /// The parts that came out on a day.
    Published {
        day: WhereDay,
        names: Vec<String>,
        /// Who tells them, when one tells them all.
        point_of_view: Option<String>,
        /// The branch with a plan whose first part came out that day: «empieza el episodio 4».
        opens: Option<Opening>,
        /// For a day with one part that had a day planned: how many days before it the part came out
        /// (after it, when negative).
        early: Option<i32>,
    },
    /// A branch with a plan whose last part came out that day: «Episodio 3 cerrado».
    Completed {
        day: WhereDay,
        branch: Opening,
        /// The part it closed with.
        last: String,
    },
    /// A decision the author recorded with that day.
    Decided {
        day: WhereDay,
        title: String,
        /// Who decided it, when the entry says; with several, when they all say the same.
        by: Option<String>,
        /// What each one decided, when several of that day begin with the same words and share the title.
        each: Vec<String>,
    },
}

/// The lines of the window that ends today, newest day first; on one day, what was decided, then what came out, then what closed.
pub(super) fn since(read: &Read, decided: &[PlotDecision], from: Day, clock: &Clock<'_>) -> Since {
    let window = from..=clock.today;
    let mut dated: Vec<(Day, u8, SinceItem)> = decisions(decided, &window, clock);
    let mut days: Vec<Day> = read
        .published_days()
        .into_iter()
        .filter(|day| window.contains(day))
        .collect();
    days.sort_unstable();
    days.dedup();
    dated.extend(
        days.into_iter()
            .map(|day| (day, 1, published(read, day, clock))),
    );
    dated.extend(
        read.holders()
            .into_iter()
            .filter_map(|holder| completed(read, holder, &window, clock)),
    );
    dated.sort_by(|a, b| b.0.cmp(&a.0).then(a.1.cmp(&b.1)));
    Since {
        from: clock.day(from),
        items: dated.into_iter().map(|(_, _, item)| item).collect(),
    }
}

/// The decisions of the window, day by day; those of a day that begin with the same words share one line.
fn decisions(
    decided: &[PlotDecision],
    window: &RangeInclusive<Day>,
    clock: &Clock<'_>,
) -> Vec<(Day, u8, SinceItem)> {
    let mut days: BTreeMap<Day, Vec<&PlotDecision>> = BTreeMap::new();
    for decision in decided {
        let day = decision.decided_on.as_deref().and_then(Day::from_iso);
        if let Some(day) = day.filter(|day| window.contains(day)) {
            days.entry(day).or_default().push(decision);
        }
    }
    days.into_iter()
        .flat_map(|(day, mut decisions)| {
            // By their files, which are numbered when several were brought in with one title.
            decisions.sort_by(|left, right| left.id.cmp(&right.id));
            told(&decisions, &clock.day(day))
                .into_iter()
                .map(move |item| (day, 0, item))
        })
        .collect()
}

fn told(decisions: &[&PlotDecision], day: &WhereDay) -> Vec<SinceItem> {
    let entries: Vec<Told<'_>> = decisions
        .iter()
        .map(|decision| Told {
            title: &decision.name,
            text: &decision.text,
        })
        .collect();
    vivarium_core::told_together(&entries)
        .into_iter()
        .map(|group| {
            let who = |at: &usize| decisions[*at].decided_by.as_ref();
            let by = group.entries.first().and_then(who);
            SinceItem::Decided {
                day: day.clone(),
                title: group.title,
                by: by
                    .filter(|by| group.entries.iter().all(|at| who(at) == Some(*by)))
                    .cloned(),
                each: group.each,
            }
        })
        .collect()
}

fn published(read: &Read, day: Day, clock: &Clock<'_>) -> SinceItem {
    let parts: Vec<usize> = read
        .units
        .iter()
        .copied()
        .filter(|&at| read.published_on(at) == Some(day))
        .collect();
    let first = parts.first().and_then(|&at| read.teller(at));
    let point_of_view = first
        .filter(|teller| parts.iter().all(|&at| read.teller(at) == Some(*teller)))
        .map(str::to_owned);
    let early = match parts.as_slice() {
        [at] => read
            .planned(*at)
            .and_then(|planned| i32::try_from(planned.since(day)).ok()),
        _ => None,
    };
    SinceItem::Published {
        day: clock.day(day),
        names: parts.iter().map(|&at| read.name(at)).collect(),
        point_of_view,
        opens: parts.iter().find_map(|&at| opening_of(read, at)),
        early,
    }
}

/// The units a branch with a plan holds, in order.
fn inside(read: &Read, holder: usize) -> Vec<usize> {
    read.units
        .iter()
        .copied()
        .filter(|&at| tree::plan_of(&read.nodes, at) == Some(holder))
        .collect()
}

/// The branch with a plan the part is the first of.
fn opening_of(read: &Read, at: usize) -> Option<Opening> {
    let holder = tree::plan_of(&read.nodes, at)?;
    (inside(read, holder).first() == Some(&at)).then(|| opening(read, holder))
}

fn opening(read: &Read, holder: usize) -> Opening {
    let node = &read.nodes[holder];
    Opening {
        level: TypeInfo::from(&node.level),
        number: node.number_text(),
        title: node.title.clone(),
    }
}

/// A branch with a plan whose last part came out in the week.
fn completed(
    read: &Read,
    holder: usize,
    window: &RangeInclusive<Day>,
    clock: &Clock<'_>,
) -> Option<(Day, u8, SinceItem)> {
    if !read.complete(holder) {
        return None;
    }
    let (day, last) = inside(read, holder)
        .into_iter()
        .filter_map(|at| Some((read.published_on(at)?, at)))
        .max()?;
    window.contains(&day).then(|| {
        let item = SinceItem::Completed {
            day: clock.day(day),
            branch: opening(read, holder),
            last: read.name(last),
        };
        (day, 2, item)
    })
}
