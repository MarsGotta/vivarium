use unicode_normalization::UnicodeNormalization;

use super::*;
use crate::base::offsets::TextOffsets;

/// The words of `text` that `asked` marks.
fn marked(asked: &str, text: &str) -> Vec<String> {
    let findable = Findable::new(text.to_owned());
    Phrase::parse(asked).map_or_else(Vec::new, |phrase| {
        let matches = findable.matches(&phrase);
        matches.into_iter().map(|at| text[at].to_owned()).collect()
    })
}

#[test]
fn words_are_whole() {
    assert_eq!(marked("barca", "La barca y las barcas."), ["barca"]);
    assert!(marked("barcas", "La barca.").is_empty());
    assert!(marked("mar", "La marea sube.").is_empty());
}

#[test]
fn capitals_accents_and_diaeresis_do_not_matter_but_the_enye_does() {
    assert_eq!(marked("CORAZON", "Mi corazón."), ["corazón"]);
    assert_eq!(marked("cafe", "Café frío."), ["Café"]);
    assert_eq!(marked("pingüino", "Un pinguino."), ["pinguino"]);
    assert_eq!(marked("pinguino", "Un PINGÜINO."), ["PINGÜINO"]);
    assert!(marked("penas", "Entre peñas.").is_empty());
    assert!(marked("peñas", "Las penas.").is_empty());
    assert_eq!(marked("PEÑAS", "Entre peñas."), ["peñas"]);
}

#[test]
fn composed_and_decomposed_texts_read_the_same() {
    let decomposed: String = "El corazón en las peñas".nfd().collect();
    assert_eq!(marked("corazon", &decomposed).len(), 1);
    assert_eq!(marked("peñas", &decomposed).len(), 1);
    assert!(marked("penas", &decomposed).is_empty());
    let asked: String = "peñas".nfd().collect();
    assert_eq!(marked(&asked, "Entre peñas."), ["peñas"]);
}

#[test]
fn several_words_stand_one_right_after_another_whatever_the_signs_between() {
    assert_eq!(marked("la barca", "—La barca —dijo."), ["La barca"]);
    assert_eq!(marked("sube iris", "La marea sube, Iris."), ["sube, Iris"]);
    assert!(marked("la barca", "La vieja barca.").is_empty());
    assert!(marked("barca la", "La barca.").is_empty());
    assert_eq!(marked("—¡barca!", "La barca."), ["barca"]);
}

#[test]
fn matches_that_overlap_are_marked_once() {
    assert_eq!(marked("ya ya", "Ya, ya, ya."), ["Ya, ya, ya"]);
    assert_eq!(marked("ya", "Ya, ya.").len(), 2);
}

#[test]
fn nothing_to_look_for_is_no_phrase() {
    for empty in ["", "  ", "—¿?", "«»"] {
        assert_eq!(Phrase::parse(empty), None, "{empty}");
    }
}

#[test]
fn a_row_is_a_sentence_with_every_match_in_it() {
    let text = "Nora miró la barca, la otra barca. Iris no. ¿La barca? —preguntó Theo.";
    let findable = Findable::new(text.to_owned());
    let rows = Phrase::parse("barca").map_or_else(Vec::new, |phrase| findable.find(&phrase));
    let shown: Vec<&str> = rows.iter().map(|row| &text[row.at.clone()]).collect();
    assert_eq!(
        shown,
        [
            "Nora miró la barca, la otra barca.",
            "¿La barca? —preguntó Theo."
        ]
    );
    assert_eq!(rows[0].matches.len(), 2);
    assert_eq!(rows[1].sentences, 2..3);
}

#[test]
fn a_line_of_dialogue_opens_a_sentence_and_its_tag_stays_with_it() {
    let text = "Calla. —¿Vienes? —preguntó Theo. —No —dijo Nora—. Luego… —Entonces sale.";
    let findable = Findable::new(text.to_owned());
    let shown: Vec<&str> = findable
        .sentences()
        .into_iter()
        .map(|at| &text[at])
        .collect();
    assert_eq!(
        shown,
        [
            "Calla.",
            "—¿Vienes? —preguntó Theo.",
            "—No —dijo Nora—.",
            "Luego…",
            "—Entonces sale."
        ]
    );
}

#[test]
fn a_match_over_two_sentences_makes_one_row_of_both() {
    let findable = Findable::new("Llegó Nora. Iris callaba. Fin.".to_owned());
    let rows = Phrase::parse("nora iris").map_or_else(Vec::new, |phrase| findable.find(&phrase));
    assert_eq!(rows.len(), 1);
    assert_eq!(
        &findable.text()[rows[0].at.clone()],
        "Llegó Nora. Iris callaba."
    );
    assert_eq!(rows[0].sentences, 0..2);
}

#[test]
fn the_marks_convert_to_utf16_past_emoji() {
    let text = "👩‍💻 La barca 🪶 barca.";
    let offsets = TextOffsets::new(text);
    let units: Vec<u16> = text.encode_utf16().collect();
    let findable = Findable::new(text.to_owned());
    let phrase = Phrase::parse("barca");
    let found = phrase.map_or_else(Vec::new, |phrase| findable.matches(&phrase));
    assert_eq!(found.len(), 2);
    for at in found {
        let range = offsets.units_at(at.start)..offsets.units_at(at.end);
        assert_eq!(String::from_utf16_lossy(&units[range]), "barca");
    }
}

#[test]
fn only_the_words_that_say_something_are_looked_for_alone() {
    assert_eq!(
        words_alone("Red de la barca, ¡rota! la red"),
        ["red", "barca", "rota"]
    );
    assert!(words_alone("barca").is_empty());
    assert!(words_alone("de la").is_empty());
}

/// Any mix of letters with and without marks, both ways of writing them, signs and emoji: what a word of
/// the text says is found in it, and every match is the word looked for.
#[test]
fn any_word_of_a_text_is_found_where_it_stands() {
    let pieces = [
        "a", "ñ", "n\u{303}", "á", "a\u{301}", "ü", "N", " ", " ", "—", ", ", ". ", "🪶", "8", "\n",
    ];
    let mut seed = 7_u64;
    for _ in 0..3000 {
        let text: String = (0..30)
            .map(|_| {
                seed = seed.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1);
                pieces[usize::try_from(seed >> 33).unwrap_or(0) % pieces.len()]
            })
            .collect();
        let findable = Findable::new(text.clone());
        for span in word_spans(&text) {
            let word = &text[span.clone()];
            let phrase = Phrase::parse(word);
            assert!(phrase.is_some(), "no phrase for {word:?}");
            let Some(phrase) = phrase else { continue };
            let found = findable.matches(&phrase);
            let holds = |at: &Range<usize>| at.start <= span.start && span.end <= at.end;
            assert!(found.iter().any(holds), "{word:?} in {text:?}");
            for row in findable.find(&phrase) {
                assert!(
                    row.matches
                        .iter()
                        .all(|hit| { row.at.start <= hit.start && hit.end <= row.at.end })
                );
            }
        }
    }
}
