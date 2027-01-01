//! What a kit says of a story: its own time, the threads it leaves open and what its characters do in it.

use serde::Deserialize;
use vivarium_core::{DateWords, Kit, StoryClock, StoryVocabulary, read_date};

use crate::kit::{default_kit, file_of};

/// How the kit tells the story's own time and what it leaves open: the types of the events and of the
/// threads, the keys that hold the author's words and their arranged order, and the words of time.
#[derive(Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct StoryConfig {
    pub(crate) event_type: String,
    pub(crate) thread_type: String,
    /// The key of the author's words for when an event happens.
    pub(crate) when: String,
    /// The key of the order the author arranged for an event whose words do not place it.
    pub(crate) arranged: String,
    /// The key of a thread's state.
    pub(crate) thread_state: String,
    /// The keys of what a thread opens and of how it should close.
    pub(crate) thread_opened: String,
    pub(crate) thread_closes: String,
    pub(crate) states: ThreadStates,
    time: TimeWords,
    /// The words a date that need not be a day is written with (E162).
    #[serde(default)]
    dates: DatesFile,
}

#[derive(Clone, Default, Deserialize)]
#[serde(rename_all = "camelCase", default)]
struct DatesFile {
    about: Vec<String>,
    from: Vec<String>,
    to: Vec<String>,
    century: Vec<String>,
    before_era: Vec<String>,
    in_era: Vec<String>,
    fillers: Vec<String>,
    /// How a year before the era is written back, «a. C.».
    era_label: String,
}

/// The words that say a thread is closed or given up; any other state is open.
#[derive(Clone, Deserialize)]
pub(crate) struct ThreadStates {
    pub(crate) closed: Vec<String>,
    pub(crate) abandoned: Vec<String>,
}

#[derive(Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
struct TimeWords {
    years: Vec<String>,
    months: Vec<String>,
    weeks: Vec<String>,
    days: Vec<String>,
    seasons: Vec<Vec<String>>,
    day_parts: Vec<Vec<String>>,
    numbers: std::collections::BTreeMap<String, u32>,
    fillers: Vec<String>,
}

impl StoryConfig {
    /// The words a date is read with; the months are the kit's.
    pub(crate) fn date_words(&self, months: &[String]) -> DateWords {
        let dates = self.dates.clone();
        DateWords {
            months: months.to_vec(),
            about: dates.about,
            from: dates.from,
            to: dates.to,
            century: dates.century,
            before_era: dates.before_era,
            in_era: dates.in_era,
            fillers: dates.fillers,
        }
    }

    pub(crate) fn era_label(&self) -> &str {
        &self.dates.era_label
    }

    pub(crate) fn vocabulary(&self) -> StoryVocabulary {
        let time = self.time.clone();
        StoryVocabulary {
            years: time.years,
            months: time.months,
            weeks: time.weeks,
            days: time.days,
            seasons: time.seasons,
            day_parts: time.day_parts,
            numbers: time.numbers.into_iter().collect(),
            fillers: time.fillers,
        }
    }
}

pub(crate) fn story(kit: &Kit) -> Option<StoryConfig> {
    file_of(kit)?.story.clone()
}

/// The calendar a kit reads moments with, and its months: its own, or the default kit's when it
/// has none.
pub(crate) fn calendar(kit: &Kit) -> Option<(StoryConfig, Vec<String>)> {
    let own = story(kit).map(|config| (config, kit.bring_in.retired.months.clone()));
    own.or_else(|| {
        let base = &default_kit().ok()?.kit;
        Some((story(base)?, base.bring_in.retired.months.clone()))
    })
}

/// Whether the words say a moment Vivarium understands, as «Se entiende» reads it. A kit with no
/// calendar of its own reads them as the default one does.
pub(crate) fn date_reader(kit: &Kit) -> impl Fn(&str) -> bool {
    let reader = calendar(kit).map(|(config, months)| {
        let clock = StoryClock::new(&config.vocabulary());
        (clock, config.date_words(&months))
    });
    move |text| {
        reader.as_ref().is_some_and(|(clock, words)| {
            clock.parse(text).is_some() || read_date(text, words).is_some()
        })
    }
}

/// What the kit says about the function of the characters: which root types are characters and arcs,
/// the key where an arc says where it is announced, and how many parts of nothing are worth a warning.
#[derive(Clone, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub(crate) struct FunctionsConfig {
    /// The root types whose roots are characters.
    pub(crate) character_types: Vec<String>,
    /// The root type of an arc.
    pub(crate) arc_type: String,
    /// The key of an arc that says where it is announced.
    pub(crate) announced: String,
    /// How many consecutive parts a character appears in and moves nothing before it is worth saying.
    pub(crate) quiet_parts: usize,
    /// How many parts an announced arc may go without advancing before it is worth saying.
    pub(crate) stalled_parts: usize,
}

impl Default for FunctionsConfig {
    fn default() -> Self {
        Self {
            character_types: Vec::new(),
            arc_type: String::new(),
            announced: "x-vivarium-announced".to_owned(),
            quiet_parts: 3,
            stalled_parts: 3,
        }
    }
}

/// The kit's words about character function; a kit that says nothing has no characters to follow.
pub(crate) fn functions(kit: &Kit) -> FunctionsConfig {
    file_of(kit)
        .and_then(|file| file.functions.clone())
        .unwrap_or_default()
}
