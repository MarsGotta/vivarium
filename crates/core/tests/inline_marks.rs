//! The marks a paragraph can show beyond bold and italic: strike-through, inline code and links, and
//! how an edit of such a paragraph is written back into its bytes.

use vivarium_core::{Document, Edit, Run, parse_runs};

fn run(text: &str) -> Run {
    Run::plain(text)
}

fn with(text: &str, change: impl Fn(&mut Run)) -> Run {
    let mut r = run(text);
    change(&mut r);
    r
}

fn written(source: &str, runs: Vec<Run>) -> Result<String, String> {
    let doc = Document::parse(source.to_owned());
    let id = doc
        .blocks()
        .first()
        .map(|b| b.id.clone())
        .unwrap_or_default();
    doc.compose(&[Edit::Paragraph { id, runs }])
        .map(|d| d.source().to_owned())
        .map_err(|e| e.to_string())
}

#[test]
fn strike_code_and_links_show_as_marks_and_hide_their_syntax() {
    let runs = parse_runs("a ~~b~~ `c` [d](https://e.f) **g**");
    let link = |r: &mut Run| r.link = Some("https://e.f".to_owned());
    assert_eq!(
        runs,
        vec![
            run("a "),
            with("b", |r| r.strike = true),
            run(" "),
            with("c", |r| r.code = true),
            run(" "),
            with("d", link),
            run(" "),
            with("g", |r| r.bold = true),
        ]
    );
}

#[test]
fn text_that_only_looks_like_a_mark_stays_text() {
    for source in [
        "a ~b~ c",
        "sin cierre `abc",
        "[nota] (aparte)",
        "![img](x.png)",
        "[a](b \"t\")",
    ] {
        let shown: String = parse_runs(source).iter().map(|r| r.text.as_str()).collect();
        assert_eq!(
            shown.replace('\\', ""),
            source.replace('\\', ""),
            "{source}"
        );
    }
}

#[test]
fn a_paragraph_with_marks_that_did_not_change_keeps_its_bytes() {
    let source = "Un ~~dos~~ `tres` [cuatro](https://a.b/c_d) y _cinco_.\n";
    let runs = parse_runs(source.trim_end());
    assert_eq!(written(source, runs), Ok(source.to_owned()));
}

#[test]
fn typing_inside_the_text_of_a_link_is_written_inside_it() {
    let source = "Ver [la guía](https://a.b) hoy.\n";
    let mut runs = parse_runs(source.trim_end());
    runs[1].text = "la guía nueva".to_owned();
    assert_eq!(
        written(source, runs),
        Ok("Ver [la guía nueva](https://a.b) hoy.\n".to_owned())
    );
}

#[test]
fn typing_inside_a_code_span_is_written_raw() {
    let source = "Usa `a_b` aquí.\n";
    let mut runs = parse_runs(source.trim_end());
    runs[1].text = "a_b*c".to_owned();
    assert_eq!(written(source, runs), Ok("Usa `a_b*c` aquí.\n".to_owned()));
}

#[test]
fn new_marks_are_written_where_they_stand_and_nothing_else_moves() {
    let source = "Uno _dos_ tres.\n";
    let runs = vec![
        run("Uno "),
        with("dos", |r| r.italic = true),
        run(" tres "),
        with("cuatro", |r| r.strike = true),
        run("."),
    ];
    assert_eq!(
        written(source, runs),
        Ok("Uno _dos_ tres ~~cuatro~~.\n".to_owned())
    );
}

#[test]
fn text_typed_like_a_mark_is_escaped_so_that_it_reads_back_as_typed() {
    let runs = vec![run("a ~~b~~ [c](d)")];
    let out = written("x\n", runs.clone());
    assert_eq!(out.map(|text| parse_runs(text.trim_end())), Ok(runs));
}
