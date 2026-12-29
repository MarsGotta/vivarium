//! A moment that need not be a day (E162): a day, a month, a year, a century, a span, or «about»
//! one of them. The words are data; what is not understood is nobody's date and stays as text.

use crate::mentions::fold;
use crate::story_time::ORDER_SPACE;

/// The words a language writes moments with. All are matched without regard to case or accents.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct DateWords {
    /// The twelve months in order.
    pub months: Vec<String>,
    /// The words for «about»: what follows is approximate.
    pub about: Vec<String>,
    /// The words that open a span, and those that part its two ends.
    pub from: Vec<String>,
    pub to: Vec<String>,
    /// The word for «century».
    pub century: Vec<String>,
    /// What closes a year before the common era, and one of it, without points or spaces.
    pub before_era: Vec<String>,
    pub in_era: Vec<String>,
    /// Small words that carry no time.
    pub fillers: Vec<String>,
}

/// One end of a moment: as much of a date as was said. A year before the era is negative.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct When {
    pub year: Option<i32>,
    pub month: Option<u8>,
    pub day: Option<u8>,
}

/// How fine a moment was said.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Grain {
    Day,
    Month,
    Year,
    Century,
}

/// A moment as the words place it: its two ends, the same for a single one.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Dating {
    pub from: When,
    pub to: When,
    pub grain: Grain,
    /// It was said as «about», and is drawn with soft edges.
    pub approximate: bool,
}

impl Dating {
    /// Where it sits in story order, on the same scale as the story's own words: 360 days a year,
    /// 30 a month. A moment with no year is in the first one.
    #[must_use]
    pub fn order(&self) -> i64 {
        let year = i64::from(self.from.year.unwrap_or(1));
        let month = i64::from(self.from.month.unwrap_or(1));
        let day = i64::from(self.from.day.unwrap_or(1));
        ((year - 1) * 360 + (month - 1) * 30 + day - 1) * ORDER_SPACE
    }
}

/// The moment `text` says, or nothing when any of it is not understood.
#[must_use]
pub fn read_date(text: &str, words: &DateWords) -> Option<Dating> {
    let mut tokens = tokens(text);
    let approximate = tokens
        .first()
        .is_some_and(|first| among(first, &words.about));
    if approximate {
        tokens.remove(0);
    }
    let opens = tokens
        .first()
        .is_some_and(|first| among(first, &words.from));
    if opens {
        tokens.remove(0);
    }
    let parted = tokens
        .iter()
        .position(|token| among(token, &words.to) || token == "-");
    let moment = match parted {
        Some(at) => span(&tokens[..at], &tokens[at + 1..], words)?,
        None if opens => return None,
        None => one(&tokens, words)?,
    };
    Some(Dating {
        approximate,
        ..moment
    })
}

/// The words and numbers of a text; a dash between them is a token of its own, and an era written
/// in two letters, «a. C.», is one word. A date written `2026-11-03` or `2026-11` stays whole.
fn tokens(text: &str) -> Vec<String> {
    let mut tokens: Vec<String> = Vec::new();
    for word in text.split(|c: char| c.is_whitespace() || c == ',') {
        let written = word.trim_end_matches('.');
        if written_date(written).is_some() {
            tokens.push(written.to_owned());
            continue;
        }
        let spaced = word.replace(['-', '–', '—'], " - ").replace('.', " ");
        for token in fold(&spaced).split_whitespace() {
            join_era(&mut tokens, token);
        }
    }
    tokens
}

fn join_era(tokens: &mut Vec<String>, token: &str) {
    match tokens.last_mut() {
        Some(last) if token == "c" && (last == "a" || last == "d") => last.push('c'),
        _ => tokens.push(token.to_owned()),
    }
}

/// A day or a month written with figures, the year first.
fn written_date(word: &str) -> Option<(When, Grain)> {
    let mut parts = word.split('-');
    let year = figures(parts.next()?, 4)?;
    let month = u8::try_from(figures(parts.next()?, 2)?).ok()?;
    let day = match parts.next() {
        Some(part) => Some(day(part).filter(|_| part.len() == 2)?),
        None => None,
    };
    let grain = day.map_or(Grain::Month, |_| Grain::Day);
    let known = parts.next().is_none() && (1..=12).contains(&month);
    known.then(|| (when(Some(year), Some(month), day), grain))
}

/// A number written with exactly `count` figures.
fn figures(text: &str, count: usize) -> Option<i32> {
    let all = text.len() == count && text.bytes().all(|byte| byte.is_ascii_digit());
    all.then(|| text.parse().ok()).flatten()
}

fn among(token: &str, list: &[String]) -> bool {
    list.iter().any(|word| fold(word) == token)
}

