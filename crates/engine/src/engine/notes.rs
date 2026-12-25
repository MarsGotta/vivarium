//! A note of the notebook as its page writes it: read as the blocks the editor shows, and saved by putting back only what
//! the author changed. A saved conversation is read message by message, and each one is written in its own place.

use std::path::Path;

use serde::{Deserialize, Serialize};
use ts_rs::TS;
use vivarium_core::{Document, RootHeader, TalkPart, read_talk, split, with_message};

use super::outside::{OUTSIDE, UNSAVED};
use super::{Engine, EngineEvent, blocks_of, edit, lock};
use crate::error::EngineError;
use crate::notebook::{self, CONVERSATION, EDITED, NOTE, NewEntry, NotebookEntry, with_front};
use crate::payload::{Block, BlockEdit};
use crate::store::{self, Directory, Store};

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

impl Engine {
    /// Reads a note of the notebook. Nothing is written.
    ///
    /// # Errors
    /// When the note is not there or its file cannot be read as a note.
    pub fn read_note(&self, work_id: &str, id: &str) -> Result<NotePage, EngineError> {
        let path = self.work(work_id)?;
        let config = self.notebook_config(&path)?;
        let work = Directory::open(&path)?;
        if !notebook::is_note(&config, id) {
            return Err(EngineError::NotFound(id.to_owned()));
        }
        let bytes = work
            .read(Path::new(id))
            .map_err(|_| EngineError::NotFound(id.to_owned()))?;
        let source = String::from_utf8(bytes).map_err(|_| unreadable())?;
        let entry = notebook::entry_of(&config, NOTE, id, &source, false).ok_or_else(unreadable)?;
        Ok(page(entry, source))
    }

    /// Starts a note with what the author wrote first. Nothing is written while there is nothing in it.
    ///
    /// # Errors
    /// When there is neither a title nor text, or the file cannot be written.
    pub fn create_note(
        &self,
        work_id: &str,
        title: &str,
        edits: Vec<BlockEdit>,
    ) -> Result<NotePage, EngineError> {
        let body = composed("", edits)?.unwrap_or_default();
        let entry = {
            let mut state = lock(&self.state);
            let path = state.work(work_id)?;
            let config = self.notebook_config(&path)?;
            let work = Directory::open(&path)?;
            let _files = store::review::lock_at(&work)?;
            let today = self.today();
            let new = NewEntry {
                kind: NOTE,
                title,
                date: &today,
                body: &body,
                ..Default::default()
            };
            notebook::create(&mut state.store, &work, &config, &new)?
        };
        let mut page = self.read_note(work_id, &entry.id)?;
        page.source = without_text(&page.source);
        Ok(page)
    }

    /// Saves what the author wrote in a note, when its file is still the one the page knows. Only what she changed is
    /// written again, and the note says when it was edited.
    ///
    /// # Errors
    /// When the file changed outside Vivarium, is gone, or cannot be written.
    pub fn save_note(
        &self,
        work_id: &str,
        id: &str,
        draft: NoteDraft,
    ) -> Result<NotebookEntry, EngineError> {
        let mut next = written(&draft.source, &draft.title, draft.parts)?;
        if next != draft.source {
            next = with_front(&next, EDITED, &(self.now)())?;
        }
        let mut state = lock(&self.state);
        let path = state.work(work_id)?;
        let config = self.notebook_config(&path)?;
        let work = Directory::open(&path)?;
        let _files = store::review::lock_at(&work)?;
        let file = Path::new(id);
        if !notebook::is_note(&config, id) {
            return Err(EngineError::NotFound(id.to_owned()));
        }
        put_back(&mut state.store, &work, file, (&draft.revision, &next))?;
        notebook::entry_of(&config, NOTE, id, &next, false).ok_or_else(unreadable)
    }

