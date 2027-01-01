//! A note of the notebook as its page writes it: read as the blocks the editor shows, and saved by putting back only what
//! the author changed. A saved conversation is read message by message, and each one is written in its own place.

use std::path::Path;

use serde::{Deserialize, Serialize};
use ts_rs::TS;
use vivarium_core::{Document, RootHeader, TalkPart, read_talk, split, with_message};

use crate::base::error::EngineError;
use crate::notebook::{CONVERSATION, NotebookEntry, with_front};
use crate::store::{self, Directory, Store};
use crate::text::blocks::{blocks_of, edit};
use crate::text::payload::{Block, BlockEdit};

/// One stretch of a note: the whole text of a note of her own, or one message or proposal of a saved conversation.
#[derive(Debug, Clone, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct NotePart {
    /// The words that name who speaks; none in a note of her own.
    pub speaker: Option<String>,
    /// Whether the author says it.
    pub mine: bool,
    /// Whether it is a proposal the conversation held.
    pub proposal: bool,
    /// The number its first block has among those of the file, from 0, as the search counts them.
    pub first: usize,
    /// Its text, as the editor shows it.
    pub blocks: Vec<Block>,
}

/// A note as its page opens it.
#[derive(Debug, Clone, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct NotePage {
    /// Its line in the list.
    pub entry: NotebookEntry,
    /// The file as read: what her edits are applied to.
    pub source: String,
    /// The title she gave it; empty when she gave none.
    pub title: String,
    /// Its text, in order.
    pub parts: Vec<NotePart>,
}

/// What the author has written in an open note, against the file as it was opened.
#[derive(Debug, Clone, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct NoteDraft {
    /// The hash of the file as it is on disk, as far as the page knows.
    pub revision: String,
    /// The file as the page opened it: the blocks of the edits are blocks of this text.
    pub source: String,
    /// Her title; empty for none.
    pub title: String,
    /// The blocks of each part, all of them.
    pub parts: Vec<Vec<BlockEdit>>,
}

/// Writes the note over the file the page knows. With no revision, the file is gone and hers takes its place.
pub(crate) fn put_back(
    store: &mut Store,
    work: &Directory,
    file: &Path,
    (revision, next): (&str, &str),
) -> Result<(), EngineError> {
    let Ok(disk) = work.read(file) else {
        if !revision.is_empty() {
            return Err(EngineError::ExternalEditConflict);
        }
        return Ok(store.create_inside(work, file, next.as_bytes(), true)?);
    };
    if store::hash(&disk) != revision {
        return Err(EngineError::ExternalEditConflict);
    }
    if next.as_bytes() != disk {
        store.write_inside(work, file, next.as_bytes(), revision)?;
    }
    Ok(())
}

pub(crate) fn unreadable() -> EngineError {
    EngineError::Invalid("the note cannot be read".to_owned())
}

/// The messages of a file that holds a conversation; none for a note of her own.
pub(crate) fn talk_of(source: &str) -> Option<Vec<TalkPart>> {
    let parts = split(source);
    RootHeader::read(parts.front)?.text(CONVERSATION)?;
    Some(read_talk(parts.body))
}

pub(crate) fn blocks_in(text: &str) -> Vec<Block> {
    blocks_of(&Document::parse(text.to_owned()))
}

/// Where each block of the file's text starts in its body.
pub(crate) fn starts_in(source: &str) -> Vec<usize> {
    let file = Document::parse(source.to_owned());
    let body = source.len() - file.body().len();
    file.blocks()
        .iter()
        .map(|block| file.start_of(block) - body)
        .collect()
}

pub(crate) fn page(entry: NotebookEntry, source: String) -> NotePage {
    let body = split(&source).body;
    let parts = match talk_of(&source) {
        Some(talk) => {
            let starts = starts_in(&source);
            talk.iter()
                .map(|part| NotePart {
                    speaker: Some(part.speaker.clone()),
                    mine: part.is_mine(),
                    proposal: part.is_proposal(),
                    first: starts.partition_point(|start| *start < part.range.start),
                    blocks: blocks_in(&part.text(body)),
                })
                .collect()
        }
        None => vec![NotePart {
            speaker: None,
            mine: true,
            proposal: false,
            first: 0,
            blocks: blocks_in(body),
        }],
    };
    let title = if entry.untitled {
        String::new()
    } else {
        entry.title.clone()
    };
    NotePage {
        entry,
        title,
        parts,
        source,
    }
}

/// The file with its front matter and the blank lines under it, and no text.
pub(crate) fn without_text(source: &str) -> String {
    let body = split(source).body;
    let text = body.trim_start_matches(['\r', '\n']);
    source[..source.len() - text.len()].to_owned()
}

/// The text with the edits of its blocks, or nothing when they say what it said.
pub(crate) fn composed(text: &str, edits: Vec<BlockEdit>) -> Result<Option<String>, EngineError> {
    let document = Document::parse(text.to_owned());
    let next = document.compose(&edits.into_iter().map(edit).collect::<Vec<_>>())?;
    Ok((next.source() != document.source()).then(|| next.source().to_owned()))
}

/// The body with each part that changed written in its place.
pub(crate) fn body_written(
    source: &str,
    mut edits: Vec<Vec<BlockEdit>>,
) -> Result<String, EngineError> {
    let body = split(source).body;
    let talk = talk_of(source);
    if edits.len() != talk.as_ref().map_or(1, Vec::len) {
        return Err(EngineError::Invalid("the note has other parts".to_owned()));
    }
    let Some(talk) = talk else {
        let only = edits.pop().unwrap_or_default();
        return Ok(composed(body, only)?.unwrap_or_else(|| body.to_owned()));
    };
    let mut next = body.to_owned();
    // From the last one, so that the places of the ones before it stay where they were read.
    for (part, edits) in talk.iter().zip(edits).rev() {
        if let Some(text) = composed(&part.text(body), edits)? {
            next = with_message(&next, part, &text);
        }
    }
    Ok(next)
}

/// The file with her title and her text, and nothing else touched.
pub(crate) fn written(
    source: &str,
    title: &str,
    edits: Vec<Vec<BlockEdit>>,
) -> Result<String, EngineError> {
    let parts = split(source);
    let body = body_written(source, edits)?;
    let next = format!("{}{}{body}", parts.bom, parts.front);
    let header = RootHeader::read(parts.front).ok_or_else(unreadable)?;
    let had = header.text("title").map(str::trim).unwrap_or_default();
    let title = title.split_whitespace().collect::<Vec<_>>().join(" ");
    if title == vivarium_core::tidy_title(had) {
        return Ok(next);
    }
    with_front(&next, "title", &title)
}
