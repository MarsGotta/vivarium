//! The practice guide's view: what is practised now, a reader's words, the list before publishing, what is settled, and
//! the two changes the view makes (DocGuia). Invented text.

use super::tests::{list, words};
use super::*;
use crate::language::mentions::MentionNames;
use crate::text::document::Document;

const AHORA: &str = "**Subtexto en el diálogo (desde el 24 de noviembre).** Que no digan lo que sienten.\n\n**Así no.** —Estoy molesta porque llegaste tarde.\n\n**Así sí.** —¿Qué tal la travesía? —Larga. Como siempre.\n\n";

fn guide() -> String {
    format!(
        "---\ntype: Practice\n---\n\n# Guía de práctica\n\n## Ahora\n\n{AHORA}**Cerrar antes.** Cortar la parte justo después de lo que cambia.\n\n_Anotado el 2 de diciembre_\n\nUna nota sobre el ahora.\n\n«Se lee como una carta que nadie mandó.» — Una lectora, sobre 2 (I), el 26 de noviembre.\n\n## Antes de publicar, mírate esto\n\n- [x] ¿Algún diálogo dice lo que ya muestra la escena? Comprobar lo marca en amarillo.\n- [ ] ¿La parte acaba en lo que cambia?\n- [ ] Léela en voz alta una vez.\n\n## Lo que ya tienes\n\n**Una sola cabeza por parte (asentado del 2 de octubre al 20 de noviembre).** Sin avisos en las últimas partes.\n\n**Menos adverbios en -mente (asentado el 15 de septiembre).**\n\n## Otra cosa\n\nTexto suelto.\n"
    )
}

fn read(source: &str) -> (Document, GuideParts) {
    let document = Document::parse(source.to_owned());
    let blocks = view_blocks(&document, &words(), &MentionNames::default());
    let parts = guide_parts(&document, &blocks, &words());
    (document, parts)
}

fn day(year: Option<u16>, month: u8, day: u8) -> Day {
    Day { year, month, day }
}

#[test]
fn what_is_practised_now_has_its_name_sentence_day_and_examples() {
    let (_, parts) = read(&guide());
    let first = &parts.now[0];
    assert_eq!(first.index, 2);
    assert_eq!(first.blocks, [2, 3, 4]);
    assert_eq!(first.title, "Subtexto en el diálogo");
    assert_eq!(first.text, "Que no digan lo que sienten.");
    assert_eq!(first.since, Some(day(None, 11, 24)));
    let example = |index: usize, text: &str| {
        let text = text.to_owned();
        Some(GuideExample { index, text })
    };
    assert_eq!(
        first.not,
        example(3, "—Estoy molesta porque llegaste tarde.")
    );
    assert_eq!(
        first.so,
        example(4, "—¿Qué tal la travesía? —Larga. Como siempre.")
    );
    let second = &parts.now[1];
    assert_eq!((second.index, second.blocks.clone()), (5, vec![5, 6]));
    assert_eq!(second.title, "Cerrar antes");
    assert_eq!(second.since, Some(day(None, 12, 2)));
    assert_eq!(parts.now.len(), 2);
}

#[test]
fn a_now_with_no_name_in_bold_is_its_first_sentence() {
    let (_, parts) = read("## Ahora\n\nSubtexto en el diálogo. Que no lo digan.\n\nUna nota.\n");
    assert_eq!(parts.now.len(), 1);
    assert_eq!(parts.now[0].title, "Subtexto en el diálogo");
    assert_eq!(parts.now[0].text, "Que no lo digan.");
    assert_eq!(parts.notes, [0, 2]);
}

#[test]
fn a_readers_words_carry_who_and_when() {
    let (_, parts) = read(&guide());
    let quote = parts.quote.unwrap_or_else(|| GuideQuote {
        index: 0,
        quote: String::new(),
        who: String::new(),
        day: None,
    });
    assert_eq!(quote.index, 8);
    assert_eq!(quote.quote, "«Se lee como una carta que nadie mandó.»");
    assert_eq!(quote.who, "Una lectora, sobre 2 (I)");
    assert_eq!(quote.day, Some(day(None, 11, 26)));
}

