//! The mark of what a text says, kept in `publication.json` and compared with the text as it is now.

use vivarium_core::{OutputBlock, Run};

use crate::store;

/// The mark of the blocks a text goes out as. It is taken over them spelled out here, so that no change
/// of the core's types changes what a record already holds. The spelling is what the first versions
/// hashed: Rust's debug output of those types as they were then.
pub(crate) fn of(blocks: &[OutputBlock]) -> String {
    store::hash(said(blocks).as_bytes())
}

fn said(blocks: &[OutputBlock]) -> String {
    list(blocks.iter().map(block))
}

fn list(items: impl Iterator<Item = String>) -> String {
    format!("[{}]", items.collect::<Vec<_>>().join(", "))
}

fn runs(runs: &[Run]) -> String {
    list(runs.iter().map(run))
}

fn cells(row: &[Vec<Run>]) -> String {
    list(row.iter().map(|cell| runs(cell)))
}

fn block(block: &OutputBlock) -> String {
    match block {
        OutputBlock::Paragraph(text) => format!("Paragraph({})", runs(text)),
        OutputBlock::Stars | OutputBlock::Rule => bare(block).to_owned(),
        OutputBlock::Heading { level, runs: text } => {
            format!("Heading {{ level: {level}, runs: {} }}", runs(text))
        }
        OutputBlock::Quote(blocks) => format!("Quote({})", said(blocks)),
        OutputBlock::List {
            ordered,
            start,
            items,
        } => {
            let items = list(items.iter().map(|item| said(item)));
            format!("List {{ ordered: {ordered}, start: {start}, items: {items} }}")
        }
        OutputBlock::Table { header, rows } => {
            let rows = list(rows.iter().map(|row| cells(row)));
            format!("Table {{ header: {}, rows: {rows} }}", cells(header))
        }
        OutputBlock::Code(code) => format!("Code({code:?})"),
        OutputBlock::Verse(text) => format!("Verse({})", runs(text)),
        OutputBlock::Picture { path, alt } => {
            format!("Picture {{ path: {path:?}, alt: {alt:?} }}")
        }
        OutputBlock::Chart(words) => format!("Chart({words:?})"),
    }
}

/// The word for a block that holds nothing.
fn bare(block: &OutputBlock) -> &str {
    if *block == OutputBlock::Stars {
        "Stars"
    } else {
        "Rule"
    }
}

/// Every field is named, so that one the core adds is decided on here: said only where it is set, it
/// leaves the marks already written as they are.
fn run(run: &Run) -> String {
    let Run {
        text,
        bold,
        italic,
        strike,
        code,
        link,
    } = run;
    format!(
        "Run {{ text: {text:?}, bold: {bold}, italic: {italic}, strike: {strike}, code: {code}, link: {link:?} }}"
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A record written by 0.4.0 holds marks of exactly these words.
    #[test]
    fn what_is_hashed_is_spelled_as_the_first_records_were() {
        let word = |text: &str| vec![Run::plain(text)];
        let linked = Run {
            italic: true,
            link: Some("https://example.com".to_owned()),
            ..Run::plain("é «no»\n\"ya\"")
        };
        let blocks = [
            OutputBlock::Heading {
                level: 2,
                runs: word("A"),
            },
            OutputBlock::Quote(vec![OutputBlock::Paragraph(vec![linked])]),
            OutputBlock::List {
                ordered: true,
                start: 3,
                items: vec![vec![OutputBlock::Stars], vec![OutputBlock::Rule]],
            },
            OutputBlock::Table {
                header: vec![word("B")],
                rows: vec![vec![word("C")]],
            },
            OutputBlock::Code("x\ty".to_owned()),
            OutputBlock::Verse(vec![]),
            OutputBlock::Picture {
                path: "a.png".to_owned(),
                alt: "a".to_owned(),
            },
            OutputBlock::Chart("barras".to_owned()),
        ];
        let run = |text: &str| {
            format!(
                "Run {{ text: {text}, bold: false, italic: false, strike: false, code: false, link: None }}"
            )
        };
        let (a, b, c) = (run("\"A\""), run("\"B\""), run("\"C\""));
        let linked = r#"Run { text: "é «no»\n\"ya\"", bold: false, italic: true, strike: false, code: false, link: Some("https://example.com") }"#;
        let expected = [
            format!("Heading {{ level: 2, runs: [{a}] }}"),
            format!("Quote([Paragraph([{linked}])])"),
            "List { ordered: true, start: 3, items: [[Stars], [Rule]] }".to_owned(),
            format!("Table {{ header: [[{b}]], rows: [[[{c}]]] }}"),
            r#"Code("x\ty")"#.to_owned(),
            "Verse([])".to_owned(),
            r#"Picture { path: "a.png", alt: "a" }"#.to_owned(),
            r#"Chart("barras")"#.to_owned(),
        ];
        assert_eq!(said(&blocks), format!("[{}]", expected.join(", ")));
    }
}
