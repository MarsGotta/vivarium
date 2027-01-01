//! Verse: a single line break inside a paragraph is a line of the poem. Opening a poem and saving it
//! with no edit leaves every byte as it was, one edited line changes only that line, and a line the
//! author adds is written as a single newline, never as two spaces or a backslash. When
//! `VIVARIUM_VERSE_DIR` names a folder of real poems, every `.md` file under it is held to the same.

use std::fs;
use std::path::{Path, PathBuf};

use vivarium_core::{
    BlockKind, Document, Edit, EditError, RichNode, RichText, Run, SlipKind, check,
};

/// Invented poems in the shapes poems are written in: two spaces at the end of each line, bare
/// newlines, indented lines, a line that is a single word and an em dash that opens a line.
const POEMS: &[&str] = &[
    "# La orilla\n\nEl agua vuelve  \nsin pedir permiso  \na la arena.\n\nOtra estrofa,  \ncon su eco.\n",
    "---\ntype: Branch\nx-vivarium-level: poema\n---\n\nUna lámpara\nen la ventana\n    y nadie\n        que la apague\n\nSola.\n",
    "Silencio\n\n—dijo la marea—\nvolveré\n\n  No\n",
    "Primera línea\r\nsegunda línea\r\n   tercera, con sangría\r\n\r\nEstrofa dos\r\n",
    "Sin salto final\ny sin más",
    "Un verso con *énfasis*  \ny otro con **fuerza**,  \nuno con \\* barra.\n",
];

fn poem(source: &str) -> Document {
    Document::parse_as(source.to_owned(), true)
}

fn unchanged(doc: &Document) -> Vec<Edit> {
    doc.blocks()
        .iter()
        .map(|block| doc.unchanged_edit(block))
        .collect()
}

fn paragraph_text(doc: &Document, at: usize) -> String {
    doc.runs_of(&doc.blocks()[at])
        .iter()
        .map(|run| run.text.as_str())
        .collect()
}

fn with_text(doc: &Document, at: usize, text: &str) -> Vec<Edit> {
    let mut edits = unchanged(doc);
    edits[at] = Edit::Paragraph {
        id: doc.blocks()[at].id.clone(),
        runs: vec![Run::plain(text)],
    };
    edits
}

/// The file after the edits, or what stopped them from being written, so an assertion shows which.
fn composed(doc: &Document, edits: &[Edit]) -> String {
    doc.compose(edits).map_or_else(
        |error| format!("the edit could not be written: {error:?}"),
        |next| next.source().to_owned(),
    )
}

#[test]
fn a_poem_opened_and_saved_with_no_edit_keeps_every_byte() {
    for source in POEMS {
        let doc = poem(source);
        assert_eq!(composed(&doc, &unchanged(&doc)), *source, "{source:?}");
    }
}

#[test]
fn every_line_break_of_a_stanza_shows_as_a_newline_and_the_indentation_stays() {
    let doc = poem(POEMS[1]);
    assert_eq!(doc.blocks().len(), 2);
    assert_eq!(
        paragraph_text(&doc, 0),
        "Una lámpara\nen la ventana\n    y nadie\n        que la apague"
    );
    assert_eq!(paragraph_text(&doc, 1), "Sola.");
}

#[test]
fn two_spaces_at_the_end_of_a_line_are_the_break_and_show_nothing() {
    let doc = poem(POEMS[0]);
    assert!(
        doc.blocks()
            .iter()
            .all(|block| block.kind != BlockKind::Fixed { rule: false })
    );
    assert_eq!(
        paragraph_text(&doc, 1),
        "El agua vuelve\nsin pedir permiso\na la arena."
    );
}

#[test]
fn a_line_of_a_single_word_and_a_first_line_indented_past_four_stay_paragraphs() {
    let doc = poem("      Eco\n\nNo\n");
    assert_eq!(doc.blocks().len(), 2);
    assert!(
        doc.blocks()
            .iter()
            .all(|block| block.kind == BlockKind::Paragraph)
    );
    assert_eq!(paragraph_text(&doc, 0), "      Eco");
    assert_eq!(paragraph_text(&doc, 1), "No");
}

#[test]
fn one_edited_line_changes_only_that_line() {
    let doc = poem(POEMS[0]);
    let edited = "El agua vuelve\nsin pedir perdón\na la arena.";
    let source = composed(&doc, &with_text(&doc, 1, edited));
    assert_eq!(
        source,
        POEMS[0].replace("sin pedir permiso  ", "sin pedir perdón  "),
        "the other lines keep their two spaces"
    );
}

