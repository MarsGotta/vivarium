//! Publishing a whole work (P27): what goes out, its HTML and PDF in the folder the author chose,
//! and the record of the last time she said she had published it, with what changed since.

use std::collections::BTreeMap;
use std::fs;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};
use std::sync::atomic::Ordering;

use serde::{Deserialize, Serialize};
use vivarium_core::{
    BlockMark, Book, BookPart, Document, OutputBlock, Run, Status, html_book, pdf_book,
    take_sources,
};

use super::{Engine, lock};
use crate::error::EngineError;
use crate::kit::Release;
use crate::payload::{
    BookChoice, BookFailure, BookGroup, BookReceipt, BookSummary, BookWhy, Gender,
};
use crate::store::{self, Directory, Store, WriteError};
use crate::tree::{self, Node};
use crate::{comments, outputs, space};

/// Where a work keeps what it last published.
mod since;

pub(crate) const RECORD: &str = ".vivarium/publication.json";

/// What the author last marked as published: the day, and what each text said then.
#[derive(Debug, Default, Serialize, Deserialize)]
struct Record {
    day: String,
    texts: BTreeMap<String, String>,
}

/// One text of the work as it would go out.
struct Text {
    at: usize,
    status: Option<Status>,
    blocks: Vec<OutputBlock>,
    only_me: usize,
    comments: u32,
}

impl Text {
    /// Whether it goes out when only what is finished does.
    fn done(&self, release: Release) -> bool {
        self.status
            .is_some_and(|status| status.is_firm(release.installments))
    }

    fn said(&self) -> String {
        // The paths of its pictures count too, so that changing one is a change.
        store::hash(format!("{:?}", self.blocks).as_bytes())
    }
}

/// The texts of a work in the order of its tree.
struct Reading {
    work: PathBuf,
    nodes: Vec<Node>,
    texts: Vec<Text>,
    release: Release,
}

