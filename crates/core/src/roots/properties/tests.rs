use super::*;

type Test = Result<(), Box<dyn std::error::Error>>;

const PART_1: &str = "../../branches/part-1.md";
const PART_3: &str = "../../branches/part-3.md";
const GONE: &str = "../../branches/gone.md";
const ORDER: [&str; 3] = [
    "branches/part-1.md",
    "branches/part-2.md",
    "branches/part-3.md",
];

fn resolve(since: &str) -> Option<String> {
    since.strip_prefix("../../").map(str::to_owned)
}

const FRONT: &str = "---\ntype: Character\ntitle: Theo\nx-vivarium-properties:\n  # his car\n  - name: Coche\n    holds: text\n    mine: kept\n    values:\n      - value: a blue van\n        source: p1\n  - name: Rumbo\n    holds: compass\n    values:\n      - value: north\n---\n";

fn since(value: &str, from: &str) -> PropertyValue {
    PropertyValue {
        since: Some(from.to_owned()),
        ..PropertyValue::of_words(value)
    }
}

fn car(front: &str) -> Vec<PropertyValue> {
    read_properties(front).remove(0).values
}

/// Where a branch stands in the order of the telling.
fn order_of(branch: &str) -> usize {
    ORDER.iter().position(|id| *id == branch).unwrap_or(0)
}

fn place(since: &str) -> Option<usize> {
    let id = resolve(since)?;
    ORDER.iter().position(|one| *one == id)
}

fn at_branch(front: &str, branch: &str) -> String {
    let values = car(front);
    let held = holding(&values, order_of(branch), place);
    held.iter().flat_map(|one| one.now.words()).collect()
}

#[test]
fn e138_a_value_that_changes_from_a_part_keeps_the_one_before() -> Test {
    let next = put_value(FRONT, "coche", &since("a grey van", PART_3)).ok_or("none")?;
    let added =
        "        source: p1\n      - value: a grey van\n        since: ../../branches/part-3.md\n";
    assert_eq!(next, FRONT.replace("        source: p1\n", added));
    let values = car(&next);
    let shown = latest(&values, |since| {
        ORDER
            .iter()
            .position(|id| resolve(since).as_deref() == Some(id))
    });
    assert_eq!(shown[0].now.words(), ["a grey van"]);
    assert_eq!(
        shown[0].before.map(PropertyValue::words),
        Some(vec!["a blue van".to_owned()])
    );
    Ok(())
}

#[test]
fn e139_each_branch_uses_what_holds_at_that_moment() -> Test {
    let next = put_value(FRONT, "Coche", &since("a grey van", PART_3)).ok_or("none")?;
    assert_eq!(at_branch(&next, ORDER[0]), "a blue van");
    assert_eq!(at_branch(&next, ORDER[1]), "a blue van");
    assert_eq!(at_branch(&next, ORDER[2]), "a grey van");
    let label = [
        Labelled {
            value: "neighbours".to_owned(),
            since: None,
        },
        Labelled {
            value: "friends".to_owned(),
            since: Some(PART_1.to_owned()),
        },
    ];
    let held = holding(&label, 1, place);
    assert_eq!(held[0].now.value, "friends");
    Ok(())
}

#[test]
fn e140_a_value_from_a_branch_that_is_gone_stays_and_holds_nowhere() -> Test {
    let next = put_value(FRONT, "Coche", &since("a red van", GONE)).ok_or("none")?;
    assert_eq!(at_branch(&next, ORDER[2]), "a blue van");
    let values = car(&next);
    let shown = latest(&values, |_| None);
    assert_eq!(shown[0].now.since.as_deref(), Some(GONE));
    let back = replace_value(&next, "Coche", 1, &PropertyValue::of_words("a red van"));
    assert!(!back.ok_or("none")?.contains("gone.md"));
    Ok(())
}

#[test]
fn an_unknown_kind_is_text_and_is_written_back_as_it_was() -> Test {
    let read = read_properties(FRONT);
    assert_eq!(read[1].holds, Holds::Unknown("compass".to_owned()));
    let next = put_value(FRONT, "Rumbo", &PropertyValue::of_words("south")).ok_or("none")?;
    assert_eq!(next, FRONT.replace("value: north", "value: south"));
    Ok(())
}

#[test]
fn e136_a_name_is_taken_without_case_or_accents() -> Test {
    assert!(add_property(FRONT, "COCHE", &Holds::Text).is_none());
    assert!(add_property(FRONT, "Cóche", &Holds::Text).is_none());
    assert!(rename_property(FRONT, "Rumbo", "coche").is_none());
    assert!(!same_property("Año", "Ano"));
    let next = add_property(FRONT, "Where", &Holds::Root).ok_or("none")?;
    assert!(next.contains("  - name: Where\n    holds: root\n---\n"));
    assert_eq!(remove_property(&next, "where").ok_or("none")?, FRONT);
    Ok(())
}

