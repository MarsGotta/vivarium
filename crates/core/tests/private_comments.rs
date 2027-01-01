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

const PRIVATE: [(&str, &str); 43] = [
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
        "under ticks that open no code",
        "\u{a0}```\n  Antes <!-- Zafiro --> Después\n",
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
        "the line that parts a list from what is under it",
        "- Antes\n- Uno\n\n<!-- -->\n\n  Después\n",
    ),
    (
        "only me above an item of several blocks",
        "<!-- vivarium: only-me -->\n1. Uno\n\n   Zafiro\n2. Dos\n\nDespués.\n",
    ),
    (
        "only me above a line alone with more under it",
        "<!-- vivarium: only-me -->\n- Uno\n\n  Zafiro\n\nDespués.\n",
    ),
    (
        "only me above an item the editor cannot show",
        "<!-- vivarium: only-me -->\n- Uno\n\n  <div>Zafiro</div>\n\n  Zafiro\n\nDespués.\n",
    ),
    (
        "only me above an item with a line glued under its quote",
        "<!-- vivarium: only-me -->\n- Uno\n\n  > dos\nZafiro\n\nDespués.\n",
    ),
    (
        "only me above an item with code",
        "<!-- vivarium: only-me -->\n- Uno\n  ```\n  uno\n\n  Zafiro\n  ```\n\nDespués.\n",
    ),
    (
        "only me in a quote, a list with a blank line",
        "> Antes\n>\n> <!-- vivarium: only-me -->\n> - Uno\n>\n>   Zafiro\n>\n> - Zafiro\n>\n> Después\n",
    ),
    (
        "only me in a quote, code with a blank line",
        "> <!-- vivarium: only-me -->\n> ```\n> uno\n>\n> Zafiro\n> ```\n>\n> Después\n",
    ),
    (
        "only me in a list, a quote",
        "- Antes\n  <!-- vivarium: only-me -->\n  > Zafiro\n- Después\n",
    ),
    (
        "only me in a list, an empty item first",
        "- Antes\n  <!-- vivarium: only-me -->\n  -\n  - Zafiro\n",
    ),
    (
        "only me in a fold, a fold",
        "<details>\n<summary>Antes</summary>\n\n<!-- vivarium: only-me -->\n<details>\n<summary>Uno</summary>\n\nZafiro\n\n</details>\n\nDespués\n\n</details>\n",
    ),
    (
        "after an open fence, in the next item",
        "- ```\n  Antes\n- Después <!-- Zafiro -->\n",
    ),
    (
        "after a fence set in from the margin",
        "  ```\nAntes\n  ```\n\nDespués <!-- Zafiro -->\n",
    ),
    (
        "after a fence in an item with lines short of it",
        "- Uno\n\n  ```\n  Antes\n  ```\n\nDespués <!-- Zafiro -->\n",
    ),
    (
        "only me in a fold",
        "<details>\n<summary>Antes</summary>\n\n<!-- vivarium: only-me -->\nZafiro\n\nDespués\n\n</details>\n",
    ),
    (
        "only me above a quote and a line under it",
        "<!-- vivarium: only-me -->\n> Uno\nZafiro\n\nDespués.\n",
    ),
    (
        "only me above a list and a heading",
        "<!-- vivarium: only-me -->\n- Uno\n## Zafiro\n\nDespués.\n",
    ),
    (
        "only me above a list and a numbered list",
        "<!-- vivarium: only-me -->\n- Uno\n1. Zafiro\n\nDespués.\n",
    ),
    (
        "only me above a list and a rule",
        "<!-- vivarium: only-me -->\n- Uno\n---\nZafiro\n\nDespués.\n",
    ),
    (
        "only me above code and a line under it",
        "<!-- vivarium: only-me -->\n```\nuno\n```\nZafiro\n\nDespués.\n",
    ),
    (
        "only me on the marker of an item, the next item",
        "- <!-- vivarium: only-me -->\n- Zafiro\n\nDespués.\n",
    ),
    (
        "only me after a hard space, a blank line",
        "\u{a0}<!-- vivarium: only-me -->\n\nZafiro\n\nDespués.\n",
    ),
    (
        "only me after a hard space, the line under it",
        "\u{a0}<!-- vivarium: only-me -->\n> Uno\nZafiro\n\nDespués.\n",
    ),
    (
        "only me in an item, a line short of it over a row that heads no table",
        "- <!-- vivarium: only-me -->\n  Uno\nZafiro\n| --- | --- |\n| Zafiro | b |\n\nDespués.\n",
    ),
    (
        "only me in a quote, a line short of it over a row that heads no table",
        "> <!-- vivarium: only-me -->\n> Uno\nZafiro\n| --- | --- |\n| Zafiro | b |\n\nDespués.\n",
    ),
    (
        "only me in a quote, under a comment never closed",
        "Antes <!-- abierto\n\n> <!-- vivarium: only-me -->\n> Zafiro\n\nDespués.\n",
    ),
    (
        "only me under a comment never closed, a heading under its block",
        "Antes <!-- abierto\n\n<!-- vivarium: only-me -->\nUno\n## Zafiro\n\nDespués.\n",
    ),
    (
        "only me in a quote, under a tick never closed",
        "> Antes ` suelto\n> <!-- vivarium: only-me -->\n> Zafiro `fin`\n\nDespués.\n",
    ),
    (
        "only me under a tick never closed, a heading under its block",
        "Antes ` suelto\n<!-- vivarium: only-me -->\nUno\n## Zafiro `fin`\n\nDespués.\n",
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
fn e115_what_stands_beside_a_private_block_still_goes_out() {
    // In «only me in a list» the mark cuts the list, and the item beside is of the one it speaks of.
    let missing: Vec<String> = PRIVATE
        .iter()
        .filter(|(name, body)| body.contains("Después") && *name != "only me in a list")
        .flat_map(|(name, body)| {
            let out = ways_out(body, GoesOut::All);
            let lost = out.into_iter().enumerate();
            lost.filter(|(_, out)| !out.contains("Despu"))
                .map(move |(way, _)| format!("{name} by way {way}"))
        })
        .collect();
    assert!(missing.is_empty(), "{}", missing.join("\n"));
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

/// Where a mark is written: what stands above it, what opens its line and what opens the lines under it.
const PLACES: [(&str, &str, &str); 6] = [
    ("", "", ""),
    ("> Antes\n>\n", "> ", "> "),
    ("- Antes\n", "  ", "  "),
    ("", "- ", "  "),
    ("", "- ", "- "),
    ("", "\u{a0}", ""),
];

const BLOCKS: [&str; 9] = [
    "Uno",
    "> Uno",
    "- Uno",
    "```\nuno\n```",
    "```\nuno",
    "| Uno |\n| --- |",
    "![Uno](a.png)",
    "<!-- uno -->",
    "<!-- vivarium: only-me -->\nUno",
];

const UNDER: [&str; 6] = [
    "Zafiro",
    "## Zafiro",
    "1. Zafiro",
    "- Zafiro",
    "> Zafiro",
    "---\nZafiro",
];

#[test]
fn e115_nothing_under_a_mark_goes_out_before_the_first_blank_line() {
    let mut leaked = Vec::new();
    for (above, opening, inside) in PLACES {
        for block in BLOCKS {
            for under in UNDER {
                let lines: String = format!("{block}\n{under}")
                    .lines()
                    .map(|line| format!("{inside}{line}\n"))
                    .collect();
                let body =
                    format!("{above}{opening}<!-- vivarium: only-me -->\n{lines}\nDespués.\n");
                let out = ways_out(&body, GoesOut::All);
                if out.iter().any(|out| out.contains(SECRET)) {
                    leaked.push(body);
                }
            }
        }
    }
    assert!(
        leaked.is_empty(),
        "{} of them, such as {:?}",
        leaked.len(),
        &leaked[..leaked.len().min(8)]
    );
}

#[test]
fn e115_a_table_short_of_a_private_block_still_goes_out() {
    for body in [
        "- <!-- vivarium: only-me -->\n  Uno\n| Antes | dos |\n| --- | --- |\n| a | b |\n",
        "> <!-- vivarium: only-me -->\n> Uno\nAntes\n| --- |\n| a |\n",
    ] {
        let copy = &ways_out(body, GoesOut::All)[0];
        assert!(copy.contains("Antes"), "{body}: {copy}");
        assert!(!copy.contains("Uno"), "{body}: {copy}");
    }
}

#[test]
fn e115_a_table_under_a_private_item_is_not_cut_from_its_head() {
    let body = "- <!-- vivarium: only-me -->\n  Uno\n| Uno |\n| --- |\n| Zafiro |\n\nDespués.\n";
    for out in ways_out(body, GoesOut::Text) {
        assert!(!out.contains(SECRET), "{out}");
        assert!(out.contains("Despu"), "{out}");
    }
}

#[test]
fn e115_a_comment_opened_inside_a_longer_private_block_is_read_to_its_end() {
    let body = "<!-- vivarium: only-me -->\n- Uno\n\n  <!--\n\nZafiro\n-->\n\nDespués.\n";
    for out in ways_out(body, GoesOut::All) {
        assert!(!out.contains(SECRET), "{out}");
        assert!(out.contains("Despu"), "{out}");
    }
}

#[test]
fn e115_the_fold_a_mark_ends_is_still_closed_in_what_goes_out() {
    for block in ["## Zafiro", "> Zafiro", "- Zafiro"] {
        let body = format!(
            "<details>\n<summary>Antes</summary>\n\n<!-- vivarium: only-me -->\n{block}\n</details>\nZafiro\n\nDespués.\n"
        );
        for release in [GoesOut::Text, GoesOut::All] {
            let out = ways_out(&body, release);
            assert!(out[0].contains("</details>"), "{block}: {}", out[0]);
            assert!(
                out.iter().all(|way| !way.contains(SECRET)),
                "{block}: {out:?}"
            );
        }
    }
}

#[test]
fn e115_a_fold_under_a_mark_stays_back_with_its_closing_tag() {
    let body = "<!-- vivarium: only-me -->\n<details>\n<summary>Zafiro</summary>\nZafiro\n</details>\n\nDespués.\n";
    for release in [GoesOut::Text, GoesOut::All] {
        let out = ways_out(body, release);
        assert!(!out[0].contains("details"), "{}", out[0]);
        assert!(out.iter().all(|way| !way.contains(SECRET)), "{out:?}");
    }
}