    /// Puts both texts of a note into versions when another program changed it under words of hers not written yet: the file
    /// as it is, and the note as she has it. She is being asked which to keep, and the other must not be lost. The note itself
    /// is not touched.
    ///
    /// Returns whether a version was recorded: not when the space keeps none.
    ///
    /// # Errors
    /// When there is no such note or what she wrote does not fit the file she opened.
    pub fn keep_both_notes(
        &self,
        work_id: &str,
        id: &str,
        draft: NoteDraft,
    ) -> Result<bool, EngineError> {
        let mine = written(&draft.source, &draft.title, draft.parts)?;
        let _one_at_a_time = lock(&self.recording);
        let path = self.work(work_id)?;
        let root = lock(&self.state).root()?.to_path_buf();
        if !notebook::is_note(&self.notebook_config(&path)?, id) {
            return Err(EngineError::NotFound(id.to_owned()));
        }
        let work = Directory::open(&path)?;
        let _files = store::review::lock_at(&work)?;
        let (file, now) = (Path::new(id), (self.now)());
        let keep = |subject: &str, bytes: Vec<u8>| {
            store::record_with(&root, &work, file, subject, &now, Some(bytes)).is_some()
        };
        let theirs = work.read(file).is_ok_and(|bytes| keep(OUTSIDE, bytes));
        let kept = keep(UNSAVED, mine.into_bytes()) || theirs;
        if kept {
            let _ = self.events.send(EngineEvent::VersionsChanged);
        }
        Ok(kept)
    }

    /// The messages of a saved conversation, in order: who speaks, and what it says as Markdown.
    ///
    /// # Errors
    /// As [`Engine::read_note`]; a note that holds no conversation has no messages.
    pub fn conversation_messages(
        &self,
        work_id: &str,
        id: &str,
    ) -> Result<Vec<(String, String)>, EngineError> {
        let source = self.read_note(work_id, id)?.source;
        let body = split(&source).body;
        Ok(talk_of(&source)
            .unwrap_or_default()
            .iter()
            .map(|part| (part.speaker.clone(), part.text(body)))
            .collect())
    }
}

/// Writes the note over the file the page knows. With no revision, the file is gone and hers takes its place.
fn put_back(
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
        store
            .write_inside(work, file, next.as_bytes(), revision)
            .map_err(crate::engine::refused)?;
    }
    Ok(())
}

fn unreadable() -> EngineError {
    EngineError::Invalid("the note cannot be read".to_owned())
}

/// The messages of a file that holds a conversation; none for a note of her own.
fn talk_of(source: &str) -> Option<Vec<TalkPart>> {
    let parts = split(source);
    RootHeader::read(parts.front)?.text(CONVERSATION)?;
    Some(read_talk(parts.body))
}

fn blocks_in(text: &str) -> Vec<Block> {
    blocks_of(&Document::parse(text.to_owned()))
}

/// Where each block of the file's text starts in its body.
fn starts_in(source: &str) -> Vec<usize> {
    let file = Document::parse(source.to_owned());
    let body = source.len() - file.body().len();
    file.blocks()
        .iter()
        .map(|block| file.start_of(block) - body)
        .collect()
}

fn page(entry: NotebookEntry, source: String) -> NotePage {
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
fn without_text(source: &str) -> String {
    let body = split(source).body;
    let text = body.trim_start_matches(['\r', '\n']);
    source[..source.len() - text.len()].to_owned()
}

/// The text with the edits of its blocks, or nothing when they say what it said.
fn composed(text: &str, edits: Vec<BlockEdit>) -> Result<Option<String>, EngineError> {
    let document = Document::parse(text.to_owned());
    let next = document.compose(&edits.into_iter().map(edit).collect::<Vec<_>>())?;
    Ok((next.source() != document.source()).then(|| next.source().to_owned()))
}

/// The body with each part that changed written in its place.
fn body_written(source: &str, mut edits: Vec<Vec<BlockEdit>>) -> Result<String, EngineError> {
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
fn written(source: &str, title: &str, edits: Vec<Vec<BlockEdit>>) -> Result<String, EngineError> {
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
