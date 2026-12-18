use std::collections::HashSet;
use std::ops::Range;

use crate::blocks::{Kind, classify_in, fixed_is_prose, is_thematic_row, split_blocks_in};
use crate::error::EditError;
use crate::frontmatter::split;
use crate::inline::{Place, Run, apply_in, parse_runs_in, plain_map_in, write_new_in};
use crate::media::{MediaKind, MediaLine, media_line, parse_media_line};
use crate::rich::{self, Node};
use crate::rich_write::write;

/// What the editor can do with a block.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BlockKind {
    /// Prose the editor shows and edits.
    Paragraph,
    /// A heading, list, quote, table or fenced code block: shown formatted and edited as such, its
    /// bytes kept for whatever the author does not change.
    Rich,
    /// A block the editor cannot model: shown read-only and kept exactly as it was.
    /// `rule` is true for a thematic break such as `* * *`.
    Fixed {
        /// Whether the block is a thematic break.
        rule: bool,
    },
}

impl BlockKind {
    /// What a rule that reads a block's source (the norm, the outputs) sees: a rich block is a block
    /// of Markdown source it does not model, like a fixed one.
    #[must_use]
    pub fn as_source(self) -> BlockKind {
        match self {
            BlockKind::Rich => BlockKind::Fixed { rule: false },
            other => other,
        }
    }
}

/// One block of a branch's prose, with the identifier the editor and the engine use for it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Block {
    /// The identifier of the block while the branch is open.
    pub id: String,
    /// What the editor can do with it.
    pub kind: BlockKind,
    pub(crate) span: Range<usize>,
}

/// What the author's editor holds for one block, in order.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Edit {
    /// A paragraph, new when no block has its `id`.
    Paragraph {
        /// The block's identifier.
        id: String,
        /// The paragraph's text with its marks.
        runs: Vec<Run>,
    },
    /// A heading, list, quote, table or code block, as the editor holds it. New when no block has its `id`.
    Rich {
        /// The block's identifier.
        id: String,
        /// The block as the editor holds it.
        node: Node,
    },
    /// A picture, sound or film standing alone on its line, as the editor holds it. New when no block has its `id`.
    /// When it says what the block's own line says, the line's bytes are kept.
    Media {
        /// The block's identifier.
        id: String,
        /// What the file is.
        kind: MediaKind,
        /// The alt text of a picture or the caption of a sound or film.
        text: String,
        /// The path as the line writes it.
        path: String,
    },
    /// A block the editor cannot model, with the text the editor holds for it. When that text is
    /// the block's own, its bytes are kept; when the author's undo of a norm fix restores other
    /// bytes, those are written in their place.
    Fixed {
        /// The block's identifier.
        id: String,
        /// The block's text as the editor holds it.
        text: String,
    },
}

impl Edit {
    fn id(&self) -> &str {
        match self {
            Edit::Paragraph { id, .. }
            | Edit::Rich { id, .. }
            | Edit::Media { id, .. }
            | Edit::Fixed { id, .. } => id,
        }
    }
}

/// A branch file read as bytes: a byte order mark, front matter and a body of blocks.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Document {
    source: String,
    pub(crate) body_start: usize,
    blocks: Vec<Block>,
    verse: bool,
}

impl Document {
    /// Reads a file's text, numbering its blocks `b0`, `b1`, …
    #[must_use]
    pub fn parse(source: String) -> Self {
        Self::parse_as(source, false)
    }

    /// Reads a file's text as the node type says: when it is `verse`, a single line break inside a
    /// paragraph is a line of the poem and the spaces that indent a line are the author's own.
    #[must_use]
    pub fn parse_as(source: String, verse: bool) -> Self {
        let parts = split(&source);
        let body_start = parts.bom.len() + parts.front.len();
        let blocks = split_blocks_in(parts.body, verse)
            .into_iter()
            .enumerate()
            .map(|(n, span)| Block {
                id: format!("b{n}"),
                kind: match span.kind {
                    Kind::Paragraph => BlockKind::Paragraph,
                    Kind::Rich => BlockKind::Rich,
                    Kind::Fixed { rule } => BlockKind::Fixed { rule },
                },
                span: body_start + span.range.start..body_start + span.range.end,
            })
            .collect();
        Self {
            source,
            body_start,
            blocks,
            verse,
        }
    }

    /// Whether the file is read as verse.
    #[must_use]
    pub fn is_verse(&self) -> bool {
        self.verse
    }

