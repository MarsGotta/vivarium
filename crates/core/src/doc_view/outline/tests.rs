use super::*;
use crate::doc_view::{ViewWords, ZeedWords, view_blocks};
use crate::document::Document;
use crate::mentions::MentionNames;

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