#[test]
fn a_quote_inside_the_readers_words_does_not_end_them() {
    let (_, parts) =
        read("## Ahora\n\n«Dijo «no» y se fue.» — Una amiga, sobre «La marea», el 2 de mayo.\n");
    let quote = parts.quote.map(|quote| (quote.quote, quote.who));
    assert_eq!(
        quote,
        Some((
            "«Dijo «no» y se fue.»".to_owned(),
            "Una amiga, sobre «La marea»".to_owned()
        ))
    );
}

#[test]
fn the_list_before_publishing_keeps_each_items_tick_and_its_note() {
    let (_, parts) = read(&guide());
    let list = parts.checklist.map(|list| (list.index, list.items));
    assert_eq!(
        list,
        Some((
            10,
            vec![
                ToDo {
                    text: "¿Algún diálogo dice lo que ya muestra la escena?".to_owned(),
                    note: Some("Comprobar lo marca en amarillo.".to_owned()),
                    checked: Some(true),
                },
                ToDo {
                    text: "¿La parte acaba en lo que cambia?".to_owned(),
                    note: None,
                    checked: Some(false),
                },
                ToDo {
                    text: "Léela en voz alta una vez".to_owned(),
                    note: None,
                    checked: Some(false),
                },
            ]
        ))
    );
}

#[test]
fn what_is_settled_has_its_days_and_the_rest_are_notes() {
    let (_, parts) = read(&guide());
    let settled: Vec<_> = parts
        .settled
        .iter()
        .map(|item| {
            (
                item.index,
                item.title.as_str(),
                item.text.as_str(),
                item.from,
                item.to,
            )
        })
        .collect();
    assert_eq!(
        settled,
        [
            (
                12,
                "Una sola cabeza por parte",
                "Sin avisos en las últimas partes.",
                Some(day(None, 10, 2)),
                Some(day(None, 11, 20))
            ),
            (
                13,
                "Menos adverbios en -mente",
                "",
                None,
                Some(day(None, 9, 15))
            ),
        ]
    );
    assert_eq!(parts.notes, [1, 7, 14, 15]);
}

#[test]
fn settling_moves_only_its_paragraphs_to_the_top_of_what_is_settled_with_the_days() {
    let source = guide();
    let (document, parts) = read(&source);
    let today = day(Some(2026), 12, 19);
    let settled = settle(&document, &parts, 2, &words(), today).unwrap_or_default();
    let moved = AHORA.replace(
        "(desde el 24 de noviembre)",
        "(asentado del 24 de noviembre al 19 de diciembre de 2026)",
    );
    let wanted = source.replace(AHORA, "").replace(
        "## Lo que ya tienes\n\n",
        &format!("## Lo que ya tienes\n\n{moved}"),
    );
    assert_eq!(settled, wanted);
    let (_, after) = read(&settled);
    assert_eq!(after.now.len(), 1);
    assert_eq!(after.settled[0].title, "Subtexto en el diálogo");
    assert_eq!(after.settled[0].from, Some(day(None, 11, 24)));
    assert_eq!(after.settled[0].to, Some(today));
    // The note under «Ahora» moved up three blocks; the rest kept their places.
    assert_eq!(after.notes, [1, 4, 14, 15]);
}

#[test]
fn settling_with_no_heading_for_it_writes_one_at_the_end_and_a_day_after_the_name() {
    let source = "## Ahora\n\n**Cerrar antes.** Cortar antes.\n\n_Anotado el 2 de diciembre_\n\nOtra cosa.\n";
    let (document, parts) = read(source);
    let settled =
        settle(&document, &parts, 1, &words(), day(Some(2026), 12, 19)).unwrap_or_default();
    assert_eq!(
        settled,
        "## Ahora\n\nOtra cosa.\n\n## Lo que ya tienes\n\n**Cerrar antes (asentado del 2 de diciembre al 19 de diciembre de 2026).** Cortar antes.\n\n_Anotado el 2 de diciembre_\n"
    );
    assert_eq!(
        settle(&document, &parts, 3, &words(), day(Some(2026), 12, 19)),
        Err(ViewEditError::NoBlock(3))
    );
}

