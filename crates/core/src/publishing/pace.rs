//! The days of the author's calendar and what a week of publishing says about the days ahead, for
//! «Dónde estamos». Plain arithmetic over the days the parts' own files hold: the moment it is and the
//! author's offset from UTC come in as parameters, and nothing here is a judgement. The author chose on
//! 19 December 2026 that this one page shows these figures; no other screen uses them.

use crate::base::calendar::Day;

/// How many days «esta semana» looks back over, today included.
pub(crate) const WEEK_DAYS: i64 = 7;

/// The first day of the week that ends today: «Desde el miércoles 9» when today is Tuesday 15.
#[must_use]
pub fn week_start(today: Day) -> Day {
    today.plus(1 - WEEK_DAYS)
}

/// The parts published in the week that ends today and on how many different days: «8 partes en 5 días».
#[must_use]
pub fn week(published: &[Day], today: Day) -> (u32, u32) {
    came_out(published, week_start(today), today)
}

/// The parts published from `from` to `today` and on how many different days.
#[must_use]
pub fn came_out(published: &[Day], from: Day, today: Day) -> (u32, u32) {
    let mut days: Vec<Day> = published
        .iter()
        .copied()
        .filter(|day| (from..=today).contains(day))
        .collect();
    let parts = days.len();
    days.sort_unstable();
    days.dedup();
    (count(parts), count(days.len()))
}

/// The day the last of `left` parts would come out at the week's pace, `parts` in seven days. Today counts
/// as the first day when nothing came out today yet. None when the week published nothing or nothing is left.
#[must_use]
pub fn forecast(today: Day, left: u32, parts: u32, published_today: bool) -> Option<Day> {
    if left == 0 || parts == 0 {
        return None;
    }
    let days = u64::from(left).saturating_mul(7).div_ceil(u64::from(parts));
    let days = i64::try_from(days).unwrap_or(i64::MAX / 2);
    let first = if published_today {
        today.plus(1)
    } else {
        today
    };
    Some(first.plus(days - 1))
}

/// Where the author stands against her delivery calendar.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Buffer {
    /// Nothing ready ahead and nothing late: «Sin colchón: vas al día».
    OnTime,
    /// This many parts are ready (approved or scheduled) for the days after today.
    Ahead(u32),
    /// This many parts that are not out had their day before today.
    Behind(u32),
}

/// The buffer from the parts not published yet that have a day: each with that day and whether its text is
/// ready (approved or scheduled). A late part says more than a ready one.
#[must_use]
pub fn buffer(planned: &[(Day, bool)], today: Day) -> Buffer {
    let behind = planned.iter().filter(|(day, _)| *day < today).count();
    let ahead = planned
        .iter()
        .filter(|(day, ready)| *ready && *day > today)
        .count();
    match (behind, ahead) {
        (0, 0) => Buffer::OnTime,
        (0, ahead) => Buffer::Ahead(count(ahead)),
        (behind, _) => Buffer::Behind(count(behind)),
    }
}

/// What the calendar plans from today on: how many parts, until which day, and how many a day when every
/// day of that stretch holds the same number.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Rhythm {
    /// The parts planned from today on.
    pub parts: u32,
    /// The last day one of them is planned for.
    pub until: Day,
    /// How many parts each day holds, when every day from the first to the last holds the same.
    pub per_day: Option<u32>,
}

/// The rhythm of the parts planned for today and after. None when none is.
#[must_use]
pub fn rhythm(planned: &[Day], today: Day) -> Option<Rhythm> {
    let mut ahead: Vec<Day> = planned
        .iter()
        .copied()
        .filter(|day| *day >= today)
        .collect();
    ahead.sort_unstable();
    let (first, until) = (*ahead.first()?, *ahead.last()?);
    let span = until.since(first) + 1;
    let per_first = ahead.iter().filter(|day| **day == first).count();
    let even = (0..span).all(|offset| {
        let day = first.plus(offset);
        ahead.iter().filter(|found| **found == day).count() == per_first
    });
    Some(Rhythm {
        parts: count(ahead.len()),
        until,
        per_day: even.then(|| count(per_first)),
    })
}

/// «Unas N palabras»: the usual length of the parts already published, the median of their words rounded to
/// the nearest hundred, and never less than a hundred. None when nothing is published.
#[must_use]
pub fn typical_length(words: &[u32]) -> Option<u32> {
    let mut sorted = words.to_vec();
    sorted.sort_unstable();
    let middle = sorted.len() / 2;
    let median = match sorted.len() {
        0 => return None,
        length if length % 2 == 1 => sorted[middle],
        _ => (sorted[middle - 1] + sorted[middle]).div_ceil(2),
    };
    Some((median.saturating_add(50) / 100 * 100).max(100))
}