#[test]
fn a_value_keeps_the_keys_vivarium_does_not_know() -> Test {
    let front = FRONT.replace("source: p1\n", "source: p1\n        mine: [1, 2] # hers\n");
    let mut value = car(&front).remove(0);
    value.value = Data::text("a green van");
    let next = put_value(&front, "Coche", &value).ok_or("none")?;
    assert_eq!(next, front.replace("a blue van", "a green van"));
    Ok(())
}

#[test]
fn every_kind_of_value_is_read_back_as_it_was_written() -> Test {
    let knows = PropertyValue {
        who: Some("../characters/iris.md".to_owned()),
        planned: Some(Planned {
            was: None,
            value: "knows".to_owned(),
            within: Some(PART_3.to_owned()),
        }),
        believes: Some("that: nothing is wrong".to_owned()),
        ..since("suspects", PART_1)
    };
    let many = PropertyValue::of_data(Data::List(vec![Data::text("./a.md"), Data::text("./b.md")]));
    let moment = PropertyValue {
        extra: vec![(
            "understood".to_owned(),
            Data::Map(vec![
                ("kind".to_owned(), Data::text("year")),
                ("approximate".to_owned(), Data::Bool(true)),
            ]),
        )],
        ..PropertyValue::of_words("around 1920")
    };
    let per_root = PropertyValue {
        of: Some("reader".to_owned()),
        ..PropertyValue::of_words("line one\nline two")
    };
    for (name, holds, value) in [
        ("Who", Holds::WhoKnows, knows),
        ("With", Holds::Root, many),
        ("When", Holds::Moment, moment),
        ("Each", Holds::TextPerRoot, per_root),
        (
            "Items",
            Holds::List,
            PropertyValue::of_data(Data::List(vec![Data::text("- a"), Data::text("#b")])),
        ),
        ("One", Holds::Option, PropertyValue::of_words("yes")),
    ] {
        let added = add_property(FRONT, name, &holds).ok_or("none")?;
        let next = put_value(&added, name, &value).ok_or("none")?;
        let read = read_properties(&next).pop().ok_or("none")?;
        assert_eq!((read.holds, read.values), (holds, vec![value]), "{next}");
        assert!(next.starts_with(FRONT.trim_end_matches("---\n")), "{next}");
    }
    Ok(())
}

#[test]
fn e141_two_roots_are_connected_with_a_label_and_since() -> Test {
    let first = Labelled {
        value: "avoid each other".to_owned(),
        since: None,
    };
    let next = connect(FRONT, "./iris.md", &first).ok_or("none")?;
    assert!(next.contains("x-vivarium-connections:\n  - with: ./iris.md\n    labels:\n      - value: avoid each other\n"), "{next}");
    let later = Labelled {
        value: "talk".to_owned(),
        since: Some(PART_3.to_owned()),
    };
    let next = connect(&next, "./iris.md", &later).ok_or("none")?;
    assert_eq!(read_connections(&next)[0].labels, [first, later]);
    assert!(
        disconnect(&next, "./iris.md")
            .ok_or("none")?
            .contains("x-vivarium-connections: []")
    );
    Ok(())
}

#[test]
fn a_plain_label_is_read_and_becomes_a_list_only_when_it_changes_from_a_branch() -> Test {
    let front = "---\ntype: Relationship\nx-vivarium-label: neighbours # so far\n---\n";
    assert_eq!(read_label(front)[0].value, "neighbours");
    let later = Labelled {
        value: "friends".to_owned(),
        since: Some(PART_1.to_owned()),
    };
    let next = put_label(front, &later).ok_or("none")?;
    assert_eq!(read_label(&next).len(), 2);
    assert_eq!(read_label(&next)[0].value, "neighbours");
    Ok(())
}

#[test]
fn an_entry_that_is_not_a_property_is_told_as_it_stands_and_stays_through_a_change() -> Test {
    let front = "---\nx-vivarium-properties:\n  - name: Rumbo\n    holds: text\n  - nombre: Muelle\n    values: [norte]\n  - solo palabras\n---\n";
    assert_eq!(
        unread_properties(front),
        ["- nombre: Muelle\n  values: [norte]", "- solo palabras"]
    );
    let added = add_property(front, "Coche", &Holds::Text).ok_or("not added")?;
    assert_eq!(unread_properties(&added), unread_properties(front));
    Ok(())
}

#[test]
fn a_list_of_properties_that_is_not_a_list_is_told_and_never_written_over() {
    let front = "---\nx-vivarium-properties: a medias\n---\n";
    assert_eq!(
        unread_properties(front),
        ["x-vivarium-properties: a medias"]
    );
    assert_eq!(add_property(front, "Coche", &Holds::Text), None);
    assert!(unread_properties("---\ntype: Place\n---\n").is_empty());
}