    /// The text of `source` read the way this document is read: the same file after a change made
    /// outside the editor's blocks.
    #[must_use]
    pub fn reread(&self, source: String) -> Document {
        Document::parse_as(source, self.verse)
    }

    /// Every byte of the file, as text.
    #[must_use]
    pub fn source(&self) -> &str {
        &self.source
    }

    /// The original Markdown body, without front matter or the byte order mark.
    #[must_use]
    pub fn body(&self) -> &str {
        &self.source[self.body_start..]
    }

    /// The front matter with its `---` lines, or nothing.
    #[must_use]
    pub fn front(&self) -> &str {
        split(&self.source).front
    }

    /// Replaces the front matter, preserving the byte order mark, body and editor block identities.
    #[must_use]
    pub fn with_front(mut self, front: &str) -> Self {
        let start = split(&self.source).bom.len();
        self.source.replace_range(start..self.body_start, front);
        let next = start + front.len();
        for block in &mut self.blocks {
            block.span = next + (block.span.start - self.body_start)
                ..next + (block.span.end - self.body_start);
        }
        self.body_start = next;
        self
    }

    /// The blocks, in order.
    #[must_use]
    pub fn blocks(&self) -> &[Block] {
        &self.blocks
    }

    /// The source bytes of a block, as text.
    #[must_use]
    pub fn text_of(&self, block: &Block) -> &str {
        &self.source[block.span.clone()]
    }

    /// The text shown for a read-only block that contains manuscript prose.
    #[must_use]
    pub fn fixed_prose_of(&self, block: &Block) -> Option<&str> {
        let text = self.text_of(block);
        (matches!(
            block.kind,
            BlockKind::Fixed { rule: false } | BlockKind::Rich
        ) && fixed_is_prose(text))
        .then_some(text)
    }

    /// Where a block's first byte sits in the file.
    #[must_use]
    pub fn start_of(&self, block: &Block) -> usize {
        block.span.start
    }

    /// The same file after a fix spliced only within its blocks: every block keeps the id the editor
    /// knows, and each block is read afresh so a fix that turned a list line into prose is a paragraph
    /// again. A norm splice never adds or removes a block, so the ids line up by position; were the
    /// number ever to differ, the blocks would be named afresh rather than mislabelled.
    #[must_use]
    pub fn resplice(&self, source: String) -> Document {
        let mut next = Document::parse_as(source, self.verse);
        if next.blocks.len() == self.blocks.len() {
            for (block, old) in next.blocks.iter_mut().zip(&self.blocks) {
                block.id = old.id.clone();
            }
        }
        next
    }

    /// Reparse a single source splice while keeping the ids of untouched blocks.
    pub(crate) fn reparse_splice(
        &self,
        source: String,
        removed: Range<usize>,
        added: usize,
    ) -> Self {
        let mut next = Self::parse_as(source, self.verse);
        let mut reserved: HashSet<_> = self.blocks.iter().map(|block| block.id.clone()).collect();
        let boundary = removed.start + added;
        for (index, block) in next.blocks.iter_mut().enumerate() {
            if let Some(old) = self.block_before_splice(&block.span, &removed, boundary) {
                block.id.clone_from(&old.id);
            } else {
                let mut id = format!("splice-{index}");
                while !reserved.insert(id.clone()) {
                    id.push('s');
                }
                block.id = id;
            }
        }
        next
    }

    fn block_before_splice(
        &self,
        span: &Range<usize>,
        removed: &Range<usize>,
        boundary: usize,
    ) -> Option<&Block> {
        if span.end <= removed.start || span.start < removed.start {
            return self
                .blocks
                .iter()
                .find(|block| block.span.start == span.start);
        }
        if span.start >= boundary {
            let at = removed.end + (span.start - boundary);
            if let Some(old) = self.blocks.iter().find(|block| block.span.start == at) {
                return Some(old);
            }
        }
        (!removed.is_empty() && span.start == removed.start)
            .then(|| {
                self.blocks
                    .iter()
                    .find(|block| block.span.start == removed.start)
            })
            .flatten()
    }

    /// The heading, list, quote, table or code block a rich block holds.
    #[must_use]
    pub fn rich_of(&self, block: &Block) -> Option<Node> {
        (block.kind == BlockKind::Rich)
            .then(|| rich::parse(self.text_of(block)))
            .flatten()
    }

