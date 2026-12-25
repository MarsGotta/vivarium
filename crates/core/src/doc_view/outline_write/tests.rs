use std::collections::BTreeMap;

use super::*;
use crate::doc_view::{OutlineWords, view_blocks};
use crate::mentions::MentionNames;

fn words() -> ViewWords {
    let list = |text: &str| text.split('|').map(str::to_owned).collect::<Vec<_>>();
    ViewWords {
        of: "de".to_owned(),
        months: list(
            "enero|febrero|marzo|abril|mayo|junio|julio|agosto|septiembre|octubre|noviembre|diciembre",
        ),
        outline: OutlineWords {
            threads: list("hilos"),
            marks: list("asoma|pesa|momento clave"),
            weekdays: list("domingo|lunes|martes|miércoles|jueves|viernes|sábado"),
            ..OutlineWords::default()
        },
        ..ViewWords::default()
    }
}

fn blocks_of(source: &str) -> Vec<ViewBlock> {
    let names = MentionNames::new([("nora", "Nora")]);
    view_blocks(&Document::parse(source.to_owned()), &words(), &names)
}

fn index_of(source: &str, start: &str) -> usize {
    let document = Document::parse(source.to_owned());
    document
        .blocks()
        .iter()
        .position(|block| document.text_of(block).starts_with(start))
        .unwrap_or(usize::MAX)
}

const SOURCE: &str = "---\ntype: Outline\nx-own: kept\n---\n\n## Episodio 1 · Primera marea\n\n**Víspera (Marta).**   Marta barre el muelle.\n\n**1 (I).** Nora vuelve *sin* Las cartas. Nadie la espera.\n\n| a | b |\n|---|---|\n| 1 | 2 |\n\nUna nota con 1 (I) dentro.\n";

/// Everything before and after the block `index` is byte for byte what it was.
fn only_block_changed(before: &str, after: &str, index: usize) {
    let span = Document::parse(before.to_owned()).blocks()[index]
        .span
        .clone();
    assert!(after.starts_with(&before[..span.start]), "{after:?}");
    assert!(after.ends_with(&before[span.end..]), "{after:?}");
}

#[test]
fn e74_a_summary_rewrites_only_its_sentence_and_its_paragraph() {
    for source in [SOURCE.to_owned(), SOURCE.replace('\n', "\r\n")] {
        let index = index_of(&source, "**1 (I).**");
        let next =
            set_line_body(&source, index, "1 (I)", "Nora vuelve con la carta.").unwrap_or_default();
        only_block_changed(&source, &next, index);
        assert!(
            next.contains("**1 (I).** Nora vuelve con la carta."),
            "{next}"
        );
        let back =
            set_line_body(&next, index, "1 (I)", "Nora vuelve sin Las cartas.").unwrap_or_default();
        assert!(back.contains("Nora vuelve sin Las cartas."), "{back}");
    }
}

#[test]
fn e74_a_narrator_is_said_in_the_lead_and_replaced_there() {
    let index = index_of(SOURCE, "**1 (I).**");
    let named = set_line_narrator(SOURCE, index, "Iris").unwrap_or_default();
    only_block_changed(SOURCE, &named, index);
    assert!(
        named.contains("**1 (I) (Iris).** Nora vuelve *sin* Las cartas."),
        "{named}"
    );
    let again = set_line_narrator(&named, index, "Theo").unwrap_or_default();
    assert!(again.contains("**1 (I) (Theo).** Nora"), "{again}");
    let eve = index_of(SOURCE, "**Víspera");
    let eve_named = set_line_narrator(SOURCE, eve, "Lena").unwrap_or_default();
    only_block_changed(SOURCE, &eve_named, eve);
    assert!(eve_named.contains("**Víspera (Lena).**"), "{eve_named}");
}

#[test]
fn e74_a_block_inserted_moved_and_removed_leaves_the_rest_as_it_was() {
    let eve = index_of(SOURCE, "**Víspera");
    let added = insert_block(SOURCE, Some(eve), "**2 (I).** Iris la ve.");
    assert_eq!(added.replace("\n\n**2 (I).** Iris la ve.", ""), SOURCE);
    assert_eq!(remove_block(&added, eve + 1).unwrap_or_default(), SOURCE);
    let moved = move_block(&added, eve + 1, index_of(&added, "**1 (I).**")).unwrap_or_default();
    assert!(
        moved.find("**1 (I).**") < moved.find("**2 (I).**"),
        "{moved}"
    );
    let back = move_block(&moved, index_of(&moved, "**2 (I).**"), eve).unwrap_or_default();
    assert_eq!(back, added);
}

