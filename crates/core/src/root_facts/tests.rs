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
