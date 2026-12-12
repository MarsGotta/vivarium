//! Scenes in story time: when each scene happens in the story, read from what the author wrote in its
//! marker, and the contradictions between that and the order the scenes are told in.
//!
//! The author writes the time as a calendar date («2026-11-15 20:30», «15/11/2026») or in the words
//! the kit gives for story time («día 3 · noche»). Calendar dates and story words are two different
//! scales, so two scenes are only compared when they are on the same scale, and a time that is only a
//! day is only compared with another by its day. Nothing here guesses: a time that cannot be read is
//! left out, never invented.
//!
//! What it finds, all from the text alone:
//!
//! - a scene told after another that happens before it, with nothing in it that says it is a memory;
//! - a scene whose opening says it comes after the one before («al día siguiente») while its own time
//!   says it does not;
//! - a chapter with a scene outside the span its episode covers, when the work declares one.

use std::cmp::Ordering;
use std::ops::Range;

use unicode_segmentation::UnicodeSegmentation;

use crate::markdown_context::markdown_prose;
use crate::mentions::fold;
use crate::story_time::{ORDER_SPACE, StoryClock};

const MINUTES_PER_DAY: i64 = 1440;
const DEFAULT_CUE_CHARS: usize = 160;

/// Which clock a time is read on.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Scale {
    /// A date on the calendar, with or without the hour.
    Calendar,
    /// The story's own words («día 3 · noche»).
    Told,
}

/// A time in the story as the engine reads it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Moment {
    scale: Scale,
    at: i64,
    whole_day: bool,
}

impl Moment {
    /// The clock it is on.
    #[must_use]
    pub fn scale(&self) -> Scale {
        self.scale
    }

    /// A number that orders moments of the same scale: later is larger.
    #[must_use]
    pub fn at(&self) -> i64 {
        self.at
    }

    /// Whether the author only said the day.
    #[must_use]
    pub fn whole_day(&self) -> bool {
        self.whole_day
    }

    fn day_length(&self) -> i64 {
        match self.scale {
            Scale::Calendar => MINUTES_PER_DAY,
            Scale::Told => ORDER_SPACE,
        }
    }

    /// The day it falls on, counted on its own scale.
    #[must_use]
    pub fn day(&self) -> i64 {
        self.at.div_euclid(self.day_length())
    }

    /// Whether it comes before, at or after `other`, or `None` when the two cannot be told apart: they
    /// are on different scales, or on the same day with one of them saying only the day.
    #[must_use]
    pub fn compare(&self, other: &Self) -> Option<Ordering> {
        if self.scale != other.scale {
            return None;
        }
        if self.whole_day || other.whole_day {
            return match self.day().cmp(&other.day()) {
                Ordering::Equal => None,
                order => Some(order),
            };
        }
        Some(self.at.cmp(&other.at))
    }

    /// The calendar date it falls on as `YYYY-MM-DD`; none for the story's own words.
    #[must_use]
    pub fn date(&self) -> Option<String> {
        (self.scale == Scale::Calendar).then(|| {
            let (year, month, day) = civil_from_days(self.day());
            format!("{year:04}-{month:02}-{day:02}")
        })
    }

    /// The same clock, `days` days later.
    #[must_use]
    pub fn plus_days(&self, days: i64) -> Self {
        Self {
            at: self.at + days * self.day_length(),
            ..*self
        }
    }
}

/// Reads what the author wrote for when a scene happens.
#[must_use]
pub fn read_moment(clock: &StoryClock, words: &str) -> Option<Moment> {
    calendar(words).or_else(|| {
        clock.parse(words).map(|time| Moment {
            scale: Scale::Told,
            at: time.order,
            whole_day: time.order.rem_euclid(ORDER_SPACE) == 0,
        })
    })
}

fn calendar(text: &str) -> Option<Moment> {
    let (year, month, day, rest) = date_and_rest(text.trim())?;
    let rest = rest.trim_start_matches(|c: char| {
        c.is_whitespace() || matches!(c, 'T' | 't' | '·' | ',' | ';' | '|')
    });
    let minutes = if rest.is_empty() {
        None
    } else {
        Some(hour_and_minute(rest)?)
    };
    Some(Moment {
        scale: Scale::Calendar,
        at: days_from_civil(year, month, day) * MINUTES_PER_DAY + minutes.unwrap_or(0),
        whole_day: minutes.is_none(),
    })
}

