//! Text anchors use the prose the editor shows. Source offsets come from the same
//! character map the Markdown editor uses, so applying a proposal can splice one range.

use std::ops::Range;

use crate::document::{Block, BlockKind, Document};
use crate::inline::escaped;
use crate::offsets::{byte_at_utf16, utf16_len};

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
}

/// The editable prose of a branch, with paragraph breaks between its blocks.
pub struct CommentProse<'a> {
    document: &'a Document,
    text: String,
    paragraphs: Vec<Paragraph<'a>>,
}

impl<'a> CommentProse<'a> {
    /// Projects the branch as shown in the editor. A barrier stands for each fixed block.
    #[must_use]
    pub fn new(document: &'a Document) -> Self {
        let mut text = String::new();
        let mut paragraphs = Vec::new();
        for (index, block) in document.blocks().iter().enumerate() {
            if index > 0 {
                text.push_str("\n\n");
            }
            if block.kind != BlockKind::Paragraph {
                text.push('\0');
                continue;
            }
            let start = text.len();
            text.extend(document.plain_map_of(block).into_iter().map(|(ch, _)| ch));
            paragraphs.push(Paragraph {
                block,
                range: start..text.len(),
            });
        }
        Self {
            document,
            text,
            paragraphs,
        }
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
        let width = anchor.quote.chars().next()?.len_utf8();
        let mut cursor = 0;
        let mut found = None;
        while let Some(at) = self.text[cursor..].find(&anchor.quote) {
            let start = cursor + at;
            let range = start..start + anchor.quote.len();
            cursor = start + width;
            if self.passage(range.clone()).as_ref() == Some(anchor) {
                if found.is_some() {
                    return None;
                }
                found = Some(range);
            }
        }
        found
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
            })
    }

    fn project_range(&self, source: Range<usize>) -> Option<Range<usize>> {
        let start = self.project_edge(source.start, false)?;
        let end = self.project_edge(source.end, true)?;
        (start < end && !self.text[start..end].contains('\0')).then_some(start..end)
    }

    fn project_edge(&self, offset: usize, end: bool) -> Option<usize> {
        let at = offset.checked_sub(usize::from(end))?;
        let paragraph = self.paragraphs.iter().find(|paragraph| {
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
            .paragraphs
            .iter()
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
