use super::*;
use crate::documents::doc_view::{OutlineWords, ViewWords, ZeedWords, view_blocks};
use crate::language::mentions::MentionNames;
use crate::text::document::Document;

fn words() -> ViewWords {
    let list = |text: &str| text.split('|').map(str::to_owned).collect::<Vec<_>>();
    ViewWords {
        decided: list("decidido|decidida"),
        proposed: list("propuesta|propuesto"),
        kept_for_end: list("se guarda para el final"),
        joiners: list("es|son"),
        by: list("por"),
        on: list("el"),
        of: "de".to_owned(),
        months: list(
            "enero|febrero|marzo|abril|mayo|junio|julio|agosto|septiembre|octubre|noviembre|diciembre",
        ),
        zeed: ZeedWords::default(),
        ..ViewWords::default()
    }
}

fn names() -> MentionNames {
    MentionNames::new([
        ("nora", "Nora"),
        ("iris", "Iris"),
        ("marta", "Marta"),
        ("subasta", "La subasta"),
    ])
}

fn node(noun: &str, number: Option<u32>, by_siblings: bool, parent: Option<usize>) -> OutlineNode {
    OutlineNode {
        noun: noun.to_owned(),
        number,
        by_siblings,
        title: None,
        parent,
    }
}

/// Episode 1 (0) with its eve (1) and chapter 1 (2) with parts I (3) and II (4); episode 2 (5) with its eve (6) and
/// chapter 2 (7) with part I (8).
fn tree() -> Vec<OutlineNode> {
    vec![
        node("episodio", Some(1), false, None),
        node("víspera", None, false, Some(0)),
        node("capítulo", Some(1), false, Some(0)),
        node("parte", Some(1), true, Some(2)),
        node("parte", Some(2), true, Some(2)),
        node("episodio", Some(2), false, None),
        node("víspera", None, false, Some(5)),
        node("capítulo", Some(2), false, Some(5)),
        node("parte", Some(1), true, Some(7)),
    ]
}

const OUTLINE: &str = "---\ntype: Outline\n---\n\n# Escaleta\n\n*Mareas* cuenta cómo Nora vuelve al puerto. Va del 3 al 9 de octubre.\n\n## Cómo leerla\n\n- **El centro son Nora e Iris.** Se guarda para el final que Iris lea las cartas.\n- **La subasta marca el reloj.** Cada episodio la acerca.\n\n## Episodio 1\n\n**Víspera (Marta).** Marta barre el muelle. Luego se va.\n\n**1 (I).** Nora vuelve sin las cartas. Nadie la espera.\n\n- **1 (II).** Iris la ve desde el faro.\n\nUna nota que la vista no reconoce.\n\n## Episodio 2\n\n- **Víspera.** El pueblo prepara la subasta.\n- Algo que no nombra ninguna parte.\n\n**2 (I).** La subasta empieza sin Nora.\n\n## Lo que queda\n\n**3 (I).** Nada todavía.\n";

fn read() -> (Vec<ViewBlock>, OutlineText) {
    let document = Document::parse(OUTLINE.to_owned());
    let blocks = view_blocks(&document, &words(), &names());
    let text = outline_text(
        &document,
        &blocks,
        &words(),
        &names(),
        &tree(),
        &["cómo leerla".to_owned()],
    );
    (blocks, text)
}

fn plain(runs: &[Run]) -> String {
    runs.iter().map(|run| run.text.as_str()).collect()
}

type Test = Result<(), Box<dyn std::error::Error>>;

#[test]
fn the_premise_is_the_first_sentence_of_the_first_plain_paragraph_before_any_section() -> Test {
    let (_, text) = read();
    let premise = text.premise.ok_or("a premise")?;
    assert_eq!(
        plain(&premise.runs),
        "Mareas cuenta cómo Nora vuelve al puerto."
    );
    assert!(premise.runs[0].italic, "the title keeps its italic");
    Ok(())
}

#[test]
fn the_reading_rules_are_the_items_under_their_heading_with_their_leads() -> Test {
    let (blocks, text) = read();
    let rules = text.rules.ok_or("the rules")?;
    assert_eq!(rules.title, "Cómo leerla");
    assert_eq!(blocks[rules.heading].text, "Cómo leerla");
    let leads: Vec<_> = rules.items.iter().map(|rule| rule.lead.clone()).collect();
    assert_eq!(
        leads,
        [
            Some("El centro son Nora e Iris".to_owned()),
            Some("La subasta marca el reloj".to_owned())
        ]
    );
    assert_eq!(plain(&rules.items[1].body), "Cada episodio la acerca.");
    Ok(())
}

