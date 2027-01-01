//! What the plan reads in names, lists and the sections of a cast file.

use super::bible::label_root;
use super::relations::{Listed, guess_pair, listed_characters, one_character};
use super::{BibleItem, Said};
use crate::bring_in::migration::record::Record;
use crate::bring_in::migration::view::BibleKind;
use crate::kit;

fn known() -> Vec<Vec<String>> {
    vec![
        vec!["aida barnes".to_owned(), "aida".to_owned()],
        vec!["edith zapater".to_owned()],
        vec!["stuart maxwell".to_owned()],
        vec!["trent flores".to_owned()],
        vec!["lev atkinson".to_owned()],
        vec!["lev vidal".to_owned()],
    ]
}

#[test]
fn a_list_of_known_characters_is_a_pair_or_a_group_and_never_one_person() {
    let known = known();
    assert!(matches!(
        listed_characters("Stuart y Trent", &known),
        Some(Listed::Pair(first, second)) if first == "Stuart" && second == "Trent"
    ));
    assert!(matches!(
        listed_characters("Aida e Edith", &known),
        Some(Listed::Pair(..))
    ));
    assert!(matches!(
        listed_characters("Stuart, Trent y Aida", &known),
        Some(Listed::Group)
    ));
    // Some of the names are nobody the folder knows: still a group of the ones it knows.
    assert!(matches!(
        listed_characters("Aida, Edith, Bella y Odette", &known),
        Some(Listed::Group)
    ));
    // One character, one name, a name that means two, and a name no character answers to.
    assert!(listed_characters("Aida y Aida Barnes", &known).is_none());
    assert!(listed_characters("El pueblo", &known).is_none());
    assert!(listed_characters("Lev y Aida", &known).is_none());
    assert!(listed_characters("Edith", &known).is_none());
}

#[test]
fn a_name_stands_for_a_character_by_its_whole_name_or_by_its_first_name_alone() {
    let known = known();
    assert_eq!(one_character("Edith Zapater", &known), Some(1));
    assert_eq!(one_character("Edith", &known), Some(1));
    assert_eq!(one_character("aida", &known), Some(0));
    // Two characters are called Lev: the first name alone says nobody.
    assert_eq!(one_character("Lev", &known), None);
    assert_eq!(one_character("Lev Atkinson", &known), Some(4));
    assert_eq!(one_character("Greta", &known), None);
}

fn item(title: &str) -> BibleItem {
    BibleItem {
        id: format!("bible:{title}"),
        file: "biblia/x.md".to_owned(),
        title: title.to_owned(),
        kind: BibleKind::Character,
        body: None,
        section: true,
        between: Vec::new(),
        know: Vec::new(),
        not_know: Vec::new(),
        aliases: Vec::new(),
        bonds: Vec::new(),
        row: None,
        said: Said::Default,
        root: None,
        fallback: None,
    }
}

#[test]
fn a_pair_of_known_characters_is_a_relationship_and_nothing_else_is() {
    let known = known();
    let record = Record::default();
    let mut pair = item("Stuart Maxwell y Trent Flores");
    guess_pair(&mut pair, &record, &known);
    assert_eq!(pair.kind, BibleKind::Relationship);
    assert_eq!(pair.between, ["Stuart Maxwell", "Trent Flores"]);
    assert_eq!(pair.said, Said::Guess);
    let mut short = item("Stuart y Trent");
    guess_pair(&mut short, &record, &known);
    assert_eq!(short.kind, BibleKind::Relationship);
    // Someone the folder does not know, two people called alike, or the same person twice.
    for title in [
        "Aida y su madre",
        "Lev y Aida",
        "Aida y Aida Barnes",
        "Los adultos",
    ] {
        let mut other = item(title);
        guess_pair(&mut other, &record, &known);
        assert_eq!(other.kind, BibleKind::Character, "{title}");
    }
}

#[test]
fn a_label_and_the_authors_choice_win_over_the_guess() {
    let known = known();
    let mut labelled = item("Stuart y Trent");
    labelled.said = Said::Label;
    guess_pair(&mut labelled, &Record::default(), &known);
    assert_eq!(labelled.kind, BibleKind::Character);
    let mut chosen = item("Stuart y Trent");
    let mut record = Record::default();
    record.set_kind(&chosen.id, BibleKind::Character);
    guess_pair(&mut chosen, &record, &known);
    assert_eq!(chosen.kind, BibleKind::Character);
}

#[test]
fn a_label_asks_for_the_type_its_kit_declares_and_says_so_when_it_has_none() {
    let narrative = kit::kit_data("long-form-narrative").map(|data| &data.kit);
    let poetry = kit::kit_data("poetry").map(|data| &data.kit);
    let (Some(narrative), Some(poetry)) = (narrative, poetry) else {
        return;
    };
    assert_eq!(
        label_root("arco", narrative),
        (Some("Arc".to_owned()), None)
    );
    assert_eq!(
        label_root("motivo", narrative),
        (Some("Motif".to_owned()), None)
    );
    assert_eq!(
        label_root("grupo", narrative),
        (Some("Group".to_owned()), None)
    );
    assert_eq!(
        label_root("Motivo", poetry),
        (Some("Motif".to_owned()), None)
    );
    // A kit that declares no group says so, and the root comes in as a reference.
    assert_eq!(
        label_root("grupo", poetry),
        (None, Some("Grupo".to_owned()))
    );
    assert_eq!(label_root("personaje", poetry), (None, None));
}
