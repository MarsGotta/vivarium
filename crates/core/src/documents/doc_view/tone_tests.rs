//! The Tono's view: its dials and their marker, its heads and their examples, and its two lists (DocTono). Invented text.

use super::tests::words;
use super::*;
use crate::language::mentions::MentionNames;
use crate::text::document::Document;

const TONE: &str = "---\ntype: Tone\n---\n\n# Cómo suena la obra\n\nUna nota que la vista no reconoce.\n\n**Distancia (3 de 10).** Pegada a quien mira. Nunca sabe más que ella.\n\n**Ritmo.** Va deprisa en las peleas (7 de 10) y se para en los silencios.\n\n**Humor.** Seco, y nunca en el clímax.\n\n## Cómo narra cada cabeza\n\n**Nora.** Lo apunta todo. Frases largas cuando se justifica.\n\n**Ejemplo.** «Lo había leído dos veces. Eso no lo hacía cierto.»\n\n**Iris.** Va directa. El humor le sirve para no contestar.\n\n**Theo.** Calla lo que sabe.\n\n**Sí**\n\n- Detalles concretos del puerto\n- Cortar justo después de lo que cambia\n\n**Nunca**\n\n- Comillas rectas en los diálogos\n- Nada de «de repente»\n- Escenas de secundarios a solas\n";

fn names() -> MentionNames {
    MentionNames::new([("nora", "Nora"), ("iris", "Iris"), ("theo", "Theo")])
}

fn parts(source: &str, told: &[&str]) -> (Document, Vec<ViewBlock>, ToneParts) {
    let document = Document::parse(source.to_owned());
    let blocks = view_blocks(&document, &words(), &names());
    let told: Vec<String> = told.iter().map(|root| (*root).to_owned()).collect();
    let parts = tone_parts(&document, &blocks, &words(), &told);
    (document, blocks, parts)
}

fn text(runs: &[crate::text::inline::Run]) -> String {
    runs.iter().map(|run| run.text.as_str()).collect()
}

#[test]
fn a_dial_reads_its_position_from_the_marker_in_its_own_paragraph() {
    let (_, _, parts) = parts(TONE, &["nora", "iris"]);
    let read: Vec<_> = parts
        .dials
        .iter()
        .map(|dial| (dial.index, dial.value, text(&dial.text)))
        .collect();
    assert_eq!(
        read,
        [
            (
                Some(2),
                Some(3),
                "Pegada a quien mira. Nunca sabe más que ella.".to_owned()
            ),
            (None, None, String::new()),
            (
                Some(3),
                Some(7),
                "Va deprisa en las peleas y se para en los silencios.".to_owned()
            ),
            (Some(4), None, "Seco, y nunca en el clímax.".to_owned()),
        ]
    );
}

#[test]
fn a_marker_outside_the_scale_or_with_other_words_is_no_position() {
    let (_, _, parts) = parts(
        "**Distancia (11 de 10).** Lejos.\n\n**Humor (2 de 5).** Poco.\n",
        &[],
    );
    assert_eq!(parts.dials[0].value, None);
    assert_eq!(parts.dials[3].value, None);
    let (_, _, lowest) = self::parts("**Ritmo (0 de 10).** Quieto.\n", &[]);
    assert!(lowest.dials.iter().any(|dial| dial.value == Some(0)));
}

#[test]
fn moving_a_dial_rewrites_only_the_number_of_its_marker() {
    let (document, _, _) = parts(TONE, &[]);
    let moved = set_dial(&document, 2, 8, &words()).unwrap_or_default();
    assert_eq!(
        moved,
        TONE.replace("**Distancia (3 de 10).**", "**Distancia (8 de 10).**")
    );
    let in_body = set_dial(&document, 3, 10, &words()).unwrap_or_default();
    assert_eq!(
        in_body,
        TONE.replace("peleas (7 de 10)", "peleas (10 de 10)")
    );
}