#[test]
fn ticking_an_item_changes_only_the_character_in_its_box() {
    let source = guide();
    let (document, _) = read(&source);
    let ticked = toggle_task(&document, 10, 1, true).unwrap_or_default();
    assert_eq!(ticked, source.replace("- [ ] ¿La parte", "- [x] ¿La parte"));
    let unticked = toggle_task(&document, 10, 0, false).unwrap_or_default();
    assert_eq!(unticked, source.replace("- [x] ¿Algún", "- [ ] ¿Algún"));
    assert_eq!(
        toggle_task(&document, 10, 3, true),
        Err(ViewEditError::NoTask(10))
    );
    assert_eq!(
        toggle_task(&document, 2, 0, true),
        Err(ViewEditError::NoTask(2))
    );
}

#[test]
fn the_trace_counts_the_last_parts_whose_log_names_what_is_practised() {
    let entries = [
        "2026-12-11\nSubtexto: dos escenas.\n".to_owned(),
        "2026-12-01\nCerrar antes.\n".to_owned(),
        "2026-11-25\nTrabajó el subtexto en el dialogo.\n".to_owned(),
    ];
    let worked = |title: &str, window: usize| {
        practice_trace(&entries, title, window).map(|trace| {
            let marks: Vec<bool> = trace.marks.iter().map(|mark| mark.worked).collect();
            (marks, trace.worked())
        })
    };
    assert_eq!(
        worked("Subtexto en el diálogo", 9),
        Some((vec![true, false, false], 1)),
        "the name is found without case or accents"
    );
    assert_eq!(worked("Subtexto", 9), Some((vec![true, false, true], 2)));
    assert_eq!(worked("Subtexto", 2), Some((vec![false, true], 1)));
    assert_eq!(worked("Ritmo", 9), None);
    assert_eq!(practice_trace(&[], "Subtexto", 9), None);
}

#[test]
fn each_mark_of_the_trace_says_which_entry_it_is_and_what_it_notes() {
    let entries = [
        "2026-12-11\n\nSubtexto en el diálogo:\ndos escenas.\n\nOtro párrafo.\n".to_owned(),
        "| 3 (I) | Cerrar antes | |".to_owned(),
        "2026-11-25\n".to_owned(),
    ];
    let marks: Vec<(String, String)> = practice_trace(&entries, "Subtexto", 9)
        .map(|trace| trace.marks)
        .unwrap_or_default()
        .into_iter()
        .map(|mark| (mark.title, mark.note))
        .collect();
    assert_eq!(
        marks,
        [
            ("2026-11-25".to_owned(), String::new()),
            ("3 (I)".to_owned(), "Cerrar antes".to_owned()),
            (
                "2026-12-11".to_owned(),
                "Subtexto en el diálogo: dos escenas.".to_owned()
            ),
        ]
    );
}

#[test]
fn the_log_is_read_newest_first_from_its_entries_or_the_guides_own_table() {
    let log = "---\ntype: Practice\n---\n\n# Bitácora\n\n## 2026-11-02\n\nAntes.\n\n## 2026-12-11\n\nDespués.\n";
    assert_eq!(
        log_entries(log),
        ["2026-12-11\n\nDespués.\n", "2026-11-02\n\nAntes.\n\n"]
    );
    let guide = "## Bitácora de práctica\n\n| Parte | Herramienta |\n| --- | --- |\n| 1 (I) | Subtexto |\n| 2 (I) | Cerrar antes |\n\n## Otra\n\n| A | B |\n| --- | --- |\n| x | y |\n";
    assert_eq!(
        table_entries(guide, &list("bitácora de práctica")),
        ["| 2 (I) | Cerrar antes |", "| 1 (I) | Subtexto |"]
    );
}

#[test]
fn a_heading_inside_code_that_shows_a_shorter_fence_is_no_entry_of_the_log() {
    let log = "````\n```\n## Dentro\n````\n\n## 2026-12-11\n\nDespués.\n";
    assert_eq!(log_entries(log), ["2026-12-11\n\nDespués.\n"]);
}
