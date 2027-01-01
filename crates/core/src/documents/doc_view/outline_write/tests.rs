use std::collections::BTreeMap;

use super::*;
use crate::documents::doc_view::{OutlineWords, view_blocks};
use crate::language::mentions::MentionNames;

fn words() -> ViewWords {
    let list = |text: &str| text.split('|').map(str::to_owned).collect::<Vec<_>>();
    ViewWords {
        of: "de".to_owned(),
        months: list(
            "enero|febrero|marzo|abril|mayo|junio|julio|agosto|septiembre|octubre|noviembre|diciembre",
        ),
        outline: OutlineWords {
            when: String::new(),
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
fn a_thread_joins_its_list_and_leaves_the_next_heading_its_mark() {
    let marks = [("Episodio 1".to_owned(), 1)];
    let source =
        "## Hilos\n\n- **La marea.** Episodio 1: asoma.\n\n<!-- vivarium: only-me -->\n## Notas\n";
    let next = write_thread(source, &blocks_of(source), &words(), "El faro", &marks);
    assert_eq!(
        next,
        Some(source.replace("asoma.\n", "asoma.\n- **El faro.** Episodio 1: asoma.\n"))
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

/// A heading the editor keeps as it is, and one with a rule written right under it.
const HEADINGS_AFTER: [&str; 2] = ["## Fin ##", "## Fin\n---"];

#[test]
fn a_heading_the_editor_does_not_model_still_ends_the_section_above_it() {
    for fin in HEADINGS_AFTER {
        for eol in ["\n", "\r\n"] {
            let source =
                format!("## A\n\nDe A.\n\n## B\n\nDe B.\n\n{fin}\n\nIgual.\n").replace('\n', eol);
            let (a, b) = (index_of(&source, "## A"), index_of(&source, "## B"));
            let swapped = format!("## B\n\nDe B.\n\n## A\n\nDe A.\n\n{fin}\n\nIgual.\n");
            assert_eq!(
                swap_sections(&source, a, b),
                Some(swapped.replace('\n', eol)),
                "{source:?}"
            );
        }
    }
}

#[test]
fn a_station_emptied_before_an_unmodelled_heading_goes_and_leaves_that_section_whole() {
    for fin in HEADINGS_AFTER {
        let source = format!("## A\n\nDe A.\n\n## B\n\n{fin}\n\nIgual.\n");
        assert_eq!(
            remove_bare_heading(&source, index_of(&source, "## B")),
            Some(format!("## A\n\nDe A.\n\n{fin}\n\nIgual.\n")),
            "{source:?}"
        );
    }
}

#[test]
fn a_hashtag_or_indented_code_ends_no_section() {
    for held in ["#marea ##", "    ## código"] {
        let source = format!("## A\n\n{held}\n\n## B\n\nDe B.\n");
        let (a, b) = (index_of(&source, "## A"), index_of(&source, "## B"));
        assert_eq!(
            swap_sections(&source, a, b),
            Some(format!("## B\n\nDe B.\n\n## A\n\n{held}\n")),
            "{source:?}"
        );
    }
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

#[test]
fn a_paragraph_added_after_code_left_open_is_not_code() {
    assert_eq!(
        insert_block("Uno.\n\n```\nabierto\n", None, "Dos."),
        "Uno.\n\n```\nabierto\n```\n\nDos.\n"
    );
}

const KEPT: &str = "<!-- vivarium: only-me -->";
const SENT: &str = "<!-- vivarium: goes-out -->";

/// What a text sends out, line by line and in no order.
fn goes_out(source: &str) -> Vec<String> {
    let copy = Document::parse(source.to_owned()).publishing_copy();
    let mut lines: Vec<String> = copy
        .plain
        .lines()
        .map(|line| line.trim().to_owned())
        .filter(|line| !line.is_empty())
        .collect();
    lines.sort();
    lines
}

#[test]
fn a_moved_paragraph_takes_its_mark_and_lands_where_it_was_sent() {
    let source = format!("{KEPT}\nUno.\n\nDos.\n\nTres.\n");
    assert_eq!(
        move_block(&source, 1, 2),
        Some(format!("Dos.\n\n{KEPT}\nUno.\n\nTres.\n"))
    );
    let source = format!("Cero.\n\nUno.\n\nDos.\n\n{KEPT}\nTres.\n");
    assert_eq!(
        move_block(&source, 4, 0),
        Some(format!("Cero.\n\n{KEPT}\nTres.\n\nUno.\n\nDos.\n"))
    );
    let neighbour = format!("{KEPT}\nq1 q2.\n\n### q3\n\n{KEPT}\n\n# q4\n");
    assert_eq!(
        move_block(&neighbour, 1, 2),
        Some(format!("### q3\n\n{KEPT}\nq1 q2.\n\n{KEPT}\n\n# q4\n"))
    );
}

#[test]
fn a_paragraph_sent_after_its_own_mark_or_right_before_it_stays() {
    let source = format!("Cero.\n\n{KEPT}\n\nUno.\n");
    for after in [0, 1, 2] {
        assert_eq!(move_block(&source, 2, after), Some(source.clone()));
    }
}

#[test]
fn a_paragraph_sent_after_the_mark_of_another_goes_above_it() {
    let source = format!("Uno.\n\n{KEPT}\nDos.\n\nTres.\n");
    assert_eq!(
        move_block(&source, 3, 1),
        Some(format!("Uno.\n\nTres.\n\n{KEPT}\nDos.\n"))
    );
}

#[test]
fn every_mark_that_waits_for_a_paragraph_moves_with_it() {
    let source = format!("{KEPT}\n\n{SENT}\nUno.\n\nDos.\n");
    assert_eq!(
        move_block(&source, 2, 3),
        Some(format!("Dos.\n\n{KEPT}\n\n{SENT}\nUno.\n"))
    );
}

#[test]
fn what_a_mark_runs_on_to_stays_back_when_a_block_is_put_in_the_middle() {
    let source = format!("{KEPT}\nUno.\n# Dos\n");
    let added = insert_block(&source, Some(1), "Llega.");
    assert_eq!(added, format!("{KEPT}\nUno.\n\nLlega.\n\n{KEPT}\n# Dos\n"));
    assert_eq!(goes_out(&added), ["Llega."]);
}

#[test]
fn a_section_takes_the_mark_over_its_heading_with_it() {
    let source = format!("{KEPT}\n## A\n\nUno.\n\n## B\n\nDos.\n");
    assert_eq!(
        swap_sections(&source, 1, 3),
        Some(format!("## B\n\nDos.\n\n{KEPT}\n## A\n\nUno.\n"))
    );
}

#[test]
fn a_mark_left_waiting_at_the_end_of_a_section_stays_where_it_was() {
    let source = format!("## A\n\nUno.\n\n{KEPT}\n## B\n\nDos.\n\n{SENT}\n");
    assert_eq!(
        swap_sections(&source, 0, 3),
        Some(format!("{KEPT}\n## B\n\nDos.\n\n## A\n\nUno.\n\n{SENT}\n"))
    );
}

#[test]
fn a_block_added_at_the_end_does_not_take_a_mark_left_waiting_there() {
    let source = format!("Uno.\n\n{KEPT}\n");
    assert_eq!(
        insert_block(&source, None, "Dos."),
        format!("Uno.\n\nDos.\n\n{KEPT}\n")
    );
    assert_eq!(
        insert_block(&format!("{KEPT}\n"), None, "Dos."),
        format!("Dos.\n\n{KEPT}\n")
    );
}

/// Numbers that look random and are the same on every run.
struct Dice(u64);

impl Dice {
    fn below(&mut self, sides: u64) -> u64 {
        self.0 = self
            .0
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        (self.0 >> 33) % sides
    }
}

/// Paragraphs, headings and lists of tasks, some of them under a mark, some written right under one another.
fn made_at_random(dice: &mut Dice, gluing: bool) -> String {
    let mut source = String::new();
    for n in 0..2 + dice.below(5) {
        let marks = [0, 0, 0, 1, 1, 2][dice.below(6) as usize];
        for _ in 0..marks {
            source.push_str([KEPT, SENT][dice.below(2) as usize]);
            source.push_str(["\n", "\n\n"][dice.below(2) as usize]);
        }
        let kind = dice.below(6);
        source.push_str(&match kind {
            0 => format!("## h{n}"),
            1 => format!("- [ ] t{n}"),
            _ => format!("u{n}."),
        });
        // Under a marked block the copy also keeps back a line written right below it, though it is a block of its
        // own: what stands under a mark is left apart here.
        let glued = gluing && dice.below(4) == 0 && marks == 0;
        source.push_str(if glued { "\n" } else { "\n\n" });
    }
    if dice.below(4) == 0 {
        source.push_str(&format!("{}\n", [KEPT, SENT][dice.below(2) as usize]));
    }
    source
}

#[test]
fn no_move_changes_what_goes_out() {
    let mut dice = Dice(1);
    for _ in 0..200 {
        let source = made_at_random(&mut dice, true);
        let count = Document::parse(source.clone()).blocks().len();
        for (index, after) in (0..count).flat_map(|a| (0..count).map(move |b| (a, b))) {
            let Some(moved) = move_block(&source, index, after) else {
                continue;
            };
            let case = format!("{source:?}: {index} after {after} gives {moved:?}");
            assert_eq!(goes_out(&moved), goes_out(&source), "{case}");
            assert_eq!(Document::parse(moved).blocks().len(), count, "{case}");
        }
    }
}

#[test]
fn no_change_of_two_sections_changes_what_goes_out() {
    let mut dice = Dice(2);
    for _ in 0..200 {
        let source = made_at_random(&mut dice, false);
        let count = Document::parse(source.clone()).blocks().len();
        for (first, second) in (0..count).flat_map(|a| (a + 1..count).map(move |b| (a, b))) {
            let Some(swapped) = swap_sections(&source, first, second) else {
                continue;
            };
            let case = format!("{source:?}: {first} and {second} give {swapped:?}");
            assert_eq!(goes_out(&swapped), goes_out(&source), "{case}");
            assert_eq!(Document::parse(swapped).blocks().len(), count, "{case}");
        }
    }
}

#[test]
fn a_paragraph_said_anew_keeps_the_marks_of_what_stays() {
    let told = "Nora sube al *faro* con [Iris](/roots/characters/iris.md) y **nadie** más.";
    let written = format!("## Episodio 2\n\n{told}\n\nOtra *cosa*.\n");
    for source in [written.clone(), written.replace('\n', "\r\n")] {
        let index = index_of(&source, "Nora sube");
        let said = |words: &str| reword_block(&source, index, words).unwrap_or_default();
        let shown = "Nora sube al faro con Iris y nadie más.";
        assert_eq!(said(shown), source);
        for (words, from, to) in [
            (format!("Hoy {shown}"), "Nora sube", "Hoy Nora sube"),
            (
                shown.replace("y nadie", "y casi nadie"),
                "y **",
                "y casi **",
            ),
            (format!("{shown} Nunca."), "más.", "más. Nunca."),
            (shown.replace("faro", "faros"), "*faro*", "*faros*"),
            (shown.replace("Iris", "Irisa"), "[Iris]", "[Irisa]"),
            (shown.replace("nadie", "nadies"), "**nadie**", "**nadies**"),
        ] {
            assert_eq!(said(&words), source.replace(from, to), "{words}");
        }
        assert_eq!(
            said("La marea baja."),
            source.replace(told, "La marea baja.")
        );
    }
}

#[test]
fn signs_typed_in_a_field_are_text_and_not_marks() {
    let source = "## Episodio 2\n\nLa marea baja.\n";
    for words in ["La *marea* baja.", "La [marea](baja).", "- La marea baja."] {
        let written = reword_block(source, 1, words).unwrap_or_default();
        assert_eq!(blocks_of(&written)[1].text, words, "{written}");
        assert_eq!(blocks_of(&written).len(), 2, "{written}");
    }
}

#[test]
fn a_heading_said_anew_keeps_its_level_and_its_marks() {
    let written = "### Episodio 2 · *El pregón*\n\nLa marea baja.\n";
    for source in [written.to_owned(), written.replace('\n', "\r\n")] {
        let next = reword_block(&source, 0, "Episodio 2 · El pregón mayor").unwrap_or_default();
        assert_eq!(next, source.replace("*El pregón*", "*El pregón mayor*"));
    }
}

/// A field shows no links: what is said over one must not come out linked to the root the old words named.
#[test]
fn a_link_that_loses_a_letter_is_not_carried_to_the_new_words() {
    let nora = "[Nora](/roots/characters/nora.md)";
    let iris = "[Iris](/roots/characters/iris.md)";
    for (told, words, kept) in [
        (format!("{nora} sube al faro."), "Iris sube al faro.", None),
        (format!("{nora} sube al faro."), "Lena sube al faro.", None),
        (
            format!("{nora} sube al faro."),
            "Hoy Nora sube al faro.",
            Some(format!("Hoy {nora} sube al faro.")),
        ),
        (format!("Hoy {nora} sube."), "Hoy Lena sube.", None),
        (format!("{iris} vuelve."), "Nora se va.", None),
        // A label in two styles is one link: what its first half kept does not hold it.
        (
            "[*No*ra](/roots/characters/nora.md) sube.".to_owned(),
            "Noel sube.",
            Some("*Noel* sube.".to_owned()),
        ),
    ] {
        let written = format!("## Episodio 2\n\n{told}\n");
        let wanted = written.replace(&told, kept.as_deref().unwrap_or(words));
        for eol in ["\n", "\r\n"] {
            let source = written.replace('\n', eol);
            let said = reword_block(&source, 1, words);
            assert_eq!(said, Some(wanted.replace('\n', eol)), "{told} -> {words}");
        }
    }
}