    /// The edit that holds a block exactly as the file has it: what an editor that changed nothing sends.
    #[must_use]
    pub fn unchanged_edit(&self, block: &Block) -> Edit {
        let id = block.id.clone();
        match (block.kind, self.rich_of(block)) {
            (BlockKind::Paragraph, _) => Edit::Paragraph {
                id,
                runs: self.runs_of(block),
            },
            (BlockKind::Rich, Some(node)) => Edit::Rich { id, node },
            _ => Edit::Fixed {
                id,
                text: self.text_of(block).to_owned(),
            },
        }
    }

    /// The runs a paragraph block shows.
    #[must_use]
    pub fn runs_of(&self, block: &Block) -> Vec<Run> {
        parse_runs_in(self.text_of(block), self.verse)
    }

    /// Each character a paragraph block shows, with the bytes of the block's source it stands for.
    pub(crate) fn plain_map_of(&self, block: &Block) -> Vec<(char, Range<usize>)> {
        plain_map_in(self.text_of(block), self.verse)
    }

    /// The document after the author's edits: every untouched block keeps its bytes, a changed
    /// paragraph is spliced where it changed, and a new paragraph is written after its neighbour.
    ///
    /// # Errors
    /// When an edit names a block this document does not have, when the edits leave out a block the
    /// editor cannot model, or when a paragraph cannot be written so that it reads back as typed.
    pub fn compose(&self, edits: &[Edit]) -> Result<Document, EditError> {
        let eol = self.eol();
        let mut out = String::from(&self.source[..self.body_start]);
        out.push_str(&self.head(eol));
        let mut blocks: Vec<Block> = Vec::new();
        let mut used = HashSet::new();
        let mut previous: Option<usize> = None;
        for edit in edits {
            let origin = self.origin(edit, &used)?;
            let Some((text, kind)) = self.block_text(edit, origin)? else {
                continue;
            };
            if !blocks.is_empty() {
                out.push_str(&self.gap(previous, origin, eol));
            }
            let start = out.len();
            out.push_str(&text);
            push_blocks(&mut blocks, edit.id(), &text, (kind, self.verse), start);
            used.extend(origin);
            previous = origin;
        }
        self.every_fixed_block_kept(&used)?;
        if self.blocks.is_empty() && blocks.is_empty() {
            return Ok(self.clone());
        }
        out.push_str(&self.tail(eol));
        Ok(Document {
            source: out,
            body_start: self.body_start,
            blocks,
            verse: self.verse,
        })
    }

    /// A block the editor cannot model is the author's text too, and only the author's own edit may
    /// remove it, which the editor cannot make: so an edit that leaves one out is refused whole.
    fn every_fixed_block_kept(&self, used: &HashSet<usize>) -> Result<(), EditError> {
        let lost = self.blocks.iter().enumerate().find(|(at, block)| {
            matches!(block.kind, BlockKind::Fixed { .. }) && !used.contains(at)
        });
        match lost {
            Some((_, block)) => Err(EditError::FixedBlockRemoved(block.id.clone())),
            None => Ok(()),
        }
    }

