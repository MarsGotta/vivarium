//! The conversations of the chat: what the author asked and what was answered, newest conversation first.

use std::io;
use std::path::Path;

use vivarium_core::instant_of;

use super::{Gathered, Parsed, Passage, Reading, block_passages};
use crate::search::work_search::Unread;
use crate::search::work_search::types::{SearchArea, SearchPlace, SearchSpeaker, SearchSpot};
use crate::team::chat::{self, ChatTurn, Conversation};

pub(super) fn read(reading: &Reading<'_>, gathered: &mut Gathered) {
    let mut found = Vec::new();
    for id in ids(reading, gathered) {
        let file = Path::new(chat::FOLDER).join(format!("{id}.json"));
        let parsed = reading
            .memory
            .parsed(&reading.work, &file, |_| parsed(reading, &id));
        match parsed {
            Ok(parsed) => found.extend(parsed.place.clone().map(|place| (place, parsed))),
            Err(Unread::Unreadable) => {
                gathered.missed(SearchArea::Conversations, &id, said_title(reading, &file));
            }
            Err(Unread::Absent) => {}
        }
    }
    found.sort_by_cached_key(|(place, _)| newest_first(place));
    for (place, parsed) in found {
        gathered.add(place, parsed);
    }
}

/// The title of a conversation that cannot be read whole, when that much of it can.
fn said_title(reading: &Reading<'_>, file: &Path) -> String {
    let bytes = reading.work.read(file).unwrap_or_default();
    let value: serde_json::Value = serde_json::from_slice(&bytes).unwrap_or_default();
    value["title"].as_str().unwrap_or_default().to_owned()
}

fn newest_first(place: &SearchPlace) -> (std::cmp::Reverse<Option<i64>>, String) {
    let updated = match place {
        SearchPlace::Conversations { updated_at, .. } => instant_of(updated_at),
        _ => None,
    };
    (std::cmp::Reverse(updated), place.id().to_owned())
}

fn ids(reading: &Reading<'_>, gathered: &mut Gathered) -> Vec<String> {
    let entries = match reading.work.entries(Path::new(chat::FOLDER)) {
        Ok(entries) => entries,
        Err(error) => {
            if error.kind() != io::ErrorKind::NotFound {
                gathered.missed(SearchArea::Conversations, chat::FOLDER, String::new());
            }
            return Vec::new();
        }
    };
    entries
        .into_iter()
        .filter_map(|(name, folder)| {
            let id = name.to_str().filter(|_| !folder)?.strip_suffix(".json")?;
            Some(id.to_owned())
        })
        .collect()
}

fn parsed(reading: &Reading<'_>, id: &str) -> Option<Parsed> {
    let Conversation {
        title,
        updated_at,
        turns,
        ..
    } = chat::stored(&reading.work, id)?;
    let place = SearchPlace::Conversations {
        conversation_id: id.to_owned(),
        title,
        updated_at,
    };
    let passages = turns.into_iter().flat_map(said).collect();
    Some(Parsed::of(Some(place), passages))
}

/// The question and the answer of one turn, as they are shown.
fn said(turn: ChatTurn) -> Vec<Passage> {
    let model = turn.model;
    let messages = [
        (SearchSpeaker::Author, turn.question),
        (SearchSpeaker::Assistant { model }, turn.answer),
    ];
    let mut passages = Vec::new();
    for (speaker, message) in messages {
        let first = passages.len();
        let mut start = 0;
        let mut block = None;
        for mut passage in block_passages(message, false) {
            let SearchSpot::Block { index, offset, .. } = passage.spot else {
                continue;
            };
            if block != Some(index) {
                start = passages_end(&passages[first..]);
                block = Some(index);
            }
            passage.spot = SearchSpot::Message {
                turn_id: turn.id.clone(),
                speaker: speaker.clone(),
                offset: start + offset,
            };
            passage.section = None;
            passages.push(passage);
        }
    }
    passages
}

/// Where the next block of a message starts: after the last line of it, and the break.
fn passages_end(message: &[Passage]) -> u32 {
    match message.last().map(|passage| (&passage.spot, &passage.text)) {
        Some((SearchSpot::Message { offset, .. }, text)) => {
            let length = u32::try_from(text.text().encode_utf16().count()).unwrap_or(u32::MAX);
            offset.saturating_add(length).saturating_add(1)
        }
        _ => 0,
    }
}
