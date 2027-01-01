//! Paragraphs the AI proposes for one of the author's documents, waiting for her decision.
//!
//! A proposal names a block of the document by its place and the revision of the file it was read
//! at, and carries the exact new text: the block's text with the view's marks added (what «Preparar
//! para la vista» proposes), or a paragraph that goes after it. Nothing is written until the author
//! accepts it, and then only that block changes, through the store. A proposal that no longer fits the
//! document is out of date and offers nothing to apply.
//!
//! The proposals wait in `.vivarium/paragraph-proposals.json` of the folder the document lives in (the
//! work, or the author space for the practice guide), beside what the author set aside, so that the
//! same proposal for the same text is not offered again.

use std::io;
use std::path::PathBuf;

use serde::{Deserialize, Serialize};
use ts_rs::{Config, TS};
use vivarium_core::{Document, ParagraphPlace};

use crate::base::error::EngineError;
use crate::store::{self, Directory, Store};
use crate::team::payload::ReviewStage;

/// A document whose paragraphs the AI may propose.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(
    tag = "kind",
    rename_all = "camelCase",
    rename_all_fields = "camelCase"
)]
pub enum ViewDocument {
    /// One of the work's documents, by the identifier it opens with: `zeed.md`, `tone.md`,
    /// `outline.md` or `where-we-are.md`.
    Work {
        /// The work's identifier.
        work_id: String,
        /// The document's identifier.
        id: String,
    },
    /// The author space's practice guide.
    PracticeGuide,
}

/// Where an accepted paragraph goes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub enum ParagraphChange {
    /// In place of the block it names.
    Replace,
    /// As a new paragraph right after the block it names.
    InsertAfter,
}

impl ParagraphChange {
    pub(crate) fn place(self) -> ParagraphPlace {
        match self {
            ParagraphChange::Replace => ParagraphPlace::Replace,
            ParagraphChange::InsertAfter => ParagraphPlace::After,
        }
    }
}

/// What a proposed paragraph is for: the marks a view recognises («Preparar para la vista»), or the example sentence of
/// one head of the Tono, which its card shows.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub enum ProposalKind {
    /// The block with the view's marks added.
    #[default]
    Marks,
    /// An example paragraph after a head's.
    Example,
}

/// A paragraph the AI proposed for a document, as the author decides it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct ParagraphProposal {
    /// What accepting or setting it aside names.
    pub id: String,
    /// What it is for.
    pub kind: ProposalKind,
    /// Whether it replaces the block or goes after it.
    pub change: ParagraphChange,
    /// The block's place in the document, from 0.
    pub block: u32,
    /// The block's exact text as the AI read it.
    pub before: String,
    /// The exact text proposed: the block's new text, or the paragraph that goes after it.
    pub text: String,
    /// It no longer fits the document: there is nothing to apply.
    pub stale: bool,
}

/// What a run would read of a document, said before it starts.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct ViewMarksReading {
    /// How many of its paragraphs and lists carry no mark the view recognises.
    pub unmarked: u32,
}

/// How a run that proposes marks ended.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct ViewMarksOutcome {
    /// How the run ended.
    pub stage: ReviewStage,
    /// The proposals kept for the author.
    pub proposed: u32,
    /// The proposals refused because they changed more than the marks: dropped, never shown.
    pub refused: u32,
}

pub(crate) fn declarations(config: &Config) -> [String; 6] {
    [
        ViewDocument::decl(config),
        ProposalKind::decl(config),
        ParagraphChange::decl(config),
        ParagraphProposal::decl(config),
        ViewMarksReading::decl(config),
        ViewMarksOutcome::decl(config),
    ]
}

/// One proposal waiting for the author.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct Held {
    pub(crate) id: String,
    /// The document's file, relative to the folder that keeps the list.
    pub(crate) file: String,
    pub(crate) block: u32,
    /// The hash of the file's bytes the proposal was read at.
    pub(crate) revision: String,
    /// What it is for; a proposal kept before examples existed is one of marks.
    #[serde(default)]
    pub(crate) kind: ProposalKind,
    pub(crate) change: ParagraphChange,
    pub(crate) before: String,
    pub(crate) text: String,
}

impl Held {
    /// Whether it still fits the document: the file it was read at, and the words it was read over at its block's
    /// number. Another version of Vivarium may count the blocks of the same file otherwise.
    pub(crate) fn fits(&self, document: &Document, revision: &str) -> bool {
        revision == self.revision && holds(document, self.block, &self.before)
    }

    /// The proposal as the screen shows it, against the document now.
    pub(crate) fn shown(&self, document: &Document, revision: &str) -> ParagraphProposal {
        ParagraphProposal {
            id: self.id.clone(),
            kind: self.kind,
            change: self.change,
            block: self.block,
            before: self.before.clone(),
            text: self.text.clone(),
            stale: !self.fits(document, revision),
        }
    }
}