#[test]
fn a_dial_with_no_marker_gets_one_after_its_name() {
    let (document, _, _) = parts(TONE, &[]);
    let added = set_dial(&document, 4, 2, &words()).unwrap_or_default();
    assert_eq!(
        added,
        TONE.replace("**Humor.** Seco", "**Humor (2 de 10).** Seco")
    );
    let point_outside = Document::parse("**Humor**. Seco.\n".to_owned());
    assert_eq!(
        set_dial(&point_outside, 0, 5, &words()).unwrap_or_default(),
        "**Humor (5 de 10)**. Seco.\n"
    );
}

#[test]
fn a_dial_past_its_scale_or_a_paragraph_with_no_name_is_refused() {
    let (document, _, _) = parts(TONE, &[]);
    assert_eq!(
        set_dial(&document, 2, 11, &words()),
        Err(ViewEditError::OutOfScale(11))
    );
    assert_eq!(
        set_dial(&document, 1, 4, &words()),
        Err(ViewEditError::NoLead(1))
    );
    assert_eq!(
        set_dial(&document, 0, 4, &words()),
        Err(ViewEditError::NotAParagraph(0))
    );
}

#[test]
fn a_head_is_the_paragraph_of_a_root_that_tells_the_work_with_its_example_after_it() {
    let (_, _, parts) = parts(TONE, &["nora", "iris"]);
    let heads: Vec<_> = parts
        .heads
        .iter()
        .map(|head| {
            (
                head.index,
                head.root.as_str(),
                head.name.as_str(),
                head.lines.clone(),
                head.example,
                head.example_text.clone(),
            )
        })
        .collect();
    assert_eq!(
        heads,
        [
            (
                6,
                "nora",
                "Nora",
                vec![
                    "Lo apunta todo.".to_owned(),
                    "Frases largas cuando se justifica.".to_owned()
                ],
                Some(7),
                Some("«Lo había leído dos veces. Eso no lo hacía cierto.»".to_owned())
            ),
            (
                8,
                "iris",
                "Iris",
                vec![
                    "Va directa.".to_owned(),
                    "El humor le sirve para no contestar.".to_owned()
                ],
                None,
                None
            ),
        ]
    );
    // Theo tells nothing of the work: his paragraph is a note.
    assert!(parts.notes.contains(&9));
}

#[test]
fn an_example_is_one_paragraph_led_by_the_kits_word_or_all_a_quote() {
    let words = words();
    assert!(is_example("**Ejemplo.** Abrió. Cerró.", &words));
    assert!(is_example("«Abrió. Cerró. Volvió a abrir.»", &words));
    assert!(is_example("**Por ejemplo:** —¿Y a ti qué?", &words));
    assert!(!is_example("Abrió. Cerró.", &words));
    assert!(!is_example("**Ejemplo.** Abrió.\n\nCerró.", &words));
    assert!(!is_example("**Ejemplo.**", &words));
    assert!(!is_example("- **Ejemplo.** Abrió.", &words));
}

#[test]
fn the_two_lists_are_read_under_their_names_and_the_rest_are_notes() {
    let (_, _, parts) = parts(TONE, &["nora", "iris"]);
    let yes = parts.yes.clone().map(|list| list.items).unwrap_or_default();
    let never = parts
        .never
        .clone()
        .map(|list| list.items)
        .unwrap_or_default();
    assert_eq!(
        yes,
        [
            "Detalles concretos del puerto",
            "Cortar justo después de lo que cambia"
        ]
    );
    assert_eq!(
        never,
        [
            "Comillas rectas en los diálogos",
            "Nada de «de repente»",
            "Escenas de secundarios a solas"
        ]
    );
    // The title and the note stay, and Theo's paragraph with the heading it was written under.
    assert_eq!(parts.notes, [0, 1, 5, 9]);
}

#[test]
fn a_never_rule_maps_to_the_check_it_names_or_the_word_it_quotes() {
    let words = words();
    assert_eq!(
        never_rule("Comillas rectas en los diálogos", &words),
        Some(NeverRule::Quotes)
    );
    assert_eq!(
        never_rule("Diálogos con GUIONES en vez de raya", &words),
        Some(NeverRule::Dash)
    );
    assert_eq!(
        never_rule("Nada de «de repente»", &words),
        Some(NeverRule::Term("de repente".to_owned()))
    );
    assert_eq!(never_rule("Escenas de secundarios a solas", &words), None);
}
