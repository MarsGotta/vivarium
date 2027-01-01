//! Text anchors use the prose the editor shows. Source offsets come from the same
//! character map the Markdown editor uses, so applying a proposal can splice one range.

use std::ops::Range;

use crate::base::offsets::{byte_at_utf16, utf16_len};
use crate::text::document::{Block, BlockKind, Document};
use crate::text::inline_write::escaped;

/// A range in one editor paragraph, measured in UTF-16 code units.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CommentSpan {
    /// The paragraph's id.
    pub block_id: String,
    /// First code unit.
    pub start: u32,
    /// One past the last code unit.
    pub end: u32,
}

/// The exact words of an anchor and up to 32 characters on either side.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Quote {
    /// The selected words.
    pub quote: String,
    /// The words before them.
    pub prefix: String,
    /// The words after them.
    pub suffix: String,
}

impl Quote {
    /// Captures a range of plain paragraph text using the editor's UTF-16 offsets.
    #[must_use]
    pub fn from_paragraph(text: &str, start: u32, end: u32) -> Option<Self> {
        let start = byte_at_utf16(text, start as usize)?;
        let end = byte_at_utf16(text, end as usize)?;
        Some(quote_with_context(
            text.get(start..end)?,
            &text[..start],
            &text[end..],
        ))
    }

    /// The one range in a paragraph with this exact quote and context.
    #[must_use]
    pub fn in_paragraph(&self, text: &str) -> Option<(u32, u32)> {
        let mut matches = text
            .match_indices(&self.quote)
            .filter(|(at, quote)| matches_context(&text[..*at], &text[at + quote.len()..], self));
        let (start, quote) = matches.next()?;
        matches.next().is_none().then(|| {
            (
                utf16_len(&text[..start]),
                utf16_len(&text[..start + quote.len()]),
            )
        })
    }
}

struct Paragraph<'a> {
    block: &'a Block,
    range: Range<usize>,
    /// Whether the block is a heading, list, quote or table: its words are marked, but a proposal
    /// is never written into it.
    rich: bool,
}

/// The editable prose of a branch, with paragraph breaks between its blocks. The words of a heading,
/// a list, a quote or a table are in it too, one line for each text the block shows.
pub struct CommentProse<'a> {
    document: &'a Document,
    text: String,
    paragraphs: Vec<Paragraph<'a>>,
}

impl<'a> CommentProse<'a> {
    /// Projects the branch as shown in the editor. A barrier stands for each fixed block, and for a
    /// rich block that holds no words.
    #[must_use]
    pub fn new(document: &'a Document) -> Self {
        Self::build(document, true)
    }

    /// The projection as it was before the words of rich blocks were part of it: a barrier stood for
    /// each of them. Ranges saved against it are carried to the present one with [`Self::from_legacy`].
    fn build(document: &'a Document, rich: bool) -> Self {
        let mut text = String::new();
        let mut paragraphs = Vec::new();
        for (index, block) in document.blocks().iter().enumerate() {
            if index > 0 {
                text.push_str("\n\n");
            }
            let shown = match block.kind {
                BlockKind::Paragraph => Some((false, None)),
                BlockKind::Rich if rich => document
                    .rich_text_of(block)
                    .map(|words| (true, Some(words))),
                _ => None,
            };
            let Some((is_rich, words)) = shown else {
                text.push('\0');
                continue;
            };
            let start = text.len();
            match words {
                Some(words) => text.push_str(&words),
                None => text.extend(document.plain_map_of(block).into_iter().map(|(ch, _)| ch)),
            }
            paragraphs.push(Paragraph {
                block,
                range: start..text.len(),
                rich: is_rich,
            });
        }
        Self {
            document,
            text,
            paragraphs,
        }
    }

    /// Where a range counted in the earlier projection, which left rich blocks out, lies in this one.
    #[must_use]
    pub fn from_legacy(&self, range: Range<usize>) -> Option<Range<usize>> {
        if !self.has_rich() {
            return Some(range);
        }
        let before = Self::build(self.document, false);
        // Cut otherwise than when the range was kept, it may end inside a letter or past the text.
        before.text.get(range.clone())?;
        self.range(&before.spans(range))
    }