    pub(crate) fn eol(&self) -> &'static str {
        match self.source.find('\n') {
            Some(at) if at > 0 && self.source.as_bytes()[at - 1] == b'\r' => "\r\n",
            _ => "\n",
        }
    }

    fn head(&self, eol: &str) -> String {
        match self.blocks.first() {
            Some(first) => self.source[self.body_start..first.span.start].to_owned(),
            None if self.source.len() == self.body_start && self.body_start == 0 => String::new(),
            None if self.source[self.body_start..].is_empty() => eol.to_owned(),
            None => self.source[self.body_start..].to_owned(),
        }
    }

    fn tail(&self, eol: &str) -> String {
        match self.blocks.last() {
            Some(last) => self.source[last.span.end..].to_owned(),
            None => eol.to_owned(),
        }
    }

    /// What goes between two blocks: the bytes that were between them when both are the file's own and
    /// were neighbours. A new paragraph takes the separator of the place it is put in when that separator
    /// holds a blank line, so that unusual blank lines around it stay as the author left them; a single
    /// line break (a heading right above its text, a line right above a list) would glue the new
    /// paragraph to its neighbour, so it gets one blank line instead.
    fn gap(&self, previous: Option<usize>, origin: Option<usize>, eol: &str) -> String {
        let fresh = || format!("{eol}{eol}");
        let between = |after: usize| {
            let (first, next) = (self.blocks.get(after)?, self.blocks.get(after + 1)?);
            let gap = &self.source[first.span.end..next.span.start];
            gap.trim().is_empty().then(|| gap.to_owned())
        };
        let sets_apart = |gap: String| (gap.matches('\n').count() >= 2).then_some(gap);
        match (previous, origin) {
            (Some(a), Some(b)) if b == a + 1 => between(a),
            (Some(a), None) => between(a).and_then(sets_apart),
            (None, Some(b)) => b.checked_sub(1).and_then(between).and_then(sets_apart),
            _ => None,
        }
        .unwrap_or_else(fresh)
    }

    fn origin(&self, edit: &Edit, used: &HashSet<usize>) -> Result<Option<usize>, EditError> {
        let found = self
            .blocks
            .iter()
            .position(|block| block.id == edit.id())
            .filter(|at| !used.contains(at));
        match (edit, found) {
            (Edit::Fixed { id, text }, None) if !is_thematic_row(text) => {
                Err(EditError::UnknownBlock(id.clone()))
            }
            _ => Ok(found),
        }
    }

    fn block_text(
        &self,
        edit: &Edit,
        origin: Option<usize>,
    ) -> Result<Option<(String, BlockKind)>, EditError> {
        let original = origin.map(|at| &self.blocks[at]);
        match edit {
            Edit::Fixed { id, text } => self.fixed_text(id, text, original),
            Edit::Paragraph { id, runs } => self.paragraph_text(id, runs, original),
            Edit::Rich { id, node } => self.rich_text(id, node, original),
            Edit::Media {
                id,
                kind,
                text,
                path,
            } => self.media_text(id, (*kind, text, path), original),
        }
    }

    /// A heading, list, quote, table or code block: its own bytes when the editor holds what the file
    /// holds, and otherwise written again in the style the file had.
    fn rich_text(
        &self,
        id: &str,
        node: &Node,
        original: Option<&Block>,
    ) -> Result<Option<(String, BlockKind)>, EditError> {
        let eol = self.eol();
        let written = match original {
            Some(block) if block.kind == BlockKind::Rich => {
                let text = self.text_of(block);
                match rich::parse(text) {
                    Some(old) if old == *node => return Ok(Some((text.to_owned(), block.kind))),
                    old => write(node, old.as_ref(), eol)?,
                }
            }
            Some(block) if block.kind != BlockKind::Paragraph => {
                return Err(EditError::UnknownBlock(id.to_owned()));
            }
            _ => write(node, None, eol)?,
        };
        Ok(Some((written, BlockKind::Rich)))
    }

    /// A block the editor cannot model: its own bytes when the text is unchanged, the author's
    /// restored bytes when an undo changed them.
    fn fixed_text(
        &self,
        id: &str,
        text: &str,
        original: Option<&Block>,
    ) -> Result<Option<(String, BlockKind)>, EditError> {
        match original {
            Some(block) if text == self.text_of(block) => {
                Ok(Some((self.text_of(block).to_owned(), block.kind)))
            }
            Some(_) => Ok(Some((text.to_owned(), rekind(text, self.verse)))),
            None => Err(EditError::UnknownBlock(id.to_owned())),
        }
    }

    /// A picture, sound or film on its own line: the file's own line when the editor holds what it
    /// holds, and the line written afresh when the alt text or the caption changed.
    fn media_text(
        &self,
        id: &str,
        (kind, text, path): (MediaKind, &str, &str),
        original: Option<&Block>,
    ) -> Result<Option<(String, BlockKind)>, EditError> {
        let own = match original {
            Some(block) if block.kind == BlockKind::Paragraph => Some(self.text_of(block)),
            Some(_) => return Err(EditError::UnknownBlock(id.to_owned())),
            None => None,
        };
        let held = MediaLine {
            kind,
            text: text.to_owned(),
            path: path.to_owned(),
        };
        let written = match own {
            Some(line) if parse_media_line(line).as_ref() == Some(&held) => line.to_owned(),
            _ => media_line(kind, text, path),
        };
        Ok(Some((written, BlockKind::Paragraph)))
    }

    /// The media a paragraph block is, when its line is only that.
    #[must_use]
    pub fn media_of(&self, block: &Block) -> Option<MediaLine> {
        (block.kind == BlockKind::Paragraph && !self.verse)
            .then(|| parse_media_line(self.text_of(block)))
            .flatten()
    }

    fn paragraph_text(
        &self,
        id: &str,
        runs: &[Run],
        original: Option<&Block>,
    ) -> Result<Option<(String, BlockKind)>, EditError> {
        match original {
            Some(block) if matches!(block.kind, BlockKind::Fixed { .. }) => {
                Err(EditError::UnknownBlock(id.to_owned()))
            }
            _ if runs.iter().all(|run| run.text.is_empty()) => Ok(None),
            _ => {
                let source = original
                    .filter(|block| block.kind == BlockKind::Paragraph)
                    .map(|block| self.text_of(block));
                Ok(self
                    .written_paragraph(source, runs)?
                    .map(|text| (text, BlockKind::Paragraph)))
            }
        }
    }

    /// The text of a paragraph the editor holds: its original bytes with only the change spliced in,
    /// or the paragraph written afresh when it has none. The editor keeps a stanza of verse in one
    /// paragraph, but a blank line in its text (pasted, or typed before the editor split it) is written
    /// as the stanza break it is, and a line break at either end, which only says that the author is
    /// about to write the next line, is left out. Nothing is written for a stanza of nothing else.
    fn written_paragraph(
        &self,
        source: Option<&str>,
        runs: &[Run],
    ) -> Result<Option<String>, EditError> {
        let (place, parts) = if self.verse {
            (Place::Verse, stanzas(runs))
        } else {
            (Place::Paragraph, vec![runs.to_vec()])
        };
        if parts.is_empty() {
            return Ok(None);
        }
        let mut written = Vec::new();
        for (at, part) in parts.iter().enumerate() {
            written.push(match source {
                Some(source) if at == 0 => apply_in(source, part, place)?,
                _ => write_new_in(part, place)?,
            });
        }
        let eol = self.eol();
        Ok(Some(written.join(&format!("{eol}{eol}"))))
    }
}

