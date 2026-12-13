use crate::{
    Block, BlockKind, Document, Run, TextOffsets,
    inline::{parse_runs, write_new},
};

/// Inserts draft paragraphs at a UTF-16 caret. Original source bytes are only displaced.
#[must_use]
pub fn insert_draft(
    document: &Document,
    caret: Option<(&Block, u32)>,
    paragraphs: &[Vec<Run>],
) -> Option<Document> {
    let source = document.source();
    let eol = if source
        .split_once('\n')
        .is_some_and(|(line, _)| line.ends_with('\r'))
    {
        "\r\n"
    } else {
        "\n"
    };
    let gap = format!("{eol}{eol}");
    let draft = draft_source(paragraphs, &gap)?;
    let (at, added) = match caret {
        Some((block, units)) => in_block(document, block, units, &draft, &gap)?,
        None => at_start(document, &draft, eol, &gap),
    };
    let mut next = source.to_owned();
    next.insert_str(at, &added);
    let next = document.reparse_splice(next, at..at, added.len());
    fixed(document).eq(fixed(&next)).then_some(next)
}

fn fixed(document: &Document) -> impl Iterator<Item = &str> {
    document
        .blocks()
        .iter()
        .filter(|block| matches!(block.kind, BlockKind::Fixed { .. }))
        .map(|block| document.text_of(block))
}

fn draft_source(paragraphs: &[Vec<Run>], gap: &str) -> Option<String> {
    let source = paragraphs
        .iter()
        .map(|runs| write_new(runs))
        .collect::<Result<Vec<_>, _>>()
        .ok()?
        .join(gap);
    let probe = Document::parse(source.clone());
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

/// Where a draft goes next to a block that is not a paragraph, which is never cut: before it or after it.
fn beside(at: usize, len: usize, units: u32, draft: &str, gap: &str) -> (usize, String) {
    if units == 0 {
        (at, format!("{draft}{gap}"))
    } else {
        (at + len, format!("{gap}{draft}"))
    }
}

fn in_block(
    document: &Document,
    block: &Block,
    units: u32,
    draft: &str,
    gap: &str,
) -> Option<(usize, String)> {
    let raw = document.text_of(block);
    let at = document.start_of(block);
    if block.kind != BlockKind::Paragraph {
        return Some(beside(at, raw.len(), units, draft, gap));
    }
    if units == 0 {
        return Some((at, format!("{draft}{gap}")));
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
    let index = plain.get(..byte)?.chars().count();
    let map = document.plain_map_of(block);
    let before = marked(&shown);
    for edge in map.get(index - 1)?.1.end..=map.get(index)?.1.start {
        if let Some((close, open)) = seam(raw, edge, &before, index) {
            return Some((at + edge, format!("{close}{gap}{draft}{gap}{open}")));
        }
    }
    None
}

fn marked(runs: &[Run]) -> Vec<(char, bool, bool)> {
    runs.iter()
        .flat_map(|run| run.text.chars().map(|ch| (ch, run.bold, run.italic)))
        .collect()
}

fn seam(
    raw: &str,
    edge: usize,
    wanted: &[(char, bool, bool)],
    index: usize,
) -> Option<(&'static str, &'static str)> {
    let left = raw.get(..edge)?;
    let right = raw.get(edge..)?;
    let (before, after) = wanted.split_at(index);
    let delimiters = [
        "", "*", "**", "***", "_", "__", "___", "*__", "__*", "_**", "**_",
    ];
    let close = delimiters
        .into_iter()
        .find(|close| marked(&parse_runs(&format!("{left}{close}"))) == before)?;
    let open = delimiters
        .into_iter()
        .find(|open| marked(&parse_runs(&format!("{open}{right}"))) == after)?;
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
