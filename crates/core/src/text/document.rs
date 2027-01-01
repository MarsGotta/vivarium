use std::cell::OnceCell;
use std::collections::HashSet;
use std::ops::Range;

use crate::base::error::EditError;
use crate::base::lines::{is_thematic_row, unclosed};
use crate::front::frontmatter::split;
use crate::text::block_mark::BlockMark;
use crate::text::blocks::{APART, Kind, classify_in, fixed_is_prose, split_blocks_in, stand_apart};
use crate::text::inline::{Place, Run, is_silent, normalize, parse_runs_in, plain_map_in, stanzas};
use crate::text::inline_write::{apply_in, write_new_in};
use crate::text::media::{MediaKind, MediaLine, media_line, parse_media_line};
use crate::text::rich;
use crate::text::rich::{Node, Text as RichText};
use crate::text::rich_write::{holdable, says_nothing, write};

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

/// Words of a rich block to put in another's place: a line of its text, in UTF-16 code units.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RichReplacement {
    /// The block.
    pub block_id: String,
    /// The line of the block's words, as `rich_lines_of` counts them.
    pub line: usize,
    /// First code unit of the words replaced.
    pub start: usize,
    /// One past the last code unit.
    pub end: usize,
    /// What goes there.
    pub with: String,
}

/// One block of a branch's prose, with the identifier the editor and the engine use for it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Block {
    /// The identifier of the block while the branch is open.
    pub id: String,
    /// What the editor can do with it.
    pub kind: BlockKind,
    pub(crate) span: Range<usize>,
    /// Whether it was written as the rest of the block above it, which the editor holds as one: an item
    /// with two paragraphs, which the blank line between them parts when the file is read.
    pub(crate) rest: bool,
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
    /// A copy of a block the editor cannot model, which the author asked for from the block's menu: it is
    /// written as it stands, after the neighbour it is put next to.
    NewFixed {
        /// The copy's identifier, which no block has yet.
        id: String,
        /// The copy's text.
        text: String,
    },
    /// A block the editor cannot model that the author asked to take away from the block's menu: it is
    /// the only way such a block leaves the file, so an edit that merely leaves one out is still refused.
    Removed {
        /// The identifier of the block that goes.
        id: String,
    },
}