#[test]
fn an_edit_in_an_indented_line_keeps_the_indentation_of_the_rest() {
    let doc = poem(POEMS[1]);
    let text = paragraph_text(&doc, 0).replace("y nadie", "y nada");
    assert_eq!(
        composed(&doc, &with_text(&doc, 0, &text)),
        POEMS[1].replace("y nadie", "y nada")
    );
}

#[test]
fn a_line_the_author_adds_is_written_as_a_single_newline() {
    let doc = poem(POEMS[0]);
    let text = format!("{}\nuna línea más", paragraph_text(&doc, 1));
    let source = composed(&doc, &with_text(&doc, 1, &text));
    assert_eq!(
        source,
        POEMS[0].replace("a la arena.\n", "a la arena.\nuna línea más\n")
    );
    assert!(!source.contains("más  \n") && !source.contains("más\\"));
}

#[test]
fn a_new_line_ends_as_the_others_of_its_file() {
    let doc = poem("Uno  \r\ndos\r\n");
    let source = composed(&doc, &with_text(&doc, 0, "Uno\ndos\n===\ntres"));
    assert_eq!(source, "Uno  \r\ndos\r\n\\===\r\ntres\r\n");
    let mut edits = unchanged(&doc);
    edits.push(Edit::Paragraph {
        id: "nuevo".to_owned(),
        runs: vec![Run::plain("Tres\n===\n\ncuatro\ncinco")],
    });
    assert_eq!(
        composed(&doc, &edits),
        "Uno  \r\ndos\r\n\r\nTres\r\n\\===\r\n\r\ncuatro\r\ncinco\r\n"
    );
}

#[test]
fn a_line_that_is_only_about_to_be_written_is_left_out_of_the_file() {
    let doc = poem(POEMS[0]);
    let text = format!("{}\n", paragraph_text(&doc, 1));
    assert_eq!(composed(&doc, &with_text(&doc, 1, &text)), POEMS[0]);
    let indented = format!("{}\n    ", paragraph_text(&doc, 1));
    assert_eq!(composed(&doc, &with_text(&doc, 1, &indented)), POEMS[0]);
}

#[test]
fn a_space_left_at_the_end_of_a_line_does_not_stop_the_save() {
    let doc = poem("Uno\n  dos\n");
    for (typed, written) in [
        ("El agua vuelve \nsin pedir ", "El agua vuelve\nsin pedir"),
        ("Uno \n  dos \t", "Uno\n  dos"),
    ] {
        let edits = with_text(&doc, 0, typed);
        let source = composed(&doc, &edits);
        assert_eq!(source, format!("{written}\n"));
        assert_eq!(composed(&poem(&source), &edits), source);
    }
}

#[test]
fn a_blank_line_in_the_text_is_written_as_the_stanza_break_it_is() -> Result<(), EditError> {
    let doc = poem("Uno\ndos\n");
    let next = doc.compose(&with_text(&doc, 0, "Uno\n\ndos"))?;
    assert_eq!(next.source(), "Uno\n\ndos\n");
    assert_eq!(next.blocks().len(), 2);
    let again = Document::parse_as(next.source().to_owned(), true);
    assert_eq!(paragraph_text(&again, 1), "dos");
    Ok(())
}

#[test]
fn a_line_that_holds_only_a_non_breaking_space_is_a_line_of_its_stanza() {
    let doc = poem("Uno\n\u{a0}\ndos\n");
    let source = composed(&doc, &with_text(&doc, 0, "Uno\n\u{a0}\ny dos"));
    assert_eq!(source, "Uno\n\u{a0}\ny dos\n");
}

#[test]
fn a_new_stanza_is_a_paragraph_after_the_last_one() {
    let doc = poem(POEMS[0]);
    let mut edits = unchanged(&doc);
    edits.push(Edit::Paragraph {
        id: "nuevo".to_owned(),
        runs: vec![Run::plain("Un verso\nlibre\n   y largo")],
    });
    assert_eq!(
        composed(&doc, &edits),
        format!("{}\nUn verso\nlibre\n   y largo\n", POEMS[0])
    );
}

