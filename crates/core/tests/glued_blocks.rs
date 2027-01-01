//! Blocks no blank line separates are blocks of their own: each one is shown and edited as what it
//! is, and the file keeps every byte of the gap between them. Only what no editor block can hold
//! (an HTML comment, a definition) stays fixed. And a list is one block, however many blank lines its
//! items hold.

use vivarium_core::{BlockKind, Document, Edit, Run};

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
        "**Rehecho:** Edith ya no pide. [Escaleta](../biblia/03.md)\n- [ ] uno\n- [x] dos\n";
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
    assert_eq!(kinds("- 11 dic. Lo que mueve a Edith\n"), [BlockKind::Rich]);
    assert_eq!(kinds("- [ ] pendiente\n"), [BlockKind::Rich]);
    assert_eq!(kinds("- Hola, dijo ella.\n"), [FIXED]);
}

#[test]
fn a_list_whose_items_hold_several_blocks_is_one_list() {
    let (list, text) = (BlockKind::Rich, BlockKind::Paragraph);
    let cases: [(&str, &[BlockKind]); 11] = [
        ("1. uno\n\n   uno y medio\n", &[list]),
        ("- uno\n\n  uno y medio\n- dos\n\nOtro.\n", &[list, text]),
        ("- uno\n\n  > cita\n\n  más\n- dos\n", &[list]),
        ("- uno\n\n  ```\n  código\n\n  más\n  ```\n- dos\n", &[list]),
        ("Texto:\n- uno\n\n  uno y medio\n- dos\n", &[text, list]),
        // Between its items a blank line parts it.
        (
            "- uno\n\n  uno y medio\n\n- dos\n- tres\n",
            &[FIXED, text, list],
        ),
        // A line of dialogue is no list, whatever is under it.
        ("- Hola, dijo ella.\n\n  Sangría.\n", &[FIXED, text]),
        (
            "* * *\n\n  Sangría.\n",
            &[BlockKind::Fixed { rule: true }, text],
        ),
        // Nothing goes on under a marker alone on its line.
        ("- uno\n-\n\n  Sangría.\n", &[list, text]),
        ("- uno\n- dos\n\n<!-- -->\n\n  Sangría.\n", &[list, text]),
        ("- uno\n- dos\n\n  <div>tres</div>\n", &[list, FIXED]),
    ];
    for (source, expected) in cases {
        assert_eq!(kinds(source), expected, "{source:?}");
        assert_eq!(unchanged(&Document::parse(source.to_owned())), source);
    }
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
fn a_block_that_becomes_a_paragraph_is_set_apart_from_the_text_it_was_glued_to() {
    let cases = [
        (
            "# Título\nEl texto sigue.\n",
            0,
            "Título\n\nEl texto sigue.\n",
        ),
        (
            "Un texto.\r\n> una cita\r\n",
            1,
            "Un texto.\r\n\r\nTítulo\r\n",
        ),
    ];
    for (source, at, expected) in cases {
        let doc = Document::parse(source.to_owned());
        let mut edits: Vec<Edit> = doc.blocks().iter().map(|b| doc.unchanged_edit(b)).collect();
        edits[at] = Edit::Paragraph {
            id: doc.blocks()[at].id.clone(),
            runs: vec![Run::plain("Título")],
        };
        let next = doc.compose(&edits).map(|d| d.source().to_owned());
        assert_eq!(next.as_deref(), Ok(expected));
    }
}

#[test]
fn a_block_that_starts_like_a_text_is_told_from_one() {
    for source in [
        "Día | Hora\n--- | ---\nLunes | 9\n",
        "Uno\\\ndos\n",
        "Uno\\  \n",
        "<details>\n<summary>Más</summary>\n\nUno.\n\n</details>\n",
        "~~~\nuno\n~~~\n",
    ] {
        assert_eq!(kinds(source), [BlockKind::Rich], "{source:?}");
    }
    assert_eq!(kinds("Día | Hora\n"), [BlockKind::Paragraph]);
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
        "**Rehecho esa noche:** Edith ya no pide, según la [Escaleta](../b/e.md).\n- [ ] uno\n";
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
        "**Rehecho esa noche:** Edith ya no pide, según la [Escaleta](../b/e.md). Y más\n- [ ] uno\n"
    );
}

#[test]
fn a_paragraph_of_a_link_or_code_with_blank_words_is_not_taken_out() {
    for only in ["[ ](https://ejemplo.com)", "` `", "&#32;"] {
        let source = format!("Antes.\n\n{only}\n\nDespués.\n");
        for verse in [false, true] {
            let doc = Document::parse_as(source.clone(), verse);
            assert_eq!(unchanged(&doc), source, "verse {verse}");
            // A copy of it is written as it is.
            let mut edits: Vec<Edit> = doc.blocks().iter().map(|b| doc.unchanged_edit(b)).collect();
            if let Edit::Paragraph { runs, .. } = &edits[1] {
                let copy = Edit::Paragraph {
                    id: "copy".to_owned(),
                    runs: runs.clone(),
                };
                edits.push(copy);
                let saved = doc.compose(&edits).map(|d| d.source().to_owned());
                assert_eq!(saved, Ok(format!("{source}\n{only}\n")), "verse {verse}");
            }
        }
    }
}

#[test]
fn a_line_at_the_margin_under_a_quote_ends_an_item_of_several_blocks() {
    let cases: [(&str, bool, &[&str]); 5] = [
        (
            "- a\n\n  > c\n| d | e |\n|---|---|\n| f | g |\n",
            false,
            &["- a\n\n  > c", "| d | e |\n|---|---|\n| f | g |"],
        ),
        (
            "- g\n\n  > i\nj\n  k\nl\n",
            true,
            &["- g\n\n  > i", "j\n  k\nl"],
        ),
        (
            "- g\n\n  > i\nj\\\n  k\\\nl\n",
            true,
            &["- g\n\n  > i", "j\\\n  k\\\nl"],
        ),
        // With no blank line inside the item, and inside a quote, the line is still the item's.
        ("- a\n  > c\ndirecta\n", false, &["- a\n  > c\ndirecta"]),
        (
            "> - a\n>\n>   > c\n> directa\n",
            false,
            &["> - a\n>\n>   > c\n> directa"],
        ),
    ];
    for (source, verse, expected) in cases {
        let doc = Document::parse_as(source.to_owned(), verse);
        let read: Vec<&str> = doc.blocks().iter().map(|b| doc.text_of(b)).collect();
        assert_eq!(read, expected, "{source:?}");
        assert_eq!(unchanged(&doc), source);
    }
}
