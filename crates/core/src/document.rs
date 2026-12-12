use std::collections::HashSet;
use std::ops::Range;

use crate::blocks::{Kind, classify, fixed_is_prose, split_blocks};
use crate::error::EditError;
use crate::frontmatter::split;
use crate::inline::{Run, apply, parse_runs, write_new};

/// What the editor can do with a block.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BlockKind {
    /// Prose the editor shows and edits.
    Paragraph,
    /// A block the editor cannot model: shown read-only and kept exactly as it was.
    /// `rule` is true for a thematic break such as `* * *`.
    Fixed {
        /// Whether the block is a thematic break.
        rule: bool,
    },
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
            Edit::Paragraph { id, .. } | Edit::Fixed { id, .. } => id,
        }
    }
}

/// A branch file read as bytes: a byte order mark, front matter and a body of blocks.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Document {
    source: String,
    pub(crate) body_start: usize,
    blocks: Vec<Block>,
}

impl Document {
    /// Reads a file's text, numbering its blocks `b0`, `b1`, …
    #[must_use]
    pub fn parse(source: String) -> Self {
        let parts = split(&source);
        let body_start = parts.bom.len() + parts.front.len();
        let blocks = split_blocks(parts.body)
            .into_iter()
            .enumerate()
            .map(|(n, span)| Block {
                id: format!("b{n}"),
                kind: match span.kind {
                    Kind::Paragraph => BlockKind::Paragraph,
                    Kind::Fixed { rule } => BlockKind::Fixed { rule },
                },
                span: body_start + span.range.start..body_start + span.range.end,
            })
            .collect();
        Self {
            source,
            body_start,
            blocks,
        }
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
        (block.kind == BlockKind::Fixed { rule: false } && fixed_is_prose(text)).then_some(text)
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
        let mut next = Document::parse(source);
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
        let mut next = Self::parse(source);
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

    /// The runs a paragraph block shows.
    #[must_use]
    pub fn runs_of(&self, block: &Block) -> Vec<Run> {
        parse_runs(self.text_of(block))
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
            let id = unique_id(edit.id(), &blocks);
            blocks.push(Block {
                id,
                kind,
                span: start..out.len(),
            });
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

    fn gap(&self, previous: Option<usize>, origin: Option<usize>, eol: &str) -> String {
        match (previous, origin) {
            (Some(a), Some(b)) if b == a + 1 => {
                self.source[self.blocks[a].span.end..self.blocks[b].span.start].to_owned()
            }
            _ => format!("{eol}{eol}"),
        }
    }

    fn origin(&self, edit: &Edit, used: &HashSet<usize>) -> Result<Option<usize>, EditError> {
        let found = self
            .blocks
            .iter()
            .position(|block| block.id == edit.id())
            .filter(|at| !used.contains(at));
        match (edit, found) {
            (Edit::Fixed { id, .. }, None) => Err(EditError::UnknownBlock(id.clone())),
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
        }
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
            Some(_) => Ok(Some((text.to_owned(), rekind(text)))),
            None => Err(EditError::UnknownBlock(id.to_owned())),
        }
    }

    fn paragraph_text(
        &self,
        id: &str,
        runs: &[Run],
        original: Option<&Block>,
    ) -> Result<Option<(String, BlockKind)>, EditError> {
        match original {
            Some(block) if block.kind != BlockKind::Paragraph => {
                Err(EditError::UnknownBlock(id.to_owned()))
            }
            _ if runs.iter().all(|run| run.text.is_empty()) => Ok(None),
            Some(block) => Ok(Some((
                apply(self.text_of(block), runs)?,
                BlockKind::Paragraph,
            ))),
            None => Ok(Some((write_new(runs)?, BlockKind::Paragraph))),
        }
    }
}

/// What the editor can do with a block whose text the author's undo restored: read it afresh, so a
/// dialogue line the fix turned into prose is a block the editor cannot model again.
fn rekind(text: &str) -> BlockKind {
    match classify(text) {
        Kind::Paragraph => BlockKind::Paragraph,
        Kind::Fixed { rule } => BlockKind::Fixed { rule },
    }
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
        match block.kind {
            BlockKind::Paragraph => Edit::Paragraph {
                id: block.id.clone(),
                runs: doc.runs_of(block),
            },
            BlockKind::Fixed { .. } => Edit::Fixed {
                id: block.id.clone(),
                text: doc.text_of(block).to_owned(),
            },
        }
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
                runs: vec![Run {
                    text: "Otro párrafo.".to_owned(),
                    bold: false,
                    italic: false,
                }],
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
}
