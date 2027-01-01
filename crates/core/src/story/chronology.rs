//! Whether moving a branch to another place of the reading order breaks the story's chronology (P19, Tablero: «al
//! arrastrar una parte, Vivarium avisa si rompe la cronología»). Only days the text already says count: a branch, a
//! place or a neighbour with no day says nothing, and nothing is guessed.

use crate::story::when_day::day_number;

/// The story days a branch or a place takes, as `YYYY-MM-DD`: one day, or a run from `from` to `to`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StorySpan {
    /// The first day.
    pub from: String,
    /// The last day: `from` again for a single day.
    pub to: String,
}

impl StorySpan {
    /// The span of the days a text says: from the first to the last.
    #[must_use]
    pub fn of(days: &[String]) -> Option<Self> {
        Some(Self {
            from: days.first()?.clone(),
            to: days.last()?.clone(),
        })
    }

    fn numbers(&self) -> Option<(i64, i64)> {
        let from = day_number(&self.from)?;
        let to = day_number(&self.to)?;
        Some((from.min(to), from.max(to)))
    }
}

/// Where a moved branch would land, on the story's calendar.
#[derive(Debug, Clone, Copy)]
pub struct Landing<'a> {
    /// The days the branch that moves takes.
    pub moved: Option<&'a StorySpan>,
    /// The days of the place it lands in (its episode), when they are known.
    pub within: Option<&'a StorySpan>,
    /// The last day a branch before it in reading order says of itself.
    pub before: Option<&'a str>,
    /// The first day a branch after it in reading order says of itself.
    pub after: Option<&'a str>,
}

/// How a move breaks the chronology.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ChronologyBreak {
    /// Its days are all before the days of the place it lands in.
    BeforePlace,
    /// Its days are all after the days of the place it lands in.
    AfterPlace,
    /// It would be read after a branch that happens later.
    BeforePrevious,
    /// It would be read before a branch that happens earlier.
    AfterNext,
}

/// Whether the landing breaks the chronology, and how; none when the days that would say so are not known.
#[must_use]
pub fn chronology_break(landing: Landing<'_>) -> Option<ChronologyBreak> {
    let (from, to) = landing.moved?.numbers()?;
    if let Some((start, end)) = landing.within.and_then(StorySpan::numbers) {
        if to < start {
            return Some(ChronologyBreak::BeforePlace);
        }
        if from > end {
            return Some(ChronologyBreak::AfterPlace);
        }
    }
    if landing
        .before
        .and_then(day_number)
        .is_some_and(|before| before > from)
    {
        return Some(ChronologyBreak::BeforePrevious);
    }
    if landing
        .after
        .and_then(day_number)
        .is_some_and(|after| after < to)
    {
        return Some(ChronologyBreak::AfterNext);
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    fn span(from: &str, to: &str) -> StorySpan {
        StorySpan {
            from: from.to_owned(),
            to: to.to_owned(),
        }
    }

    #[test]
    fn a_part_that_lands_in_an_episode_whose_days_it_does_not_share_breaks_the_chronology() {
        let part = span("1986-10-03", "1986-10-03");
        let later = span("1986-10-11", "1986-10-12");
        let earlier = span("1986-09-28", "1986-09-30");
        let same = span("1986-10-01", "1986-10-05");
        let landing = |within| Landing {
            moved: Some(&part),
            within: Some(within),
            before: None,
            after: None,
        };
        assert_eq!(
            chronology_break(landing(&later)),
            Some(ChronologyBreak::BeforePlace)
        );
        assert_eq!(
            chronology_break(landing(&earlier)),
            Some(ChronologyBreak::AfterPlace)
        );
        assert_eq!(chronology_break(landing(&same)), None);
    }

    #[test]
    fn a_part_read_after_one_that_happens_later_or_before_one_that_happens_earlier_breaks_it() {
        let part = span("1986-10-05", "1986-10-05");
        let landing = |before, after| Landing {
            moved: Some(&part),
            within: None,
            before,
            after,
        };
        assert_eq!(
            chronology_break(landing(Some("1986-10-07"), None)),
            Some(ChronologyBreak::BeforePrevious)
        );
        assert_eq!(
            chronology_break(landing(None, Some("1986-10-04"))),
            Some(ChronologyBreak::AfterNext)
        );
        assert_eq!(
            chronology_break(landing(Some("1986-10-05"), Some("1986-10-05"))),
            None,
            "the same day keeps the order"
        );
    }

    #[test]
    fn nothing_is_said_when_the_days_that_would_say_it_are_not_known() {
        let place = span("1986-10-11", "1986-10-12");
        assert_eq!(
            chronology_break(Landing {
                moved: None,
                within: Some(&place),
                before: Some("1986-12-01"),
                after: None,
            }),
            None
        );
        let part = span("1986-10-05", "1986-10-05");
        assert_eq!(
            chronology_break(Landing {
                moved: Some(&part),
                within: None,
                before: None,
                after: None,
            }),
            None
        );
        let unreadable = span("el lunes", "el martes");
        assert_eq!(
            chronology_break(Landing {
                moved: Some(&unreadable),
                within: Some(&place),
                before: None,
                after: None,
            }),
            None
        );
    }
}