/// The year, month and day a text starts with (`2026-11-15` or `15/11/2026`), and what follows.
fn date_and_rest(text: &str) -> Option<(i64, i64, i64, &str)> {
    let end = text
        .find(|c: char| !(c.is_ascii_digit() || c == '-' || c == '/'))
        .unwrap_or(text.len());
    let (date, rest) = text.split_at(end);
    let parts: Vec<&str> = date.split(['-', '/']).collect();
    let [a, b, c] = parts.as_slice() else {
        return None;
    };
    let (year, month, day) = match (a.len(), c.len()) {
        (4, _) => (a, b, c),
        (_, 4) => (c, b, a),
        _ => return None,
    };
    let (year, month, day) = (year.parse().ok()?, month.parse().ok()?, day.parse().ok()?);
    real_date(year, month, day).then_some((year, month, day, rest))
}

fn real_date(year: i64, month: i64, day: i64) -> bool {
    (1..=12).contains(&month) && (1..=days_in_month(year, month)).contains(&day)
}

fn hour_and_minute(text: &str) -> Option<i64> {
    let text = text.trim().trim_end_matches(['h', 'H']).trim_end();
    let mut parts = text.split(':');
    let hour: i64 = parts.next()?.parse().ok()?;
    let minute: i64 = parts.next()?.parse().ok()?;
    if let Some(seconds) = parts.next() {
        seconds.parse::<i64>().ok().filter(|s| *s < 60)?;
    }
    if parts.next().is_some() || hour > 23 || minute > 59 {
        return None;
    }
    Some(hour * 60 + minute)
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

// ── The checks ──────────────────────────────────────────────────────────────────────────────────

/// What the kit says about how a scene announces its place in time.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct TimeRules {
    /// Phrases that open a scene to say it comes after the one before («al día siguiente»).
    pub after_cues: Vec<String>,
    /// Phrases that open a scene to say it looks back («años antes»).
    pub before_cues: Vec<String>,
    /// Kinds of scene that look back (the kit's «recuerdo»).
    pub retrospective_kinds: Vec<String>,
    /// How many characters of a scene's opening the cues are looked for in; 0 for the default.
    pub cue_chars: usize,
}

/// A scene as the checks need it, listed in the order the work tells them.
#[derive(Debug, Clone)]
pub struct TimedScene<'a> {
    /// The chapter it is told in: scenes are compared within one chapter.
    pub chapter: usize,
    /// The episode the chapter belongs to, when the work has episodes.
    pub episode: Option<usize>,
    /// What the author wrote for when it happens.
    pub when: Option<&'a str>,
    /// Its kind.
    pub kind: Option<&'a str>,
    /// Its prose, as Markdown.
    pub text: &'a str,
}

/// How many days an episode covers, and where it starts when the work says so.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EpisodeSpan {
    /// The episode, as the scenes name it.
    pub episode: usize,
    /// How many days it covers.
    pub days: i64,
    /// Where it starts, in the author's words; when absent, its first scene with a time starts it.
    pub starts: Option<String>,
}

/// A contradiction between the story's time and the telling. Scene numbers are positions in the list
/// the checks were given.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TimeIssue {
    /// `scene` is told after `with` and happens before it, and nothing in it says it looks back.
    OutOfOrder { scene: usize, with: usize },
    /// `scene` opens by saying it comes after `with`, and its own time does not agree.
    CueContradicts {
        scene: usize,
        with: usize,
        /// The cue the opening uses.
        cue: String,
        /// The sentence that holds it.
        sentence: String,
    },
    /// `scene` is told in a chapter of `episode` but happens outside the days the episode covers.
    OutsideSpan {
        scene: usize,
        episode: usize,
        /// The first day the episode covers, and the first day it does not.
        from: Moment,
        until: Moment,
    },
}