#[test]
fn a_heading_that_names_a_branch_opens_its_section_and_the_next_heading_of_its_level_closes_it() {
    let (blocks, text) = read();
    let section = |words: &str| {
        blocks
            .iter()
            .position(|block| block.text.starts_with(words))
            .and_then(|at| text.section_of[at])
    };
    assert_eq!(section("Episodio 1"), Some(0));
    assert_eq!(section("Una nota"), Some(0));
    assert_eq!(section("Episodio 2"), Some(5));
    assert_eq!(section("Lo que queda"), None);
    assert_eq!(section("Cómo leerla"), None);
}

#[test]
fn a_bold_lead_names_a_part_by_its_number_or_an_eve_by_its_noun_inside_its_section() {
    let (_, text) = read();
    let lines: Vec<(usize, String, String)> = text
        .lines
        .iter()
        .map(|line| (line.target, line.lead.clone(), plain(&line.body)))
        .collect();
    assert_eq!(
        lines,
        [
            (
                1,
                "Víspera (Marta)".to_owned(),
                "Marta barre el muelle.".to_owned()
            ),
            (
                3,
                "1 (I)".to_owned(),
                "Nora vuelve sin las cartas.".to_owned()
            ),
            (
                4,
                "1 (II)".to_owned(),
                "Iris la ve desde el faro.".to_owned()
            ),
            (
                6,
                "Víspera".to_owned(),
                "El pueblo prepara la subasta.".to_owned()
            ),
            (
                8,
                "2 (I)".to_owned(),
                "La subasta empieza sin Nora.".to_owned()
            ),
        ],
        "a lead that names no branch («3 (I)») is no line"
    );
    assert_eq!(text.lines[0].lead_roots, ["marta"]);
    assert_eq!(text.lines[4].roots, ["subasta", "nora"]);
}

#[test]
fn what_is_kept_for_the_end_is_read_in_paragraphs_and_list_items() {
    let (_, text) = read();
    let kept: Vec<_> = text
        .kept
        .iter()
        .map(|kept| (kept.text.clone(), kept.roots.clone()))
        .collect();
    assert_eq!(
        kept,
        [(
            "Que Iris lea las cartas.".to_owned(),
            vec!["iris".to_owned()]
        )]
    );
}

#[test]
fn what_the_views_do_not_draw_stays_a_note_with_the_heading_it_was_written_under() {
    let (blocks, text) = read();
    let notes: Vec<_> = text
        .notes
        .iter()
        .map(|&index| {
            blocks[index]
                .text
                .lines()
                .next()
                .unwrap_or_default()
                .to_owned()
        })
        .collect();
    assert_eq!(
        notes,
        [
            "Episodio 1",
            "Una nota que la vista no reconoce.",
            "Episodio 2",
            "- **Víspera.** El pueblo prepara la subasta.",
            "Lo que queda",
            "3 (I). Nada todavía.",
        ],
        "the title goes with the premise; a list whose items do not all name a branch stays whole, and a paragraph that names none stays"
    );
}

fn turning_words() -> ViewWords {
    ViewWords {
        outline: OutlineWords {
            when: String::new(),
            turning: vec!["giro".to_owned(), "punto de giro".to_owned()],
            ..Default::default()
        },
        ..words()
    }
}

fn read_with(source: &str, words: &ViewWords) -> (Vec<ViewBlock>, OutlineText) {
    let document = Document::parse(source.to_owned());
    let blocks = view_blocks(&document, words, &names());
    let text = outline_text(
        &document,
        &blocks,
        words,
        &names(),
        &tree(),
        &["cómo leerla".to_owned()],
    );
    (blocks, text)
}

#[test]
fn a_reading_rule_that_names_a_turning_point_at_a_part_keys_that_part_for_its_line() {
    let source = "# Escaleta\n\n## Cómo leerla\n\n- **La subasta.** Punto de giro en 2 (I): nadie puja ya. Cada episodio la acerca.\n- **Iris.** Llega a las cartas en 1 (II).\n- Giro en 1 (I): Nora no dice nada, pero no nombra a nadie más.\n";
    let (_, text) = read_with(source, &turning_words());
    let turns: Vec<_> = text
        .turns
        .iter()
        .map(|turn| (turn.target, turn.roots.clone(), turn.text.clone()))
        .collect();
    assert_eq!(
        turns,
        [
            (
                8,
                vec!["subasta".to_owned()],
                "Punto de giro en 2 (I): nadie puja ya".to_owned()
            ),
            (
                3,
                vec!["nora".to_owned()],
                "Giro en 1 (I): Nora no dice nada, pero no nombra a nadie más".to_owned()
            ),
        ],
        "a rule with no turning word, and one that names no part, key nothing"
    );
}