impl Edit {
    fn id(&self) -> &str {
        match self {
            Edit::Paragraph { id, .. }
            | Edit::Rich { id, .. }
            | Edit::Media { id, .. }
            | Edit::NewFixed { id, .. }
            | Edit::Removed { id }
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
                rest: false,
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

    /// The block of `other`, a reading of the same text, that this one names `id`. Each reading names its
    /// blocks in its own way, so it is the one that starts at the same place.
    #[must_use]
    pub fn same_block<'a>(&self, id: &str, other: &'a Document) -> Option<&'a Block> {
        let start = self.blocks.iter().find(|block| block.id == id)?.span.start;
        other.blocks.iter().find(|block| block.span.start == start)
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

    /// The words a rich block shows, one line for each heading, paragraph of an item or a quote and
    /// cell of a table, in the order the editor shows them. Code has no line.
    #[must_use]
    pub fn rich_lines_of(&self, block: &Block) -> Option<Vec<String>> {
        self.rich_of(block)
            .map(|node| crate::text::rich_text::lines(&node))
    }

    /// The same words as one text, its lines joined by a line break: what mentions, norm rules and
    /// comments mark. Nothing for a block with no words in it.
    #[must_use]
    pub fn rich_text_of(&self, block: &Block) -> Option<String> {
        let lines = self.rich_lines_of(block)?;
        let text = lines.join("\n");
        (!text.is_empty()).then_some(text)
    }

    /// The document with words of rich blocks replaced, as the author's own edit in the editor would
    /// write them: every block that is not named keeps its bytes, and a named one is written again in the
    /// style the file gave it.
    ///
    /// # Errors
    /// When a block is not a rich block or a line is not there.
    pub fn replace_in_rich(&self, replacements: &[RichReplacement]) -> Result<Document, EditError> {
        let mut edits = Vec::with_capacity(self.blocks.len());
        for block in &self.blocks {
            let mut mine: Vec<&RichReplacement> = replacements
                .iter()
                .filter(|replacement| replacement.block_id == block.id)
                .collect();
            if mine.is_empty() {
                edits.push(self.unchanged_edit(block));
                continue;
            }
            let unknown = || EditError::UnknownBlock(block.id.clone());
            let mut node = self.rich_of(block).ok_or_else(unknown)?;
            mine.sort_by_key(|replacement| {
                std::cmp::Reverse((replacement.line, replacement.start))
            });
            let mut texts = crate::text::rich_text::texts_mut(&mut node);
            for replacement in mine {
                let text = texts.get_mut(replacement.line).ok_or_else(unknown)?;
                if !crate::text::rich_text::replace(
                    text,
                    replacement.start,
                    replacement.end,
                    &replacement.with,
                ) {
                    return Err(unknown());
                }
            }
            edits.push(Edit::Rich {
                id: block.id.clone(),
                node,
            });
        }
        self.compose(&edits)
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
        parse_runs_in(self.text_of(block), self.place())
    }

    /// Each character a paragraph block shows, with the bytes of the block's source it stands for.
    pub(crate) fn plain_map_of(&self, block: &Block) -> Vec<(char, Range<usize>)> {
        plain_map_in(self.text_of(block), self.place())
    }

    /// How the text of a paragraph is read and written.
    pub(crate) fn place(&self) -> Place {
        if self.verse {
            Place::Verse(self.eol())
        } else {
            Place::Paragraph
        }
    }

    /// The document after the author's edits: every untouched block keeps its bytes, a changed
    /// paragraph is spliced where it changed, and a new paragraph is written after its neighbour.
    ///
    /// # Errors
    /// When an edit names a block this document does not have, or when the edits leave out a block the
    /// editor cannot model.
    pub fn compose(&self, edits: &[Edit]) -> Result<Document, EditError> {
        let eol = self.eol();
        let mut out = String::from(&self.source[..self.body_start]);
        out.push_str(&self.head(eol));
        let mut blocks: Vec<Block> = Vec::new();
        let mut used = HashSet::new();
        let mut previous: Option<usize> = None;
        let read = OnceCell::new();
        self.take_away(edits, &mut used)?;
        for edit in edits
            .iter()
            .filter(|edit| !matches!(edit, Edit::Removed { .. }))
        {
            let origin = self.origin(edit, &used)?;
            let last = origin.map(|at| self.last_of(at, edits));
            let held = origin
                .zip(last)
                .map(|(at, last)| self.held_as(edit, at, last));
            let Some((text, kind)) = self.block_text(edit, held.as_ref(), &read)? else {
                continue;
            };
            if let Some(above) = blocks.last_mut() {
                let closing = self.closing(&out[above.span.clone()]);
                out.push_str(&closing);
                above.span.end += closing.len();
                let above = &out[above.span.clone()];
                out.push_str(&self.gap_after((above, previous), (&text, origin), eol));
            }
            let start = out.len();
            out.push_str(&text);
            push_blocks(&mut blocks, edit.id(), &text, (kind, self.verse), start);
            previous = last;
            used.extend(origin.into_iter().flat_map(|at| at..=last.unwrap_or(at)));
        }
        self.every_fixed_block_kept(&used)?;
        if self.blocks.is_empty() && blocks.is_empty() {
            return Ok(self.clone());
        }
        out.push_str(&self.tail(eol));
        Ok(self.saved(out, blocks))
    }

    /// The document a save leaves: `source` and where its blocks stand in it.
    fn saved(&self, mut source: String, mut blocks: Vec<Block>) -> Document {
        let written = self.keep_headless(&mut source);
        for block in &mut blocks {
            block.span = block.span.start + written..block.span.end + written;
        }
        Document {
            source,
            body_start: self.body_start,
            blocks,
            verse: self.verse,
        }
    }

    /// The last block of what the editor holds as the one at `at`: itself, or the last of the rest of it
    /// that no edit names on its own.
    fn last_of(&self, at: usize, edits: &[Edit]) -> usize {
        let named = |block: &Block| edits.iter().any(|edit| edit.id() == block.id);
        let rest = self.blocks[at + 1..]
            .iter()
            .take_while(|block| block.rest && !named(block));
        at + rest.count()
    }

    /// The block of the file an edit writes over, from its first line to the end of the rest of it. The
    /// stanzas of a verse are each written on their own, so a verse is over its first.
    fn held_as(&self, edit: &Edit, at: usize, last: usize) -> Block {
        let mut block = self.blocks[at].clone();
        if matches!(edit, Edit::Rich { node, .. } if !matches!(node, Node::Verse(_))) {
            block.span.end = self.blocks[last].span.end;
        }
        block
    }

    /// A block the editor cannot model is the author's text too, and only the author's own edit may
    /// remove it, which the editor cannot make: so an edit that leaves one out is refused whole. The rest
    /// of a block the editor holds as one is not a block of its own there: it goes with it.
    fn every_fixed_block_kept(&self, used: &HashSet<usize>) -> Result<(), EditError> {
        let lost = self.blocks.iter().enumerate().find(|(at, block)| {
            matches!(block.kind, BlockKind::Fixed { .. }) && !block.rest && !used.contains(at)
        });
        match lost {
            Some((_, block)) => Err(EditError::FixedBlockRemoved(block.id.clone())),
            None => Ok(()),
        }
    }

    /// With no front matter, a `---` that came to stand first in `next` would open one, and what stands under it
    /// would be on no screen: an empty line, which no reader takes for front matter, goes first. Gives its bytes.
    pub(crate) fn keep_headless(&self, next: &mut String) -> usize {
        if !self.front().is_empty() || split(next).front.is_empty() {
            return 0;
        }
        next.insert_str(self.body_start, self.eol());
        self.eol().len()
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
            // A body with no block may hold a separator line: what comes starts its own line.
            None if self.source.ends_with('\n') => self.source[self.body_start..].to_owned(),
            None => format!("{}{eol}", &self.source[self.body_start..]),
        }
    }

