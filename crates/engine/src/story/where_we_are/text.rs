//! What the view recognises in the text of `where-we-are.md` (the note the last session closed with) and what
//! it leaves under «Notas», and the pending rows it reads from what the engine already keeps: the decisions
//! the text still contradicts and the threads the story has open.

use std::cmp::Reverse;
use std::path::Path;

use vivarium_core::{CalendarDay as Day, Document};

use crate::notebook::decisions::{PlotDecision, RetiredHit, RetiredPlace};
use crate::store::Directory;
use crate::story::where_we_are::text;

/// The file at the root of a work that says where the work stands.
pub(crate) const WHERE_WE_ARE: &str = "where-we-are.md";

/// The text of `where-we-are.md` as it is saved, when the work has one.
pub(crate) fn saved(directory: &Directory) -> Option<Document> {
    let source = directory
        .read(Path::new(WHERE_WE_ARE))
        .ok()
        .and_then(|bytes| String::from_utf8(bytes).ok())?;
    Some(Document::parse(source))
}

/// Whether a document of the work is `where-we-are.md`.
pub(crate) fn is_where_we_are(document_id: &str) -> bool {
    document_id == WHERE_WE_ARE
}

/// The note the last session closed with (its place, its text after the bold opening, and the day the opening
/// names) and the place of every other block of the text, in order. The note is the newest paragraph that opens in
/// bold with a day, «**13 de diciembre, por la noche.** …», the first in the text when several share it; a
/// day written without its year is the latest that is not after today. An HTML comment is not shown.
pub(crate) fn recognised(
    document: &Document,
    months: &[String],
    today: Day,
) -> (Option<(usize, String, Day)>, Vec<usize>) {
    let blocks: Vec<&str> = document
        .blocks()
        .iter()
        .map(|block| document.text_of(block))
        .collect();
    let note = blocks
        .iter()
        .enumerate()
        .filter_map(|(at, text)| {
            let (month, day) = text::lead_day(text.trim_start(), months)?;
            Some((today.latest_with(month, day)?, at, after_lead(text)?))
        })
        .max_by_key(|(day, at, _)| (*day, Reverse(*at)));
    let used = note.as_ref().map(|(_, at, _)| *at);
    let notes = blocks
        .iter()
        .enumerate()
        .filter(|(at, text)| Some(*at) != used && !is_comment(text))
        .map(|(at, _)| at)
        .collect();
    (note.map(|(day, at, text)| (at, text, day)), notes)
}

/// A paragraph after its bold opening, on one line.
pub(crate) fn after_lead(text: &str) -> Option<String> {
    let rest = text.trim_start().strip_prefix("**")?;
    let after = &rest[rest.find("**")? + 2..];
    let line = after.split_whitespace().collect::<Vec<_>>().join(" ");
    (!line.is_empty()).then_some(line)
}

pub(crate) fn is_comment(text: &str) -> bool {
    let text = text.trim();
    text.is_empty() || (text.starts_with("<!--") && text.ends_with("-->"))
}

/// The places that tell one of the decision's own phrases, with only those sentences; never its own file.
pub(crate) fn telling(places: &[RetiredPlace], decision: &PlotDecision) -> Vec<RetiredPlace> {
    let own: Vec<String> = decision
        .retired_phrases
        .iter()
        .map(|phrase| phrase.to_lowercase())
        .collect();
    places
        .iter()
        .filter(|place| place.id != decision.id)
        .filter_map(|place| {
            let hits: Vec<RetiredHit> = place
                .hits
                .iter()
                .filter(|hit| own.contains(&hit.phrase.to_lowercase()))
                .cloned()
                .collect();
            (!hits.is_empty()).then(|| RetiredPlace {
                hits,
                ..place.clone()
            })
        })
        .collect()
}

/// The month and day the bold lead of a line names, «**A 9 de diciembre.**» as (12, 9).
pub(crate) fn lead_day(line: &str, months: &[String]) -> Option<(u32, u32)> {
    let lead = line.strip_prefix("**")?.split("**").next()?.to_lowercase();
    let words: Vec<&str> = lead
        .split(|c: char| !c.is_alphanumeric())
        .filter(|word| !word.is_empty())
        .collect();
    words.windows(3).find_map(|window| {
        let [day, de, month] = window else {
            return None;
        };
        let day = day
            .parse::<u32>()
            .ok()
            .filter(|day| (1..=31).contains(day))?;
        let month = months
            .iter()
            .position(|name| name.to_lowercase() == *month)?;
        (*de == "de").then(|| (u32::try_from(month).unwrap_or(0) + 1, day))
    })
}
