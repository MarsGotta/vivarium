//! P20 · nothing of a comment and nothing marked only-me goes out, by any way out.

use vivarium_core::{
    Book, BookPart, Document, GoesOut, html_book, html_output, pdf_book, pdf_output,
};

const SECRET: &str = "Zafiro";

/// The copy's two forms, the HTML and the PDF of the part, and the HTML and PDF of a whole work.
fn ways_out(body: &str, release: GoesOut) -> Vec<String> {
    let document = Document::parse(format!("---\ntype: Branch\n---\n\n{body}"));
    let copy = document.publishing_copy_of(release);
    let blocks = document.output_blocks_of(release);
    let book = Book {
        front: None,
        index: None,
        parts: vec![BookPart {
            depth: 0,
            title: "Uno".to_owned(),
            blocks: blocks.clone(),
        }],
    };
    let text = |bytes: Vec<u8>| String::from_utf8_lossy(&bytes).into_owned();
    vec![
        copy.plain,
        copy.html,
        html_output(&blocks),
        text(pdf_output(&blocks)),
        html_book(&book, &Default::default()),
        text(pdf_book(&book, &Default::default())),
    ]
}

const PRIVATE: [(&str, &str); 14] = [
    (
        "blank lines",
        "Antes.\n\n<!--\nuno\n\nZafiro\n\ntres\n-->\n\nDespués.\n",
    ),
    ("in a paragraph", "Antes <!-- Zafiro --> Después.\n"),
    ("heading", "Antes.\n\n## Después <!-- Zafiro -->\n"),
    ("list item", "- Antes <!-- Zafiro -->\n- Después\n"),
    ("nested list", "- Antes\n  - Después <!-- Zafiro -->\n"),
    ("quote", "> Antes <!-- Zafiro --> Después\n"),
    (
        "table cell",
        "| Antes | Después |\n| --- | --- |\n| uno <!-- Zafiro --> | dos |\n",
    ),
    ("verse", "Antes\\\n<!-- Zafiro -->\\\nDespués\n"),
    (
        "never closed",
        "Antes.\n\nDespués. <!-- abierto\n\nZafiro\n\n- Zafiro\n",
    ),
    (
        "never closed in a list",
        "- Antes\n- Después <!-- abierto\n- Zafiro\n",
    ),
    (
        "after an open fence in a list",
        "- ```\n  Antes\n\nDespués <!-- Zafiro -->\n",
    ),
    (
        "only me in a quote",
        "> Antes\n>\n> <!-- vivarium: only-me -->\n> Zafiro\n>\n> Después\n",
    ),
    (
        "only me in a list",
        "- Antes\n  <!-- vivarium: only-me -->\n  - Zafiro\n- Después\n",
    ),
    (
        "only me in a fold",
        "<details>\n<summary>Antes</summary>\n\n<!-- vivarium: only-me -->\nZafiro\n\nDespués\n\n</details>\n",
    ),
];

#[test]
fn e115_nothing_private_goes_out_by_any_way() {
    let mut leaked = Vec::new();
    for release in [GoesOut::Text, GoesOut::All] {
        for (name, body) in PRIVATE {
            for (way, out) in ways_out(body, release).iter().enumerate() {
                if out.contains(SECRET) || out.contains("<!--") {
                    leaked.push(format!("{name} by way {way} ({release:?}): {out}"));
                }
            }
        }
    }
    assert!(leaked.is_empty(), "{}", leaked.join("\n"));
}

#[test]
fn e115_what_is_around_a_comment_still_goes_out() {
    let body = "Antes.\n\n<!--\nZafiro\n\nZafiro\n-->\n\n> Uno <!-- Zafiro --> dos\n\nDespués.\n";
    for out in ways_out(body, GoesOut::All) {
        for word in ["Antes", "Uno", "dos", "Despu"] {
            assert!(out.contains(word), "{word}: {out}");
        }
    }
}

#[test]
fn e115_a_comment_written_as_code_is_text_in_the_copy() {
    for body in [
        "```\n<!-- Zafiro -->\n```\n\nDespués.\n",
        "Se escribe `<!--` así.\n\nZafiro.\n",
    ] {
        let out = ways_out(body, GoesOut::All);
        assert!(out[0].contains(SECRET), "{body}: {}", out[0]);
    }
}