    /// Whether the words of a heading, list, quote or table are in the projection.
    #[must_use]
    pub fn has_rich(&self) -> bool {
        self.paragraphs.iter().any(|paragraph| paragraph.rich)
    }

    /// The paragraphs, which a proposal may be written into.
    fn plain(&self) -> impl Iterator<Item = &Paragraph<'a>> {
        self.paragraphs.iter().filter(|paragraph| !paragraph.rich)
    }

    /// Finds the unique best occurrence. A surviving repeat with the wrong context is not a match.
    #[must_use]
    pub fn resolve(&self, anchor: &Quote) -> Option<Range<usize>> {
        self.resolve_with(anchor, false)
    }

    /// On a different saved revision, keep an anchor only when all of its tracked context agrees.
    #[must_use]
    pub fn resolve_tracked(&self, anchor: &Quote) -> Option<Range<usize>> {
        self.resolve_with(anchor, true)
    }

    /// The one occurrence whose words on both sides are still those the anchor was made with, in the
    /// text the editor shows or in the saved Markdown. An anchor with no record of where it was never
    /// follows a repeat whose other side changed: with identical paragraphs, the side that still agrees
    /// belongs to either of them, so a deleted twin must not hand its comment to the one that is left.
    #[must_use]
    pub fn resolve_whole(&self, anchor: &Quote) -> Option<Range<usize>> {
        if anchor.quote.contains('\0') {
            return None;
        }
        self.only_place(&anchor.quote, |range| self.whole_context(range, anchor))
    }

    /// For a text that has not changed and was cut into other blocks, as another version reads it. Only
    /// the space between blocks, the gap of a fixed block and the backslashes of saved Markdown depend
    /// on the cut, so the one place whose words on both sides agree, those aside, is the anchor's.
    #[must_use]
    pub fn resolve_recut(&self, anchor: &Quote) -> Option<Range<usize>> {
        if anchor.quote.contains('\0') {
            return None;
        }
        // The space at the edges of the quote depends on the cut too: the same words without it are another place.
        let words = self.only_place(anchor.quote.trim(), |range| {
            self.agrees_around(&range, anchor)
        })?;
        let lead = anchor.quote.len() - anchor.quote.trim_start().len();
        let start = words.start.checked_sub(lead)?;
        let range = start..start + anchor.quote.len();
        (self.text.get(range.clone()) == Some(anchor.quote.as_str())).then_some(range)
    }

    /// Whether the quote is at `range` between the words it was kept with, what depends on the cut aside.
    #[must_use]
    pub fn stands_at(&self, range: &Range<usize>, anchor: &Quote) -> bool {
        self.text.get(range.clone()) == Some(anchor.quote.as_str())
            && self.agrees_around(range, anchor)
    }

    fn agrees_around(&self, range: &Range<usize>, anchor: &Quote) -> bool {
        let mut before = self.text[..range.start].chars().rev().filter(outlasts_cut);
        let mut after = self.text[range.end..].chars().filter(outlasts_cut);
        let mut prefix = anchor.prefix.chars().rev().filter(outlasts_cut);
        let mut suffix = anchor.suffix.chars().filter(outlasts_cut);
        prefix.all(|ch| before.next() == Some(ch)) && suffix.all(|ch| after.next() == Some(ch))
    }

    /// The one place of the quote that `holds` accepts; none when it accepts two.
    fn only_place(
        &self,
        quote: &str,
        holds: impl Fn(Range<usize>) -> bool,
    ) -> Option<Range<usize>> {
        let width = quote.chars().next()?.len_utf8();
        let mut cursor = 0;
        let mut found = None;
        while let Some(at) = self.text[cursor..].find(quote) {
            let start = cursor + at;
            let range = start..start + quote.len();
            cursor = start + width;
            if holds(range.clone()) {
                if found.is_some() {
                    return None;
                }
                found = Some(range);
            }
        }
        found
    }

    fn whole_context(&self, range: Range<usize>, anchor: &Quote) -> bool {
        let before = &self.text[..range.start];
        let after = &self.text[range.end..];
        let raw = self
            .source_edge(range.start, false)
            .zip(self.source_edge(range.end, true))
            .map(|(from, to)| {
                let body = self.document.body_start;
                let source = &self.document.source()[body..];
                (&source[..from - body], &source[to - body..])
            });
        let side_before = anchor.prefix.is_empty()
            || before.ends_with(&anchor.prefix)
            || raw.is_some_and(|(raw, _)| raw.ends_with(&anchor.prefix));
        let side_after = anchor.suffix.is_empty()
            || after.starts_with(&anchor.suffix)
            || raw.is_some_and(|(_, raw)| raw.starts_with(&anchor.suffix));
        side_before && side_after
    }

    fn resolve_with(&self, anchor: &Quote, tracked: bool) -> Option<Range<usize>> {
        let width = anchor.quote.chars().next()?.len_utf8();
        if anchor.quote.contains('\0') {
            return None;
        }
        let mut cursor = 0;
        let mut best = None;
        let mut score = 0;
        while let Some(at) = self.text[cursor..].find(&anchor.quote) {
            let start = cursor + at;
            let end = start + anchor.quote.len();
            cursor = start + width;
            let evidence = self.evidence(start..end, anchor, tracked);
            match evidence.cmp(&score) {
                std::cmp::Ordering::Greater => {
                    best = Some(start..end);
                    score = evidence;
                }
                std::cmp::Ordering::Equal => best = None,
                std::cmp::Ordering::Less => {}
            }
        }
        best
    }

    fn evidence(&self, range: Range<usize>, anchor: &Quote, tracked: bool) -> usize {
        let plain = context_score(&self.text, range.clone(), anchor, tracked);
        if tracked || plain >= 2 {
            return plain;
        }
        let source = self.raw_context_score(range, anchor).unwrap_or_default();
        plain.max(source)
    }

    fn raw_context_score(&self, range: Range<usize>, anchor: &Quote) -> Option<usize> {
        let body = self.document.body_start;
        let from = self.source_edge(range.start, false)? - body;
        let to = self.source_edge(range.end, true)? - body;
        Some(context_score(
            &self.document.source()[body..],
            from..to,
            anchor,
            false,
        ))
    }

    /// Length of the editable projection, in UTF-8 bytes.
    #[must_use]
    pub fn len(&self) -> usize {
        self.text.len()
    }

    /// Whether there is any searchable prose.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.paragraphs.is_empty()
    }

    /// Converts the endpoints selected in the editor into a range in the prose.
    #[must_use]
    pub fn range(&self, spans: &[CommentSpan]) -> Option<Range<usize>> {
        let first = spans.first()?;
        let last = spans.last()?;
        let start = self.offset(&first.block_id, first.start)?;
        let end = self.offset(&last.block_id, last.end)?;
        (start < end && !self.text[start..end].contains('\0')).then_some(start..end)
    }

    /// The same spans, with their paragraphs named as a fresh reading of the file names them. The open document keeps the
    /// ids the editor knows while the author writes; whoever reads the file again numbers its blocks from the start, and by
    /// the old names would find another paragraph or none.
    #[must_use]
    pub fn reopened(&self, spans: &[CommentSpan]) -> Option<Vec<CommentSpan>> {
        let fresh = self.document.reread(self.document.source().to_owned());
        spans
            .iter()
            .map(|span| {
                let block = self.document.same_block(&span.block_id, &fresh)?;
                Some(CommentSpan {
                    block_id: block.id.clone(),
                    ..span.clone()
                })
            })
            .collect()
    }

    /// Where these words are, when they are in the text exactly once.
    #[must_use]
    pub fn once(&self, words: &str) -> Option<Range<usize>> {
        let mut found = self.text.match_indices(words);
        let (start, _) = found.next().filter(|_| !words.is_empty())?;
        found.next().is_none().then(|| start..start + words.len())
    }

    /// The exact quote and context at a known range.
    #[must_use]
    pub fn quote(&self, range: Range<usize>) -> Option<Quote> {
        let quote = self.text.get(range.clone())?;
        let before = self.text.get(..range.start)?.rsplit('\0').next()?;
        let after = self.text.get(range.end..)?.split('\0').next()?;
        Some(quote_with_context(quote, before, after))
    }

    /// Captures the selection and its surrounding text within the selected paragraphs.
    #[must_use]
    pub fn passage(&self, range: Range<usize>) -> Option<Quote> {
        let start = self
            .paragraphs
            .iter()
            .find(|paragraph| paragraph.range.contains(&range.start))?;
        let end = self.paragraphs.iter().find(|paragraph| {
            paragraph.range.start < range.end && range.end <= paragraph.range.end
        })?;
        let quote = self.text.get(range.clone())?;
        (!quote.is_empty() && !quote.contains('\0')).then(|| Quote {
            quote: quote.to_owned(),
            prefix: self.text[start.range.start..range.start].to_owned(),
            suffix: self.text[range.end..end.range.end].to_owned(),
        })
    }

    /// Relocates an exact, unique selection when other paragraphs changed.
    #[must_use]
    pub fn resolve_passage(&self, anchor: &Quote) -> Option<Range<usize>> {
        self.only_place(&anchor.quote, |range| {
            self.passage(range).as_ref() == Some(anchor)
        })
    }

    /// Locates a quote written as saved Markdown or as the wording shown in the editor.
    /// An exact Markdown occurrence takes precedence when both forms appear.
    #[must_use]
    pub fn proposal_range(&self, quote: &str) -> Option<Range<usize>> {
        self.proposal_in(quote, 0..self.text.len())
    }

    /// Locates a proposal within the passage the author chose to review.
    #[must_use]
    pub fn proposal_in(&self, quote: &str, scope: Range<usize>) -> Option<Range<usize>> {
        if quote.is_empty() || quote.contains('\0') {
            return None;
        }
        let body = self.document.body_start;
        self.document.source()[body..]
            .match_indices(quote)
            .filter_map(|(start, _)| self.project_range(body + start..body + start + quote.len()))
            .find(|range| scope.start <= range.start && range.end <= scope.end)
            .or_else(|| {
                self.text
                    .get(scope.clone())?
                    .find(quote)
                    .map(|start| scope.start + start..scope.start + start + quote.len())
                    .filter(|found| !self.in_rich(found))
            })
    }

    fn in_rich(&self, range: &Range<usize>) -> bool {
        self.paragraphs.iter().any(|paragraph| {
            paragraph.rich && paragraph.range.start < range.end && range.start < paragraph.range.end
        })
    }

    fn project_range(&self, source: Range<usize>) -> Option<Range<usize>> {
        let start = self.project_edge(source.start, false)?;
        let end = self.project_edge(source.end, true)?;
        (start < end && !self.text[start..end].contains('\0')).then_some(start..end)
    }

    fn project_edge(&self, offset: usize, end: bool) -> Option<usize> {
        let at = offset.checked_sub(usize::from(end))?;
        let paragraph = self.plain().find(|paragraph| {
            let from = self.document.start_of(paragraph.block);
            (from..from + self.document.text_of(paragraph.block).len()).contains(&at)
        })?;
        let local = offset - self.document.start_of(paragraph.block);
        let mut projected = paragraph.range.start;
        for (ch, source) in self.document.plain_map_of(paragraph.block) {
            if source.start >= local {
                break;
            }
            if source.end > local {
                return None;
            }
            projected += ch.len_utf8();
        }
        Some(projected)
    }

    /// Places a resolved quote on the editor's paragraphs.
    #[must_use]
    pub fn spans(&self, range: Range<usize>) -> Vec<CommentSpan> {
        self.paragraphs
            .iter()
            .filter_map(|paragraph| {
                let from = range.start.max(paragraph.range.start);
                let to = range.end.min(paragraph.range.end);
                (from < to).then(|| CommentSpan {
                    block_id: paragraph.block.id.clone(),
                    start: utf16_len(&self.text[paragraph.range.start..from]),
                    end: utf16_len(&self.text[paragraph.range.start..to]),
                })
            })
            .collect()
    }

    /// Replaces only the bytes the quote stands for. Refuses a replacement that would reinterpret
    /// adjacent Markdown, such as a splice across unbalanced emphasis delimiters.
    #[must_use]
    pub fn splice(&self, range: Range<usize>, proposal: &str) -> Option<Document> {
        let from = self.source_edge(range.start, false)?;
        let to = self.source_edge(range.end, true)?;
        let mut source = self.document.source().to_owned();
        let proposal = proposal.replace("\r\n", "\n");
        let replacement = replacement_source(&proposal, &source);
        source.replace_range(from..to, &replacement);
        let next = self
            .document
            .reparse_splice(source, from..to, replacement.len());
        let mut wanted = self.text.clone();
        let shown = proposal
            .split("\n\n")
            .map(|part| {
                if self.document.is_verse() {
                    part.to_owned()
                } else {
                    part.replace('\n', " ")
                }
            })
            .collect::<Vec<_>>()
            .join("\n\n");
        wanted.replace_range(range, &shown);
        let wanted = wanted.split("\n\n").filter(|part| !part.trim().is_empty());
        let actual = CommentProse::new(&next);
        (actual
            .text
            .split("\n\n")
            .filter(|part| !part.is_empty())
            .eq(wanted)
            && self.keeps_fixed(&next))
        .then_some(next)
    }

    fn keeps_fixed(&self, next: &Document) -> bool {
        fixed_ids(self.document).eq(fixed_ids(next))
    }

    fn offset(&self, id: &str, units: u32) -> Option<usize> {
        let paragraph = self
            .paragraphs
            .iter()
            .find(|paragraph| paragraph.block.id == id)?;
        byte_at_utf16(&self.text[paragraph.range.clone()], units as usize)
            .map(|offset| paragraph.range.start + offset)
    }

    fn source_edge(&self, offset: usize, end: bool) -> Option<usize> {
        let paragraph = self
            .plain()
            .find(|p| p.range.contains(&offset) || offset == p.range.end)?;
        let mut index = self.text[paragraph.range.start..offset].chars().count();
        if end {
            index = index.checked_sub(1)?;
        }
        let map = self.document.plain_map_of(paragraph.block);
        let (_, source) = map.get(index)?;
        let edge = if end { source.end } else { source.start };
        Some(self.document.start_of(paragraph.block) + edge)
    }
}

