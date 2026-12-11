//! Story time: the words an author writes for when something happens in the story («día 3 · noche»,
//! «otoño del año 2»), read into a sortable order. The words each language uses come from the kit as
//! data; nothing here knows Spanish.

use std::collections::BTreeMap;

use unicode_normalization::UnicodeNormalization;

use crate::mentions::fold;

/// Distance between two neighbouring orders at the finest grain the parser writes, so that an event the
/// author arranges between two others has room to sit between them.
pub const ORDER_SPACE: i64 = 1024;

const DAYS_PER_WEEK: i64 = 7;
const DAYS_PER_MONTH: i64 = 30;
const DAYS_PER_SEASON: i64 = 90;
const DAYS_PER_YEAR: i64 = 360;
/// Room for the parts of a day (and the «no part» slot) inside one day.
const SLOTS_PER_DAY: i64 = 16;
const LARGEST_NUMBER: u32 = 100_000;

/// The words a kit gives for writing story time. Every word is matched without regard to case or accents.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct StoryVocabulary {
    /// The words for «year», singular and plural.
    pub years: Vec<String>,
    /// The words for «month», singular and plural.
    pub months: Vec<String>,
    /// The words for «week», singular and plural.
    pub weeks: Vec<String>,
    /// The words for «day», singular and plural.
    pub days: Vec<String>,
    /// The names of each season, in the order the seasons come; each season may have several names.
    pub seasons: Vec<Vec<String>>,
    /// The names of each part of a day, earliest first; each part may have several names.
    pub day_parts: Vec<Vec<String>>,
    /// Number words and ordinals, each with its value.
    pub numbers: Vec<(String, u32)>,
    /// Small words that carry no time («de», «del», «la»).
    pub fillers: Vec<String>,
}

/// Where an event sits in the story, as the author's words place it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct StoryTime {
    /// The sortable order: later in the story is larger.
    pub order: i64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Unit {
    Year,
    Month,
    Week,
    Day,
}

#[derive(Debug, Clone, Copy)]
enum Word {
    Unit(Unit),
    Season(i64),
    Part(i64),
    Number { value: u32, ordinal: bool },
    Filler,
}

/// A vocabulary prepared for reading many texts.
#[derive(Debug, Clone)]
pub struct StoryClock {
    words: BTreeMap<String, Word>,
}

impl StoryClock {
    /// Prepares `vocabulary` for reading.
    #[must_use]
    pub fn new(vocabulary: &StoryVocabulary) -> Self {
        let mut words = BTreeMap::new();
        let mut add = |list: &[String], word: Word| {
            for text in list {
                words.insert(plain(text), word);
            }
        };
        add(&vocabulary.years, Word::Unit(Unit::Year));
        add(&vocabulary.months, Word::Unit(Unit::Month));
        add(&vocabulary.weeks, Word::Unit(Unit::Week));
        add(&vocabulary.days, Word::Unit(Unit::Day));
        for (at, names) in (1..).zip(&vocabulary.seasons) {
            add(names, Word::Season(at));
        }
        for (at, names) in (1..).zip(&vocabulary.day_parts) {
            add(names, Word::Part(at));
        }
        add(&vocabulary.fillers, Word::Filler);
        for (text, value) in &vocabulary.numbers {
            let ordinal = true;
            words.insert(
                plain(text),
                Word::Number {
                    value: *value,
                    ordinal,
                },
            );
        }
        Self { words }
    }

    /// The story time the words say, or `None` when they do not say one this reader can place.
    #[must_use]
    pub fn parse(&self, text: &str) -> Option<StoryTime> {
        let words = self.read(text)?;
        Parts::from_words(&words)?
            .order()
            .map(|order| StoryTime { order })
    }

    fn read(&self, text: &str) -> Option<Vec<Word>> {
        let letters: Vec<char> = plain(text)
            .chars()
            .filter(|c| !matches!(c, 'º' | 'ª' | '°'))
            .collect();
        // «3.er» is one ordinal: the point between a digit and a letter joins them.
        let cleaned: String = letters
            .iter()
            .enumerate()
            .filter_map(|(at, &c)| {
                let joins = c == '.'
                    && at > 0
                    && letters[at - 1].is_ascii_digit()
                    && letters.get(at + 1).is_some_and(|next| next.is_alphabetic());
                if joins {
                    None
                } else {
                    Some(if c.is_alphanumeric() { c } else { ' ' })
                }
            })
            .collect();
        let mut words = Vec::new();
        for token in cleaned.split_whitespace() {
            words.push(self.word(token)?);
        }
        (!words.is_empty()).then_some(words)
    }

