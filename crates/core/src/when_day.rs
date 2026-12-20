//! The «Cuándo.» line an episode's plan opens with («**Cuándo.** Primera semana de regatas, desde el domingo 28 de
//! noviembre de 2004.») and the days it says, read without guessing: a day nobody wrote is never made up.

/// The text of the bold «Cuándo.» sentence, up to the end of its paragraph, when the text has one.
#[must_use]
pub fn when_line(text: &str) -> Option<&str> {
    let mut offset = 0;
    for line in text.split_inclusive('\n') {
        let trimmed = line.trim_start();
        let lower = trimmed.to_lowercase();
        for mark in ["**cuándo.**", "**cuando.**", "**cuándo:**", "**cuando:**"] {
            if lower.starts_with(mark) {
                let start = offset + (line.len() - trimmed.len()) + mark.len();
                return Some(text[start..offset + line.len()].trim());
            }
        }
        offset += line.len();
    }
    None
}

/// Every day a text says in words, such as «28 de noviembre de 2004», as `2004-11-28`, in the order they come.
#[must_use]
pub fn days_in(text: &str, months: &[String]) -> Vec<String> {
    let lower = text.to_lowercase();
    let words: Vec<&str> = lower
        .split(|c: char| !c.is_alphanumeric())
        .filter(|word| !word.is_empty())
        .collect();
    words
        .windows(5)
        .filter_map(|window| {
            let [day, de, month, de_again, year] = window else {
                return None;
            };
            let month = months
                .iter()
                .position(|name| name.to_lowercase() == *month)?
                + 1;
            let (day, year) = (day.parse::<u32>().ok()?, year.parse::<u32>().ok()?);
            (*de == "de" && *de_again == "de" && (1..=31).contains(&day) && year >= 1000)
                .then(|| format!("{year:04}-{month:02}-{day:02}"))
        })
        .collect()
}

/// The words between which a number is not a day: «a las 6», «de 3», «la 2».
const NOT_BEFORE_A_DAY: [&str; 11] = [
    "de", "del", "al", "a", "y", "la", "las", "el", "los", "en", "por",
];

/// What one stretch of a sentence says about a day.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Said {
    /// «de 2004»: the year the days around it are in.
    Year(i64),
    /// «28 de noviembre de 2004».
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

/// A day from its parts, when it is one: `2004-11-28`.
fn iso(year: i64, month: i64, day: i64) -> Option<String> {
    let text = format!("{year:04}-{month:02}-{day:02}");
    crate::planned::is_iso_date(&text).then_some(text)
}

/// The month after (`step` 1) or before (`step` -1) a month, with its year.
fn next_month((year, month): (i64, i64), step: i64) -> (i64, i64) {
    let index = year * 12 + month - 1 + step;
    (index.div_euclid(12), index.rem_euclid(12) + 1)
}

/// A day as `(year, month, day)`.
type Day = (i64, i64, i64);

