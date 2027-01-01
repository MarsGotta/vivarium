use crate::base::offsets::TextOffsets;
use crate::text::document::{Block, BlockKind, Document};
use crate::text::inline::Run;
use crate::text::inline::{Place, parse_runs_in};
use crate::text::inline_write::write_new_in;

/// Inserts draft paragraphs at a UTF-16 caret. Original source bytes are only displaced. In a poem each paragraph
/// of the draft is a stanza, whose lines stay lines.
#[must_use]
pub fn insert_draft(
    document: &Document,
    caret: Option<(&Block, u32)>,
    paragraphs: &[Vec<Run>],
) -> Option<Document> {
    let source = document.source();
    let lines = Lines {
        eol: document.eol(),
        verse: document.is_verse(),
    };
    let eol = lines.eol;
    let gap = format!("{eol}{eol}");
    let draft = draft_source(paragraphs, lines, &gap)?;
    let (at, added) = match caret {
        Some((block, units)) => in_block(document, block, units, &draft, lines)?,
        None => at_start(document, &draft, eol, &gap),
    };
    let (at, added) = match mark_waiting_at(document, at) {
        Some(above) => (above, format!("{draft}{gap}")),
        None => (at, added),
    };
    let mut next = source.to_owned();
    next.insert_str(at, &added);
    let next = document.reparse_splice(next, at..at, added.len());
    fixed(document).eq(fixed(&next)).then_some(next)
}

/// The blocks the draft must leave as they are. A mark line is not counted: a paragraph cut in two repeats its own.
fn fixed(document: &Document) -> impl Iterator<Item = &str> {
    document
        .blocks()
        .iter()
        .filter(|block| matches!(block.kind, BlockKind::Fixed { .. }))
        .filter(|block| document.mark_line(block).is_none())
        .map(|block| document.text_of(block))
}

/// Where the line of a mark starts, when `at` stands between it and the block it marks: a draft put there would
/// take the mark, so it goes above.
fn mark_waiting_at(document: &Document, at: usize) -> Option<usize> {
    document
        .marked()
        .map(|(block, line, _)| (document.start_of(line), document.start_of(block)))
        .find(|&(line, block)| line < at && at <= block)
        .map(|(line, _)| line)
}

/// How the file a draft goes into holds its lines.
#[derive(Clone, Copy)]
struct Lines {
    eol: &'static str,
    verse: bool,
}

impl Lines {
    fn place(self) -> Place {
        if self.verse {
            Place::Verse(self.eol)
        } else {
            Place::Paragraph
        }
    }
}

fn draft_source(paragraphs: &[Vec<Run>], lines: Lines, gap: &str) -> Option<String> {
    let written: Vec<String> = paragraphs
        .iter()
        .map(|runs| write_new_in(runs, lines.place()))
        .collect();
    let source = written.join(gap);
    let probe = Document::parse_as(source.clone(), lines.verse);
    if source.is_empty()
        || probe.blocks().len() != paragraphs.len()
        || !probe
            .blocks()
            .iter()
            .all(|block| block.kind == BlockKind::Paragraph)
    {
        return None;
    }
    Some(source)
}

fn at_start(document: &Document, draft: &str, eol: &str, gap: &str) -> (usize, String) {
    if let Some(first) = document.blocks().first() {
        return (document.start_of(first), format!("{draft}{gap}"));
    }
    let front = document.front();
    let prefix = if front.is_empty() {
        ""
    } else if front.ends_with('\n') {
        eol
    } else {
        gap
    };
    (document.body_start, format!("{prefix}{draft}"))
}

fn in_block(
    document: &Document,
    block: &Block,
    units: u32,
    draft: &str,
    lines: Lines,
) -> Option<(usize, String)> {
    let raw = document.text_of(block);
    let at = document.start_of(block);
    let gap = format!("{0}{0}", lines.eol);
    if units == 0 {
        return Some((at, format!("{draft}{gap}")));
    }
    // Only a paragraph is cut: next to any other block the draft goes after it.
    if block.kind != BlockKind::Paragraph {
        let gap = document.parting(raw, &gap, draft);
        return Some((at + raw.len(), format!("{gap}{draft}")));
    }
    let shown = document.runs_of(block);
    let plain = shown
        .iter()
        .map(|run| run.text.as_str())
        .collect::<String>();
    let byte = TextOffsets::new(&plain).byte_at(units as usize)?;
    if byte == plain.len() {
        return Some((at + raw.len(), format!("{gap}{draft}")));
    }
    // At the end of a line of a stanza it is cut after the break, so that what follows starts a line of its own.
    let ended = lines.verse && plain.get(byte..)?.starts_with('\n');
    let index = plain.get(..byte)?.chars().count() + usize::from(ended);
    cut_in_two(document, block, (&shown, index), draft, lines)
}

