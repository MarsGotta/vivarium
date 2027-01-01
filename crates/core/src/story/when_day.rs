//! The line that says when, which a plan opens with under the kit's word for it («**Cuándo.** Primera semana de regatas, desde el sábado 28 de
//! noviembre de 1998.») and the days it says, read without guessing: a day nobody wrote is never made up.

use crate::base::calendar::Day;
use crate::base::letters::keeping_enye;

/// What follows the bold `word` («**Cuándo.**»), up to the end of its paragraph, when the text has such a line.
#[must_use]
pub fn when_line<'a>(text: &'a str, word: &str) -> Option<&'a str> {
    let mut offset = 0;
    for line in text.split_inclusive('\n') {
        if let Some(length) = when_mark(line.trim_start(), word) {
            let start = offset + (line.len() - line.trim_start().len()) + length;
            return Some(text[start..offset + line.len()].trim());
        }
        offset += line.len();
    }
    None
}

/// The bytes of «**word.**» or «**word:**» at the start of a line that opens with it.
fn when_mark(line: &str, word: &str) -> Option<usize> {
    let (lead, _) = line.strip_prefix("**")?.split_once("**")?;
    let said = keeping_enye(lead);
    let name = said.strip_suffix(['.', ':'])?;
    (name == keeping_enye(word)).then_some(lead.len() + 4)
}

/// The words between which a number is not a day: «a las 6», «de 3», «la 2».
const NOT_BEFORE_A_DAY: [&str; 11] = [
    "de", "del", "al", "a", "y", "la", "las", "el", "los", "en", "por",
];

/// What one stretch of a sentence says about a day.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Said {
    /// «de 1998»: the year the days around it are in.
    Year(i64),
    /// «28 de noviembre de 1998».
    Full(i64, i64, i64),
    /// «25 de diciembre»: the year comes from the sentence or from the days before it.
    DayMonth(i64, i64),
    /// «22» in «del lunes 22 al miércoles 24 de noviembre» (`true`, a range that the next date ends), or «21» in «y
    /// domingo 21» after a date (`false`, the same month as the day before it).
    Bare(i64, bool),
}

/// The first sentence of a text: where it says when the story happens. What follows («Sale del jueves 31 de diciembre
/// de 2026…») is the author's own planning, not the story's calendar.
fn first_sentence(text: &str) -> &str {
    for (at, c) in text.char_indices() {
        if c != '.' {
            continue;
        }
        let after = &text[at + 1..];
        let rest = after.trim_start();
        let spaced = rest.len() < after.len();
        if rest.is_empty() || (spaced && rest.chars().next().is_some_and(char::is_uppercase)) {
            return &text[..at];
        }
    }
    text
}

fn month_of(word: &str, months: &[String]) -> Option<i64> {
    months
        .iter()
        .position(|name| name.to_lowercase() == word)
        .and_then(|at| i64::try_from(at + 1).ok())
}

fn words_of(text: &str) -> Vec<&str> {
    text.split(|c: char| !c.is_alphanumeric())
        .filter(|word| !word.is_empty())
        .collect()
}

/// What the number at `at` says, and how many words after it belong to it.
fn said_at(words: &[&str], at: usize, months: &[String]) -> Option<(Said, usize)> {
    let number = words[at].parse::<i64>().ok()?;
    let word = |offset: usize| words.get(at + offset).copied();
    if (1000..=9999).contains(&number) {
        return Some((Said::Year(number), 0));
    }
    if !(1..=31).contains(&number) {
        return None;
    }
    let month = word(2)
        .filter(|_| word(1) == Some("de"))
        .and_then(|name| month_of(name, months));
    if let Some(month) = month {
        let year = word(4)
            .filter(|_| word(3) == Some("de"))
            .and_then(|year| year.parse::<i64>().ok())
            .filter(|year| (1000..=9999).contains(year));
        return Some(year.map_or((Said::DayMonth(number, month), 2), |year| {
            (Said::Full(number, month, year), 4)
        }));
    }
    if word(1) == Some("al") {
        return Some((Said::Bare(number, true), 0));
    }
    let previous = at.checked_sub(1).map(|before| words[before])?;
    (previous.chars().all(char::is_alphabetic) && !NOT_BEFORE_A_DAY.contains(&previous))
        .then_some((Said::Bare(number, false), 0))
}

/// What the words of a sentence say about days, in their order.
fn read_said(words: &[&str], months: &[String]) -> Vec<Said> {
    let mut said = Vec::new();
    let mut at = 0;
    while at < words.len() {
        if let Some((item, skip)) = said_at(words, at, months) {
            said.push(item);
            at += skip;
        }
        at += 1;
    }
    said
}

/// A day from its parts, when it is one: `1998-11-28`.
fn iso(year: i64, month: i64, day: i64) -> Option<String> {
    Day::from_civil(year, month, day).map(Day::iso)
}

/// The month after (`step` 1) or before (`step` -1) a month, with its year.
fn next_month((year, month): (i64, i64), step: i64) -> (i64, i64) {
    let index = year * 12 + month - 1 + step;
    (index.div_euclid(12), index.rem_euclid(12) + 1)
}

