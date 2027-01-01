//! E158 · a stanza of verse: a paragraph whose lines end in a hard break, kept byte for byte.

use vivarium_core::{
    Document, Edit, OutputBlock, Quiet, RichNode, RichText, Run, html_output, pdf_output,
};

const SOURCE: &str = "---\ntype: Branch\n---\n\nNora cerró la lonja\\\ny guardó las *llaves*\\\nen el bolsillo de Iris.\n\n  Nadie dijo nada,\\\n  ni siquiera Theo.\n\nUn párrafo.\n";

fn edits(document: &Document) -> Vec<Edit> {
    document
        .blocks()
        .iter()
        .map(|block| document.unchanged_edit(block))
        .collect()
}

fn verse(text: &str) -> RichNode {
    RichNode::Verse(RichText::new(vec![Run::plain(text)]))
}

fn first_as(document: &Document, node: RichNode) -> Vec<Edit> {
    let mut edits = edits(document);
    let id = document.blocks()[0].id.clone();
    edits[0] = Edit::Rich { id, node };
    edits
}

fn composed(source: &str, node: RichNode) -> Option<String> {
    let document = Document::parse(source.to_owned());
    let edits = first_as(&document, node);
    document
        .compose(&edits)
        .ok()
        .map(|next| next.source().to_owned())
}

#[test]
fn e158_saving_a_poem_nobody_touched_keeps_every_byte() {
    for source in [SOURCE.to_owned(), SOURCE.replace('\n', "\r\n")] {
        let document = Document::parse(source.clone());
        let next = document.compose(&edits(&document));
        assert_eq!(next.map(|next| next.source().to_owned()), Ok(source));
    }
}

#[test]
fn e158_each_line_is_a_verse_and_a_blank_line_parts_the_stanzas() {
    let document = Document::parse(SOURCE.to_owned());
    let lines: Vec<Option<Vec<String>>> = document
        .blocks()
        .iter()
        .map(|block| document.rich_lines_of(block))
        .collect();
    assert_eq!(
        lines,
        [
            Some(vec![
                "Nora cerró la lonja\ny guardó las llaves\nen el bolsillo de Iris.".to_owned()
            ]),
            Some(vec!["  Nadie dijo nada,\n  ni siquiera Theo.".to_owned()]),
            None,
        ]
    );
}

#[test]
fn e158_a_changed_line_keeps_the_hard_breaks_and_the_marks_of_the_others() {
    let document = Document::parse(SOURCE.to_owned());
    let block = &document.blocks()[0];
    let next = match document.rich_of(block) {
        Some(RichNode::Verse(mut text)) => {
            text.runs[0].text = text.runs[0].text.replace("lonja", "puerta");
            composed(SOURCE, RichNode::Verse(RichText::new(text.runs)))
        }
        _ => None,
    };
    assert_eq!(next, Some(SOURCE.replace("lonja", "puerta")));
}

#[test]
fn e158_a_new_stanza_is_written_with_a_hard_break_after_every_line_but_the_last() {
    let source = "Antes.\n";
    let next = composed(source, verse("uno\ndos\n\ntres\ncuatro\n"));
    assert_eq!(next.as_deref(), Some("uno\\\ndos\n\ntres\\\ncuatro\n"));
}

#[test]
fn e158_a_stanza_of_one_line_stays_a_stanza_when_it_is_read_again() {
    let written = composed("Antes.\n", verse("uno\n"));
    assert_eq!(written.as_deref(), Some("uno\\\n"));
    let document = Document::parse(written.unwrap_or_default());
    assert!(matches!(
        document.rich_of(&document.blocks()[0]),
        Some(RichNode::Verse(_))
    ));
    let kept = document.compose(&edits(&document));
    assert_eq!(
        kept.map(|next| next.source().to_owned()),
        Ok("uno\\\n".to_owned())
    );
    assert!(!document.publishing_copy().plain.contains('\\'));
    assert!(!html_output(&document.output_blocks()).contains('\\'));
}