    fn word(&self, token: &str) -> Option<Word> {
        if let Some(word) = self.words.get(token) {
            return Some(*word);
        }
        let digits = token.chars().take_while(char::is_ascii_digit).count();
        let (number, suffix) = token.split_at(digits);
        if number.is_empty() || suffix.chars().count() > 2 {
            return None;
        }
        let value = number
            .parse()
            .ok()
            .filter(|value| *value <= LARGEST_NUMBER)?;
        Some(Word::Number {
            value,
            ordinal: !suffix.is_empty(),
        })
    }
}

/// The number a unit at `at` counts: an ordinal written before it («tercer día»), or the number after it
/// («día 3», «día tercero»).
fn number_for(words: &[Word], consumed: &mut [bool], at: usize) -> Option<u32> {
    let before = (0..at).rev().find(|&i| !matches!(words[i], Word::Filler));
    let after = (at + 1..words.len()).find(|&i| !matches!(words[i], Word::Filler));
    let candidates = [
        before.filter(|&i| matches!(words[i], Word::Number { ordinal: true, .. })),
        after,
    ];
    for index in candidates.into_iter().flatten() {
        if let Word::Number { value, .. } = words[index]
            && !consumed[index]
        {
            consumed[index] = true;
            return (value > 0).then_some(value);
        }
    }
    None
}

#[derive(Default)]
struct Parts {
    year: Option<i64>,
    month: Option<i64>,
    week: Option<i64>,
    day: Option<i64>,
    season: Option<i64>,
    part: Option<i64>,
}

impl Parts {
    /// Counts each unit with the number the words give it. Every number must belong to a unit.
    fn from_words(words: &[Word]) -> Option<Self> {
        let mut parts = Self::default();
        let mut consumed = vec![false; words.len()];
        for (at, word) in words.iter().enumerate() {
            match *word {
                Word::Unit(unit) => parts.set_unit(unit, number_for(words, &mut consumed, at)?)?,
                Word::Season(season) => parts.set_season(season)?,
                Word::Part(part) => parts.set_part(part)?,
                Word::Number { .. } | Word::Filler => {}
            }
        }
        let loose = words
            .iter()
            .zip(&consumed)
            .any(|(word, used)| matches!(word, Word::Number { .. }) && !used);
        (!loose).then_some(parts)
    }

    fn set_unit(&mut self, unit: Unit, value: u32) -> Option<()> {
        let slot = match unit {
            Unit::Year => &mut self.year,
            Unit::Month => &mut self.month,
            Unit::Week => &mut self.week,
            Unit::Day => &mut self.day,
        };
        slot.replace(i64::from(value)).is_none().then_some(())
    }

    fn set_season(&mut self, season: i64) -> Option<()> {
        self.season.replace(season).is_none().then_some(())
    }

    fn set_part(&mut self, part: i64) -> Option<()> {
        self.part.replace(part).is_none().then_some(())
    }

    /// A season and a month name the same stretch of the year in two ways; a text with both is not placed.
    fn order(&self) -> Option<i64> {
        if self.season.is_some() && self.month.is_some() {
            return None;
        }
        if self.year.is_none()
            && self.month.is_none()
            && self.week.is_none()
            && self.day.is_none()
            && self.season.is_none()
        {
            return None;
        }
        let at = |value: Option<i64>, length: i64| value.map_or(0, |value| (value - 1) * length);
        let days = at(self.year, DAYS_PER_YEAR)
            + at(self.season, DAYS_PER_SEASON)
            + at(self.month, DAYS_PER_MONTH)
            + at(self.week, DAYS_PER_WEEK)
            + at(self.day, 1);
        Some((days * SLOTS_PER_DAY + self.part.unwrap_or(0)) * ORDER_SPACE / SLOTS_PER_DAY)
    }
}

/// An order that puts an event between two neighbours: the one before it and the one after it, either
/// of which may be absent. Neighbours with no room left between them put the event beside the first.
#[must_use]
pub fn order_between(before: Option<i64>, after: Option<i64>) -> i64 {
    match (before, after) {
        (Some(before), Some(after)) => match after.checked_sub(before) {
            Some(gap) if gap >= 2 => before + gap / 2,
            _ => before,
        },
        (Some(before), None) => before.saturating_add(ORDER_SPACE),
        (None, Some(after)) => after.saturating_sub(ORDER_SPACE),
        (None, None) => 0,
    }
}

