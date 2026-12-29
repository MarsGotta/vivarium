//! The days of the author's calendar and what a week of publishing says about the days ahead, for
//! «Dónde estamos». Plain arithmetic over the days the parts' own files hold: the moment it is and the
//! author's offset from UTC come in as parameters, and nothing here is a judgement. The author chose on
//! 19 December 2026 that this one page shows these figures; no other screen uses them.

/// How many days «esta semana» looks back over, today included.
pub const WEEK_DAYS: i64 = 7;

/// A day of the calendar, counted in days since 1970-01-01.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Day(i64);

impl Day {
    /// The day a file writes as `YYYY-MM-DD` (anything after the tenth character is not read), when it
    /// is a day of the calendar.
    #[must_use]
    pub fn from_iso(text: &str) -> Option<Day> {
        let text = text.trim().get(..10)?;
        let bytes = text.as_bytes();
        if bytes[4] != b'-' || bytes[7] != b'-' {
            return None;
        }
        let year: i64 = text[..4].parse().ok()?;
        let month: i64 = text[5..7].parse().ok()?;
        let day: i64 = text[8..10].parse().ok()?;
        Day::from_civil(year, month, day)
    }

    /// The day of a calendar date, when it is one.
    #[must_use]
    pub fn from_civil(year: i64, month: i64, day: i64) -> Option<Day> {
        ((1..=12).contains(&month) && (1..=days_in_month(year, month)).contains(&day))
            .then(|| Day(days_from_civil(year, month, day)))
    }

    /// The day it is at `seconds` since 1970 (UTC) for someone `offset` seconds east of UTC.
    #[must_use]
    pub fn of_moment(seconds: i64, offset: i32) -> Day {
        Day((seconds + i64::from(offset)).div_euclid(86_400))
    }

    /// As a file writes it: `2026-12-15`.
    #[must_use]
    pub fn iso(self) -> String {
        let (year, month, day) = civil_from_days(self.0);
        format!("{year:04}-{month:02}-{day:02}")
    }

    /// The year, the month (1 to 12) and the day of the month.
    #[must_use]
    pub fn civil(self) -> (i64, u32, u32) {
        let (year, month, day) = civil_from_days(self.0);
        (
            year,
            u32::try_from(month).unwrap_or(1),
            u32::try_from(day).unwrap_or(1),
        )
    }

    /// The first day of its month.
    #[must_use]
    pub fn first_of_month(self) -> Day {
        let (_, _, day) = self.civil();
        self.plus(1 - i64::from(day))
    }

    /// The day of the week, Sunday first (0) as the interface's names are listed.
    #[must_use]
    pub fn weekday(self) -> u8 {
        // 1970-01-01 was a Thursday.
        u8::try_from((self.0 + 4).rem_euclid(7)).unwrap_or(0)
    }

    /// The day `days` later (earlier when negative).
    #[must_use]
    pub fn plus(self, days: i64) -> Day {
        Day(self.0 + days)
    }

    /// How many days `earlier` comes before this one.
    #[must_use]
    pub fn since(self, earlier: Day) -> i64 {
        self.0 - earlier.0
    }

    /// The latest day with `month` and `day` that is not after this one: a day a text writes without its
    /// year. None when no year has it (the 30th of February).
    #[must_use]
    pub fn latest_with(self, month: u32, day: u32) -> Option<Day> {
        let (year, _, _) = self.civil();
        let (month, day) = (i64::from(month), i64::from(day));
        (0..=8)
            .filter_map(|back| Day::from_civil(year - back, month, day))
            .find(|found| *found <= self)
    }
}

/// The hour and minute it is at `seconds` since 1970 (UTC) for someone `offset` seconds east of UTC.
#[must_use]
pub fn clock_time(seconds: i64, offset: i32) -> (u32, u32) {
    let minutes = (seconds + i64::from(offset)).rem_euclid(86_400) / 60;
    (
        u32::try_from(minutes / 60).unwrap_or(0),
        u32::try_from(minutes % 60).unwrap_or(0),
    )
}

/// `seconds` since 1970 (UTC) as an ISO 8601 instant written `offset` seconds east of UTC. Its first ten
/// characters are the day on the calendar of whoever lives there: `2026-12-12T00:30:00+01:00`.
#[must_use]
pub fn instant_text(seconds: i64, offset: i32) -> String {
    let local = seconds + i64::from(offset);
    let (sign, minutes) = (if offset < 0 { '-' } else { '+' }, offset.abs() / 60);
    let (hour, minute) = clock_time(seconds, offset);
    format!(
        "{}T{hour:02}:{minute:02}:{:02}{sign}{:02}:{:02}",
        Day::of_moment(seconds, offset).iso(),
        local.rem_euclid(60),
        minutes / 60,
        minutes % 60
    )
}

/// The seconds since 1970 (UTC) an ISO 8601 instant names, written in UTC (`Z`) or with its offset, and with
/// or without a fraction of a second. Two instants are told apart, or put in order, by this and never by
/// their text: `2026-12-11T23:30:00Z` and `2026-12-12T00:30:00+01:00` are the same moment.
#[must_use]
pub fn instant_of(text: &str) -> Option<i64> {
    let (date, rest) = text.trim().split_once('T')?;
    let Day(days) = Day::from_iso(date).filter(|_| date.len() == 10)?;
    let (clock, offset) = rest.split_at(rest.find(['Z', '+', '-'])?);
    Some(days * 86_400 + seconds_of(clock)? - offset_of(offset)?)
}