/// A day as `(year, month, day)`.
type Ymd = (i64, i64, i64);

/// The year of «25 de diciembre»: the next full date's in the sentence (one less when its month comes later in the year),
/// else the year the sentence names, else the day before it, one year on when the months go back.
fn year_of(
    month: i64,
    later: &[Said],
    sentence_year: Option<i64>,
    last: Option<Ymd>,
) -> Option<i64> {
    let full = later.iter().find_map(|next| match *next {
        Said::Full(_, full_month, year) => Some(if month > full_month { year - 1 } else { year }),
        _ => None,
    });
    full.or(sentence_year).or_else(|| {
        last.map(|(year, last_month, _)| if month < last_month { year + 1 } else { year })
    })
}

/// A bare day after a dated one: in its month, or in the next when the number goes back («del 30 y el 2»).
fn after(day: i64, (year, month, last_day): Ymd) -> Ymd {
    let (year, month) = if day < last_day {
        next_month((year, month), 1)
    } else {
        (year, month)
    };
    (year, month, day)
}

/// A bare day that opens a range: in the month the range ends in, or the one before when the number is larger.
fn before_end(day: i64, (year, month, end_day): Ymd) -> Ymd {
    let (year, month) = if day > end_day {
        next_month((year, month), -1)
    } else {
        (year, month)
    };
    (year, month, day)
}

/// Gives each thing said its year and month: the sentence's own year, the next full date's, or the day before it, one
/// year on when the months go back (December, then January). Without any year, nothing is read.
fn resolve(said: &[Said], before: Option<Ymd>) -> Vec<Ymd> {
    let mut sentence_year = None;
    let mut last = before;
    let mut days: Vec<Option<Ymd>> = Vec::with_capacity(said.len());
    for (at, item) in said.iter().enumerate() {
        let day = match *item {
            Said::Year(year) => {
                sentence_year = Some(year);
                None
            }
            Said::Full(day, month, year) => Some((year, month, day)),
            Said::DayMonth(day, month) => {
                year_of(month, &said[at + 1..], sentence_year, last).map(|year| (year, month, day))
            }
            Said::Bare(day, false) => last.map(|last| after(day, last)),
            Said::Bare(_, true) => None,
        };
        last = day.or(last);
        days.push(day);
    }
    for (at, item) in said.iter().enumerate() {
        if let Said::Bare(day, true) = *item {
            days[at] = days[at + 1..]
                .iter()
                .flatten()
                .next()
                .map(|end| before_end(day, *end));
        }
    }
    days.into_iter().flatten().collect()
}

/// The days the first sentence of a «Cuándo.» line says, as `YYYY-MM-DD`, in order. A day written without its year
/// takes the year the sentence names, or the year of the day read before it (`before`, the last day of the episode
/// before), one more when the months go back from December to January. A bare number counts as a day only beside a date
/// with its month («del domingo 22 al martes 24 de noviembre de 1998», «y lunes 23»). Nothing falls in a year nobody
/// wrote.
#[must_use]
pub fn story_days(text: &str, months: &[String], before: Option<&str>) -> Vec<String> {
    let lower = first_sentence(text).to_lowercase();
    let said = read_said(&words_of(&lower), months);
    if !said
        .iter()
        .any(|item| matches!(item, Said::Full(..) | Said::DayMonth(..)))
    {
        return Vec::new();
    }
    let before = before.and_then(|day| {
        let mut parts = day.split('-').map(|part| part.parse::<i64>().ok());
        Some((parts.next()??, parts.next()??, parts.next()??))
    });
    resolve(&said, before)
        .into_iter()
        .filter_map(|(year, month, day)| iso(year, month, day))
        .collect()
}

/// The first day a text says whole, such as «11 de diciembre de 2026», as `2026-12-11`. A day the calendar does
/// not have is not one.
#[must_use]
pub fn day_in(text: &str, months: &[String]) -> Option<String> {
    let lower = text.to_lowercase();
    let words = words_of(&lower);
    (0..words.len()).find_map(|at| match said_at(&words, at, months)?.0 {
        Said::Full(day, month, year) => iso(year, month, day),
        _ => None,
    })
}