impl Engine {
    fn read_book(&self, work_id: &str) -> Result<Reading, EngineError> {
        let work = lock(&self.state).work(work_id)?;
        let kit = self.work_kit(&work);
        let release = crate::kit::release_of(&kit, &work);
        let nodes = tree::scan(&work, &kit);
        let directory = Directory::open(&work)?;
        let mut texts = Vec::new();
        for (at, node) in nodes.iter().enumerate() {
            if !kit.is_publishable(&node.level.id) {
                continue;
            }
            let bytes = directory.read(Path::new(&node.id))?;
            let source = String::from_utf8(bytes)
                .map_err(|_| EngineError::Invalid(format!("{} is not UTF-8 text", node.id)))?;
            let document = Document::parse(source);
            let marks = document.block_marks();
            let mut blocks = document.output_blocks_of(release.goes_out);
            outputs::pictures::place(&node.id, &mut blocks);
            texts.push(Text {
                at,
                status: node.saved_status,
                blocks,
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
        let root = lock(&self.state).root()?.to_path_buf();
        let record = record_of(&reading.work);
        let level = reading
            .texts
            .first()
            .map(|text| &reading.nodes[text.at].level);
        let changed = record
            .as_ref()
            .map_or_else(Vec::new, |record| changed(reading, record));
        Ok(BookSummary {
            title: space::summary(&reading.work, &self.kit)
                .map_or_else(|| work_id.to_owned(), |found| found.title),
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

    pub(super) fn save_book_unless(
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
        let Some(folder) = outputs::folder_of(lock(&self.state).root()?, work_id)? else {
            return Ok(nothing);
        };
        let folder = outputs::check_folder(&folder, &reading.work)?;
        let made = made_of(&reading, &summary, choice, stopped)?;
        if stopped() {
            return Ok(nothing);
        }
        let state = lock(&self.state);
        Ok(written(&state.store, &folder, work_id, made))
    }
}

fn record_of(work: &Path) -> Option<Record> {
    serde_json::from_slice(&fs::read(work.join(RECORD)).ok()?).ok()
}

fn write_record(store: &mut Store, work: &Directory, bytes: &[u8]) -> Result<(), EngineError> {
    let relative = Path::new(RECORD);
    match work.read(relative) {
        Ok(held) => store
            .write_inside(work, relative, bytes, &store::hash(&held))
            .map_err(crate::engine::refused),
        Err(error) if error.kind() == ErrorKind::NotFound => {
            Ok(store.create_inside(work, relative, bytes, true)?)
        }
        Err(error) => Err(error.into()),
    }
}

/// Writes each file on its own: one that fails never takes the other with it.
fn written(store: &Store, folder: &Path, work_id: &str, made: Made) -> BookReceipt {
    let mut files = Vec::new();
    let mut failed = Vec::new();
    for (extension, bytes) in made.files {
        let name = format!("{work_id}.{extension}");
        match write_file(store, &folder.join(&name), &bytes) {
            Ok(()) => files.push(name),
            Err(why) => failed.push(BookFailure { name, why }),
        }
    }
    BookReceipt {
        folder: Some(folder.to_string_lossy().into_owned()),
        files,
        failed,
        pictures_left: made.pictures_left,
    }
}

/// Writes one file whole or not at all, and never over a file Vivarium did not make.
fn write_file(store: &Store, path: &Path, bytes: &[u8]) -> Result<(), BookWhy> {
    if fs::read(path).is_ok_and(|held| !outputs::left_by_vivarium(&held)) {
        return Err(BookWhy::Taken);
    }
    store
        .write_output(path, bytes)
        .map_err(|error| match error {
            WriteError::Changed => BookWhy::Other,
            WriteError::Io(error) => match error.kind() {
                ErrorKind::StorageFull | ErrorKind::QuotaExceeded => BookWhy::Full,
                ErrorKind::PermissionDenied | ErrorKind::ReadOnlyFilesystem => BookWhy::Denied,
                _ => BookWhy::Other,
            },
        })
}

fn count(reading: &Reading, which: impl Fn(&Text) -> bool) -> u32 {
    u32::try_from(reading.texts.iter().filter(|text| which(text)).count()).unwrap_or(u32::MAX)
}

/// How many blocks of a kind go out in the whole work.
fn found(reading: &Reading, which: impl Fn(&OutputBlock) -> bool) -> u32 {
    let found = reading
        .texts
        .iter()
        .flat_map(|text| &text.blocks)
        .filter(|block| which(block))
        .count();
    u32::try_from(found).unwrap_or(u32::MAX)
}

/// Whether a block is one the author can leave out of the files all at once.
fn aside(block: &OutputBlock) -> bool {
    matches!(
        block,
        OutputBlock::Table { .. } | OutputBlock::Picture { .. } | OutputBlock::Chart(_)
    )
}

/// The node at the top that holds `at`.
fn top_of(nodes: &[Node], mut at: usize) -> usize {
    while let Some(parent) = nodes[at].parent {
        at = parent;
    }
    at
}

/// How many of the texts under each node at the top are finished.
fn groups(reading: &Reading) -> Vec<BookGroup> {
    let mut groups: BTreeMap<usize, (u32, u32)> = BTreeMap::new();
    for text in &reading.texts {
        let group = groups.entry(top_of(&reading.nodes, text.at)).or_default();
        group.0 += u32::from(text.done(reading.release));
        group.1 += 1;
    }
    groups
        .into_iter()
        .map(|(at, (done, total))| BookGroup {
            name: reading.nodes[at].label.clone(),
            done,
            total,
        })
        .collect()
}

fn changed<'a>(reading: &'a Reading, record: &Record) -> Vec<&'a Node> {
    reading
        .texts
        .iter()
        .filter(|text| {
            record
                .texts
                .get(&reading.nodes[text.at].id)
                .is_some_and(|said| *said != text.said())
        })
        .map(|text| &reading.nodes[text.at])
        .collect()
}

/// The files of a work before they are written.
struct Made {
    files: [(&'static str, Vec<u8>); 2],
    pictures_left: u32,
}

/// The two files of the texts chosen, with their pictures.
fn made_of(
    reading: &Reading,
    summary: &BookSummary,
    choice: &BookChoice,
    stopped: &dyn Fn() -> bool,
) -> Result<Made, EngineError> {
    let book = book_of(reading, summary, choice);
    let blocks = book.parts.iter().flat_map(|part| &part.blocks);
    let pictures = outputs::pictures::load(&Directory::open(&reading.work)?, blocks, stopped);
    let shown = book.parts.iter().flat_map(|part| &part.blocks);
    Ok(Made {
        pictures_left: outputs::pictures::left_out(shown, &pictures),
        files: [
            ("html", html_book(&book, &pictures).into_bytes()),
            ("pdf", pdf_book(&book, &pictures)),
        ],
    })
}

/// Takes the sources out of a text's quotes and notes each once, to list them at the end.
fn note_sources(cited: &mut Vec<String>, blocks: &mut [OutputBlock]) {
    for source in take_sources(blocks) {
        if !cited.contains(&source) {
            cited.push(source);
        }
    }
}

/// The texts chosen, each under the headings that hold it; a group with none of them does not go.
fn book_of(reading: &Reading, summary: &BookSummary, choice: &BookChoice) -> Book {
    let mut parts = Vec::new();
    let mut said: Vec<usize> = Vec::new();
    let mut cited: Vec<String> = Vec::new();
    for text in &reading.texts {
        let goes = if choice.all {
            !text.blocks.is_empty()
        } else {
            text.done(reading.release)
        };
        if !goes {
            continue;
        }
        for at in chain(&reading.nodes, text.at) {
            if at != text.at && !said.contains(&at) {
                said.push(at);
                parts.push(part_of(&reading.nodes[at], Vec::new()));
            }
        }
        let mut blocks: Vec<OutputBlock> = text
            .blocks
            .iter()
            .filter(|block| choice.tables || !aside(block))
            .cloned()
            .collect();
        note_sources(&mut cited, &mut blocks);
        parts.push(part_of(&reading.nodes[text.at], blocks));
    }
    if choice.sources {
        list_sources(&mut parts, cited);
    }
    Book {
        front: choice
            .front
            .then(|| (summary.title.clone(), summary.author.clone())),
        index: choice.index.then(|| "Índice".to_owned()),
        parts,
    }
}

/// What was quoted, at the end of the book under the words of the box that asks for it.
fn list_sources(parts: &mut Vec<BookPart>, cited: Vec<String>) {
    if cited.is_empty() {
        return;
    }
    let items = cited
        .iter()
        .map(|source| vec![OutputBlock::Paragraph(vec![Run::plain(source)])])
        .collect();
    parts.push(BookPart {
        depth: 0,
        title: "De dónde sale cada cita".to_owned(),
        blocks: vec![OutputBlock::List {
            ordered: false,
            start: 1,
            items,
        }],
    });
}

/// The nodes from the top down to `at`.
fn chain(nodes: &[Node], mut at: usize) -> Vec<usize> {
    let mut chain = vec![at];
    while let Some(parent) = nodes[at].parent {
        chain.push(parent);
        at = parent;
    }
    chain.reverse();
    chain
}

fn part_of(node: &Node, blocks: Vec<OutputBlock>) -> BookPart {
    BookPart {
        depth: u8::try_from(node.depth).unwrap_or(u8::MAX),
        title: node.label.clone(),
        blocks,
    }
}

impl Engine {
    /// In a work that comes out together, what a text establishes is firm once it is approved.
    pub(super) fn firm_on_approval(&self, store: &mut Store, work: &Path, branch_id: &str) {
        let kit = self.work_kit(work);
        if crate::kit::release_of(&kit, work).installments {
            return;
        }
        if let Ok(directory) = Directory::open(work) {
            crate::additions::firm(store, &directory, branch_id, &crate::kit::additions(&kit));
        }
    }
}