/// Whether a character of the prose is there however the text is cut into blocks.
fn outlasts_cut(ch: &char) -> bool {
    !ch.is_whitespace() && !matches!(ch, '\0' | '\\')
}

fn quote_with_context(quote: &str, before: &str, after: &str) -> Quote {
    let start = before.char_indices().rev().nth(31).map_or(0, |(at, _)| at);
    Quote {
        quote: quote.to_owned(),
        prefix: before[start..].to_owned(),
        suffix: after.chars().take(32).collect(),
    }
}

fn fixed_ids(document: &Document) -> impl Iterator<Item = &str> {
    document
        .blocks()
        .iter()
        .filter(|block| block.kind != BlockKind::Paragraph)
        .map(|block| block.id.as_str())
}

fn context_score(text: &str, range: Range<usize>, anchor: &Quote, tracked: bool) -> usize {
    let before = &text[..range.start];
    let after = &text[range.end..];
    if tracked {
        return usize::from(matches_context(before, after, anchor));
    }
    if anchor.prefix.is_empty() && anchor.suffix.is_empty() {
        return 1;
    }
    usize::from(!anchor.prefix.is_empty() && before.ends_with(&anchor.prefix))
        + usize::from(!anchor.suffix.is_empty() && after.starts_with(&anchor.suffix))
}

