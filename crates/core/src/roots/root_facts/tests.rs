use super::*;

const PLACE: &str = "---\ntype: Place\ntitle: Casa de los Vance  # mine\nx-extra: 1\n---\n\n# Casa de los Vance\n\nHuele a sal.\n";

fn fact<'a>(heading: &'a str, text: &'a str, note: &'a str) -> NewFact<'a> {
    NewFact {
        heading,
        text,
        whole: false,
        quoted: false,
        note,
    }
}

#[test]
fn e68_a_fact_goes_under_a_new_heading_with_its_footnote_and_every_other_byte_stays() {
    let added = add_fact(
        PLACE,
        &fact(
            "Cómo se siente estar ahí",
            "La linterna gira.",
            "[8 (III)](../../branches/part-3.md), borrador",
        ),
    );
    assert_eq!(
        added,
        format!(
            "{PLACE}\n## Cómo se siente estar ahí\n\nLa linterna gira.[^1]\n\n[^1]: [8 (III)](../../branches/part-3.md), borrador\n"
        )
    );
}

#[test]
fn a_second_fact_joins_the_section_and_numbers_after_the_footnotes_already_there() {
    let source = "---\ntype: Place\n---\n\n## Cómo se siente\n\nHuele a sal.[^4]\n\n## Quién va\n\nNora.\n\n[^4]: [1 (I)](a.md)\n";
    let added = add_fact(
        source,
        &fact("cómo se siente", "La luz tiembla.", "[2 (I)](b.md)"),
    );
    assert_eq!(
        added,
        "---\ntype: Place\n---\n\n## Cómo se siente\n\nHuele a sal.[^4]\n\nLa luz tiembla.[^5]\n\n## Quién va\n\nNora.\n\n[^4]: [1 (I)](a.md)\n\n[^5]: [2 (I)](b.md)\n"
    );
}

#[test]
fn a_file_with_crlf_keeps_its_line_endings() {
    let source = "---\r\ntype: Place\r\n---\r\n\r\nHuele a sal.\r\n";
    let added = add_fact(source, &fact("Citas", "Una frase.", "[1](a.md)"));
    assert_eq!(
        added,
        "---\r\ntype: Place\r\n---\r\n\r\nHuele a sal.\r\n\r\n## Citas\r\n\r\nUna frase.[^1]\r\n\r\n[^1]: [1](a.md)\r\n"
    );
}

#[test]
fn an_empty_root_gets_a_blank_line_after_its_header() {
    let added = add_fact(
        "---\ntype: Object\n---\n",
        &fact("Aspecto", "Rojo.", "[1](a.md)"),
    );
    assert_eq!(
        added,
        "---\ntype: Object\n---\n\n## Aspecto\n\nRojo.[^1]\n\n[^1]: [1](a.md)\n"
    );
}

#[test]
fn a_table_keeps_its_lines_and_the_mark_stands_below_it() {
    let mut table = fact("Aspecto", "| a |\n| - |\n| b |\n", "[1](a.md)");
    table.whole = true;
    let added = add_fact("---\ntype: Object\n---\n", &table);
    assert!(added.contains("| a |\n| - |\n| b |\n\n[^1]\n"));
    assert_eq!(facts(&added)[0].text, "| a |\n| - |\n| b |");
}

#[test]
fn facts_are_read_with_their_heading_link_and_tail() {
    let source = "## Citas\n\n> La mesa ya estaba.[^2]\n\n[^2]: [8 (II)](../p.md), borrador\n";
    assert_eq!(
        facts(source),
        vec![Fact {
            heading: "Citas".into(),
            text: "La mesa ya estaba.".into(),
            label: "2".into(),
            link: Some(("8 (II)".into(), "../p.md".into())),
            tail: ", borrador".into(),
            quoted: true,
        }]
    );
}

#[test]
fn publishing_takes_the_draft_word_out_of_that_parts_footnotes_alone() {
    let source =
        "Uno.[^1] Dos.[^2]\n\n[^1]: [a](p.md), borrador, de la IA\n[^2]: [b](q.md), borrador\n";
    assert_eq!(
        without_note_word(source, "borrador", |href| href == "p.md"),
        Some("Uno.[^1] Dos.[^2]\n\n[^1]: [a](p.md), de la IA\n[^2]: [b](q.md), borrador\n".into())
    );
    assert_eq!(
        without_note_word(source, "borrador", |href| href == "r.md"),
        None
    );
}