    fn tail(&self, eol: &str) -> String {
        match self.blocks.last() {
            Some(last) => self.source[last.span.end..].to_owned(),
            None => eol.to_owned(),
        }
    }

    /// What goes between two blocks, each one with the place it had in the file. A block stands right
    /// under its mark: a mark that moved, or a new one, takes no blank line after it. Neighbours the file
    /// already had keep what was between them, unless one of them says now what would run into the other.
    fn gap_after(
        &self,
        (above, previous): (&str, Option<usize>),
        (text, origin): (&str, Option<usize>),
        eol: &str,
    ) -> String {
        let neighbours = matches!((previous, origin), (Some(a), Some(b)) if b == a + 1);
        let gap = if BlockMark::read(above).is_some() && !neighbours {
            eol.to_owned()
        } else {
            self.gap(previous, origin, eol)
        };
        let same = |text: &str, at: Option<usize>| {
            at.is_some_and(|at| self.text_of(&self.blocks[at]) == text)
        };
        if neighbours && same(above, previous) && same(text, origin) {
            gap
        } else {
            self.parting(above, &gap, text)
        }
    }

    /// What goes between two blocks so that each is read as it is alone: `gap`, or a blank line when it would
    /// join them, with [`APART`] in it when a blank line is not enough. Before it, what closes the one above.
    pub(crate) fn parting(&self, above: &str, gap: &str, next: &str) -> String {
        let closing = self.closing(above);
        let above = format!("{above}{closing}");
        let blank = self.blank_line();
        let apart = format!("{blank}{APART}{blank}");
        let gap = [gap, &blank, &apart]
            .into_iter()
            .find(|gap| stand_apart(&above, gap, next, self.verse))
            .unwrap_or(&blank);
        format!("{closing}{gap}")
    }

    /// The line that ends the code `block` leaves open, or nothing: without it what follows would be code too.
    pub(crate) fn closing(&self, block: &str) -> String {
        unclosed(block).map_or_else(String::new, |fence| format!("{}{fence}", self.eol()))
    }

    /// The line breaks of a blank line between two blocks.
    pub(crate) fn blank_line(&self) -> String {
        self.eol().repeat(2)
    }

    /// Takes the blocks in `run` out of the file: the bytes that go, and what stands in their place. Their
    /// neighbours keep between them the blank line that was on either side of the run.
    pub(crate) fn cut(&self, run: Range<usize>) -> (Range<usize>, String) {
        let blocks = &self.blocks;
        let (start, end) = (blocks[run.start].span.start, blocks[run.end - 1].span.end);
        let above = run.start.checked_sub(1).map(|at| &blocks[at]);
        match (above, blocks.get(run.end)) {
            (Some(above), Some(next)) => {
                let before = &self.source[above.span.end..start];
                let after = &self.source[end..next.span.start];
                let parts = |gap: &str| gap.matches('\n').count() > 1;
                let gap = if !parts(before) && parts(after) {
                    after
                } else {
                    before
                };
                let gap = self.parting(self.text_of(above), gap, self.text_of(next));
                (above.span.end..next.span.start, gap)
            }
            (None, Some(next)) => (start..next.span.start, String::new()),
            (Some(above), None) => (above.span.end..end, String::new()),
            (None, None) => (start..end, String::new()),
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
            Some(self.source[first.span.end..next.span.start].to_owned())
        };
        let sets_apart =
            |gap: String| (gap.trim().is_empty() && gap.matches('\n').count() >= 2).then_some(gap);
        match (previous, origin) {
            (Some(a), Some(b)) if b == a + 1 => between(a),
            (Some(a), None) => between(a).and_then(sets_apart),
            (None, Some(b)) => b.checked_sub(1).and_then(between).and_then(sets_apart),
            _ => None,
        }
        .unwrap_or_else(fresh)
    }