fn matches_context(before: &str, after: &str, anchor: &Quote) -> bool {
    let left = before.ends_with(&anchor.prefix) && (!anchor.prefix.is_empty() || before.is_empty());
    let right =
        after.starts_with(&anchor.suffix) && (!anchor.suffix.is_empty() || after.is_empty());
    left && right
}

fn replacement_source(proposal: &str, source: &str) -> String {
    let eol = if source
        .split_once('\n')
        .is_some_and(|(line, _)| line.ends_with('\r'))
    {
        "\r\n"
    } else {
        "\n"
    };
    proposal
        .split('\n')
        .map(|line| line.chars().map(escaped).collect::<String>())
        .collect::<Vec<_>>()
        .join(eol)
}

#[cfg(test)]
mod tests {
    use super::*;

    const RICH: &str = "# La marea\n\nLa marea sube.\n\n- Iris sube\n- Theo baja la marea\n\n> Nora calla\n\n| Quién | Dónde |\n|---|---|\n| Iris | el faro |\n";

    type Checked = Result<(), String>;

    fn span(doc: &Document, block: usize, start: u32, end: u32) -> Result<CommentSpan, String> {
        let block_id = doc.blocks().get(block).ok_or("no such block")?.id.clone();
        Ok(CommentSpan {
            block_id,
            start,
            end,
        })
    }

