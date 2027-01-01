//! Publishing a whole work (P27): what goes out, its HTML and PDF in the folder the author chose,
//! and the record of the last time she said she had published it, with what changed since.

/// The mark of what a text says.
pub(crate) mod mark;

use std::collections::BTreeMap;
use std::fs;
use std::io::{self, ErrorKind};
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use vivarium_core::{Book, BookPart, OutputBlock, Run, Status, html_book, pdf_book, take_sources};

use crate::base::error::EngineError;
use crate::kit::Release;
use crate::publishing::outputs;
use crate::publishing::payload::{
    BookChoice, BookFailure, BookGroup, BookReceipt, BookSummary, BookWhy,
};
use crate::store::layout::PUBLICATION;
use crate::store::review::read_sidecar;
use crate::store::{self, Directory, Store, WriteError};
use crate::tree::Node;

/// What the author last marked as published: the day, and what each text said then.
#[derive(Debug, Default, Serialize, Deserialize)]
pub(crate) struct Record {
    pub(crate) day: String,
    pub(crate) texts: BTreeMap<String, String>,
}

/// One text of the work as it would go out.
pub(crate) struct Text {
    pub(crate) at: usize,
    pub(crate) status: Option<Status>,
    /// The bytes it was read from, which a version kept of this reading holds.
    pub(crate) held: Vec<u8>,
    pub(crate) blocks: Vec<OutputBlock>,
    /// For a poem, the mark of it read as prose, which is what the first versions recorded.
    pub(crate) as_prose: Option<String>,
    pub(crate) only_me: usize,
    pub(crate) comments: u32,
}

impl Text {
    /// Whether it goes out when only what is finished does.
    pub(crate) fn done(&self, release: Release) -> bool {
        self.status
            .is_some_and(|status| status.is_firm(release.installments))
    }

    pub(crate) fn said(&self) -> String {
        // The paths of its pictures count too, so that changing one is a change.
        mark::of(&self.blocks)
    }

    /// Whether it still says what a recorded mark was taken over.
    fn still_says(&self, recorded: &str) -> bool {
        self.said() == recorded || self.as_prose.as_deref() == Some(recorded)
    }
}

/// The texts of a work in the order of its tree.
pub(crate) struct Reading {
    pub(crate) work: PathBuf,
    pub(crate) nodes: Vec<Node>,
    pub(crate) texts: Vec<Text>,
    pub(crate) release: Release,
}

/// What was last marked as published: none when nothing was, an error that names the file when it cannot be read.
pub(crate) fn record_of(work: &Path) -> io::Result<Option<Record>> {
    read_sidecar(&Directory::open(work)?, PathBuf::from(PUBLICATION))?.decode()
}

pub(crate) fn write_record(
    store: &mut Store,
    work: &Directory,
    bytes: &[u8],
) -> Result<(), EngineError> {
    let relative = Path::new(PUBLICATION);
    match work.read(relative) {
        Ok(held) => store
            .write_inside(work, relative, bytes, &store::hash(&held))
            .map_err(EngineError::from),
        Err(error) if error.kind() == ErrorKind::NotFound => {
            Ok(store.create_inside(work, relative, bytes, true)?)
        }
        Err(error) => Err(error.into()),
    }
}

/// Writes each file on its own: one that fails never takes the other with it.
pub(crate) fn written(folder: &Path, work_id: &str, made: Made) -> BookReceipt {
    let mut files = Vec::new();
    let mut failed = Vec::new();
    for (extension, bytes) in made.files {
        let name = format!("{work_id}.{extension}");
        match write_file(&folder.join(&name), &bytes) {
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
pub(crate) fn write_file(path: &Path, bytes: &[u8]) -> Result<(), BookWhy> {
    if fs::read(path).is_ok_and(|held| !outputs::left_by_vivarium(&held)) {
        return Err(BookWhy::Taken);
    }
    Store::write_output(path, bytes).map_err(|error| match error {
        WriteError::Changed => BookWhy::Other,
        WriteError::Io(error) => match error.kind() {
            ErrorKind::StorageFull | ErrorKind::QuotaExceeded => BookWhy::Full,
            ErrorKind::PermissionDenied | ErrorKind::ReadOnlyFilesystem => BookWhy::Denied,
            _ => BookWhy::Other,
        },
    })
}

pub(crate) fn count(reading: &Reading, which: impl Fn(&Text) -> bool) -> u32 {
    u32::try_from(reading.texts.iter().filter(|text| which(text)).count()).unwrap_or(u32::MAX)
}

/// How many blocks of a kind go out in the whole work.
pub(crate) fn found(reading: &Reading, which: impl Fn(&OutputBlock) -> bool) -> u32 {
    let found = reading
        .texts
        .iter()
        .flat_map(|text| &text.blocks)
        .filter(|block| which(block))
        .count();
    u32::try_from(found).unwrap_or(u32::MAX)
}

/// Whether a block is one the author can leave out of the files all at once.
pub(crate) fn aside(block: &OutputBlock) -> bool {
    matches!(
        block,
        OutputBlock::Table { .. } | OutputBlock::Picture { .. } | OutputBlock::Chart(_)
    )
}

/// The node at the top that holds `at`.
pub(crate) fn top_of(nodes: &[Node], mut at: usize) -> usize {
    while let Some(parent) = nodes[at].parent {
        at = parent;
    }
    at
}

/// How many of the texts under each node at the top are finished.
pub(crate) fn groups(reading: &Reading) -> Vec<BookGroup> {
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

pub(crate) fn changed<'a>(reading: &'a Reading, record: &Record) -> Vec<&'a Node> {
    reading
        .texts
        .iter()
        .filter(|text| {
            record
                .texts
                .get(&reading.nodes[text.at].id)
                .is_some_and(|recorded| !text.still_says(recorded))
        })
        .map(|text| &reading.nodes[text.at])
        .collect()
}

/// The files of a work before they are written.
pub(crate) struct Made {
    files: [(&'static str, Vec<u8>); 2],
    pictures_left: u32,
}

/// The two files of the texts chosen, with their pictures.
pub(crate) fn made_of(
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
pub(crate) fn note_sources(cited: &mut Vec<String>, blocks: &mut [OutputBlock]) {
    for source in take_sources(blocks) {
        if !cited.contains(&source) {
            cited.push(source);
        }
    }
}

/// The texts chosen, each under the headings that hold it; a group with none of them does not go.
pub(crate) fn book_of(reading: &Reading, summary: &BookSummary, choice: &BookChoice) -> Book {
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
pub(crate) fn list_sources(parts: &mut Vec<BookPart>, cited: Vec<String>) {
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
pub(crate) fn chain(nodes: &[Node], mut at: usize) -> Vec<usize> {
    let mut chain = vec![at];
    while let Some(parent) = nodes[at].parent {
        chain.push(parent);
        at = parent;
    }
    chain.reverse();
    chain
}

pub(crate) fn part_of(node: &Node, blocks: Vec<OutputBlock>) -> BookPart {
    BookPart {
        depth: u8::try_from(node.depth).unwrap_or(u8::MAX),
        title: node.label.clone(),
        blocks,
    }
}
