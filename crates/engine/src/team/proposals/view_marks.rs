//! «Preparar para la vista»: the AI proposes the marks a document's view recognises and the block
//! lacks, and the author accepts each one. What a run would read, the run itself (on demand only, and
//! stoppable), the proposals waiting for the author, and accepting one or setting it aside.
//!
//! The proposals are paragraphs for a document (`proposals::paragraphs`): accepting one writes
//! that block, and only that block, through the store, over the revision it was read at.

use std::path::{Path, PathBuf};

use vivarium_core::{
    Document, MarksRefusal, ParagraphPlace, change_paragraph, holds_paragraphs, is_example,
    marks_only,
};

use crate::base::error::EngineError;
use crate::store::layout::DocumentKind;
use crate::store::{self, Directory, Store};
use crate::team::proposals::mark_run;
use crate::team::proposals::paragraphs::Held;

/// Where a document lives, and what a run on it reads and watches.
pub(crate) struct Target {
    /// The folder that keeps the proposals: the work, or the author space for the practice guide.
    pub(crate) home: Directory,
    /// The document's file, relative to `home`.
    pub(crate) file: String,
    /// The folder the run's audit watches: the work, or the practice guide's own folder.
    pub(crate) audit: Directory,
    /// The work and its folder, for a document of a work.
    pub(crate) work: Option<(String, PathBuf)>,
    /// What the document is, in English, for the prompt.
    pub(crate) name: &'static str,
}

/// What the run is told the document is.
pub(crate) fn name_of(kind: DocumentKind) -> &'static str {
    match kind {
        DocumentKind::Zeed => {
            "seed document (zeed.md: what the work grows from and what is decided)"
        }
        DocumentKind::Tone => "tone document (tone.md: how the work sounds, head by head)",
        DocumentKind::Outline => "outline (outline.md: the plan of the work, stop by stop)",
        DocumentKind::WhereWeAre => "state document (where-we-are.md: where the work stands)",
    }
}

/// The document's saved text.
pub(crate) fn source_of(home: &Directory, file: &str) -> Result<String, EngineError> {
    let bytes = home
        .read(Path::new(file))
        .map_err(|_| EngineError::NotFound(file.to_owned()))?;
    String::from_utf8(bytes)
        .map_err(|_| EngineError::Invalid("the document is not UTF-8 text".to_owned()))
}

pub(crate) fn reader(target: &Target) -> mark_run::Reader {
    let home = target.home.clone();
    let file = target.file.clone();
    Box::new(move || source_of(&home, &file))
}

/// The block's text as the AI read it and its text with the marks, when the proposal adds or moves the
/// view's marks and nothing else; otherwise why not, in words the model can act on.
pub(crate) fn judged(
    source: &str,
    asked: &mark_run::ProposeMarks,
) -> Result<(String, String), String> {
    if asked.revision != store::hash(source.as_bytes()) {
        return Err(
            "the document changed since you read it: read it again with read_paragraphs".to_owned(),
        );
    }
    let document = Document::parse(source.to_owned());
    let at = usize::try_from(asked.block).unwrap_or(usize::MAX);
    let block = document
        .blocks()
        .get(at)
        .ok_or_else(|| format!("the document has no block {at}"))?;
    if !holds_paragraphs(&document, block) {
        return Err(format!(
            "block {at} is not a paragraph or a list: propose marks only for those"
        ));
    }
    let before = document.text_of(block).to_owned();
    let text = in_the_blocks_lines(&before, &asked.text);
    marks_only(&before, &text).map_err(refusal)?;
    change_paragraph(&document, at, ParagraphPlace::Replace, &text)
        .map_err(|error| error.to_string())?;
    Ok((before, text))
}

