//! The calendar every rule counts with: a day, an instant on the author's clock, and the one place where a count of days becomes a
//! date and back. Days are counted from 1970-01-01, in the proleptic Gregorian calendar.

pub(crate) fn days_in_month(year: i64, month: i64) -> i64 {
    match month {
        2 if year % 4 == 0 && (year % 100 != 0 || year % 400 == 0) => 29,
        2 => 28,
        4 | 6 | 9 | 11 => 30,
        _ => 31,
    }
}

/// Days since 1970-01-01 of a calendar date. A day past the end of its month runs on into the next.
pub(crate) fn days_from_civil(year: i64, month: i64, day: i64) -> i64 {
    let year = if month <= 2 { year - 1 } else { year };
    let era = year.div_euclid(400);
    let year_of_era = year - era * 400;
    let month_from_march = (month + 9) % 12;
    let day_of_year = (153 * month_from_march + 2) / 5 + day - 1;
    let day_of_era = year_of_era * 365 + year_of_era / 4 - year_of_era / 100 + day_of_year;
    era * 146_097 + day_of_era - 719_468
}

/// The year, the month and the day of a count of days since 1970-01-01.
pub(crate) fn civil_from_days(days: i64) -> (i64, i64, i64) {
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
}