/// The days since 1970-01-01 of a `YYYY-MM-DD` day, for placing it on an axis.
#[must_use]
pub fn day_number(day: &str) -> Option<i64> {
    Day::from_iso(day).map(|day| day.since(Day::of_moment(0, 0)))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn months() -> Vec<String> {
        "enero febrero marzo abril mayo junio julio agosto septiembre octubre noviembre diciembre"
            .split(' ')
            .map(str::to_owned)
            .collect()
    }

    #[test]
    fn the_when_line_is_found_with_its_accent_written_apart() {
        assert_eq!(
            when_line("**Cua\u{301}ndo.** El lunes.\n", "Cuándo"),
            Some("El lunes.")
        );
    }

    #[test]
    fn the_line_that_says_when_opens_with_the_kits_word_for_it() {
        let plan = "**When:** Monday.\n";
        assert_eq!(when_line(plan, "When"), Some("Monday."));
        assert_eq!(when_line(plan, "Cuándo"), None);
        assert_eq!(when_line("**Whenever.** Monday.\n", "When"), None);
    }

    #[test]
    fn the_when_line_is_the_bold_sentence_of_the_plan() {
        let plan = "# Episodio 4\n\n**Cuándo.** Primera semana de regatas, desde el sábado 28 de noviembre de 1998.\n\nOtra cosa.\n";
        assert_eq!(
            when_line(plan, "Cuándo"),
            Some("Primera semana de regatas, desde el sábado 28 de noviembre de 1998.")
        );
        assert_eq!(when_line("Nada de eso.\n", "Cuándo"), None);
    }

    #[test]
    fn a_day_said_in_words_is_read() {
        let months: Vec<String> = [
            "enero",
            "febrero",
            "marzo",
            "abril",
            "mayo",
            "junio",
            "julio",
            "agosto",
            "septiembre",
            "octubre",
            "noviembre",
            "diciembre",
        ]
        .iter()
        .map(|month| (*month).to_owned())
        .collect();
        assert_eq!(
            day_in("Quitado (Ria, 11 de diciembre de 2026).", &months).as_deref(),
            Some("2026-12-11")
        );
        assert_eq!(
            day_in("1 de Enero de 2027", &months).as_deref(),
            Some("2027-01-01")
        );
        assert_eq!(day_in("sin fecha, de diciembre", &months), None);
    }

    #[test]
    fn a_day_that_does_not_exist_is_not_taken_for_one() {
        let months = ["enero", "febrero", "marzo"].map(str::to_owned);
        assert_eq!(day_in("Quitado el 31 de febrero de 2026.", &months), None);
        assert_eq!(
            day_in(
                "No el 29 de febrero de 2027, sino el 1 de marzo de 2027.",
                &months
            )
            .as_deref(),
            Some("2027-03-01")
        );
    }

    #[test]
    fn a_day_without_its_year_takes_the_year_its_sentence_or_the_episode_before_says() {
        let months = months();
        assert_eq!(
            story_days(
                "Del domingo 22 al martes 24 de noviembre de 1998. El lunes es Santa Clarisa.",
                &months,
                None
            ),
            ["1998-11-22", "1998-11-24"]
        );
        assert_eq!(
            story_days(
                "Semana de Navidad de 1998, del sábado 19 al viernes 25 de diciembre. Sale del martes 22 al viernes 25 de diciembre de 2026.",
                &months,
                None
            ),
            ["1998-12-19", "1998-12-25"]
        );
        assert_eq!(
            story_days(
                "Viernes 20 de noviembre de 1998, la primera marea, y sábado 21.",
                &months,
                None
            ),
            ["1998-11-20", "1998-11-21"]
        );
        assert_eq!(
            story_days(
                "La salida del sábado 2 de enero y la primera regata del año, el domingo 3.",
                &months,
                Some("1998-12-26")
            ),
            ["1999-01-02", "1999-01-03"]
        );
        assert_eq!(
            story_days("El lunes 7 de diciembre.", &months, Some("1998-11-28")),
            ["1998-12-07"]
        );
    }

    #[test]
    fn what_follows_the_first_sentence_never_dates_the_story() {
        let said = "Pleamar de 1999: la salida del sábado 2 de enero y la primera regata del año, el domingo 3. Sale del jueves 31 de diciembre de 2026 al domingo 3 de enero de 2027.";
        assert_eq!(
            story_days(said, &months(), None),
            ["1999-01-02", "1999-01-03"]
        );
    }

    #[test]
    fn nothing_is_read_without_a_month_or_without_a_year() {
        let months = months();
        assert!(story_days("día 3", &months, Some("1998-11-28")).is_empty());
        assert!(story_days("El 25 de diciembre, a las 6.", &months, None).is_empty());
        assert_eq!(
            story_days("El 25 de diciembre, a las 6.", &months, Some("1998-12-19")),
            ["1998-12-25"]
        );
    }

    #[test]
    fn days_count_from_the_epoch() {
        // The interface counts days with a function of its own, held to these same cases (dates-rules.test.mjs).
        for (day, number) in [
            ("1600-01-01", -135_140),
            ("1969-12-31", -1),
            ("1970-01-01", 0),
            ("1998-11-28", 10_558),
            ("2000-02-29", 11_016),
            ("2000-03-01", 11_017),
            ("2026-12-31", 20_818),
            ("2100-03-01", 47_541),
        ] {
            assert_eq!(day_number(day), Some(number), "{day}");
        }
        assert_eq!(day_number("2026-02-30"), None);
        assert_eq!(
            day_number("1999-01-06")
                .zip(day_number("1998-11-28"))
                .map(|(a, b)| a - b),
            Some(39)
        );
        assert_eq!(day_number("1998-13-01"), None);
    }
}