#[test]
fn with_no_turning_word_in_the_kit_no_rule_keys_anything() {
    let source = "# Escaleta\n\n## Cómo leerla\n\n- **La subasta.** Punto de giro en 2 (I): nadie puja ya.\n";
    let (_, text) = read_with(source, &words());
    assert!(text.turns.is_empty());
}

#[test]
fn a_heading_that_holds_the_label_of_one_branch_opens_its_section() {
    let source = "# Escaleta\n\n## Lo que pasa en el episodio 2: la subasta\n\nCuando.\n\n## Episodio 1 y episodio 2\n\nNada.\n\n## Cómo leerla\n\nNada.\n";
    let (blocks, text) = read_with(source, &words());
    let section = |words: &str| {
        blocks
            .iter()
            .position(|block| block.text.starts_with(words))
            .and_then(|at| text.section_of[at])
    };
    assert_eq!(section("Lo que pasa"), Some(5));
    assert_eq!(section("Cuando"), Some(5));
    assert_eq!(
        section("Episodio 1 y"),
        Some(0),
        "a heading that starts with a branch is that branch's, as before"
    );
    assert_eq!(section("Cómo leerla"), None);
}

#[test]
fn the_plan_item_of_a_part_is_found_by_the_name_the_recognizer_reads() {
    let plan = "Un plan.\n\n**Cuándo.** El 3 de octubre.\n\n- **Parte (I).** Nora vuelve sin las cartas. Nadie la espera.\n- **Capítulo 1, parte II.** No es una forma reconocida.\n\n**1 (II).** Iris la ve desde el faro.\n";
    let document = Document::parse(plan.to_owned());
    let item = |holder, open| plan_item(&document, &words(), &tree(), holder, open);
    assert_eq!(
        item(Some(2), 3).as_deref(),
        Some("Nora vuelve sin las cartas. Nadie la espera."),
        "«Parte (I)» names the part inside the chapter that holds the plan"
    );
    assert_eq!(
        item(Some(2), 4).as_deref(),
        Some("Iris la ve desde el faro."),
        "«1 (II)» names the second part"
    );
    assert_eq!(
        item(Some(2), 8),
        None,
        "a part of another chapter has no item"
    );
    assert_eq!(
        item(None, 3),
        None,
        "«Parte (I)» alone names two parts, so without the plan's chapter it names none"
    );
}

/// E74: a station just added has only its heading, and the views draw it; an empty heading that names nothing stays.
#[test]
fn a_heading_of_a_branch_with_nothing_under_it_is_no_note() {
    let (blocks, text) = read_with("## Episodio 2\n\n## Lo que queda\n", &words());
    let noted: Vec<&str> = blocks
        .iter()
        .filter(|block| text.notes.contains(&block.index))
        .map(|block| block.text.as_str())
        .collect();

    assert_eq!(noted, ["Lo que queda"]);
}

/// E149: in a tree of another species the Índice names each text by its title, of one word too.
#[test]
fn a_line_led_by_a_title_of_one_word_is_the_line_of_that_text() {
    let mut nodes = vec![
        node("bloque", Some(1), false, None),
        node("tema", None, false, Some(0)),
    ];
    nodes[0].title = Some("El horno".to_owned());
    nodes[1].title = Some("Vapor".to_owned());
    let document = Document::parse("## El horno\n\n**Vapor.** Una bandeja con agua.\n".to_owned());
    let blocks = view_blocks(&document, &words(), &names());
    let read = outline_text(&document, &blocks, &words(), &names(), &nodes, &[]);
    assert_eq!(
        read.lines
            .iter()
            .map(|line| line.target)
            .collect::<Vec<_>>(),
        [1]
    );
}

#[test]
fn a_mark_line_over_what_a_station_tells_or_over_its_day_is_passed_over() {
    let source = "## Episodio 1\n\n<!-- vivarium: only-me -->\n**Cuándo.** El 3 de octubre.\n\n<!-- vivarium: only-me -->\nNora vuelve.\n";
    let mut words = words();
    words.outline.when = "Cuándo".to_owned();
    let (_, text) = read_with(source, &words);
    let station = |index| OutlineSummary { target: 0, index };
    assert_eq!(text.whens, [station(2)]);
    assert_eq!(text.summaries, [station(4)]);
    assert!(
        text.notes.is_empty(),
        "the marks go with their blocks: {:?}",
        text.notes
    );
}