    #[test]
    fn a_passage_of_a_document_being_written_is_the_same_one_when_the_file_is_read_again() -> Checked
    {
        let opened = Document::parse("Nora calla.\n\nIris sube.\n".to_owned());
        let paragraph = |id: &str, text: &str| crate::Edit::Paragraph {
            id: id.to_owned(),
            runs: vec![crate::Run::plain(text)],
        };
        let written = opened
            .compose(&[
                paragraph("b0", "Nora calla."),
                paragraph("nuevo", "Theo baja."),
                paragraph("b1", "Iris sube."),
            ])
            .map_err(|error| error.to_string())?;
        let here = span(&written, 2, 0, 9)?;
        let again = CommentProse::new(&written)
            .reopened(std::slice::from_ref(&here))
            .ok_or("not found")?;
        let file = Document::parse(written.source().to_owned());
        let prose = CommentProse::new(&file);
        let range = prose.range(&again).ok_or("not in the file")?;
        assert_eq!(prose.quote(range).ok_or("no words")?.quote, "Iris sube");
        assert_ne!(again[0].block_id, here.block_id);
        Ok(())
    }

    #[test]
    fn the_words_of_headings_lists_quotes_and_tables_are_prose_a_comment_can_stand_on() -> Checked {
        let doc = Document::parse(RICH.to_owned());
        let prose = CommentProse::new(&doc);
        for (quote, block, start, end) in [
            ("marea", 0, 3, 8),
            ("Iris sube", 2, 0, 9),
            ("baja la marea", 2, 15, 28),
            ("Nora", 3, 0, 4),
            ("faro", 4, 20, 24),
        ] {
            let span = span(&doc, block, start, end)?;
            let range = prose.range(std::slice::from_ref(&span)).ok_or(quote)?;
            assert_eq!(
                prose.quote(range.clone()).map(|q| q.quote).as_deref(),
                Some(quote)
            );
            assert_eq!(prose.spans(range), vec![span]);
        }
        Ok(())
    }