/// The year of «25 de diciembre»: the next full date's in the sentence (one less when its month comes later in the year),
/// else the year the sentence names, else the day before it, one year on when the months go back.
fn year_of(
    month: i64,
    later: &[Said],
    sentence_year: Option<i64>,
    last: Option<Day>,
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
fn after(day: i64, (year, month, last_day): Day) -> Day {
    let (year, month) = if day < last_day {
        next_month((year, month), 1)
    } else {
        (year, month)
    };
    (year, month, day)
}

/// A bare day that opens a range: in the month the range ends in, or the one before when the number is larger.
fn before_end(day: i64, (year, month, end_day): Day) -> Day {
    let (year, month) = if day > end_day {
        next_month((year, month), -1)
    } else {
        (year, month)
    };
    (year, month, day)
}

/// Gives each thing said its year and month: the sentence's own year, the next full date's, or the day before it, one
/// year on when the months go back (December, then January). Without any year, nothing is read.
fn resolve(said: &[Said], before: Option<Day>) -> Vec<Day> {
    let mut sentence_year = None;
    let mut last = before;
    let mut days: Vec<Option<Day>> = Vec::with_capacity(said.len());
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
/// with its month («del lunes 22 al miércoles 24 de noviembre de 2004», «y domingo 21»). Nothing falls in a year nobody
/// wrote.
#[must_use]
pub fn story_days(text: &str, months: &[String], before: Option<&str>) -> Vec<String> {
    let lower = first_sentence(text).to_lowercase();
    let words: Vec<&str> = lower
        .split(|c: char| !c.is_alphanumeric())
        .filter(|word| !word.is_empty())
        .collect();
    let said = read_said(&words, months);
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

/// The days since 1970-01-01 of a `YYYY-MM-DD` day, for placing it on an axis.
#[must_use]
pub fn day_number(day: &str) -> Option<i64> {
    let mut parts = day.split('-').map(|part| part.parse::<i64>().ok());
    let (year, month, date) = (parts.next()??, parts.next()??, parts.next()??);
    if !(1..=12).contains(&month) || !(1..=31).contains(&date) {
        return None;
    }
    let year = if month <= 2 { year - 1 } else { year };
    let era = year.div_euclid(400);
    let of_year = year.rem_euclid(400);
    let of_month = (month + 9) % 12;
    let of_day = (153 * of_month + 2) / 5 + date - 1;
    let of_era = of_year * 365 + of_year / 4 - of_year / 100 + of_day;
    Some(era * 146_097 + of_era - 719_468)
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
    fn the_when_line_is_the_bold_sentence_of_the_plan() {
        let plan = "# Episodio 4\n\n**Cuándo.** Primera semana de regatas, desde el domingo 28 de noviembre de 2004.\n\nOtra cosa.\n";
        assert_eq!(
            when_line(plan),
            Some("Primera semana de regatas, desde el domingo 28 de noviembre de 2004.")
        );
        assert_eq!(when_line("Nada de eso.\n"), None);
    }

    #[test]
    fn the_days_are_read_in_order_and_a_word_without_a_day_says_none() {
        let said = "Desde el domingo 28 de noviembre de 2004 hasta el 6 de Enero de 2005.";
        assert_eq!(days_in(said, &months()), ["2004-11-28", "2005-01-06"]);
        assert!(days_in("Primera semana de regatas", &months()).is_empty());
    }

    #[test]
    fn a_day_without_its_year_takes_the_year_its_sentence_or_the_episode_before_says() {
        let months = months();
        assert_eq!(
            story_days(
                "Del lunes 22 al miércoles 24 de noviembre de 2004. El lunes es Santa Clarisa.",
                &months,
                None
            ),
            ["2004-11-22", "2004-11-24"]
        );
        assert_eq!(
            story_days(
                "Semana de Navidad de 2004, del domingo 19 al sábado 25 de diciembre. Sale del martes 22 al viernes 25 de diciembre de 2026.",
                &months,
                None
            ),
            ["2004-12-19", "2004-12-25"]
        );
        assert_eq!(
            story_days(
                "Sábado 20 de noviembre de 2004, la noche del baile, y domingo 21.",
                &months,
                None
            ),
            ["2004-11-20", "2004-11-21"]
        );
        assert_eq!(
            story_days(
                "La salida del domingo 2 de enero y la primera regata del año, el lunes 3.",
                &months,
                Some("2004-12-26")
            ),
            ["2005-01-02", "2005-01-03"]
        );
        assert_eq!(
            story_days("El martes 7 de diciembre.", &months, Some("2004-11-28")),
            ["2004-12-07"]
        );
    }

    #[test]
    fn what_follows_the_first_sentence_never_dates_the_story() {
        let said = "Pleamar de 2005: la salida del domingo 2 de enero y la primera regata del año, el lunes 3. Sale del jueves 31 de diciembre de 2026 al domingo 3 de enero de 2027.";
        assert_eq!(
            story_days(said, &months(), None),
            ["2005-01-02", "2005-01-03"]
        );
    }

    #[test]
    fn nothing_is_read_without_a_month_or_without_a_year() {
        let months = months();
        assert!(story_days("día 3", &months, Some("2004-11-28")).is_empty());
        assert!(story_days("El 25 de diciembre, a las 6.", &months, None).is_empty());
        assert_eq!(
            story_days("El 25 de diciembre, a las 6.", &months, Some("2004-12-19")),
            ["2004-12-25"]
        );
    }

    #[test]
    fn days_count_from_the_epoch() {
        assert_eq!(day_number("1970-01-01"), Some(0));
        assert_eq!(day_number("2004-11-28"), Some(12_750));
        assert_eq!(
            day_number("2005-01-06")
                .zip(day_number("2004-11-28"))
                .map(|(a, b)| a - b),
            Some(39)
        );
        assert_eq!(day_number("2004-13-01"), None);
    }
}
