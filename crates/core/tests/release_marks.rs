//! E115 and E155 · what goes out, by the species and by the mark of each block.

use vivarium_core::{
    BlockMark, Document, Edit, GoesOut, Item, List, ListKind, Quiet, RichNode, RichText, Run,
    html_output, pdf_output,
};

const SOURCE: &str = "---\ntype: Branch\n---\n\nAntes.\n\n| Día | Hora |\n| --- | --- |\n| Lunes | 11 |\n\n- [ ] Preguntar a Iris\n\n***\n\nDespués. <!-- un comentario -->\n";

fn sent(source: &str, release: GoesOut) -> (String, String, String) {
    let document = Document::parse(source.to_owned());
    let blocks = document.output_blocks_of(release);
    (
        document.publishing_copy_of(release).plain,
        html_output(&blocks),
        String::from_utf8_lossy(&pdf_output(&blocks)).into_owned(),
    )
}

#[test]
fn e115_the_scene_break_goes_out_and_the_task_list_and_the_comment_do_not() {
    let (plain, html, pdf) = sent(SOURCE, GoesOut::Text);
    assert!(plain.contains("***") && pdf.contains("(*   *   *) Tj"));
    // Three asterisks in the page too: the sites leave out a line (the author, 29 December 2026).
    assert!(html.contains(">***</p>") && !html.contains("<hr"), "{html}");
    for (name, out) in [("copy", &plain), ("html", &html), ("pdf", &pdf)] {
        assert!(
            !out.contains("Preguntar") && !out.contains("comentario"),
            "{name}: {out}"
        );
        assert!(
            !out.contains("Lunes"),
            "a work of text keeps the table: {name}"
        );
    }
}

#[test]
fn e155_a_work_that_sends_all_sends_the_table_and_keeps_the_task_list() {
    let (plain, html, _) = sent(SOURCE, GoesOut::All);
    assert!(plain.contains("Lunes\t11") && html.contains("<td>Lunes</td>"));
    assert!(!plain.contains("Preguntar") && !html.contains("Preguntar"));
}

#[test]
fn e155_only_me_keeps_a_block_and_goes_out_sends_that_one_and_no_other() {
    let kept = SOURCE.replace("| Día |", "<!-- vivarium: only-me -->\n| Día |");
    let (plain, html, pdf) = sent(&kept, GoesOut::All);
    assert!(!plain.contains("Lunes") && !html.contains("Lunes") && !pdf.contains("Lunes"));
    let two = format!("{SOURCE}\n| Mes |\n| --- |\n| Mayo |\n");
    let one = two.replace("| Día |", "<!-- vivarium: goes-out -->\n| Día |");
    let (plain, html, _) = sent(&one, GoesOut::Text);
    assert!(plain.contains("Lunes") && html.contains("<td>Lunes</td>"));
    assert!(!plain.contains("Mayo") && !html.contains("Mayo"));
}

#[test]
fn a_mark_is_a_block_of_its_own_and_speaks_of_the_next_whatever_it_is() {
    for block in [
        "Un párrafo.",
        "- [ ] Una tarea",
        "<details>\n<summary>Más</summary>\n\nDentro.\n\n</details>",
        "```\ncódigo\n```",
        "uno\\\ndos",
    ] {
        let source = format!("Antes.\n\n<!-- vivarium: only-me -->\n{block}\n");
        let document = Document::parse(source.clone());
        assert_eq!(document.blocks().len(), 3, "{block}");
        let marks = document.block_marks();
        assert_eq!(marks.values().next(), Some(&BlockMark::OnlyMe), "{block}");
        let edits: Vec<Edit> = document
            .blocks()
            .iter()
            .map(|block| document.unchanged_edit(block))
            .collect();
        let next = document
            .compose(&edits)
            .map(|next| next.source().to_owned());
        assert_eq!(next, Ok(source), "{block}");
    }
}

#[test]
fn a_new_mark_is_written_right_above_its_block() {
    let document = Document::parse("Antes.\n\nDespués.\n".to_owned());
    let mut edits: Vec<Edit> = document
        .blocks()
        .iter()
        .map(|block| document.unchanged_edit(block))
        .collect();
    edits.insert(
        1,
        Edit::NewFixed {
            id: "m1".to_owned(),
            text: "<!-- vivarium: only-me -->".to_owned(),
        },
    );
    let next = document
        .compose(&edits)
        .map(|next| next.source().to_owned());
    assert_eq!(
        next.as_deref(),
        Ok("Antes.\n\n<!-- vivarium: only-me -->\nDespués.\n")
    );
}

#[test]
fn e155_a_list_kept_for_the_author_stays_whole_when_the_file_is_opened_again() {
    let item = |lines: &[&str]| Item {
        checked: None,
        content: lines
            .iter()
            .map(|line| RichNode::Paragraph(RichText::new(vec![Run::plain(line)])))
            .collect(),
        style: Quiet::default(),
    };
    for items in [
        vec![item(&["Uno", "Lunes"])],
        vec![item(&["Uno", "Lunes"]), item(&["Dos"])],
        vec![item(&["Uno"]), item(&["Dos", "Lunes", "Lunes"])],
    ] {
        let document = Document::parse("Antes.\n\nDespués.\n".to_owned());
        let [first, last] = document.blocks() else {
            unreachable!("two paragraphs");
        };
        let saved = document.compose(&[
            document.unchanged_edit(first),
            Edit::NewFixed {
                id: "m".to_owned(),
                text: "<!-- vivarium: only-me -->".to_owned(),
            },
            Edit::Rich {
                id: "l".to_owned(),
                node: RichNode::List(List {
                    kind: ListKind::Bullet,
                    start: 1,
                    items,
                    style: Quiet::default(),
                }),
            },
            document.unchanged_edit(last),
        ]);
        let source = saved.map_or_else(|error| error.to_string(), |next| next.source().to_owned());
        let (plain, html, pdf) = sent(&source, GoesOut::All);
        for out in [plain, html, pdf] {
            assert!(
                !out.contains("Lunes") && out.contains("Despu"),
                "{source}\n{out}"
            );
        }
    }
}