    #[test]
    fn a_range_that_crosses_two_lines_of_a_list_keeps_the_line_break() -> Checked {
        let doc = Document::parse(RICH.to_owned());
        let prose = CommentProse::new(&doc);
        let range = prose
            .range(&[span(&doc, 2, 5, 15)?])
            .ok_or("no range in the list")?;
        assert_eq!(
            prose.quote(range).map(|q| q.quote).as_deref(),
            Some("sube\nTheo ")
        );
        Ok(())
    }

    #[test]
    fn a_proposal_is_never_written_into_a_rich_block() -> Checked {
        let doc = Document::parse(RICH.to_owned());
        let prose = CommentProse::new(&doc);
        let at = prose
            .text
            .find("Theo baja la marea")
            .ok_or("the list is in the prose")?
            + 13;
        assert!(prose.splice(at..at + 5, "niebla").is_none());
        // A question about the words is another matter: they can be read and quoted.
        assert!(prose.passage(at..at + 5).is_some());
        // The same words in a paragraph are found as before, and a quote found only in a heading is not.
        assert!(prose.proposal_range("Nora calla").is_none());
        assert!(prose.proposal_range("La marea sube").is_some());
        Ok(())
    }

    #[test]
    fn a_range_counted_before_rich_words_joined_the_prose_is_carried_to_where_it_lies_now()
    -> Checked {
        let doc = Document::parse(RICH.to_owned());
        let now = CommentProse::new(&doc);
        let before = CommentProse::build(&doc, false);
        let found = before
            .proposal_range("La marea sube")
            .ok_or("not in the paragraph")?;
        let moved = now.from_legacy(found.clone()).ok_or("not carried over")?;
        assert_ne!(found, moved);
        assert_eq!(
            now.quote(moved).map(|q| q.quote).as_deref(),
            Some("La marea sube")
        );
        Ok(())
    }