/// The seconds since midnight that `14:52:07`, or `14:52:07.250`, says.
fn seconds_of(clock: &str) -> Option<i64> {
    let whole = clock.split_once('.').map_or(clock, |(whole, _)| whole);
    let parts: Vec<i64> = whole
        .split(':')
        .map(|part| part.parse().ok())
        .collect::<Option<_>>()?;
    let [hours, minutes, seconds] = parts[..] else {
        return None;
    };
    Some(hours * 3_600 + minutes * 60 + seconds)
}

/// The seconds east of UTC that `Z`, `+01:00` or `-05:00` says.
fn offset_of(text: &str) -> Option<i64> {
    let sign = match text.get(..1)? {
        "Z" if text.len() == 1 => return Some(0),
        "+" => 1,
        "-" => -1,
        _ => return None,
    };
    let (hours, minutes) = text.get(1..)?.split_once(':')?;
    Some(sign * (hours.parse::<i64>().ok()? * 3_600 + minutes.parse::<i64>().ok()? * 60))
}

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

fn days_in_month(year: i64, month: i64) -> i64 {
    match month {
        2 if year % 4 == 0 && (year % 100 != 0 || year % 400 == 0) => 29,
        2 => 28,
        4 | 6 | 9 | 11 => 30,
        _ => 31,
    }
}

/// Days since 1970-01-01 of a calendar date.
fn days_from_civil(year: i64, month: i64, day: i64) -> i64 {
    let year = if month <= 2 { year - 1 } else { year };
    let era = year.div_euclid(400);
    let year_of_era = year - era * 400;
    let month_from_march = (month + 9) % 12;
    let day_of_year = (153 * month_from_march + 2) / 5 + day - 1;
    let day_of_era = year_of_era * 365 + year_of_era / 4 - year_of_era / 100 + day_of_year;
    era * 146_097 + day_of_era - 719_468
}

/// The calendar date of a count of days since 1970-01-01.
fn civil_from_days(days: i64) -> (i64, i64, i64) {
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let day_of_era = z - era * 146_097;
    let year_of_era =
        (day_of_era - day_of_era / 1460 + day_of_era / 36_524 - day_of_era / 146_096) / 365;
    let day_of_year = day_of_era - (365 * year_of_era + year_of_era / 4 - year_of_era / 100);
    let month_from_march = (5 * day_of_year + 2) / 153;
    let day = day_of_year - (153 * month_from_march + 2) / 5 + 1;
    let month = if month_from_march < 10 {
        month_from_march + 3
    } else {
        month_from_march - 9
    };
    (year_of_era + era * 400 + i64::from(month <= 2), month, day)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn day(text: &str) -> Day {
        Day::from_iso(text).unwrap_or(Day(0))
    }

    #[test]
    fn a_day_reads_and_writes_as_its_file_says_it_and_knows_its_weekday() {
        assert_eq!(day("2026-12-15").iso(), "2026-12-15");
        // Tuesday 15 December 2026, Sunday first.
        assert_eq!(day("2026-12-15").weekday(), 2);
        assert_eq!(day("2026-12-13").weekday(), 0);
        assert_eq!(Day::from_iso("2026-02-30"), None);
        assert_eq!(Day::from_iso("15 de diciembre"), None);
        assert_eq!(day("2026-12-09T20:45:00").iso(), "2026-12-09");
    }

    #[test]
    fn the_day_of_a_moment_is_the_authors_own_day_not_utcs() {
        // 23:30 UTC on the 15th is already the 16th at 00:30 in Madrid (UTC+1), and still the 15th in New York.
        let moment = 1_797_377_400; // 2026-12-15T23:30:00Z
        assert_eq!(Day::of_moment(moment, 0).iso(), "2026-12-15");
        assert_eq!(Day::of_moment(moment, 3600).iso(), "2026-12-16");
        assert_eq!(Day::of_moment(moment, -5 * 3600).iso(), "2026-12-15");
        assert_eq!(clock_time(moment, 3600), (0, 30));
        assert_eq!(clock_time(moment, -5 * 3600), (18, 30));
    }

    #[test]
    fn an_instant_is_written_on_the_authors_clock_and_read_back_from_any() {
        let moment = 1_797_377_400; // 2026-12-15T23:30:00Z
        assert_eq!(instant_text(moment, 3600), "2026-12-16T00:30:00+01:00");
        assert_eq!(instant_text(moment, 0), "2026-12-15T23:30:00+00:00");
        assert_eq!(
            instant_text(moment, -(3 * 3600 + 1800)),
            "2026-12-15T20:00:00-03:30"
        );
        for text in [
            "2026-12-15T23:30:00Z",
            "2026-12-15T23:30:00.250Z",
            "2026-12-16T00:30:00+01:00",
            "2026-12-15T20:00:00-03:30",
        ] {
            assert_eq!(instant_of(text), Some(moment), "{text}");
        }
        for text in ["", "2026-12-15", "2026-12-15T23:30:00", "ayer"] {
            assert_eq!(instant_of(text), None, "{text}");
        }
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