/// The head's paragraph's text as the AI read it and the example, when the example is exactly one paragraph the Tono
/// reads as an example and it is proposed after the head the run is about; otherwise why not, in words the model can
/// act on.
pub(crate) fn judged_example(
    source: &str,
    asked: &mark_run::ProposeMarks,
    head: u32,
    words: &vivarium_core::ViewWords,
) -> Result<(String, String), String> {
    if asked.revision != store::hash(source.as_bytes()) {
        return Err(
            "the document changed since you read it: read it again with read_paragraphs".to_owned(),
        );
    }
    if asked.block != head {
        return Err(format!(
            "propose the example of block {head}, the head this run is about, and no other"
        ));
    }
    let text = asked.text.trim().to_owned();
    if !is_example(&text, words) {
        let lead = words
            .tone
            .example
            .first()
            .map(|word| capitalized(word))
            .unwrap_or_default();
        return Err(format!(
            "an example is exactly one paragraph that opens with **{lead}.** in bold: no blank line, heading, list or quote block"
        ));
    }
    let document = Document::parse(source.to_owned());
    let at = usize::try_from(head).unwrap_or(usize::MAX);
    change_paragraph(&document, at, ParagraphPlace::After, &text)
        .map_err(|error| error.to_string())?;
    let before = document
        .blocks()
        .get(at)
        .map(|block| document.text_of(block).to_owned())
        .unwrap_or_default();
    Ok((before, text))
}

/// The name in bold the paragraph at `block` opens with: the head an example is asked for.
pub(crate) fn head_name(
    source: &str,
    block: u32,
    words: &vivarium_core::ViewWords,
) -> Option<String> {
    let document = Document::parse(source.to_owned());
    let names = vivarium_core::MentionNames::default();
    let blocks = vivarium_core::view_blocks(&document, words, &names);
    let read = blocks.get(usize::try_from(block).ok()?)?;
    (read.shape == vivarium_core::Shape::Paragraph)
        .then(|| read.lead.clone())
        .flatten()
}

pub(crate) fn capitalized(word: &str) -> String {
    let mut chars = word.chars();
    chars
        .next()
        .map(|first| first.to_uppercase().chain(chars).collect())
        .unwrap_or_default()
}

pub(crate) fn refusal(why: MarksRefusal) -> String {
    match why {
        MarksRefusal::Unchanged => {
            "that is the block as it is: propose only a block that gains a mark".to_owned()
        }
        MarksRefusal::TextChanged => "the proposal changes more than the marks: keep every word, sign, space and line break of the block exactly as it is, and only add a bold name at its start or a status marker".to_owned(),
        MarksRefusal::MarkRemoved => {
            "the proposal takes away a mark the block had: marks may be added or moved, never removed"
                .to_owned()
        }
    }
}

/// The proposed text with the line endings the block has, and without the line break a block never
/// ends with.
pub(crate) fn in_the_blocks_lines(before: &str, text: &str) -> String {
    let text = text.trim_end_matches(['\n', '\r']);
    if before.contains("\r\n") && !text.contains("\r\n") {
        text.replace('\n', "\r\n")
    } else {
        text.to_owned()
    }
}

/// The document with an accepted proposal in it, when the proposal still fits the document.
pub(crate) fn applied(document: &Document, held: &Held) -> Result<String, EngineError> {
    if !held.fits(document, &store::hash(document.source().as_bytes())) {
        return Err(EngineError::StaleComment);
    }
    let at = usize::try_from(held.block).unwrap_or(usize::MAX);
    change_paragraph(document, at, held.change.place(), &held.text)
        .map_err(|error| EngineError::Invalid(error.to_string()))
}

/// Changes the space's practice guide with the text `change` gives, over the bytes it holds now.
pub(crate) fn rewrite_space_document(
    store: &mut Store,
    target: &Target,
    change: impl FnOnce(&Document) -> Result<String, EngineError>,
) -> Result<(), EngineError> {
    let source = source_of(&target.home, &target.file)?;
    let base = store::hash(source.as_bytes());
    let text = change(&Document::parse(source))?;
    store.write_in(
        &target.home,
        Path::new(&target.file),
        text.as_bytes(),
        &base,
    )?;
    Ok(())
}