/// What the editor can do with a block whose text the author's undo restored: read it afresh, so a
/// dialogue line the fix turned into prose is a block the editor cannot model again.
fn rekind(text: &str, verse: bool) -> BlockKind {
    match classify_in(text, verse) {
        Kind::Paragraph => BlockKind::Paragraph,
        Kind::Rich => BlockKind::Rich,
        Kind::Fixed { rule } => BlockKind::Fixed { rule },
    }
}

/// The blocks a written block reads as: one, unless it holds a blank line that parts it.
fn pieces(text: &str, kind: BlockKind, verse: bool) -> Vec<(Range<usize>, BlockKind)> {
    let one = vec![(0..text.len(), kind)];
    if kind != BlockKind::Rich && !(verse && kind == BlockKind::Paragraph) {
        return one;
    }
    let spans = split_blocks_in(text, verse);
    if spans.len() < 2 {
        return one;
    }
    spans
        .into_iter()
        .map(|span| {
            let kind = match span.kind {
                Kind::Paragraph => BlockKind::Paragraph,
                Kind::Rich => BlockKind::Rich,
                Kind::Fixed { rule } => BlockKind::Fixed { rule },
            };
            (span.range, kind)
        })
        .collect()
}

/// Adds the block or blocks a written text reads as, the first under the editor's id.
fn push_blocks(
    blocks: &mut Vec<Block>,
    id: &str,
    text: &str,
    (kind, verse): (BlockKind, bool),
    start: usize,
) {
    for (n, (range, kind)) in pieces(text, kind, verse).into_iter().enumerate() {
        let wanted = if n == 0 {
            id.to_owned()
        } else {
            format!("{id}+{n}")
        };
        blocks.push(Block {
            id: unique_id(&wanted, blocks),
            kind,
            span: start + range.start..start + range.end,
        });
    }
}

/// The stanzas a verse paragraph's text holds: the parts a blank line separates, each with the line
/// breaks at its ends taken off but the spaces that indent its first line kept. Text with no line
/// break is the one stanza it is, as it stands.
fn stanzas(runs: &[Run]) -> Vec<Vec<Run>> {
    let chars: Vec<(char, usize)> = runs
        .iter()
        .enumerate()
        .flat_map(|(at, run)| run.text.chars().map(move |ch| (ch, at)))
        .collect();
    if !chars.iter().any(|(ch, _)| *ch == '\n') {
        return vec![runs.to_vec()];
    }
    let rebuild = |range: Range<usize>| -> Vec<Run> {
        let mut out: Vec<(usize, Run)> = Vec::new();
        for &(ch, at) in &chars[range] {
            match out.last_mut() {
                Some((last, run)) if *last == at => run.text.push(ch),
                _ => out.push((
                    at,
                    Run {
                        text: ch.to_string(),
                        ..runs[at].clone()
                    },
                )),
            }
        }
        out.into_iter().map(|(_, run)| run).collect()
    };
    stanza_ranges(&chars)
        .into_iter()
        .map(rebuild)
        .filter(|part| part.iter().any(|run| !run.text.trim().is_empty()))
        .collect()
}