#[test]
fn replacing_a_fact_keeps_its_number_and_the_rest() {
    let source = "## Barca\n\nAzul.[^1]\n\nFin.\n\n[^1]: [a](p.md)\n";
    assert_eq!(
        replace_fact(source, "1", "Gris.", "[b](q.md)"),
        Some("## Barca\n\nGris.[^1]\n\nFin.\n\n[^1]: [b](q.md)\n".into())
    );
}

/// The file after replacing fact 1 of `body`, whose only footnote of its own is added below it.
fn replaced(body: &str) -> Option<String> {
    replace_fact(
        &format!("{body}\n\n[^1]: [a](p.md)\n"),
        "1",
        "Gris.",
        "[b](q.md)",
    )
}

fn after(body: &str) -> Option<String> {
    Some(format!("{body}\n\n[^1]: [b](q.md)\n"))
}

#[test]
fn a_fact_over_several_lines_is_replaced_whole() {
    assert_eq!(
        replaced("Antes.\n\nLa barca es azul\ny tiene remos.[^1]\n\nDespués."),
        after("Antes.\n\nGris.[^1]\n\nDespués.")
    );
    assert_eq!(replaced("> Azul\n> y con remos.[^1]"), after("> Gris.[^1]"));
    assert_eq!(
        replaced("## Barca\nAzul.[^1]"),
        after("## Barca\nGris.[^1]")
    );
}

#[test]
fn a_fact_in_a_list_keeps_its_mark_and_its_neighbours() {
    assert_eq!(
        replaced("- Azul.[^1]\n- Con remos."),
        after("- Gris.[^1]\n- Con remos.")
    );
    assert_eq!(
        replaced("  2. Azul\n     claro.[^1]"),
        after("  2. Gris.[^1]")
    );
}

#[test]
fn a_fact_that_shares_its_words_with_something_else_is_not_replaced() {
    for body in [
        "Azul.[^1] Con remos.[^2]",
        "Azul.[^2]\nCon remos.[^1]",
        "- Con remos.\n- Azul.[^1]",
        "Lo que se sabe:\n- Azul.[^1]",
        "> - Con remos.\n> - Azul.[^1]",
        "Con remos.\n> Azul.[^1]",
        "| Color |\n| --- |\n| Azul[^1] |",
        "Con remos.\n## Barca\nAzul.[^1]",
        "```\nremos\n```\nAzul.[^1]",
        "Azul.[^1]\n\nRemos.[^1]",
    ] {
        assert_eq!(replaced(body), None, "{body}");
    }
}

#[test]
fn a_footnote_written_above_its_fact_is_replaced_without_moving_the_rest() {
    assert_eq!(
        replace_fact(
            "[^1]: [a](p.md)\n\nLa canción dice «ámbar».[^1]\n\nFin.\n",
            "1",
            "Gris.",
            "[una fuente con nombre más largo](q.md)"
        ),
        Some("[^1]: [una fuente con nombre más largo](q.md)\n\nGris.[^1]\n\nFin.\n".into())
    );
}

#[test]
fn a_mark_written_in_code_is_not_the_fact() {
    let code = "```\nAzul.[^1]\n[^1]: no\n```";
    assert_eq!(
        replaced(&format!("{code}\n\nAzul.[^1]")),
        after(&format!("{code}\n\nGris.[^1]"))
    );
}

/// Code fenced by four accents shows a fence of three, and ends only at one of four.
#[test]
fn code_that_shows_a_shorter_fence_ends_at_its_own() {
    let source = "````\n```\n## Dentro\n````\n\nLa luz gira.[^1]\n\n[^1]: a mano\n";
    let found = facts(source);
    assert_eq!(found.len(), 1);
    assert_eq!(
        (found[0].heading.as_str(), found[0].text.as_str()),
        ("", "La luz gira.")
    );
}

#[test]
fn a_fact_added_after_code_left_open_is_not_code() {
    let open = "## Cómo\n\n```\nabierto\n";
    let note = "\n\n[^1]: nota\n";
    for (source, heading, grown) in [
        (open, "Cómo", "## Cómo\n\n```\nabierto\n```\n\nSal.[^1]"),
        (
            open,
            "Quién",
            "## Cómo\n\n```\nabierto\n```\n\n## Quién\n\nSal.[^1]",
        ),
        (
            "## Cómo\n\nMar.\n\n## Resto\n\n```\nabierto\n",
            "Cómo",
            "## Cómo\n\nMar.\n\nSal.[^1]\n\n## Resto\n\n```\nabierto\n```",
        ),
    ] {
        let added = add_fact(source, &fact(heading, "Sal.", "nota"));
        assert_eq!(
            added,
            format!("{grown}{note}"),
            "{source:?} under {heading}"
        );
    }
}