/// Every scene's time, in the order given; `None` where the author wrote nothing or something that
/// cannot be placed.
#[must_use]
pub fn moments(clock: &StoryClock, scenes: &[TimedScene<'_>]) -> Vec<Option<Moment>> {
    scenes
        .iter()
        .map(|scene| scene.when.and_then(|words| read_moment(clock, words)))
        .collect()
}

/// The contradictions between the times of `scenes` and the order they are told in.
#[must_use]
pub fn check_time(
    clock: &StoryClock,
    rules: &TimeRules,
    scenes: &[TimedScene<'_>],
    spans: &[EpisodeSpan],
) -> Vec<TimeIssue> {
    let times = moments(clock, scenes);
    let looking_back = scenes
        .iter()
        .map(|scene| looks_back(rules, scene))
        .collect::<Vec<_>>();
    let mut issues = Vec::new();
    let mut last_main: Option<(usize, usize)> = None;
    for (at, scene) in scenes.iter().enumerate() {
        if last_main.is_some_and(|(chapter, _)| chapter != scene.chapter) {
            last_main = None;
        }
        let Some(time) = times[at] else { continue };
        let Some((_, before)) = last_main else {
            if !looking_back[at] {
                last_main = Some((scene.chapter, at));
            }
            continue;
        };
        let order = times[before].and_then(|earlier| time.compare(&earlier));
        issues.extend(judge(rules, scene, (at, before), order, looking_back[at]));
        if !looking_back[at] && order != Some(Ordering::Less) {
            last_main = Some((scene.chapter, at));
        }
    }
    issues.extend(span_issues(clock, &times, &looking_back, scenes, spans));
    issues
}

/// What a scene's time says against the scene before it in the main line of the chapter.
fn judge(
    rules: &TimeRules,
    scene: &TimedScene<'_>,
    (at, before): (usize, usize),
    order: Option<Ordering>,
    looks_back: bool,
) -> Option<TimeIssue> {
    let cue = cue_in(&scene.text_opening(rules), &rules.after_cues);
    match (order, cue) {
        (Some(Ordering::Less | Ordering::Equal), Some(cue)) => Some(TimeIssue::CueContradicts {
            scene: at,
            with: before,
            sentence: sentence_with(scene.text, &cue),
            cue,
        }),
        (Some(Ordering::Less), None) if !looks_back => Some(TimeIssue::OutOfOrder {
            scene: at,
            with: before,
        }),
        _ => None,
    }
}

fn span_issues(
    clock: &StoryClock,
    times: &[Option<Moment>],
    looking_back: &[bool],
    scenes: &[TimedScene<'_>],
    spans: &[EpisodeSpan],
) -> Vec<TimeIssue> {
    let mut issues = Vec::new();
    for span in spans.iter().filter(|span| span.days > 0) {
        let inside: Vec<usize> = (0..scenes.len())
            .filter(|&at| scenes[at].episode == Some(span.episode))
            .filter(|&at| times[at].is_some() && !looking_back[at])
            .collect();
        let named = span
            .starts
            .as_deref()
            .and_then(|words| read_moment(clock, words));
        let Some(first) = named.or_else(|| inside.first().and_then(|&at| times[at])) else {
            continue;
        };
        let from = Moment {
            at: first.day() * first.day_length(),
            whole_day: true,
            ..first
        };
        let until = from.plus_days(span.days);
        let mut seen = Vec::new();
        for &at in &inside {
            let Some(time) = times[at].filter(|time| time.scale() == first.scale()) else {
                continue;
            };
            let outside = time.day() < from.day() || time.day() >= until.day();
            if outside && !seen.contains(&scenes[at].chapter) {
                seen.push(scenes[at].chapter);
                issues.push(TimeIssue::OutsideSpan {
                    scene: at,
                    episode: span.episode,
                    from,
                    until,
                });
            }
        }
    }
    issues
}

impl TimedScene<'_> {
    fn text_opening(&self, rules: &TimeRules) -> String {
        let limit = if rules.cue_chars == 0 {
            DEFAULT_CUE_CHARS
        } else {
            rules.cue_chars
        };
        let prose = markdown_prose(self.text);
        fold(&prose.chars().take(limit).collect::<String>())
    }
}

fn looks_back(rules: &TimeRules, scene: &TimedScene<'_>) -> bool {
    scene
        .kind
        .is_some_and(|kind| rules.retrospective_kinds.iter().any(|k| k == kind))
        || cue_in(&scene.text_opening(rules), &rules.before_cues).is_some()
}

/// The cue, as the kit wrote it, that the folded opening holds as whole words.
fn cue_in(opening: &str, cues: &[String]) -> Option<String> {
    cues.iter()
        .find(|cue| find_phrase(opening, &fold(cue)).is_some())
        .cloned()
}

/// Whether `text` says `phrase` as whole words, without regard to case.
#[must_use]
pub fn says(text: &str, phrase: &str) -> bool {
    find_phrase(&fold(text), &fold(phrase)).is_some()
}

/// Where `needle` sits in `hay` as whole words; both are already folded.
#[must_use]
pub(crate) fn find_phrase(hay: &str, needle: &str) -> Option<Range<usize>> {
    if needle.is_empty() {
        return None;
    }
    let word = |c: char| c.is_alphanumeric() || c == '_';
    let mut from = 0;
    while let Some(found) = hay[from..].find(needle) {
        let start = from + found;
        let end = start + needle.len();
        let clear_before = !hay[..start].chars().next_back().is_some_and(word);
        let clear_after = !hay[end..].chars().next().is_some_and(word);
        if clear_before && clear_after {
            return Some(start..end);
        }
        from = start + hay[start..].chars().next().map_or(1, char::len_utf8);
    }
    None
}

/// The sentence of `text` that holds `cue`, or its first sentence.
fn sentence_with(text: &str, cue: &str) -> String {
    let prose = markdown_prose(text);
    let wanted = fold(cue);
    let mut first = None;
    for sentence in prose.split_sentence_bounds() {
        let trimmed = sentence.trim();
        if trimmed.is_empty() {
            continue;
        }
        first.get_or_insert(trimmed);
        if find_phrase(&fold(trimmed), &wanted).is_some() {
            return trimmed.to_owned();
        }
    }
    first.unwrap_or_default().to_owned()
}

/// The first sentence of a scene's prose, for the quote a warning shows.
#[must_use]
pub fn opening_sentence(text: &str) -> String {
    let prose = markdown_prose(text);
    prose
        .split_sentence_bounds()
        .map(str::trim)
        .find(|sentence| !sentence.is_empty())
        .unwrap_or_default()
        .to_owned()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::story_time::StoryVocabulary;

    fn clock() -> StoryClock {
        StoryClock::new(&StoryVocabulary {
            days: vec!["día".into(), "días".into()],
            day_parts: vec![vec!["mañana".into()], vec!["noche".into()]],
            numbers: vec![("tres".into(), 3)],
            fillers: vec!["de".into()],
            ..StoryVocabulary::default()
        })
    }

    fn rules() -> TimeRules {
        TimeRules {
            after_cues: vec!["al día siguiente".into(), "más tarde".into()],
            before_cues: vec!["años antes".into(), "la víspera".into()],
            retrospective_kinds: vec!["memory".into()],
            cue_chars: 0,
        }
    }

    fn scene<'a>(chapter: usize, when: Option<&'a str>, text: &'a str) -> TimedScene<'a> {
        TimedScene {
            chapter,
            episode: Some(0),
            when,
            kind: None,
            text,
        }
    }

    #[test]
    fn a_calendar_date_and_an_hour_are_read_and_compared() -> Result<(), &'static str> {
        let c = clock();
        let read = |words: &str| read_moment(&c, words).ok_or("not read");
        let day = read("2026-11-15")?;
        let evening = read("2026-11-15 20:30")?;
        let slash = read("15/11/2026 · 21:00")?;
        assert!(day.whole_day() && !evening.whole_day());
        assert_eq!(evening.compare(&slash), Some(Ordering::Less));
        assert_eq!(
            day.compare(&evening),
            None,
            "same day, one says only the day"
        );
        assert_eq!(slash.date().as_deref(), Some("2026-11-15"));
        assert_eq!(
            read_moment(&c, "29/02/2028")
                .and_then(|m| m.date())
                .as_deref(),
            Some("2028-02-29")
        );
        assert_eq!(read_moment(&c, "2026-02-30"), None);
        assert_eq!(read_moment(&c, "2026-11-15 25:00"), None);
        assert_eq!(read_moment(&c, "mañana por la tarde"), None);
        Ok(())
    }

    #[test]
    fn the_stories_own_words_are_a_separate_scale() -> Result<(), &'static str> {
        let c = clock();
        let read = |words: &str| read_moment(&c, words).ok_or("not read");
        let told = read("día 3 · noche")?;
        let dated = read("2026-11-15")?;
        assert_eq!(told.scale(), Scale::Told);
        assert_eq!(told.compare(&dated), None);
        let earlier = read("día 3 · mañana")?;
        assert_eq!(earlier.compare(&told), Some(Ordering::Less));
        Ok(())
    }

    #[test]
    fn a_scene_told_later_that_happens_earlier_is_out_of_order() {
        let scenes = [
            scene(0, Some("2026-11-15 20:30"), "Iris llegó al puerto."),
            scene(0, Some("2026-11-15 18:00"), "Theo esperaba en el muelle."),
        ];
        assert_eq!(
            check_time(&clock(), &rules(), &scenes, &[]),
            [TimeIssue::OutOfOrder { scene: 1, with: 0 }]
        );
    }

    #[test]
    fn a_scene_that_looks_back_is_not_out_of_order() {
        let mut memory = scene(0, Some("2026-11-15 18:00"), "Años antes, Theo esperaba.");
        let scenes = [
            scene(0, Some("2026-11-15 20:30"), "Iris llegó."),
            memory.clone(),
        ];
        assert!(check_time(&clock(), &rules(), &scenes, &[]).is_empty());
        memory.text = "Theo esperaba.";
        memory.kind = Some("memory");
        let scenes = [scene(0, Some("2026-11-15 20:30"), "Iris llegó."), memory];
        assert!(check_time(&clock(), &rules(), &scenes, &[]).is_empty());
    }

    #[test]
    fn scenes_in_other_chapters_are_not_compared() {
        let scenes = [
            scene(0, Some("2026-11-15 20:30"), "Iris llegó."),
            scene(1, Some("2026-11-14 18:00"), "Theo esperaba."),
        ];
        assert!(check_time(&clock(), &rules(), &scenes, &[]).is_empty());
    }

    #[test]
    fn an_opening_cue_that_the_date_contradicts_is_found_with_its_sentence() {
        let scenes = [
            scene(0, Some("2026-11-15 20:30"), "Iris llegó."),
            scene(
                0,
                Some("2026-11-14 09:00"),
                "Al día siguiente, Theo llamó. Nadie contestó.",
            ),
        ];
        let issues = check_time(&clock(), &rules(), &scenes, &[]);
        assert_eq!(
            issues,
            [TimeIssue::CueContradicts {
                scene: 1,
                with: 0,
                cue: "al día siguiente".into(),
                sentence: "Al día siguiente, Theo llamó.".into()
            }]
        );
    }

    #[test]
    fn a_cue_the_date_agrees_with_is_quiet() {
        let scenes = [
            scene(0, Some("2026-11-15 20:30"), "Iris llegó."),
            scene(0, Some("2026-11-16 09:00"), "Al día siguiente, Theo llamó."),
        ];
        assert!(check_time(&clock(), &rules(), &scenes, &[]).is_empty());
    }

    #[test]
    fn a_chapter_outside_its_episodes_span_is_found_once() {
        let scenes = [
            scene(0, Some("2026-11-15"), "Uno."),
            scene(0, Some("2026-11-17"), "Dos."),
            scene(1, Some("2026-11-24"), "Tres."),
            scene(1, Some("2026-11-25"), "Cuatro."),
        ];
        let span = EpisodeSpan {
            episode: 0,
            days: 7,
            starts: None,
        };
        let issues = check_time(&clock(), &rules(), &scenes, &[span]);
        assert_eq!(issues.len(), 1);
        assert!(matches!(
            issues[0],
            TimeIssue::OutsideSpan {
                scene: 2,
                episode: 0,
                ..
            }
        ));
    }

    #[test]
    fn the_work_can_name_where_an_episode_starts() {
        let scenes = [
            scene(0, Some("2026-11-20"), "Uno."),
            scene(0, Some("2026-11-21"), "Dos."),
        ];
        let span = EpisodeSpan {
            episode: 0,
            days: 7,
            starts: Some("2026-11-15".into()),
        };
        assert!(check_time(&clock(), &rules(), &scenes, std::slice::from_ref(&span)).is_empty());
        let late = [scene(0, Some("2026-11-22"), "Uno.")];
        assert_eq!(check_time(&clock(), &rules(), &late, &[span]).len(), 1);
    }

    #[test]
    fn a_scene_without_a_readable_time_is_left_alone() {
        let scenes = [
            scene(0, Some("2026-11-15 20:30"), "Iris llegó."),
            scene(0, Some("cuando cayó la tarde"), "Theo esperaba."),
            scene(0, None, "Nadie."),
        ];
        assert!(check_time(&clock(), &rules(), &scenes, &[]).is_empty());
    }
}