/// The ranges of `chars` that lie between the blank lines, with a line break at either edge cut off.
fn stanza_ranges(chars: &[(char, usize)]) -> Vec<Range<usize>> {
    let mut ranges = Vec::new();
    let mut start = 0;
    let mut i = 0;
    while i < chars.len() {
        let end = chars[i..]
            .iter()
            .position(|(ch, _)| !ch.is_whitespace())
            .map_or(chars.len(), |len| i + len);
        if end == i {
            i += 1;
            continue;
        }
        let breaks: Vec<usize> = (i..end).filter(|&at| chars[at].0 == '\n').collect();
        if let (Some(&first), Some(&last)) = (breaks.first(), breaks.last()) {
            if i == 0 {
                start = last + 1;
            } else if end == chars.len() || breaks.len() >= 2 {
                ranges.push(start..first);
                start = last + 1;
            }
        }
        i = end;
    }
    if start < chars.len() {
        ranges.push(start..chars.len());
    }
    ranges
}

fn unique_id(wanted: &str, blocks: &[Block]) -> String {
    if blocks.iter().all(|block| block.id != wanted) {
        return wanted.to_owned();
    }
    format!("{wanted}-{}", blocks.len())
}

#[cfg(test)]
mod tests {
    use super::*;

    const SRC: &str = "---\ntype: Branch\n---\n\nUn párrafo.\n\n- ¿Vienes?\n";

    #[test]
    fn composing_an_empty_editor_keeps_the_original_blank_body() {
        for source in [
            "",
            "---\ntype: Place\n---\n\n",
            "\u{feff}---\r\ntype: Branch\r\n---\r\n",
        ] {
            let doc = Document::parse(source.to_owned());
            assert_eq!(doc.compose(&[]), Ok(doc.clone()));
        }
    }

    fn edit_of(doc: &Document, block: &Block) -> Edit {
        doc.unchanged_edit(block)
    }

    #[test]
    fn an_unchanged_fixed_block_keeps_its_bytes() {
        let doc = Document::parse(SRC.to_owned());
        let edits: Vec<Edit> = doc.blocks().iter().map(|b| edit_of(&doc, b)).collect();
        assert_eq!(
            doc.compose(&edits).map(|d| d.source().to_owned()),
            Ok(SRC.to_owned())
        );
    }

    #[test]
    fn the_undo_of_a_norm_fix_restores_the_fixed_block_text() {
        // After the fix the dialogue line is prose; the author's undo holds the list line again.
        let doc = Document::parse(SRC.replace("- ¿Vienes?", "—¿Vienes?"));
        let edits: Vec<Edit> = doc
            .blocks()
            .iter()
            .map(|b| {
                if doc.text_of(b).contains("¿Vienes?") {
                    Edit::Fixed {
                        id: b.id.clone(),
                        text: "- ¿Vienes?".to_owned(),
                    }
                } else {
                    edit_of(&doc, b)
                }
            })
            .collect();
        assert_eq!(
            doc.compose(&edits).map(|d| d.source().to_owned()),
            Ok(SRC.to_owned())
        );
    }

    #[test]
    fn a_fix_keeps_the_block_ids_the_editor_knows() {
        // The author inserted a paragraph (a fresh id) before the read-only line, so the ids the
        // editor holds are not the sequential ones a fresh parse would give.
        let doc = Document::parse(SRC.to_owned());
        let edits = vec![
            Edit::Paragraph {
                id: "b0".to_owned(),
                runs: doc.runs_of(&doc.blocks()[0]),
            },
            Edit::Paragraph {
                id: "nuevo".to_owned(),
                runs: vec![Run::plain("Otro párrafo.")],
            },
            Edit::Fixed {
                id: "b1".to_owned(),
                text: "- ¿Vienes?".to_owned(),
            },
        ];
        let got = doc.compose(&edits).map(|inserted| {
            let fixed = inserted.source().replace("- ¿Vienes?", "—¿Vienes?");
            let re = inserted.resplice(fixed);
            (
                re.blocks().iter().map(|b| b.id.clone()).collect::<Vec<_>>(),
                re.blocks()
                    .last()
                    .map(|b| (b.kind, re.text_of(b).to_owned())),
            )
        });
        // The ids survive, and the line the fix turned into prose is a paragraph again under its own id.
        assert_eq!(
            got,
            Ok((
                vec!["b0".to_owned(), "nuevo".to_owned(), "b1".to_owned()],
                Some((BlockKind::Paragraph, "—¿Vienes?".to_owned())),
            ))
        );
    }