#[test]
fn a_block_of_verse_put_in_a_poem_is_one_more_stanza_of_it() -> Result<(), EditError> {
    let doc = poem(POEMS[1]);
    let mut edits = unchanged(&doc);
    edits.push(Edit::Rich {
        id: "nuevo".to_owned(),
        node: RichNode::Verse(RichText::new(vec![Run::plain("Un verso\n  y otro\n\nNo")])),
    });
    let next = doc.compose(&edits)?;
    assert_eq!(
        next.source(),
        format!("{}\nUn verso\n  y otro\n\nNo\n", POEMS[1])
    );
    assert_eq!(next.compose(&edits)?.source(), next.source());
    Ok(())
}

#[test]
fn a_quote_of_verse_in_a_poem_is_a_quote() {
    let source = "Uno\n\n> El agua vuelve\\\n> sin pedir permiso\n\nDos\n";
    let doc = poem(source);
    assert_eq!(doc.blocks()[1].kind, BlockKind::Rich);
    assert_eq!(composed(&doc, &unchanged(&doc)), source);
}

#[test]
fn a_line_that_would_start_a_list_is_written_so_it_stays_a_line() {
    let doc = poem("Uno\ndos\n");
    let source = composed(&doc, &with_text(&doc, 0, "Uno\n- dos\n1. tres"));
    let again = Document::parse_as(source, true);
    assert_eq!(paragraph_text(&again, 0), "Uno\n- dos\n1. tres");
}

#[test]
fn a_line_that_would_draw_under_the_one_above_or_open_a_block_is_one_more_line() {
    for text in [
        "Uno\n===",
        "Uno\n---",
        "Uno\n| - |",
        "Uno\n          y dos",
        "          Uno\ny dos",
        "     - Uno\n     # dos",
    ] {
        let doc = poem("Antes.\n");
        let mut edits = unchanged(&doc);
        edits.push(Edit::Paragraph {
            id: "nuevo".to_owned(),
            runs: vec![Run::plain(text)],
        });
        let again = poem(&composed(&doc, &edits));
        assert_eq!(again.blocks().len(), 2, "{text:?}");
        assert_eq!(paragraph_text(&again, 1), text);
    }
}

#[test]
fn the_two_spaces_at_the_end_of_a_line_and_the_indentation_are_no_slip_for_the_norm() {
    for source in [POEMS[0], POEMS[1]] {
        let doc = poem(source);
        assert!(
            check(&doc).iter().all(|slip| slip.kind != SlipKind::Space),
            "{:?}",
            check(&doc)
        );
    }
}

#[test]
fn a_document_read_as_prose_is_read_as_before() {
    let doc = Document::parse(POEMS[0].to_owned());
    assert!(
        doc.blocks()
            .iter()
            .skip(1)
            .all(|block| block.kind == BlockKind::Fixed { rule: false })
    );
}

fn markdown_files(dir: &Path, out: &mut Vec<PathBuf>) {
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            markdown_files(&path, out);
        } else if path.extension().is_some_and(|ext| ext == "md") {
            out.push(path);
        }
    }
}

#[test]
fn real_poems_keep_their_bytes_and_one_edited_line_changes_one_line() {
    let Some(dir) = std::env::var_os("VIVARIUM_VERSE_DIR") else {
        return;
    };
    let mut files = Vec::new();
    markdown_files(Path::new(&dir), &mut files);
    assert!(!files.is_empty(), "no poems under VIVARIUM_VERSE_DIR");
    for path in files {
        let Ok(source) = fs::read_to_string(&path) else {
            continue;
        };
        let doc = poem(&source);
        assert_eq!(
            composed(&doc, &unchanged(&doc)),
            source,
            "{}",
            path.display()
        );
        let Some(at) = doc.blocks().iter().position(|block| {
            block.kind == BlockKind::Paragraph && doc.text_of(block).contains('\n')
        }) else {
            continue;
        };
        let text = paragraph_text(&doc, at);
        let first = text.lines().next().unwrap_or_default().to_owned();
        let edited = text.replacen(&first, &format!("{first} ·"), 1);
        let next = composed(&doc, &with_text(&doc, at, &edited));
        let changed: Vec<_> = source
            .lines()
            .zip(next.lines())
            .filter(|(a, b)| a != b)
            .collect();
        assert_eq!(changed.len(), 1, "{}: {changed:?}", path.display());
        assert_eq!(
            source.lines().count(),
            next.lines().count(),
            "{}",
            path.display()
        );
    }
}