/// The paragraph cut in two before character `index` of what it shows, with the draft between the halves; nothing
/// when no place there leaves each half marked as it was.
fn cut_in_two(
    document: &Document,
    block: &Block,
    (shown, index): (&[Run], usize),
    draft: &str,
    lines: Lines,
) -> Option<(usize, String)> {
    let raw = document.text_of(block);
    let map = document.plain_map_of(block);
    let before = marked(shown);
    for edge in map.get(index - 1)?.1.end..=map.get(index)?.1.start {
        if let Some((close, open)) = seam(raw, edge, (&before, index), lines) {
            let above = gap_above(raw.get(..edge)?, close, lines);
            let below = lines.eol.repeat(2);
            let mark = document.mark_above(&block.id);
            let added = format!("{close}{above}{draft}{below}{mark}{open}");
            return Some((document.start_of(block) + edge, added));
        }
    }
    None
}

/// The blank line between the first half of a cut paragraph, `left`, and the draft. The break a line of a stanza
/// ends with is already one of its two.
fn gap_above(left: &str, close: &str, lines: Lines) -> String {
    let broken = lines.verse && close.is_empty() && left.ends_with('\n');
    lines.eol.repeat(if broken { 1 } else { 2 })
}

fn marked(runs: &[Run]) -> Vec<(char, bool, bool)> {
    runs.iter()
        .flat_map(|run| run.text.chars().map(|ch| (ch, run.bold, run.italic)))
        .collect()
}