fn holds(document: &Document, block: u32, text: &str) -> bool {
    usize::try_from(block)
        .ok()
        .and_then(|at| document.blocks().get(at))
        .is_some_and(|found| document.text_of(found) == text)
}

/// A proposal the author set aside, by the text it was about and the text it proposed.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
struct SetAside {
    file: String,
    before: String,
    text: String,
}

impl SetAside {
    fn of(held: &Held) -> Self {
        Self {
            file: held.file.clone(),
            before: store::hash(held.before.as_bytes()),
            text: store::hash(held.text.as_bytes()),
        }
    }
}

#[derive(Default, Serialize, Deserialize)]
struct File {
    #[serde(default)]
    proposals: Vec<Held>,
    #[serde(default)]
    dismissed: Vec<SetAside>,
}

const AT: &str = ".vivarium/paragraph-proposals.json";

fn read(home: &Directory) -> io::Result<(File, Option<String>)> {
    store::review::read_record(home, AT)
}

fn save(
    store: &mut Store,
    home: &Directory,
    file: &File,
    base: Option<&str>,
) -> Result<(), EngineError> {
    let bytes =
        serde_json::to_vec_pretty(file).map_err(|error| EngineError::Io(error.to_string()))?;
    let at = PathBuf::from(AT);
    match base {
        Some(base) => store.write_inside(home, &at, &bytes, base)?,
        None => store.create_inside(home, &at, &bytes, true)?,
    }
    store.versioned_paths(home.path(), &[&at]);
    Ok(())
}

/// What waits for the author about the document `file`.
pub(crate) fn held(home: &Directory, file: &str) -> Result<Vec<Held>, EngineError> {
    let mut found = read(home)?.0.proposals;
    found.retain(|held| held.file == file);
    Ok(found)
}

/// Whether the author already set this proposal aside for this text.
pub(crate) fn set_aside(home: &Directory, held: &Held) -> Result<bool, EngineError> {
    Ok(read(home)?.0.dismissed.contains(&SetAside::of(held)))
}

/// Keeps a proposal, in place of an earlier one about the same block of the same revision.
pub(crate) fn keep(store: &mut Store, home: &Directory, more: Held) -> Result<(), EngineError> {
    let (mut file, base) = read(home)?;
    file.proposals.retain(|found| {
        !(found.file == more.file
            && found.block == more.block
            && found.revision == more.revision
            && found.change == more.change)
    });
    file.proposals.push(more);
    save(store, home, &file, base.as_deref())
}

/// The proposal `id` of the document `file`.
///
/// # Errors
/// When there is no such proposal.
pub(crate) fn find(home: &Directory, file: &str, id: &str) -> Result<Held, EngineError> {
    held(home, file)?
        .into_iter()
        .find(|held| held.id == id)
        .ok_or_else(|| EngineError::NotFound(id.to_owned()))
}

/// Takes a proposal away because the author set it aside, and remembers it for the same text when asked to.
pub(crate) fn dismiss(
    store: &mut Store,
    home: &Directory,
    gone: &Held,
    remember: bool,
) -> Result<(), EngineError> {
    let (mut file, base) = read(home)?;
    file.proposals.retain(|found| found.id != gone.id);
    let aside = SetAside::of(gone);
    if remember && !file.dismissed.contains(&aside) {
        file.dismissed.push(aside);
    }
    save(store, home, &file, base.as_deref())
}

/// Takes an accepted proposal away. The others read at the same revision of the same document move
/// to the document as it is now, at their block's new place, when their block still holds the text
/// they were read with: accepting one proposal does not put the rest out of date.
pub(crate) fn accepted(
    store: &mut Store,
    home: &Directory,
    done: &Held,
    now: &Document,
) -> Result<(), EngineError> {
    let (mut file, base) = read(home)?;
    let revision = store::hash(now.source().as_bytes());
    file.proposals.retain(|found| found.id != done.id);
    for other in &mut file.proposals {
        if other.file == done.file && other.revision == done.revision {
            rebase(other, done, now, &revision);
        }
    }
    save(store, home, &file, base.as_deref())
}

/// Moves a proposal to the document after `done` was accepted, when its block is still as it was read.
fn rebase(other: &mut Held, done: &Held, now: &Document, revision: &str) {
    let shifted = done.change == ParagraphChange::InsertAfter && other.block > done.block;
    let block = if shifted {
        other.block + 1
    } else {
        other.block
    };
    if holds(now, block, &other.before)
        && !(other.block == done.block && done.change == ParagraphChange::Replace)
    {
        other.block = block;
        revision.clone_into(&mut other.revision);
    }
}