fn count(length: usize) -> u32 {
    u32::try_from(length).unwrap_or(u32::MAX)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn day(text: &str) -> Day {
        Day::from_iso(text).unwrap_or(Day::of_moment(0, 0))
    }

    #[test]
    fn the_week_counts_parts_and_days_from_six_days_ago_to_today() {
        let today = day("2026-12-15");
        let published = [
            "2026-12-08", // the day before the week: not counted
            "2026-12-09",
            "2026-12-10",
            "2026-12-11",
            "2026-12-11",
            "2026-12-11",
            "2026-12-12",
            "2026-12-13",
            "2026-12-13",
        ]
        .map(day);
        assert_eq!(week_start(today).iso(), "2026-12-09");
        assert_eq!(week(&published, today), (8, 5));
        assert_eq!(week(&[], today), (0, 0));
    }

    #[test]
    fn a_week_that_crosses_a_month_starts_in_the_month_before() {
        let today = day("2027-01-03");
        assert_eq!(week_start(today).iso(), "2026-12-28");
        let published = ["2026-12-27", "2026-12-28", "2027-01-01"].map(day);
        assert_eq!(week(&published, today), (2, 2));
    }

    #[test]
    fn the_forecast_follows_the_weeks_pace_and_says_nothing_without_one() {
        let today = day("2026-12-15");
        // One a day: the last of three comes out the day after tomorrow, today being the first.
        assert_eq!(
            forecast(today, 3, 7, false).map(Day::iso).as_deref(),
            Some("2026-12-17")
        );
        // Today's already out: the three start tomorrow.
        assert_eq!(
            forecast(today, 3, 7, true).map(Day::iso).as_deref(),
            Some("2026-12-18")
        );
        // Eight a week: 24 left need 21 days.
        assert_eq!(
            forecast(today, 24, 8, false).map(Day::iso).as_deref(),
            Some("2027-01-04")
        );
        assert_eq!(forecast(today, 24, 0, false), None);
        assert_eq!(forecast(today, 0, 8, false), None);
    }

    #[test]
    fn the_buffer_says_on_time_ahead_or_behind() {
        let today = day("2026-12-15");
        let on_time = [(day("2026-12-15"), false), (day("2026-12-16"), false)];
        assert_eq!(buffer(&on_time, today), Buffer::OnTime);
        let ahead = [
            (day("2026-12-15"), true),
            (day("2026-12-16"), true),
            (day("2026-12-17"), true),
            (day("2026-12-18"), false),
        ];
        assert_eq!(buffer(&ahead, today), Buffer::Ahead(2));
        let behind = [
            (day("2026-12-13"), true),
            (day("2026-12-14"), false),
            (day("2026-12-16"), true),
        ];
        assert_eq!(buffer(&behind, today), Buffer::Behind(2));
        assert_eq!(buffer(&[], today), Buffer::OnTime);
    }

    #[test]
    fn the_rhythm_is_a_number_a_day_only_when_every_day_holds_it() {
        let today = day("2026-12-15");
        let daily: Vec<Day> = (0..13).map(|offset| today.plus(offset)).collect();
        assert_eq!(
            rhythm(&daily, today),
            Some(Rhythm {
                parts: 13,
                until: day("2026-12-27"),
                per_day: Some(1)
            })
        );
        let gap = [day("2026-12-16"), day("2026-12-18"), day("2026-12-12")];
        assert_eq!(
            rhythm(&gap, today),
            Some(Rhythm {
                parts: 2,
                until: day("2026-12-18"),
                per_day: None
            })
        );
        assert_eq!(rhythm(&[day("2026-12-01")], today), None);
    }

    #[test]
    fn the_usual_length_is_the_median_to_the_nearest_hundred() {
        assert_eq!(typical_length(&[2_480, 2_610, 2_390]), Some(2_500));
        assert_eq!(typical_length(&[1_240, 1_360]), Some(1_300));
        assert_eq!(typical_length(&[12]), Some(100));
        assert_eq!(typical_length(&[]), None);
    }

    #[test]
    fn a_day_without_its_year_is_the_latest_that_is_not_after_today() {
        let today = day("2027-01-02");
        assert_eq!(
            today.latest_with(12, 30).map(Day::iso).as_deref(),
            Some("2026-12-30")
        );
        assert_eq!(
            today.latest_with(1, 2).map(Day::iso).as_deref(),
            Some("2027-01-02")
        );
        assert_eq!(
            today.latest_with(2, 29).map(Day::iso).as_deref(),
            Some("2024-02-29")
        );
    }
}