    /// Marks as used the blocks the author asked to take away, so that they are neither written nor missed.
    fn take_away(&self, edits: &[Edit], used: &mut HashSet<usize>) -> Result<(), EditError> {
        for edit in edits {
            let Edit::Removed { id } = edit else {
                continue;
            };
            let at = self
                .blocks
                .iter()
                .position(|block| block.id == *id)
                .filter(|at| !used.contains(at))
                .ok_or_else(|| EditError::UnknownBlock(id.clone()))?;
            used.insert(at);
        }
        Ok(())
    }

    fn origin(&self, edit: &Edit, used: &HashSet<usize>) -> Result<Option<usize>, EditError> {
        if matches!(edit, Edit::NewFixed { .. } | Edit::Removed { .. }) {
            return Ok(None);
        }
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
        original: Option<&Block>,
        read: &Paragraphs,
    ) -> Result<Option<(String, BlockKind)>, EditError> {
        match edit {
            Edit::Fixed { id, text } => self.fixed_text(id, text, original),
            Edit::NewFixed { text, .. } => Ok(Some((text.clone(), rekind(text, self.verse)))),
            Edit::Removed { .. } => Ok(None),
            Edit::Paragraph { id, runs } => self.paragraph_text(id, runs, original, read),
            Edit::Rich { id, node } => self.rich_text(id, node, original, read),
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
        read: &Paragraphs,
    ) -> Result<Option<(String, BlockKind)>, EditError> {
        if let Node::Verse(text) = node {
            // In a poem every paragraph is verse already.
            return if self.verse {
                self.paragraph_text(id, &text.runs, original, read)
            } else {
                Ok(self.verse_text(&text.runs, node, original))
            };
        }
        if self.waits_for_words(node, original) {
            return Ok(None);
        }
        let eol = self.eol();
        let written = match original {
            Some(block) if block.kind == BlockKind::Rich => {
                rewritten(self.text_of(block), node, eol, self.verse)
            }
            Some(block) if block.kind != BlockKind::Paragraph => {
                return Err(EditError::UnknownBlock(id.to_owned()));
            }
            // A copy of a heading, list, quote or table the file already has is written as that one is.
            _ => match self.twin_of(node) {
                Some(text) => return Ok(Some((text.to_owned(), BlockKind::Rich))),
                None => write(node, None, eol, self.verse),
            },
        };
        Ok(Some((written, BlockKind::Rich)))
    }

    /// A stanza of verse the editor holds. Its own bytes when nothing changed; otherwise each stanza
    /// its text holds, written with a `\` after every line but the last, or after its only line.
    fn verse_text(
        &self,
        runs: &[Run],
        node: &Node,
        original: Option<&Block>,
    ) -> Option<(String, BlockKind)> {
        let eol = self.eol();
        let old = original.and_then(|block| {
            let text = self.text_of(block);
            rich::parse(text).map(|old| (text, old))
        });
        if let Some((text, old)) = &old
            && *old == *node
        {
            return Some(((*text).to_owned(), BlockKind::Rich));
        }
        if is_silent(runs) {
            return None;
        }
        let mut written = Vec::new();
        for (at, part) in stanzas(runs).into_iter().enumerate() {
            let old = old.as_ref().filter(|_| at == 0).map(|(_, old)| old);
            written.push(write(&Node::Verse(RichText::new(part)), old, eol, false));
        }
        // A space alone under a link or in code is written as nothing: a block of nothing would part no list
        // from what follows it.
        written.retain(|text| !text.is_empty());
        let joined = written.join(&format!("{eol}{eol}"));
        (!written.is_empty()).then_some((joined, BlockKind::Rich))
    }

    /// Whether `node` is a list with nothing in it, which is not written until it says something, as an
    /// empty paragraph is not. One the file already has stays.
    fn waits_for_words(&self, node: &Node, original: Option<&Block>) -> bool {
        let in_the_file = |block| rich::parse(self.text_of(block)).as_ref() == Some(node);
        matches!(node, Node::List(_)) && says_nothing(node) && !original.is_some_and(in_the_file)
    }

    /// The bytes of a block of the file that reads as `node`, for a copy of it.
    fn twin_of(&self, node: &Node) -> Option<&str> {
        self.blocks
            .iter()
            .filter(|block| block.kind == BlockKind::Rich)
            .map(|block| self.text_of(block))
            .find(|text| rich::parse(text).as_ref() == Some(node))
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
            // A thematic break the author typed (or copied from a scene break) is written as it stands.
            None if is_thematic_row(text) => Ok(Some((text.to_owned(), rekind(text, self.verse)))),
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
        (block.kind == BlockKind::Paragraph)
            .then(|| parse_media_line(self.text_of(block)))
            .flatten()
    }

    fn paragraph_text(
        &self,
        id: &str,
        runs: &[Run],
        original: Option<&Block>,
        read: &Paragraphs,
    ) -> Result<Option<(String, BlockKind)>, EditError> {
        match original {
            Some(block) if matches!(block.kind, BlockKind::Fixed { .. }) => {
                Err(EditError::UnknownBlock(id.to_owned()))
            }
            _ => {
                let held = original.filter(|block| block.kind == BlockKind::Paragraph);
                // One sent as it was keeps its bytes, even one that shows nothing.
                if let Some(block) = held
                    && normalize(&self.runs_of(block)) == normalize(runs)
                {
                    let text = self.text_of(block).to_owned();
                    return Ok(Some((text, BlockKind::Paragraph)));
                }
                if is_silent(runs) {
                    return Ok(None);
                }
                let source = held.map(|block| self.text_of(block));
                // A copy of a paragraph the file already has is written as that one is, marks and all.
                let paragraphs = || read.get_or_init(|| self.paragraphs());
                if source.is_none()
                    && let Some((twin, _)) = paragraphs().iter().find(|(_, held)| held == runs)
                {
                    return Ok(Some((twin.clone(), BlockKind::Paragraph)));
                }
                let written = self.written_paragraph(source, runs);
                Ok(written.map(|text| (text, BlockKind::Paragraph)))
            }
        }
    }

    /// The bytes and the text of each paragraph of the file.
    fn paragraphs(&self) -> Vec<(String, Vec<Run>)> {
        let blocks = self.blocks.iter();
        let paragraphs = blocks.filter(|block| block.kind == BlockKind::Paragraph);
        paragraphs
            .map(|block| (self.text_of(block).to_owned(), self.runs_of(block)))
            .collect()
    }

    /// The text of a paragraph the editor holds: its original bytes with only the change spliced in,
    /// or the paragraph written afresh when it has none. The editor keeps a stanza of verse in one
    /// paragraph, but a blank line in its text (pasted, or typed before the editor split it) is written
    /// as the stanza break it is, and a line break at either end, which only says that the author is
    /// about to write the next line, is left out. Nothing is written for a stanza of nothing else.
    fn written_paragraph(&self, source: Option<&str>, runs: &[Run]) -> Option<String> {
        let place = self.place();
        let parts = if self.verse {
            stanzas(runs)
        } else {
            vec![runs.to_vec()]
        };
        let written = parts.iter().enumerate().map(|(at, part)| match source {
            Some(source) if at == 0 => apply_in(source, part, place),
            _ => write_new_in(part, place),
        });
        let written: Vec<String> = written.filter(|text| !text.is_empty()).collect();
        (!written.is_empty()).then(|| written.join(&self.blank_line()))
    }
}

/// The paragraphs of the file, read once when the first new one looks for the one it copies.
type Paragraphs = OnceCell<Vec<(String, Vec<Run>)>>;

/// What the editor can do with a block whose text the author's undo restored: read it afresh, so a
/// dialogue line the fix turned into prose is a block the editor cannot model again.
fn rekind(text: &str, verse: bool) -> BlockKind {
    match classify_in(text, verse) {
        Kind::Paragraph => BlockKind::Paragraph,
        Kind::Rich => BlockKind::Rich,
        Kind::Fixed { rule } => BlockKind::Fixed { rule },
    }
}

/// The blocks a written block reads as: one, unless it holds a blank line that parts it. The first stays
/// what the editor holds, even when it reads alone as a line the editor would not touch.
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
        .enumerate()
        .map(|(at, span)| {
            let kind = match span.kind {
                Kind::Paragraph => BlockKind::Paragraph,
                Kind::Rich => BlockKind::Rich,
                Kind::Fixed { .. } if at == 0 => kind,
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
            rest: n > 0,
        });
    }
}