    #[test]
    fn an_anchor_with_no_record_needs_the_words_on_both_sides() {
        let doc = Document::parse("La marea subía.\n\nLa marea subía.\n\nDespués.".to_owned());
        let prose = CommentProse::new(&doc);
        let both = Quote {
            quote: "marea".to_owned(),
            prefix: "La marea subía.\n\nLa ".to_owned(),
            suffix: " subía.\n\nDespués.".to_owned(),
        };
        assert!(prose.resolve_whole(&both).is_some());
        let left = Document::parse("La marea subía.\n\nDespués.".to_owned());
        let prose = CommentProse::new(&left);
        assert!(prose.resolve_whole(&both).is_none());
        assert!(
            prose.resolve(&both).is_some(),
            "one side is enough to look, never to trust"
        );
    }

    #[test]
    fn a_proposal_prefers_an_exact_markdown_occurrence() {
        let doc = Document::parse(
            "Primero la *campana* sonó. Después la campana sonó y todo cambió.".to_owned(),
        );
        let prose = CommentProse::new(&doc);
        let quote = "la campana sonó";
        let start = "Primero la campana sonó. Después ".len();
        assert_eq!(
            prose.proposal_range(quote),
            Some(start..start + quote.len())
        );
    }

    #[test]
    fn markdown_and_rendered_quotes_share_the_editors_range() {
        let doc = Document::parse("La **campana** sonó. Después, *silencio*.".to_owned());
        let prose = CommentProse::new(&doc);
        let plain = "La campana sonó";
        for quote in [plain, "La **campana** sonó"] {
            let range = prose.proposal_range(quote);
            assert_eq!(range, Some(0..plain.len()));
            assert_eq!(
                range
                    .and_then(|range| prose.quote(range))
                    .map(|anchor| anchor.quote),
                Some(plain.to_owned()),
            );
        }
        assert_eq!(
            prose.proposal_range("*silencio*"),
            prose.proposal_range("silencio")
        );
    }

    #[test]
    fn resolves_the_context_and_refuses_a_surviving_repeat_with_different_context() {
        let text = "La primera adelantó un pie.\n\nAl cerrar la puerta adelantó un pie.";
        let doc = Document::parse(text.to_owned());
        let prose = CommentProse::new(&doc);
        let start = text.find("adelantó").unwrap_or_default();
        let anchor = prose.quote(start..start + "adelantó".len());
        assert_eq!(
            anchor.as_ref().and_then(|quote| prose.resolve(quote)),
            Some(start..start + "adelantó".len())
        );
        let changed = Document::parse("Al cerrar la puerta adelantó un pie.".to_owned());
        assert_eq!(
            anchor
                .as_ref()
                .and_then(|quote| CommentProse::new(&changed).resolve(quote)),
            None
        );
    }

    /// Whether the words found by what was kept around them are the ones at `at`.
    fn recut(source: &str, prefix: &str, suffix: &str, at: usize) -> bool {
        let doc = Document::parse(source.to_owned());
        let anchor = Quote {
            quote: "Nora".to_owned(),
            prefix: prefix.to_owned(),
            suffix: suffix.to_owned(),
        };
        CommentProse::new(&doc).resolve_recut(&anchor) == Some(at..at + 4)
    }

    #[test]
    fn a_text_cut_otherwise_is_read_without_its_white_space() {
        assert!(recut("Iris.\n\nNora calla.", "Iris.\n   ", "\n\ncalla.", 7));
    }

    #[test]
    fn a_text_cut_otherwise_is_read_without_the_gaps_of_its_fixed_blocks() {
        assert!(recut(
            "Iris.\n\n***\n\nNora calla.",
            "Iris.\n\n",
            " calla.",
            10
        ));
    }

    #[test]
    fn a_text_cut_otherwise_is_read_without_the_backslashes_of_saved_markdown() {
        assert!(recut("Iris.\n\nNora calla.", "Iris\\.\\\n", " calla\\.", 7));
    }

    #[test]
    fn a_text_cut_otherwise_needs_both_sides_to_agree_in_one_place_only() {
        let twice = "Iris. Nora calla.\n\nIris. Nora calla.";
        assert!(!recut(twice, "Iris. ", " calla.", 6));
        assert!(!recut("Iris. Nora calla.", "Theo. ", " calla.", 6));
        assert!(!recut("Iris. Nora calla.", "Iris. ", " baja.", 6));
    }

