//! Publishing a whole work (P27): what goes out, its HTML and PDF in the folder the author chose,
//! and the record of the last time she said she had published it, with what changed since.

/// Where a work keeps what it last published.
mod since;

use std::path::Path;
use std::sync::atomic::Ordering;

use vivarium_core::{BlockMark, Document, OutputBlock, Status};

use crate::base::error::EngineError;
use crate::engine::Engine;
use crate::kit::payload::Gender;
use crate::kit::{self, Release};
use crate::library::space;
use crate::publishing::book::{
    Reading, Text, changed, count, found, groups, made_of, mark, record_of, written,
};
use crate::publishing::outputs;
use crate::publishing::payload::{BookChoice, BookReceipt, BookSummary};
use crate::roots::additions::firm;
use crate::store::undo::Written;
use crate::store::{Directory, Store};
use crate::tree;
use crate::writing::comments;

/// The blocks of a text as they go into a file.
fn going_out(id: &str, document: &Document, release: Release) -> Vec<OutputBlock> {
    let mut blocks = document.output_blocks_of(release.goes_out);
    outputs::pictures::place(id, &mut blocks);
    blocks
}

impl Engine {
    fn read_book(&self, work_id: &str) -> Result<Reading, EngineError> {
        let work = self.state().work(work_id)?;
        let kit = self.work_kit(&work);
        let release = kit::release_of(&kit, &work);
        let nodes = tree::scan(&work, &kit);
        let directory = Directory::open(&work)?;
        let mut texts = Vec::new();
        for (at, node) in nodes.iter().enumerate() {
            if !kit.is_publishable(&node.level.id) {
                continue;
            }
            let bytes = directory.read(Path::new(&node.id))?;
            let source = std::str::from_utf8(&bytes)
                .map_err(|_| EngineError::Invalid(format!("{} is not UTF-8 text", node.id)))?;
            let document = node.document(source.to_owned());
            let marks = document.block_marks();
            let blocks = going_out(&node.id, &document, release);
            let as_prose = document.is_verse().then(|| {
                let prose = Document::parse(source.to_owned());
                mark::of(&going_out(&node.id, &prose, release))
            });
            texts.push(Text {
                at,
                status: node.saved_status,
                held: bytes,
                blocks,
                as_prose,
                only_me: marks
                    .values()
                    .filter(|&&mark| mark == BlockMark::OnlyMe)
                    .count(),
                comments: comments::open_comments(&work, &work.join(&node.id)),
            });
        }
        Ok(Reading {
            work,
            nodes,
            texts,
            release,
        })
    }

    /// What publishing the whole work would take and leave, and what changed since the last time.
    ///
    /// # Errors
    /// When the work is not there or one of its texts cannot be read.
    pub fn book_summary(&self, work_id: &str) -> Result<BookSummary, EngineError> {
        let reading = self.read_book(work_id)?;
        self.summary_of(work_id, &reading)
    }

    fn summary_of(&self, work_id: &str, reading: &Reading) -> Result<BookSummary, EngineError> {
        let root = self.state().root()?.to_path_buf();
        let record = since::shown_record(&reading.work);
        let level = reading
            .texts
            .first()
            .map(|text| &reading.nodes[text.at].level);
        let changed = record
            .as_ref()
            .map_or_else(Vec::new, |record| changed(reading, record));
        Ok(BookSummary {
            title: space::title(&reading.work).unwrap_or_else(|| work_id.to_owned()),
            author: space::display_name(&root),
            noun: level.map(|level| level.noun.clone()).unwrap_or_default(),
            plural: level.map(|level| level.plural.clone()).unwrap_or_default(),
            gender: match level.map(|level| level.gender) {
                Some(vivarium_core::Gender::Feminine) => Gender::Feminine,
                _ => Gender::Masculine,
            },
            installments: reading.release.installments,
            groups: groups(reading),
            done: count(reading, |text| text.done(reading.release)),
            total: count(reading, |_| true),
            written: count(reading, |text| !text.blocks.is_empty()),
            drafts: count(reading, |text| {
                !text.blocks.is_empty() && !text.done(reading.release)
            }),
            tables: found(reading, |block| matches!(block, OutputBlock::Table { .. })),
            pictures: found(reading, |block| {
                matches!(block, OutputBlock::Picture { .. })
            }),
            charts: found(reading, |block| matches!(block, OutputBlock::Chart(_))),
            only_me: u32::try_from(reading.texts.iter().map(|text| text.only_me).sum::<usize>())
                .unwrap_or(u32::MAX),
            comments: reading.texts.iter().map(|text| text.comments).sum(),
            record_unread: record.is_none() && record_of(&reading.work).is_err(),
            published_on: record.map(|record| record.day),
            changed: changed.iter().map(|node| node.label.clone()).collect(),
        })
    }

    /// Stops the saving of a whole work that is under way: it writes nothing.
    pub fn cancel_book(&self) {
        self.book_cancels.fetch_add(1, Ordering::SeqCst);
    }

    /// Writes the HTML and the PDF of the work into the folder chosen for it. One that fails says
    /// why and leaves no half file, and never takes the other with it. Cancelled in time, it
    /// writes neither.
    ///
    /// # Errors
    /// When the work cannot be read or the folder is gone or inside the work.
    pub fn save_book(
        &self,
        work_id: &str,
        choice: &BookChoice,
    ) -> Result<BookReceipt, EngineError> {
        let asked = self.book_cancels.load(Ordering::SeqCst);
        self.save_book_unless(work_id, choice, &|| {
            self.book_cancels.load(Ordering::SeqCst) != asked
        })
    }

    pub(crate) fn save_book_unless(
        &self,
        work_id: &str,
        choice: &BookChoice,
        stopped: &dyn Fn() -> bool,
    ) -> Result<BookReceipt, EngineError> {
        let reading = self.read_book(work_id)?;
        let summary = self.summary_of(work_id, &reading)?;
        let nothing = BookReceipt {
            folder: None,
            files: Vec::new(),
            failed: Vec::new(),
            pictures_left: 0,
        };
        let Some(folder) = outputs::folder_of(self.state().root()?, work_id)? else {
            return Ok(nothing);
        };
        let folder = outputs::check_folder(&folder, &reading.work)?;
        let made = made_of(&reading, &summary, choice, stopped)?;
        if stopped() {
            return Ok(nothing);
        }
        Ok(written(&folder, work_id, made))
    }
}

impl Engine {
    /// What a text establishes is firm once `status` settles it: published, or approved in a work that
    /// comes out together. The roots that says so in are written over, and returned.
    pub(crate) fn firm_when_settled(
        &self,
        store: &mut Store,
        work: &Path,
        branch_id: &str,
        status: Status,
    ) -> Vec<Written> {
        let kit = self.work_kit(work);
        if !status.is_firm(kit::release_of(&kit, work).installments) {
            return Vec::new();
        }
        Directory::open(work).map_or_else(
            |_| Vec::new(),
            |directory| firm(store, &directory, branch_id, &kit::additions(&kit)),
        )
    }
}