fn span(first: &[String], last: &[String], words: &DateWords) -> Option<Dating> {
    let end = one(last, words)?;
    let start = one(first, words)?;
    // «De febrero a abril de 1920»: the start takes the year of the end.
    let from = When {
        year: start.from.year.or(end.to.year),
        ..start.from
    };
    let forward = (from.year, from.month, from.day) <= (end.to.year, end.to.month, end.to.day);
    // Months of every year may run over the new year: «de noviembre a febrero».
    let yearly = from.year.is_none() && end.to.year.is_none();
    let months = from.month.zip(end.to.month);
    let wraps = yearly && months.is_some_and(|(opens, closes)| opens > closes);
    (forward || wraps).then_some(Dating {
        from,
        to: end.to,
        grain: start.grain.max(end.grain),
        approximate: false,
    })
}

fn one(tokens: &[String], words: &DateWords) -> Option<Dating> {
    let (tokens, sign) = era(tokens, words);
    let said: Vec<&str> = tokens
        .iter()
        .map(String::as_str)
        .filter(|token| !among(token, &words.fillers) && !among(token, &words.from))
        .collect();
    if let [century, number] = said.as_slice()
        && words.century.iter().any(|word| fold(word) == *century)
    {
        return century_of(number, sign);
    }
    dated(&said, sign, words)
}

/// The words without the closing era, and whether its years count backwards.
fn era<'a>(tokens: &'a [String], words: &DateWords) -> (&'a [String], i32) {
    for take in [2, 1] {
        let Some(at) = tokens.len().checked_sub(take) else {
            continue;
        };
        let closing = tokens[at..].concat();
        if among(&closing, &words.before_era) {
            return (&tokens[..at], -1);
        }
        if among(&closing, &words.in_era) {
            return (&tokens[..at], 1);
        }
    }
    (tokens, 1)
}

/// «Siglo XIX»: the hundred years it names.
fn century_of(number: &str, sign: i32) -> Option<Dating> {
    let century = roman(number).or_else(|| number.parse().ok())?;
    let (first, last) = ((century - 1) * 100 + 1, century * 100);
    let (from, to) = if sign < 0 {
        (-last, -first)
    } else {
        (first, last)
    };
    let end = |year| When {
        year: Some(year),
        month: None,
        day: None,
    };
    (1..=40).contains(&century).then(|| Dating {
        from: end(from),
        to: end(to),
        grain: Grain::Century,
        approximate: false,
    })
}

fn roman(text: &str) -> Option<i32> {
    let mut total = 0;
    let mut previous = 0;
    for letter in text.chars().rev() {
        let value = match letter {
            'i' => 1,
            'v' => 5,
            'x' => 10,
            'l' => 50,
            _ => return None,
        };
        total += if value < previous { -value } else { value };
        previous = value;
    }
    (total > 0).then_some(total)
}

/// A day, a month or a year, with what was said of it: «12 de marzo de 1920», «marzo», «1920».
fn dated(said: &[&str], sign: i32, words: &DateWords) -> Option<Dating> {
    let reader = Reader { sign, words };
    let (when, grain) = match said {
        [only] => written_date(only).or_else(|| reader.alone(only))?,
        [first, second] => reader.pair(first, second)?,
        [first, second, third] => (
            when(
                Some(reader.year(third)?),
                Some(reader.month(second)?),
                Some(day(first)?),
            ),
            Grain::Day,
        ),
        _ => return None,
    };
    let known = when.year.is_some() || when.month.is_some();
    known.then_some(Dating {
        from: when,
        to: when,
        grain,
        approximate: false,
    })
}

/// What reads the numbers and names of one date.
struct Reader<'a> {
    /// Whether years count backwards.
    sign: i32,
    words: &'a DateWords,
}

impl Reader<'_> {
    fn month(&self, token: &str) -> Option<u8> {
        let months = &self.words.months;
        let at = months.iter().position(|name| fold(name) == token)?;
        u8::try_from(at + 1).ok()
    }

    fn year(&self, token: &str) -> Option<i32> {
        token.parse::<i32>().ok().map(|year| year * self.sign)
    }

    /// A month, or a year: a lone small number is a day of nothing, so a year has three figures
    /// or an era.
    fn alone(&self, only: &str) -> Option<(When, Grain)> {
        if let Some(month) = self.month(only) {
            return Some((when(None, Some(month), None), Grain::Month));
        }
        let long = only.len() >= 3 || self.sign < 0;
        long.then(|| (when(self.year(only), None, None), Grain::Year))
    }

    /// A month with its year, or a day with its month.
    fn pair(&self, first: &str, second: &str) -> Option<(When, Grain)> {
        match (self.month(first), self.month(second)) {
            (Some(month), None) => {
                let year = Some(self.year(second)?);
                Some((when(year, Some(month), None), Grain::Month))
            }
            (None, Some(month)) => Some((when(None, Some(month), Some(day(first)?)), Grain::Day)),
            _ => None,
        }
    }
}

fn day(token: &str) -> Option<u8> {
    token.parse().ok().filter(|day| (1..=31).contains(day))
}

fn when(year: Option<i32>, month: Option<u8>, day: Option<u8>) -> When {
    When { year, month, day }
}