    #[test]
    fn a_range_counted_over_another_cut_is_not_carried_when_it_ends_inside_a_letter() {
        let source = "- Escena del faro.\n\n  - Nora no sabe nada.\n\nLena cruza la plaza una vez m\u{e1}s y mira el reloj.\n";
        let doc = Document::parse(source.to_owned());
        assert_eq!(CommentProse::new(&doc).from_legacy(26..33), None);
    }

    #[test]
    fn a_range_of_another_cut_is_not_taken_where_the_same_letters_stand_between_others() {
        let doc = Document::parse("Marta mira el reloj.".to_owned());
        let prose = CommentProse::new(&doc);
        let anchor = Quote {
            quote: "el".to_owned(),
            prefix: "Marta mira ".to_owned(),
            suffix: " reloj.".to_owned(),
        };
        assert!(prose.stands_at(&(11..13), &anchor));
        assert!(!prose.stands_at(&(15..17), &anchor));
    }

    #[test]
    fn a_paragraph_that_lost_its_indentation_is_not_taken_for_another_that_keeps_it() {
        let source = "- Escena del faro.\n\n  Pendiente.\n\n  - Falta la luz.\n\n- Escena del muelle.\n\n  Pendiente.\n";
        let doc = Document::parse(source.to_owned());
        let anchor = Quote {
            quote: "  Pendiente.".to_owned(),
            prefix: "\n\n".to_owned(),
            suffix: "\n\n".to_owned(),
        };
        assert_eq!(CommentProse::new(&doc).resolve_recut(&anchor), None);
    }

    #[test]
    fn deleting_a_paragraph_keeps_the_fixed_block_and_all_surrounding_bytes() {
        let source = "Al norte.\r\n\r\n—Me quedo.\r\n\r\n* * *\r\n\r\nAl sur.";
        let doc = Document::parse(source.to_owned());
        let prose = CommentProse::new(&doc);
        let at = prose.range(&[CommentSpan {
            block_id: "b1".to_owned(),
            start: 0,
            end: 10,
        }]);
        let next = at.and_then(|range| prose.splice(range, ""));
        assert_eq!(
            next.as_ref().map(Document::source),
            Some("Al norte.\r\n\r\n\r\n\r\n* * *\r\n\r\nAl sur.")
        );
        assert_eq!(
            next.as_ref()
                .and_then(|doc| doc.blocks().get(1))
                .map(|block| block.id.as_str()),
            Some("b2")
        );
    }

    #[test]
    fn deleting_the_first_repeat_keeps_the_surviving_paragraph_id() {
        let doc = Document::parse("eco eco".to_owned());
        let next = CommentProse::new(&doc).splice(0..4, "");
        assert_eq!(next.as_ref().map(Document::source), Some("eco"));
        assert_eq!(
            next.as_ref()
                .and_then(|doc| doc.blocks().first())
                .map(|block| &block.id),
            doc.blocks().first().map(|block| &block.id)
        );
    }

    #[test]
    fn stored_context_can_include_the_raw_bytes_before_the_first_paragraph() {
        let source = "---\r\ntype: Branch\r\n---\r\n\r\n**Sí.**\r\n";
        let doc = Document::parse(source.to_owned());
        let prose = CommentProse::new(&doc);
        let anchor = Quote {
            quote: "Sí.".to_owned(),
            prefix: "\r\n**".to_owned(),
            suffix: "**\r\n".to_owned(),
        };
        assert_eq!(prose.resolve(&anchor), Some(0..4));
    }

    #[test]
    fn splices_the_marked_text_without_touching_emphasis_or_line_endings() {
        let source = "\u{feff}---\r\ntype: Branch\r\n---\r\n\r\n🪶 **canción** en la\r\nmesa.";
        let doc = Document::parse(source.to_owned());
        let prose = CommentProse::new(&doc);
        let span = CommentSpan {
            block_id: "b0".to_owned(),
            start: 3,
            end: 10,
        };
        let next = prose
            .range(&[span])
            .and_then(|range| prose.splice(range, "voz"));
        assert_eq!(
            next.map(|doc| doc.source().to_owned()),
            Some(source.replace("canción", "voz"))
        );
    }
}