fn quote(content: &[RichNode]) -> RichNode {
    RichNode::Quote {
        notice: None,
        content: content.to_vec(),
        style: Quiet::default(),
    }
}

#[test]
fn e158_the_line_about_to_be_written_in_a_verse_inside_a_quote_waits_for_its_words() {
    let line = |text: &str| RichNode::Paragraph(RichText::new(vec![Run::plain(text)]));
    for (typed, kept, written) in [
        ("Uno\ndos\n", verse("Uno\ndos"), "> Uno\\\n> dos\n"),
        (
            "\nUno\n\ndos \n ",
            verse("Uno\n\ndos"),
            "> Uno\\\n> \\\n> dos\n",
        ),
        ("  Uno\n", line("Uno"), "> Uno\n"),
    ] {
        let source = composed("Nada.\n", quote(&[verse(typed)])).unwrap_or_default();
        assert_eq!(source, written);
        let again = Document::parse(source);
        assert_eq!(again.rich_of(&again.blocks()[0]), Some(quote(&[kept])));
    }
}

#[test]
fn e158_an_indented_verse_under_a_list_inside_a_quote_is_not_one_more_block_of_the_list() {
    let list = Document::parse("- Nora\n- Iris\n".to_owned());
    let list = list.rich_of(&list.blocks()[0]).into_iter();
    let held: Vec<RichNode> = list.chain([verse(""), verse("  Uno\n  dos")]).collect();
    let source = composed("Nada.\n", quote(&held)).unwrap_or_default();
    assert_eq!(source, "> - Nora\n> - Iris\n>\n> Uno\\\n>   dos\n");
    let again = Document::parse(source);
    let kept = [held[0].clone(), verse("Uno\n  dos")];
    assert_eq!(again.rich_of(&again.blocks()[0]), Some(quote(&kept)));
}

#[test]
fn e158_a_verse_keeps_its_indentation_as_far_as_a_text_in_prose_can_hold_it() {
    for (typed, kept) in [
        ("Uno\n\tdos\n        tres", "Uno\n\tdos\n        tres"),
        // Four spaces before the first line would make code of it.
        ("      Uno\n      dos", "   Uno\n      dos"),
        ("\tUno\n\tdos", "Uno\n\tdos"),
    ] {
        let source = composed("Nada.\n", verse(typed)).unwrap_or_default();
        assert_eq!(source, format!("{}\n", kept.replace('\n', "\\\n")));
        let again = Document::parse(source);
        assert_eq!(again.rich_of(&again.blocks()[0]), Some(verse(kept)));
    }
}

#[test]
fn a_paragraph_broken_with_two_spaces_is_still_kept_as_it_was() {
    let document = Document::parse("uno  \ndos\n".to_owned());
    assert_eq!(document.rich_of(&document.blocks()[0]), None);
}

#[test]
fn e158_publishing_keeps_the_breaks_in_the_copy_the_html_and_the_pdf() {
    let document = Document::parse(SOURCE.to_owned());
    let copy = document.publishing_copy();
    assert!(
        copy.plain
            .contains("Nora cerró la lonja\ny guardó las llaves\nen el")
    );
    assert!(!copy.plain.contains('\\'));
    assert!(copy.html.contains("Nora cerró la lonja<br>y guardó las "));
    let blocks = document.output_blocks();
    assert!(matches!(blocks[0], OutputBlock::Verse(_)));
    let html = html_output(&blocks);
    assert_eq!(html.matches("text-indent:-2em").count(), 5, "{html}");
    assert!(html.contains(">  ni siquiera Theo.</div>"), "{html}");
    let pdf = String::from_utf8_lossy(&pdf_output(&blocks)).into_owned();
    assert!(!pdf.contains("\\\\) Tj"));
}

#[test]
fn a_verse_too_wide_for_the_page_folds_further_in() {
    let long = format!("{}\\\nfin\n", "marea ".repeat(30).trim_end());
    let pdf =
        String::from_utf8_lossy(&pdf_output(&Document::parse(long).output_blocks())).into_owned();
    assert!(pdf.contains(" 28.00 ") && pdf.contains(" 44.00 "), "{pdf}");
}