#[test]
fn e74_renumbering_changes_the_references_that_open_a_line_and_not_the_prose() {
    let nodes = [
        node("episodio", Some(1), None, false),
        node("parte", Some(1), Some(0), true),
    ];
    let lines: Vec<usize> = vec![index_of(SOURCE, "**1 (I).**"), index_of(SOURCE, "Una nota")];
    let names: BTreeMap<usize, String> = [(1, "1 (II)".to_owned())].into_iter().collect();
    let next = renumber_references(SOURCE, &lines, &nodes, &names);
    assert_eq!(next, SOURCE.replace("**1 (I).**", "**1 (II).**"));
}

fn node(noun: &str, number: Option<u32>, parent: Option<usize>, by_siblings: bool) -> OutlineNode {
    OutlineNode {
        noun: noun.to_owned(),
        number,
        by_siblings,
        title: None,
        parent,
    }
}

#[test]
fn e74_a_thread_is_listed_under_its_heading_which_is_made_the_first_time() {
    let marks = [("Episodio 1".to_owned(), 1), ("Episodio 2".to_owned(), 3)];
    let first =
        write_thread(SOURCE, &blocks_of(SOURCE), &words(), "La marea", &marks).unwrap_or_default();
    assert_eq!(
        first,
        format!(
            "{SOURCE}\n## Hilos\n\n- **La marea.** Episodio 1: asoma · Episodio 2: momento clave.\n"
        )
    );
    let second = write_thread(&first, &blocks_of(&first), &words(), "El faro", &marks[..1])
        .unwrap_or_default();
    assert!(second.starts_with(first.trim_end()), "{second}");
    assert!(
        second.ends_with("momento clave.\n- **El faro.** Episodio 1: asoma.\n"),
        "{second}"
    );
}

#[test]
fn e74_a_day_is_replaced_where_it_is_written() {
    let source = "**Cuándo.** El 11 de octubre de 1986, con la marea alta.\n";
    let day = Day {
        year: Some(1986),
        month: 10,
        day: 21,
    };
    let next = replace_when(source, 0, &words(), day).unwrap_or_default();
    assert_eq!(next, source.replace("11 de octubre", "21 de octubre"));
    assert_eq!(replace_when("Sin día.\n", 0, &words(), day), None);
}

#[test]
fn e74_a_day_keeps_its_weekday_right_and_a_range_only_moves_its_start() {
    let day = |month, number| Day {
        year: Some(1986),
        month,
        day: number,
    };
    let single = "**Cuándo.** Sábado 11 de octubre de 1986.\n";
    assert_eq!(
        replace_when(single, 0, &words(), day(11, 3)).unwrap_or_default(),
        "**Cuándo.** Lunes 3 de noviembre de 1986.\n"
    );
    let range = "**Cuándo.** Del lunes 6 al miércoles 8 de octubre de 1986.\n";
    assert_eq!(
        replace_when(range, 0, &words(), day(10, 7)).unwrap_or_default(),
        range.replace("lunes 6", "martes 7")
    );
    assert_eq!(replace_when(range, 0, &words(), day(10, 9)), None);
    assert_eq!(replace_when(range, 0, &words(), day(11, 6)), None);
}

#[test]
fn e74_two_sections_change_places_and_nothing_between_or_around_them_changes() {
    let source = "# Uno\n\n## A\n\nDe A.\n\n## B\n\nDe B.\n\n- más B\n\n## Fin\n\nIgual.\n";
    let (a, b) = (index_of(source, "## A"), index_of(source, "## B"));
    let swapped = swap_sections(source, a, b).unwrap_or_default();
    assert_eq!(
        swapped,
        "# Uno\n\n## B\n\nDe B.\n\n- más B\n\n## A\n\nDe A.\n\n## Fin\n\nIgual.\n"
    );
    let (b_now, a_now) = (index_of(&swapped, "## B"), index_of(&swapped, "## A"));
    assert_eq!(
        swap_sections(&swapped, b_now, a_now).as_deref(),
        Some(source)
    );
}

/// E74: a station that changes its place is said by its new number, and its name stays.
#[test]
fn e74_renumbering_a_station_heading_keeps_its_name() {
    let source = "## Episodio 3 · La fiesta\n\nLa fiesta se prepara.\n";
    let named = [OutlineNode {
        title: Some("La fiesta".to_owned()),
        ..node("episodio", Some(3), None, false)
    }];
    let names: BTreeMap<usize, String> = [(0, "Episodio 4".to_owned())].into_iter().collect();
    let next = renumber_references(source, &[index_of(source, "## Episodio 3")], &named, &names);
    assert_eq!(next, source.replace("Episodio 3", "Episodio 4"));
}