    #[test]
    fn a_paragraph_put_between_two_keeps_the_blank_lines_the_file_had_around_it() {
        let doc = Document::parse("Uno.\n\n\n\nDos.\n".to_owned());
        let edits = vec![
            doc.unchanged_edit(&doc.blocks()[0]),
            Edit::Paragraph {
                id: "nuevo".to_owned(),
                runs: vec![Run::plain("Nuevo.")],
            },
            doc.unchanged_edit(&doc.blocks()[1]),
        ];
        assert_eq!(
            doc.compose(&edits).map(|made| made.source().to_owned()),
            Ok("Uno.\n\n\n\nNuevo.\n\n\n\nDos.\n".to_owned())
        );
    }

    /// The text a new paragraph called «Nuevo.» makes when it is put right after block `after` of `source`.
    fn with_new_after(source: &str, after: usize) -> String {
        let doc = Document::parse(source.to_owned());
        let mut edits: Vec<Edit> = doc
            .blocks()
            .iter()
            .map(|block| doc.unchanged_edit(block))
            .collect();
        edits.insert(
            after + 1,
            Edit::Paragraph {
                id: "nuevo".to_owned(),
                runs: vec![Run::plain("Nuevo.")],
            },
        );
        doc.compose(&edits)
            .map(|made| made.source().to_owned())
            .unwrap_or_default()
    }

    #[test]
    fn a_new_paragraph_is_never_glued_to_a_neighbour_one_line_break_away() {
        for (source, after, written) in [
            (
                "# Título\nPrimer párrafo.\n",
                0,
                "# Título\n\nNuevo.\n\nPrimer párrafo.\n",
            ),
            (
                "Ella dijo:\n- uno\n- dos\n",
                0,
                "Ella dijo:\n\nNuevo.\n\n- uno\n- dos\n",
            ),
        ] {
            let made = with_new_after(source, after);
            assert_eq!(made, written, "{source:?}");
            assert_eq!(
                Document::parse(made).blocks().len(),
                Document::parse(source.to_owned()).blocks().len() + 1,
                "the new paragraph stays a block of its own"
            );
        }
    }

    #[test]
    fn a_paragraph_added_at_the_end_is_set_off_by_one_blank_line() {
        let doc = Document::parse("Uno.\n\n\n\nDos.".to_owned());
        let edits = vec![
            doc.unchanged_edit(&doc.blocks()[0]),
            doc.unchanged_edit(&doc.blocks()[1]),
            Edit::Paragraph {
                id: "nuevo".to_owned(),
                runs: vec![Run::plain("Nuevo.")],
            },
        ];
        assert_eq!(
            doc.compose(&edits).map(|made| made.source().to_owned()),
            Ok("Uno.\n\n\n\nDos.\n\nNuevo.".to_owned())
        );
    }

    const WITH_MEDIA: &str =
        "Antes.\n\n![Nora en la ventana](a.assets/p.jpg)\n\n[Su voz](a.assets/v.m4a)\n\nDespués.\n";

    fn media(doc: &Document, at: usize, text: &str) -> Edit {
        let block = &doc.blocks()[at];
        doc.media_of(block).map_or_else(
            || edit_of(doc, block),
            |line| Edit::Media {
                id: block.id.clone(),
                kind: line.kind,
                text: text.to_owned(),
                path: line.path,
            },
        )
    }

    fn edits_with(doc: &Document, replace: impl Fn(usize) -> Option<Edit>) -> Vec<Edit> {
        (0..doc.blocks().len())
            .filter_map(|at| match replace(at) {
                Some(edit) => Some(edit),
                None if doc.media_of(&doc.blocks()[at]).is_some() => None,
                None => Some(edit_of(doc, &doc.blocks()[at])),
            })
            .collect()
    }

    #[test]
    fn media_lines_are_found_and_kept_byte_for_byte() {
        let doc = Document::parse(WITH_MEDIA.to_owned());
        assert_eq!(
            doc.blocks()
                .iter()
                .filter(|b| doc.media_of(b).is_some())
                .count(),
            2
        );
        let same = edits_with(&doc, |at| match at {
            1 => Some(media(&doc, 1, "Nora en la ventana")),
            2 => Some(media(&doc, 2, "Su voz")),
            _ => None,
        });
        assert_eq!(
            doc.compose(&same).map(|d| d.source().to_owned()),
            Ok(WITH_MEDIA.to_owned())
        );
    }