fn unique_id(wanted: &str, blocks: &[Block]) -> String {
    if blocks.iter().all(|block| block.id != wanted) {
        return wanted.to_owned();
    }
    format!("{wanted}-{}", blocks.len())
}

/// The bytes of a block the file has: its own when they say what the editor holds.
fn rewritten(text: &str, node: &Node, eol: &str, verse: bool) -> String {
    match rich::parse(text) {
        Some(old) if old == *node || holdable(node).contains(&old) => text.to_owned(),
        old => write(node, old.as_ref(), eol, verse),
    }
}

/// What closes the code `text` leaves open at its end, from the line break before the closing line, or
/// nothing. Whatever is written after `text` without it would be code too.
pub(crate) fn closing_of(text: &str) -> String {
    let document = Document::parse(text.to_owned());
    document
        .blocks()
        .last()
        .map_or_else(String::new, |last| document.closing(document.text_of(last)))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::text::inline::texts_read;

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

    #[test]
    fn a_first_block_starts_its_own_line_after_a_body_that_holds_none() {
        for head in ["<!-- -->", "<!-- -->\n"] {
            let doc = Document::parse(format!("---\ntype: Branch\n---\n\n{head}"));
            let written = doc.compose(&[Edit::Paragraph {
                id: "written".to_owned(),
                runs: parse_runs_in("Nuevo.", Place::Paragraph),
            }]);
            let expected = "---\ntype: Branch\n---\n\n<!-- -->\nNuevo.\n";
            assert_eq!(
                written.as_ref().map(Document::source),
                Ok(expected),
                "{head:?}"
            );
        }
    }

    fn edit_of(doc: &Document, block: &Block) -> Edit {
        doc.unchanged_edit(block)
    }

    #[test]
    fn a_block_is_found_in_another_reading_of_the_text_whatever_each_calls_it() {
        let opened = Document::parse(SRC.to_owned());
        let mut edits: Vec<Edit> = vec![Edit::Paragraph {
            id: "written".to_owned(),
            runs: parse_runs_in("Antes de todo.", Place::Paragraph),
        }];
        edits.extend(opened.blocks().iter().map(|b| edit_of(&opened, b)));
        let saved = opened.compose(&edits).unwrap_or(opened);
        let file = saved.reread(saved.source().to_owned());
        let named =
            |from: &Document, id: &str, to| from.same_block(id, to).map(|block| block.id.clone());
        assert_eq!(named(&saved, "written", &file), Some("b0".to_owned()));
        assert_eq!(named(&saved, "b0", &file), Some("b1".to_owned()));
        assert_eq!(named(&file, "b1", &saved), Some("b0".to_owned()));
        assert_eq!(named(&file, "written", &saved), None);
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
    fn code_the_file_leaves_open_is_closed_only_when_something_follows_it() -> Result<(), EditError>
    {
        for (source, written) in [
            ("```\nuna", "```\nuna\n```\n\nNuevo."),
            (
                "Uno.\n\n  ~~~~ js\n```\n",
                "Uno.\n\n  ~~~~ js\n```\n~~~~\n\nNuevo.\n",
            ),
            ("```\r\nuna\r\n", "```\r\nuna\r\n```\r\n\r\nNuevo.\r\n"),
        ] {
            let doc = Document::parse(source.to_owned());
            let mut held: Vec<Edit> = doc.blocks().iter().map(|b| edit_of(&doc, b)).collect();
            assert_eq!(doc.compose(&held)?.source(), source);
            held.push(Edit::Paragraph {
                id: "nuevo".to_owned(),
                runs: vec![Run::plain("Nuevo.")],
            });
            let next = doc.compose(&held)?;
            assert_eq!(next.source(), written);
            assert_eq!(next.compose(&held)?.source(), written);
            let again = Document::parse(written.to_owned());
            let codes = |doc: &Document| -> Vec<Option<Node>> {
                doc.blocks()
                    .iter()
                    .map(|block| doc.rich_of(block))
                    .collect()
            };
            assert_eq!(codes(&again), codes(&next));
            assert_eq!(again.blocks().len(), held.len());
        }
        Ok(())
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
    fn explicit(
        source: &str,
        edits: impl FnOnce(&Document) -> Vec<Edit>,
    ) -> Result<String, EditError> {
        let doc = Document::parse(source.to_owned());
        let edits = edits(&doc);
        doc.compose(&edits).map(|made| made.source().to_owned())
    }

    fn unchanged(doc: &Document) -> Vec<Edit> {
        doc.blocks().iter().map(|b| doc.unchanged_edit(b)).collect()
    }

    const WITH_NOTE: &str = "Uno.\n\n<!-- nota -->\n\n[^1]: Fue en noviembre.\n\nDos.\n";

    #[test]
    fn a_read_only_block_goes_only_when_the_author_says_so() {
        // Left out of the edits it is refused, as ever.
        assert!(matches!(
            explicit(WITH_NOTE, |doc| {
                let mut all = unchanged(doc);
                all.remove(1);
                all
            }),
            Err(EditError::FixedBlockRemoved(_))
        ));
        // Named as removed, it goes and every other block keeps its bytes.
        assert_eq!(
            explicit(WITH_NOTE, |doc| {
                let mut all = unchanged(doc);
                all[1] = Edit::Removed {
                    id: doc.blocks()[1].id.clone(),
                };
                all[2] = Edit::Removed {
                    id: doc.blocks()[2].id.clone(),
                };
                all
            }),
            Ok("Uno.\n\nDos.\n".to_owned())
        );
        assert_eq!(
            explicit(WITH_NOTE, |doc| {
                let mut all = unchanged(doc);
                all[3] = Edit::Removed {
                    id: doc.blocks()[3].id.clone(),
                };
                all
            }),
            Ok("Uno.\n\n<!-- nota -->\n\n[^1]: Fue en noviembre.\n".to_owned())
        );
    }

    #[test]
    fn removing_the_first_or_the_last_read_only_block_keeps_the_ends_of_the_file() {
        let source = "<!-- nota -->\n\nUno.\n\n[^1]: Fue en noviembre.\n";
        let made = explicit(source, |doc| {
            let mut all = unchanged(doc);
            all[0] = Edit::Removed {
                id: doc.blocks()[0].id.clone(),
            };
            all
        });
        assert_eq!(made, Ok("Uno.\n\n[^1]: Fue en noviembre.\n".to_owned()));
        let made = explicit(source, |doc| {
            let mut all = unchanged(doc);
            all[0] = Edit::Removed {
                id: doc.blocks()[0].id.clone(),
            };
            all[2] = Edit::Removed {
                id: doc.blocks()[2].id.clone(),
            };
            all
        });
        assert_eq!(made, Ok("Uno.\n".to_owned()));
    }

    /// Edits the HTML comment of `WITH_NOTE` to `text`, the way the editor's raw field sends it.
    fn note_edited(source: &str, text: &str) -> Result<String, EditError> {
        explicit(source, |doc| {
            let mut all = unchanged(doc);
            all[1] = Edit::Fixed {
                id: doc.blocks()[1].id.clone(),
                text: text.to_owned(),
            };
            all
        })
    }

    #[test]
    fn an_html_comment_the_author_edits_is_written_as_typed_and_every_other_byte_stays() {
        // Owner decision of 2026-12-20: a comment of the file is edited as raw text and saved byte for byte.
        let typed = "<!-- nota: revisar\n   la   marea  -->";
        assert_eq!(
            note_edited(WITH_NOTE, typed),
            Ok(WITH_NOTE.replace("<!-- nota -->", typed))
        );
        // Unchanged text writes the file's own bytes, spacing and line endings included.
        let crlf = "Uno.\r\n\r\n<!--  a\r\n  b  -->\r\n\r\nDos.\r\n";
        assert_eq!(
            note_edited(crlf, "<!--  a\r\n  b  -->"),
            Ok(crlf.to_owned())
        );
        assert_eq!(
            note_edited(crlf, "<!--  a\r\n  b c -->"),
            Ok(crlf.replace("b  -->", "b c -->"))
        );
    }

    #[test]
    fn a_removal_of_a_block_that_is_not_there_is_refused() {
        assert_eq!(
            explicit(WITH_NOTE, |doc| {
                let mut all = unchanged(doc);
                all.push(Edit::Removed {
                    id: "nope".to_owned(),
                });
                all
            }),
            Err(EditError::UnknownBlock("nope".to_owned()))
        );
    }

    #[test]
    fn a_copy_of_a_read_only_block_is_written_where_it_is_put_and_nothing_else_changes() {
        assert_eq!(
            explicit(WITH_NOTE, |doc| {
                let mut all = unchanged(doc);
                all.insert(
                    2,
                    Edit::NewFixed {
                        id: "copia".to_owned(),
                        text: "<!-- nota -->".to_owned(),
                    },
                );
                all
            }),
            Ok(
                "Uno.\n\n<!-- nota -->\n\n<!-- nota -->\n\n[^1]: Fue en noviembre.\n\nDos.\n"
                    .to_owned()
            )
        );
        // A fixed block with an id nobody has, sent as a plain edit, is still refused.
        assert!(matches!(
            explicit(WITH_NOTE, |doc| {
                let mut all = unchanged(doc);
                all.insert(
                    2,
                    Edit::Fixed {
                        id: "copia".to_owned(),
                        text: "<!-- nota -->".to_owned(),
                    },
                );
                all
            }),
            Err(EditError::UnknownBlock(_))
        ));
    }

    fn with_list_moved(source: &str, from: usize, to: usize) -> String {
        let doc = Document::parse(source.to_owned());
        let mut edits = unchanged(&doc);
        let at = doc
            .blocks()
            .iter()
            .position(|b| b.kind == BlockKind::Rich)
            .unwrap_or(0);
        if let Some(Node::List(mut list)) = doc.rich_of(&doc.blocks()[at]) {
            let item = list.items.remove(from);
            list.items.insert(to, item);
            edits[at] = Edit::Rich {
                id: doc.blocks()[at].id.clone(),
                node: Node::List(list),
            };
        }
        doc.compose(&edits)
            .map(|made| made.source().to_owned())
            .unwrap_or_default()
    }

    #[test]
    fn a_list_item_moved_keeps_the_bytes_of_every_item() {
        let source = "Antes.\n\n*   uno **fuerte**\n*   dos\n*   tres con \\* barra\n\nDespués.\n";
        assert_eq!(
            with_list_moved(source, 2, 0),
            "Antes.\n\n*   tres con \\* barra\n*   uno **fuerte**\n*   dos\n\nDespués.\n"
        );
        assert_eq!(
            with_list_moved(source, 0, 2),
            "Antes.\n\n*   dos\n*   tres con \\* barra\n*   uno **fuerte**\n\nDespués.\n"
        );
    }
    #[test]
    fn a_table_row_moved_keeps_the_bytes_of_every_row() {
        let source = "| Nombre | Edad |\n| ------ | ---- |\n| Iris   | 30   |\n| Theo   | 41   |\n|Nora|52|\n";
        let doc = Document::parse(source.to_owned());
        let mut edits = unchanged(&doc);
        if let Some(Node::Table(mut table)) = doc.rich_of(&doc.blocks()[0]) {
            let row = table.rows.remove(2);
            table.rows.insert(0, row);
            edits[0] = Edit::Rich {
                id: doc.blocks()[0].id.clone(),
                node: Node::Table(table),
            };
        }
        assert_eq!(
            doc.compose(&edits).map(|made| made.source().to_owned()),
            Ok("| Nombre | Edad |\n| ------ | ---- |\n|Nora|52|\n| Iris   | 30   |\n| Theo   | 41   |\n".to_owned())
        );
    }
    #[test]
    fn a_long_text_is_not_read_to_be_opened_and_once_for_all_the_paragraphs_pasted_in_it() {
        let source: String = (0..50)
            .map(|n| format!("Nora contó {n} redes.\n\n"))
            .collect();
        let opening = texts_read(|| assert_eq!(Document::parse(source.clone()).blocks().len(), 50));
        assert_eq!(opening, 0);
        let doc = Document::parse(source);
        let mut edits = unchanged(&doc);
        edits.extend((0..20).map(|n| Edit::Paragraph {
            id: format!("n{n}"),
            runs: vec![Run::plain(&format!("Iris contó {n} barcas."))],
        }));
        let saving = texts_read(|| assert!(doc.compose(&edits).is_ok()));
        // Each of the fifty against what the editor holds, once more to look for copies, and what is written of each new one.
        assert_eq!(saving, 50 + 50 + 20);
    }

    #[test]
    fn a_copy_of_a_block_is_written_as_the_block_is_and_a_copied_break_as_it_stands() {
        let source = "Uno con _énfasis_.\n\n*   alfa **fuerte**\n*   beta\n\n* * *\n\nDos.\n";
        let made = explicit(source, |doc| {
            let mut all = unchanged(doc);
            let paragraph = match doc.unchanged_edit(&doc.blocks()[0]) {
                Edit::Paragraph { runs, .. } => Edit::Paragraph {
                    id: "p".to_owned(),
                    runs,
                },
                other => other,
            };
            let list = match doc.unchanged_edit(&doc.blocks()[1]) {
                Edit::Rich { node, .. } => Edit::Rich {
                    id: "l".to_owned(),
                    node,
                },
                other => other,
            };
            all.insert(2, list);
            all.insert(1, paragraph);
            all.push(Edit::Fixed {
                id: "r".to_owned(),
                text: "* * *".to_owned(),
            });
            all
        });
        assert_eq!(
            made,
            Ok("Uno con _énfasis_.\n\nUno con _énfasis_.\n\n*   alfa **fuerte**\n*   beta\n\n*   alfa **fuerte**\n*   beta\n\n* * *\n\nDos.\n\n* * *\n".to_owned())
        );
    }
}
