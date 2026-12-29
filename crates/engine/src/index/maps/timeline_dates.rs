//! E162 · the events whose words are a date rather than a day of the story: where they sit, whether
//! they are only rough, and how each reads at the scales of the axis, with the one the dates ask for.

use vivarium_core::{DateWords, Dating, Grain, read_date};

use super::timeline::{Placement, ScaleMarks, TimeScale, TimelineEvent, sort_in_story_order};

/// Places the dated events, sorts all of them again, says how each reads at every scale and
/// returns the scale the dates ask for.
pub(super) fn place(
    events: &mut [TimelineEvent],
    words: &DateWords,
    era: &str,
) -> Option<TimeScale> {
    let dates: Vec<Option<Dating>> = events
        .iter_mut()
        .map(|event| date_event(event, words))
        .collect();
    let dated: Vec<Dating> = dates.into_iter().flatten().collect();
    if dated.is_empty() {
        return None;
    }
    sort_in_story_order(events, &mut []);
    for event in events {
        event.marks = event
            .when
            .as_deref()
            .and_then(|text| read_date(text, words))
            .map(|dating| marks(&dating, words, era));
    }
    Some(asked(&dated))
}

fn date_event(event: &mut TimelineEvent, words: &DateWords) -> Option<Dating> {
    let dating = event
        .when
        .as_deref()
        .and_then(|text| read_date(text, words))?;
    event.soft = dating.approximate;
    // The story's own words come first: «día 3» is already placed.
    if event.placement != Placement::Words {
        event.placement = Placement::Words;
        event.order = Some(dating.order());
    }
    Some(dating)
}

/// The dates give the scale: days when all of them are days of one month, months when some date is
/// finer than a year and none is of another year, centuries when they span more than two, years
/// otherwise.
///
/// The axis of the months view asks the same way (`ui/src/rules/season-axis.ts`): the cases both
/// must answer alike are in `timeline_scales.json`, beside this file.
fn asked(dated: &[Dating]) -> TimeScale {
    let first = dated.first().map(|dating| dating.from);
    let one_year = dated.iter().all(|dating| {
        Some(dating.from.year) == first.map(|when| when.year) && dating.to.year == dating.from.year
    });
    let one_month = dated.iter().all(|dating| {
        dating.grain == Grain::Day
            && Some(dating.from.month) == first.map(|when| when.month)
            && dating.to.month == dating.from.month
    });
    let years = dated
        .iter()
        .flat_map(|dating| [dating.from.year, dating.to.year])
        .flatten();
    let span = years
        .clone()
        .max()
        .zip(years.min())
        .map_or(0, |(last, first)| last - first);
    if one_year && one_month {
        TimeScale::Days
    } else if one_year && dated.iter().any(|dating| dating.grain < Grain::Year) {
        TimeScale::Months
    } else if span > 200 {
        TimeScale::Centuries
    } else {
        TimeScale::Years
    }
}

/// A date at each scale. One said more coarsely than a scale reads as it was said.
fn marks(dating: &Dating, words: &DateWords, era: &str) -> ScaleMarks {
    let month = dating
        .from
        .month
        .and_then(|month| words.months.get(usize::from(month.saturating_sub(1))))
        .cloned();
    let year = dating.from.year.map(|year| year_label(year, era));
    let century = dating.from.year.map(|year| century_label(year, words, era));
    let years = if dating.grain == Grain::Century {
        century.clone()
    } else {
        year.or_else(|| month.clone())
    };
    let months = month.or_else(|| years.clone());
    let days = match dating.from.day {
        Some(day) => months.as_ref().map(|month| format!("{day} {month}")),
        None => months.clone(),
    };
    ScaleMarks {
        days,
        months,
        centuries: century.or_else(|| years.clone()),
        years,
    }
}

/// «siglo XVI», with the word the kit's language has for it.
fn century_label(year: i32, words: &DateWords, era: &str) -> String {
    let word = words.century.first().map_or("", String::as_str);
    let number = (year.unsigned_abs().saturating_sub(1)) / 100 + 1;
    let label = format!("{word} {}", roman(number));
    if year < 0 {
        format!("{label} {era}")
    } else {
        label
    }
}

fn roman(mut number: u32) -> String {
    const STEPS: [(u32, &str); 9] = [
        (100, "C"),
        (90, "XC"),
        (50, "L"),
        (40, "XL"),
        (10, "X"),
        (9, "IX"),
        (5, "V"),
        (4, "IV"),
        (1, "I"),
    ];
    let mut said = String::new();
    for (value, letters) in STEPS {
        while number >= value {
            said.push_str(letters);
            number -= value;
        }
    }
    said
}

fn year_label(year: i32, era: &str) -> String {
    if year < 0 {
        format!("{} {era}", year.unsigned_abs())
    } else {
        year.to_string()
    }
}

#[cfg(test)]
mod tests {
    use serde::Deserialize;
    use vivarium_core::{Dating, Grain, When};

    use super::{TimeScale, asked};

    #[derive(Deserialize)]
    struct Case {
        scale: String,
        dates: Vec<Said>,
    }

    #[derive(Deserialize)]
    struct Said {
        from: End,
        to: End,
        epoch: bool,
    }

    #[derive(Clone, Copy, Deserialize)]
    struct End {
        year: Option<i32>,
        month: Option<u8>,
        day: Option<u8>,
    }

    fn grain(end: End) -> Grain {
        match (end.day, end.month) {
            (Some(_), _) => Grain::Day,
            (None, Some(_)) => Grain::Month,
            (None, None) => Grain::Year,
        }
    }

    fn when(end: End) -> When {
        When {
            year: end.year,
            month: end.month,
            day: end.day,
        }
    }

    fn dating(said: &Said) -> Dating {
        let coarsest = grain(said.from).max(grain(said.to));
        Dating {
            from: when(said.from),
            to: when(said.to),
            grain: if said.epoch { Grain::Century } else { coarsest },
            approximate: false,
        }
    }

    fn name(scale: TimeScale) -> &'static str {
        match scale {
            TimeScale::Days => "days",
            TimeScale::Months => "months",
            TimeScale::Years => "years",
            TimeScale::Centuries => "centuries",
        }
    }

    #[test]
    fn e162_the_scale_asked_for_is_the_one_the_months_view_asks_for() {
        let cases: Vec<Case> =
            serde_json::from_str(include_str!("timeline_scales.json")).unwrap_or_default();
        assert!(!cases.is_empty());
        for case in cases {
            let dated: Vec<Dating> = case.dates.iter().map(dating).collect();
            assert_eq!(name(asked(&dated)), case.scale);
        }
    }
}