fn plain(text: &str) -> String {
    fold(text)
        .nfd()
        .filter(|c| !('\u{300}'..='\u{36f}').contains(c))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn words(list: &[&str]) -> Vec<String> {
        list.iter().map(|word| (*word).to_owned()).collect()
    }

    #[test]
    fn ordering_between_hand_written_extremes_never_overflows() {
        assert_eq!(order_between(Some(i64::MIN), Some(i64::MAX)), i64::MIN);
        assert_eq!(order_between(Some(i64::MAX), None), i64::MAX);
        assert_eq!(order_between(None, Some(i64::MIN)), i64::MIN);
        assert_eq!(order_between(Some(10), Some(20)), 15);
    }

    fn clock() -> StoryClock {
        StoryClock::new(&StoryVocabulary {
            years: words(&["año", "años"]),
            months: words(&["mes", "meses"]),
            weeks: words(&["semana", "semanas"]),
            days: words(&["día", "días"]),
            seasons: vec![
                words(&["primavera"]),
                words(&["verano"]),
                words(&["otoño"]),
                words(&["invierno"]),
            ],
            day_parts: vec![
                words(&["madrugada"]),
                words(&["mañana"]),
                words(&["mediodía"]),
                words(&["tarde"]),
                words(&["noche"]),
            ],
            numbers: [
                ("primer", 1),
                ("primero", 1),
                ("segundo", 2),
                ("segunda", 2),
                ("tercer", 3),
                ("tercero", 3),
                ("uno", 1),
                ("dos", 2),
                ("tres", 3),
            ]
            .map(|(word, value)| (word.to_owned(), value))
            .to_vec(),
            fillers: words(&["de", "del", "la", "el", "en", "al", "y"]),
        })
    }

    fn order(text: &str) -> Option<i64> {
        clock().parse(text).map(|time| time.order)
    }

    /// The order of words that must parse; a failure shows as the smallest number.
    fn at(text: &str) -> i64 {
        order(text).unwrap_or(i64::MIN)
    }

    #[test]
    fn a_day_and_a_part_of_the_day_place_an_event_in_the_story() {
        let night = at("día 3 · noche");
        let morning = at("Día 3, mañana");
        let next = at("día 4");
        assert!(morning < night && night < next);
    }

    #[test]
    fn a_season_of_a_year_places_an_event_after_the_year_before_it() {
        let autumn = at("otoño del año 2");
        let winter = at("invierno del año 2");
        let year_three = at("año 3");
        let year_two = at("año 2");
        assert!(year_two < autumn && autumn < winter && winter < year_three);
    }

    #[test]
    fn ordinals_in_words_and_with_suffixes_count_like_numbers() {
        assert_eq!(order("el tercer día"), order("día 3"));
        assert_eq!(order("3.er día"), order("día 3"));
        assert_eq!(order("segunda semana"), order("semana 2"));
        assert_eq!(order("día tres"), order("día 3"));
        assert_eq!(order("primer año, tercer mes"), order("año 1 mes 3"));
    }

    #[test]
    fn accents_and_case_do_not_matter() {
        assert_eq!(order("DIA 3 · NOCHE"), order("día 3 · noche"));
        assert_eq!(order("Otono del ano 2"), order("otoño del año 2"));
    }

    #[test]
    fn weeks_months_and_years_sort_as_longer_stretches() {
        let day = at("día 20");
        let week = at("semana 4");
        let month = at("mes 2");
        let year = at("año 2");
        assert!(day < week);
        assert!(day < month && month < year);
    }

    #[test]
    fn words_that_say_no_time_do_not_parse() {
        for text in [
            "",
            "   ",
            "hace mucho",
            "una tarde cualquiera",
            "noche",
            "día",
            "día tres cuatro",
            "día 3 día 4",
            "2 años 3 meses",
            "día 0",
            "verano del mes 2",
        ] {
            assert_eq!(order(text), None, "{text:?}");
        }
    }

    #[test]
    fn the_order_between_two_neighbours_sits_in_the_gap() {
        assert_eq!(order_between(Some(0), Some(100)), 50);
        assert_eq!(order_between(Some(5), Some(6)), 5);
        assert_eq!(order_between(Some(10), None), 10 + ORDER_SPACE);
        assert_eq!(order_between(None, Some(10)), 10 - ORDER_SPACE);
        assert_eq!(order_between(None, None), 0);
    }

    #[test]
    fn an_arranged_order_fits_between_two_parsed_days() {
        let before = at("día 3");
        let after = at("día 4");
        let between = order_between(Some(before), Some(after));
        assert!(before < between && between < after);
    }
}