fn seam(
    raw: &str,
    edge: usize,
    (wanted, index): (&[(char, bool, bool)], usize),
    lines: Lines,
) -> Option<(&'static str, &'static str)> {
    let shown = |source: String| marked(&parse_runs_in(&source, lines.place()));
    let left = raw.get(..edge)?;
    let right = raw.get(edge..)?;
    let (before, after) = wanted.split_at(index);
    let delimiters = [
        "", "*", "**", "***", "_", "__", "___", "*__", "__*", "_**", "**_",
    ];
    let close = delimiters
        .into_iter()
        .find(|close| shown(format!("{left}{close}")) == before)?;
    let open = delimiters
        .into_iter()
        .find(|open| shown(format!("{open}{right}")) == after)?;
    Some((close, open))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn prose() -> Vec<Vec<Run>> {
        vec![vec![Run::plain("Ada cierra la puerta.")]]
    }

    #[test]
    fn splits_at_a_utf16_cursor_and_preserves_surrounding_source() {
        let source = "\u{feff}---\r\ntype: Branch\r\n---\r\n\r\nNo. **Mar🌿sal**.\r\n\r\n* * *\r\n\r\n_Al sur._";
        let document = Document::parse(source.to_owned());
        let next = insert_draft(
            &document,
            document.blocks().first().map(|block| (block, 9)),
            &prose(),
        );
        let added = "**\r\n\r\nAda cierra la puerta.\r\n\r\n**";
        assert_eq!(
            next.as_ref().map(Document::source),
            Some(source.replace("🌿sal", &format!("🌿{added}sal")).as_str())
        );
    }

    /// The source after `draft` is put into the poem `source` at the UTF-16 offset `units` of its first stanza.
    fn put_in_a_poem(source: &str, units: u32, draft: &str) -> Option<String> {
        let document = Document::parse_as(source.to_owned(), true);
        let caret = document.blocks().first().map(|block| (block, units));
        let stanza = vec![vec![Run::plain(draft)]];
        insert_draft(&document, caret, &stanza).map(|next| next.source().to_owned())
    }

    #[test]
    fn a_stanza_keeps_its_lines_when_it_goes_into_a_poem() {
        let draft = "La marea sube\n  y el faro calla.";
        assert_eq!(
            put_in_a_poem("Nora.\n", 5, draft).as_deref(),
            Some("Nora.\n\nLa marea sube\n  y el faro calla.\n")
        );
        assert_eq!(
            put_in_a_poem("Nora.\r\n", 0, draft).as_deref(),
            Some("La marea sube\r\n  y el faro calla.\r\n\r\nNora.\r\n")
        );
    }

    #[test]
    fn a_stanza_is_parted_where_the_cursor_is_with_no_blank_line_too_many() {
        let poem = "Nora mira\nel mar.\n";
        let parted = Some("Nora mira\n\nTheo.\n\nel mar.\n");
        // At the end of the first line, and at the start of the second.
        assert_eq!(put_in_a_poem(poem, 9, "Theo.").as_deref(), parted);
        assert_eq!(put_in_a_poem(poem, 10, "Theo.").as_deref(), parted);
        assert_eq!(
            put_in_a_poem(poem, 4, "Theo.").as_deref(),
            Some("Nora\n\nTheo.\n\n mira\nel mar.\n")
        );
    }

    #[test]
    fn a_marked_stanza_parted_keeps_its_mark_on_both_halves() {
        let poem = format!("{ONLY_ME}\nNora mira\nel mar.\n");
        let document = Document::parse_as(poem, true);
        let stanza = document.blocks().get(1);
        for units in [9, 10] {
            let next = insert_draft(&document, stanza.map(|block| (block, units)), &prose());
            let expected =
                format!("{ONLY_ME}\nNora mira\n\nAda cierra la puerta.\n\n{ONLY_ME}\nel mar.\n");
            assert_eq!(next.as_ref().map(Document::source), Some(expected.as_str()));
            assert_eq!(
                next.as_ref().map(marked_texts),
                Some(vec!["Nora mira", "el mar."])
            );
        }
    }

    #[test]
    fn inserting_before_a_paragraph_keeps_its_editor_identity() {
        let document = Document::parse("Original.".to_owned());
        let next = insert_draft(
            &document,
            document.blocks().first().map(|block| (block, 0)),
            &prose(),
        );
        let ids = next.as_ref().map(|doc| {
            doc.blocks()
                .iter()
                .map(|block| block.id.as_str())
                .collect::<Vec<_>>()
        });
        assert_eq!(ids, Some(vec!["splice-0", "b0"]));
    }

    const ONLY_ME: &str = "<!-- vivarium: only-me -->";

    fn drafted_at(source: &str, block: usize, units: u32) -> Option<Document> {
        let document = Document::parse(source.to_owned());
        let caret = document.blocks().get(block).map(|block| (block, units));
        insert_draft(&document, caret, &prose())
    }

    fn marked_texts(document: &Document) -> Vec<&str> {
        let marks = document.block_marks();
        let blocks = document.blocks().iter();
        blocks
            .filter(|block| marks.contains_key(block.id.as_str()))
            .map(|block| document.text_of(block))
            .collect()
    }

    #[test]
    fn a_draft_before_a_marked_block_goes_above_its_mark() {
        for marked in ["Nora guarda la llave.", "- Nora\n- Iris", "***"] {
            let source = format!("Antes.\n\n{ONLY_ME}\n{marked}\n");
            let next = drafted_at(&source, 2, 0);
            let expected = format!("Antes.\n\nAda cierra la puerta.\n\n{ONLY_ME}\n{marked}\n");
            assert_eq!(next.as_ref().map(Document::source), Some(expected.as_str()));
            assert_eq!(next.as_ref().map(marked_texts), Some(vec![marked]));
        }
    }

    #[test]
    fn a_draft_after_the_marker_of_a_scene_stays_above_the_mark_that_waits_there() {
        let source = format!("{ONLY_ME}\n***\n<!-- scene: abc123 -->\n\nNora.\n");
        let next = drafted_at(&source, 1, 1);
        assert_eq!(next.as_ref().map(marked_texts), Some(vec!["Nora."]));
    }

    #[test]
    fn a_draft_inside_a_marked_paragraph_leaves_both_halves_marked() {
        let source = format!("{ONLY_ME}\r\nNora guarda la llave.\r\n");
        let next = drafted_at(&source, 1, 11);
        let expected = format!(
            "{ONLY_ME}\r\nNora guarda\r\n\r\nAda cierra la puerta.\r\n\r\n{ONLY_ME}\r\n la llave.\r\n"
        );
        assert_eq!(next.as_ref().map(Document::source), Some(expected.as_str()));
        let halves = vec!["Nora guarda", " la llave."];
        assert_eq!(next.as_ref().map(marked_texts), Some(halves));
    }

    #[test]
    fn a_draft_after_code_the_file_leaves_open_is_no_code() {
        let document = Document::parse("```\nuna\n".to_owned());
        let caret = document.blocks().first().map(|block| (block, 3));
        let next = insert_draft(&document, caret, &prose());
        let expected = "```\nuna\n```\n\nAda cierra la puerta.\n";
        assert_eq!(next.as_ref().map(Document::source), Some(expected));
    }

    #[test]
    fn an_empty_branch_retains_the_original_front_matter_and_trailing_bytes() {
        let source = "---\r\ntype: Branch\r\nother: 'unknown'\r\n---\r\n\r\n";
        let document = Document::parse(source.to_owned());
        let next = insert_draft(&document, None, &prose());
        let expected =
            "---\r\ntype: Branch\r\nother: 'unknown'\r\n---\r\n\r\nAda cierra la puerta.\r\n";
        assert_eq!(next.as_ref().map(Document::source), Some(expected));
    }
}
