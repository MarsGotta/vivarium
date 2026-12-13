//! Blocks no blank line separates are blocks of their own: each one is shown and edited as what it
//! is, and the file keeps every byte of the gap between them. Only what no editor block can hold
//! (an HTML comment, a definition) stays fixed.

use vivarium_core::{BlockKind, Document, Edit};

fn kinds(source: &str) -> Vec<BlockKind> {
    let doc = Document::parse(source.to_owned());
    doc.blocks().iter().map(|block| block.kind).collect()
}

fn unchanged(doc: &Document) -> String {
    let edits: Vec<Edit> = doc.blocks().iter().map(|b| doc.unchanged_edit(b)).collect();
    doc.compose(&edits)
        .map(|d| d.source().to_owned())
        .unwrap_or_default()
}

const FIXED: BlockKind = BlockKind::Fixed { rule: false };

#[test]
fn a_paragraph_straight_above_a_task_list_is_a_paragraph_and_a_list() {
    let source =
        "**Rehecho:** Elise ya no pide. [Escaleta](../biblia/03.md)\n- [ ] uno\n- [x] dos\n";
    assert_eq!(kinds(source), [BlockKind::Paragraph, BlockKind::Rich]);
    let doc = Document::parse(source.to_owned());
    assert_eq!(unchanged(&doc), source);
}

#[test]
fn every_class_of_glued_blocks_reads_as_what_it_is() {
    let cases: [(&str, Vec<BlockKind>); 9] = [
        (
            "# Título\nEl texto sigue.\n",
            vec![BlockKind::Rich, BlockKind::Paragraph],
        ),
        (
            "Un texto.\n## Título\n",
            vec![BlockKind::Paragraph, BlockKind::Rich],
        ),
        (
            "Un texto.\n> una cita\n",
            vec![BlockKind::Paragraph, BlockKind::Rich],
        ),
        (
            "Un texto.\n1. uno\n2. dos\n",
            vec![BlockKind::Paragraph, BlockKind::Rich],
        ),
        (
            "- uno\n- dos\n# Título\n",
            vec![BlockKind::Rich, BlockKind::Rich],
        ),
        (
            "## Título\n<!-- vivarium: nota -->\n",
            vec![BlockKind::Rich, FIXED],
        ),
        (
            "Un texto.\n<!-- nota -->\nOtro texto.\n",
            vec![BlockKind::Paragraph, FIXED, BlockKind::Paragraph],
        ),
        ("* uno\n- 2 dos\n", vec![BlockKind::Rich, BlockKind::Rich]),
        (
            "Un texto.\n* * *\nOtro.\n",
            vec![
                BlockKind::Paragraph,
                BlockKind::Fixed { rule: true },
                BlockKind::Paragraph,
            ],
        ),
    ];
    for (source, expected) in cases {
        assert_eq!(kinds(source), expected, "{source:?}");
        let doc = Document::parse(source.to_owned());
        assert_eq!(unchanged(&doc), source, "{source:?}");
    }
}

#[test]
fn a_scene_break_keeps_its_marker_when_text_is_glued_above_it() {
    let source = "Un texto.\n* * *\n<!-- vivarium: scene -->\nOtro.\n";
    let kinds = kinds(source);
    assert_eq!(kinds[0], BlockKind::Paragraph);
    assert_eq!(kinds[1], BlockKind::Fixed { rule: true });
}

#[test]
fn a_lone_link_item_is_a_list_and_a_lone_spoken_dash_stays_prose() {
    assert_eq!(kinds("- [Víspera 1](../v01.md)\n"), [BlockKind::Rich]);
    assert_eq!(kinds("- **Etiqueta.** Texto\n"), [BlockKind::Rich]);
    assert_eq!(kinds("- 11 dic. Lo que mueve a Elise\n"), [BlockKind::Rich]);
    assert_eq!(kinds("- [ ] pendiente\n"), [BlockKind::Rich]);
    assert_eq!(kinds("- Hola, dijo ella.\n"), [FIXED]);
}

#[test]
fn editing_the_paragraph_above_a_list_changes_only_that_paragraph() {
    let source = "Un texto.\n- uno\n- dos\n";
    let doc = Document::parse(source.to_owned());
    let mut edits: Vec<Edit> = doc.blocks().iter().map(|b| doc.unchanged_edit(b)).collect();
    if let Edit::Paragraph { runs, .. } = &mut edits[0] {
        runs[0].text.push_str(" más");
    }
    let next = doc
        .compose(&edits)
        .map(|d| d.source().to_owned())
        .unwrap_or_default();
    assert_eq!(next, "Un texto. más\n- uno\n- dos\n");
}

#[test]
fn rows_that_are_one_block_stay_one_block() {
    // A hard break keeps the paragraph whole, and so a setext heading.
    assert_eq!(kinds("Una línea  \notra línea\n- uno\n"), [FIXED]);
    assert_eq!(kinds("Título\n======\n"), [FIXED]);
}

#[test]
fn typing_after_a_link_at_the_end_of_a_paragraph_is_written_after_what_ends_it() {
    let source =
        "**Rehecho esa noche:** Elise ya no pide, según la [Escaleta](../b/e.md).\n- [ ] uno\n";
    let doc = Document::parse(source.to_owned());
    let mut edits: Vec<Edit> = doc.blocks().iter().map(|b| doc.unchanged_edit(b)).collect();
    if let Edit::Paragraph { runs, .. } = &mut edits[0]
        && let Some(run) = runs.last_mut()
    {
        run.text.push_str(" Y más");
    }
    let next = doc
        .compose(&edits)
        .map(|d| d.source().to_owned())
        .unwrap_or_default();
    assert_eq!(
        next,
        "**Rehecho esa noche:** Elise ya no pide, según la [Escaleta](../b/e.md). Y más\n- [ ] uno\n"
    );
}