    #[test]
    fn a_new_alt_text_changes_only_its_line() {
        let doc = Document::parse(WITH_MEDIA.to_owned());
        let edits = edits_with(&doc, |at| match at {
            1 => Some(media(&doc, 1, "Nora de espaldas")),
            2 => Some(media(&doc, 2, "Su voz")),
            _ => None,
        });
        assert_eq!(
            doc.compose(&edits).map(|d| d.source().to_owned()),
            Ok(WITH_MEDIA.replace("Nora en la ventana", "Nora de espaldas"))
        );
    }

    #[test]
    fn a_media_block_can_be_added_and_taken_away() {
        let doc = Document::parse(WITH_MEDIA.to_owned());
        let mut edits = edits_with(&doc, |at| match at {
            1 => Some(media(&doc, 1, "Nora en la ventana")),
            _ => None,
        });
        edits.insert(
            1,
            Edit::Media {
                id: "nuevo".into(),
                kind: MediaKind::Video,
                text: "Rodaje".into(),
                path: "a.assets/r.mov".into(),
            },
        );
        let composed = doc.compose(&edits).map(|d| d.source().to_owned());
        assert_eq!(
            composed,
            Ok("Antes.\n\n[Rodaje](a.assets/r.mov)\n\n![Nora en la ventana](a.assets/p.jpg)\n\nDespués.\n".to_owned())
        );
    }

    /// The text the blocks of `source` make when the editor sends them in `order` (indexes of the file's own blocks).
    fn reordered(source: &str, order: &[usize]) -> String {
        let doc = Document::parse(source.to_owned());
        let edits: Vec<Edit> = order
            .iter()
            .map(|&at| doc.unchanged_edit(&doc.blocks()[at]))
            .collect();
        doc.compose(&edits)
            .map(|made| made.source().to_owned())
            .unwrap_or_default()
    }

    #[test]
    fn moving_a_paragraph_down_changes_no_byte_of_any_block() {
        assert_eq!(
            reordered(
                "---\ntype: Branch\n---\n\nUno.\n\nDos.\n\nTres.\n",
                &[1, 0, 2]
            ),
            "---\ntype: Branch\n---\n\nDos.\n\nUno.\n\nTres.\n"
        );
    }

    #[test]
    fn moving_the_first_block_last_and_the_last_block_first_keeps_the_ends_of_the_file() {
        let source = "---\ntype: Branch\n---\n\n*Uno* con **fuerza**.\n\nDos.\n\nTres.\n";
        assert_eq!(
            reordered(source, &[1, 2, 0]),
            "---\ntype: Branch\n---\n\nDos.\n\nTres.\n\n*Uno* con **fuerza**.\n"
        );
        assert_eq!(
            reordered(source, &[2, 0, 1]),
            "---\ntype: Branch\n---\n\nTres.\n\n*Uno* con **fuerza**.\n\nDos.\n"
        );
    }

    #[test]
    fn moving_a_block_the_editor_cannot_model_keeps_its_bytes() {
        let source = "Uno.\n\n<div class=\"x\">\n  html\n</div>\n\nDos.\n\n* * *\n\nTres.\n";
        assert_eq!(
            reordered(source, &[2, 0, 1, 3, 4]),
            "Dos.\n\nUno.\n\n<div class=\"x\">\n  html\n</div>\n\n* * *\n\nTres.\n"
        );
        // The thematic break, which starts a scene, goes up above its paragraph with its own spelling.
        assert_eq!(
            reordered(source, &[0, 3, 1, 2, 4]),
            "Uno.\n\n* * *\n\n<div class=\"x\">\n  html\n</div>\n\nDos.\n\nTres.\n"
        );
    }

    #[test]
    fn the_separators_between_blocks_that_stay_together_are_as_the_author_left_them() {
        let source = "Uno.\n\n\n\nDos.\n\nTres.\n\n\nCuatro.\n";
        // «Uno» goes to the end: «Tres» and «Cuatro» are still neighbours and keep their wide gap.
        assert_eq!(
            reordered(source, &[1, 2, 3, 0]),
            "Dos.\n\nTres.\n\n\nCuatro.\n\nUno.\n"
        );
    }

    #[test]
    fn a_move_and_the_unchanged_order_read_back_with_the_same_blocks() {
        let source = "Uno.\n\n# Título\n\n- a\n- b\n\nDos.\n";
        let made = reordered(source, &[3, 0, 1, 2]);
        let doc = Document::parse(made);
        let texts: Vec<&str> = doc.blocks().iter().map(|b| doc.text_of(b)).collect();
        assert_eq!(texts, vec!["Dos.", "Uno.", "# Título", "- a\n- b"]);
        assert_eq!(reordered(source, &[0, 1, 2, 3]), source);
    }
}
