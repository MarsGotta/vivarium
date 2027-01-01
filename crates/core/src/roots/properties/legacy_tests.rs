use super::*;

type Test = Result<(), Box<dyn std::error::Error>>;

fn field(key: &str, name: &str, shape: OldShape) -> OldField {
    let holds = match shape {
        OldShape::Knowers | OldShape::Unaware => Holds::WhoKnows,
        OldShape::Members => Holds::Root,
        OldShape::Uses => Holds::TextPerRoot,
        OldShape::Words => Holds::Text,
    };
    OldField {
        key: key.to_owned(),
        name: name.to_owned(),
        holds,
        shape,
    }
}

fn fields() -> Vec<OldField> {
    vec![
        field("x-vivarium-age", "Edad", OldShape::Words),
        field("x-vivarium-known-by", "Quién lo sabe", OldShape::Knowers),
        field("x-vivarium-unknown-by", "Quién lo sabe", OldShape::Unaware),
        field("x-vivarium-between", "Entre", OldShape::Members),
        field("x-vivarium-alias-used-by", "Apodos", OldShape::Uses),
    ]
}

/// Every old field, in every way it is written.
const PIECES: [&str; 9] = [
    "x-vivarium-age: 17 # a guess\n",
    "x-vivarium-age: [\"ten: or so\", 'it''s']\n",
    "x-vivarium-known-by:\n  # hers\n  - who: ../characters/iris.md\n    since: ../../branches/part-2.md\n    certainty: suspects\n    mine: kept words\n  - { who: ../characters/theo.md, since: always }\n",
    "x-vivarium-unknown-by:\n- ../characters/nora.md # not yet\n",
    "x-vivarium-between: [\"../characters/nora.md\", \"../characters/iris.md\"]\n",
    "x-vivarium-alias-used-by:\n  - who: ../characters/iris.md\n    since: ../../branches/part-1.md\n    alias: Norita\n",
    "x-vivarium-label: neighbours # so far\n",
    "x-vivarium-links:\n  - to: /roots/places/pier.md\n    label: lives there\n  - to: /roots/places/bar.md\n",
    "x-vivarium-fields:\n  - label: Boat\n    value: \"The Gull\"\n  - label: Debt\n    value: |-\n      two lines\n      of it\n",
];

/// Every word a front matter holds, keys apart.
fn words(data: &Data, out: &mut Vec<String>) {
    match data {
        Data::Map(entries) => entries.iter().for_each(|(_, value)| words(value, out)),
        Data::List(items) => items.iter().for_each(|item| words(item, out)),
        other => out.extend(other.word()),
    }
}

/// Words that the new format says another way: a property says them instead.
fn said_otherwise(word: &str) -> bool {
    matches!(word, "always")
}

#[test]
fn nothing_the_author_wrote_disappears_for_any_mix_of_old_fields() -> Test {
    for mix in 0..(1_u32 << PIECES.len()) {
        let body: String = PIECES
            .iter()
            .enumerate()
            .filter(|(at, piece)| {
                // The two ways of writing an age cannot both be in one file.
                mix & (1 << at) != 0
                    && !(*at == 1 && mix & 1 != 0 && piece.starts_with("x-vivarium-age"))
            })
            .map(|(_, piece)| *piece)
            .collect();
        let front = format!("---\ntype: Secret\ntitle: The letters\nodd: {{ a: 1 }}\n{body}---\n");
        let converted = convert_root(&front, &fields());
        assert!(converted.kept.is_empty(), "{front}{:?}", converted.kept);
        assert!(
            !has_old_fields(&converted.front, &fields()),
            "{}",
            converted.front
        );
        let mut before = Vec::new();
        words(&read_front(&front).ok_or("none")?, &mut before);
        let mut after = Vec::new();
        words(&read_front(&converted.front).ok_or("none")?, &mut after);
        for word in before.iter().filter(|word| !said_otherwise(word)) {
            assert!(
                after.contains(word),
                "{word} lost from\n{front}{}",
                converted.front
            );
        }
        for line in front
            .lines()
            .filter_map(|line| line.split_once(" # ").map(|(_, words)| words))
        {
            assert!(
                converted.front.contains(line),
                "comment {line} lost\n{}",
                converted.front
            );
        }
        let again = convert_root(&converted.front, &fields());
        assert_eq!(again.front, converted.front);
    }
    Ok(())
}

#[test]
fn old_fields_are_read_as_properties_without_writing() {
    let front = format!("---\ntype: Secret\n{}{}---\n", PIECES[2], PIECES[3]);
    let read = read_properties(&convert_root(&front, &fields()).front);
    assert_eq!(read.len(), 1);
    assert_eq!(read[0].holds, Holds::WhoKnows);
    let said: Vec<String> = read[0]
        .values
        .iter()
        .flat_map(PropertyValue::words)
        .collect();
    assert_eq!(said, ["suspects", "knows", "not-yet"]);
}

#[test]
fn what_cannot_be_turned_stays_under_its_old_key() {
    let front = "---\ntype: Secret\nx-vivarium-age: { years: 3 }\nx-vivarium-known-by:\n  - since: always\nx-vivarium-fields:\n  - label: Edad\n    value: nine\n---\n";
    let converted = convert_root(front, &fields());
    assert_eq!(converted.kept, ["x-vivarium-age", "x-vivarium-known-by"]);
    assert!(
        converted
            .front
            .contains("x-vivarium-age: { years: 3 }\nx-vivarium-known-by:\n  - since: always\n")
    );
}

#[test]
fn a_converted_root_is_still_read_the_old_way() -> Test {
    let front = format!(
        "---\ntype: Secret\n{}{}{}{}{}---\n",
        PIECES[2], PIECES[3], PIECES[4], PIECES[6], PIECES[8]
    );
    let converted = convert_root(&front, &fields()).front;
    let view = old_view(&converted, &fields(), None);
    let data = read_front(&view).ok_or("none")?;
    assert_eq!(
        data.get("x-vivarium-known-by").ok_or("none")?.items().len(),
        2
    );
    assert_eq!(
        data.get("x-vivarium-unknown-by").ok_or("none")?.words(),
        ["../characters/nora.md"]
    );
    assert_eq!(
        data.get("x-vivarium-between").ok_or("none")?.words().len(),
        2
    );
    assert_eq!(
        data.get("x-vivarium-label").ok_or("none")?.words(),
        ["neighbours"]
    );
    assert_eq!(
        data.get("x-vivarium-fields").ok_or("none")?.items().len(),
        2
    );
    assert!(data.get("x-vivarium-properties").is_none());
    assert_eq!(old_view(&front, &fields(), None), front);
    Ok(())
}

#[test]
fn the_old_view_says_what_holds_at_the_branch() -> Test {
    let front = "---\ntype: Character\nx-vivarium-properties:\n  - name: Edad\n    holds: text\n    values:\n      - value: nine\n      - value: ten\n        since: p3\n---\n";
    let position = |since: &str| (since == "p3").then_some(2);
    let age = |branch| {
        let view = old_view(
            front,
            &fields(),
            Some(&Moment {
                position: &position,
                branch,
            }),
        );
        read_front(&view)?
            .get("x-vivarium-age")
            .and_then(Data::word)
    };
    assert_eq!(age(1).as_deref(), Some("nine"));
    assert_eq!(age(2).as_deref(), Some("ten"));
    Ok(())
}

#[test]
fn a_writer_of_the_old_fields_changes_the_properties_and_keeps_their_history() -> Test {
    let front = "---\ntype: Secret\nx-vivarium-properties:\n  - name: Edad\n    holds: text\n    values:\n      - value: nine\n      - value: ten\n        since: p3\n  - name: Quién lo sabe\n    holds: who-knows\n    values:\n      - who: a.md\n        value: knows\n        believes: nothing\n---\n";
    let same = edit_old(front, &fields(), |view| Some(view.to_owned())).ok_or("none")?;
    assert_eq!(same, front);
    let aged = edit_old(front, &fields(), |view| {
        crate::RootHeader::read(view)?.with_text("x-vivarium-age", "eleven")
    })
    .ok_or("none")?;
    assert_eq!(aged, front.replace("value: ten", "value: eleven"));
    let columns = ["who".to_owned(), "since".to_owned()];
    let told = edit_old(front, &fields(), |view| {
        let values = [Some("b.md".to_owned()), Some("p1".to_owned())];
        crate::RootHeader::read(view)?.with_record("x-vivarium-known-by", 1, &columns, &values)
    })
    .ok_or("none")?;
    assert!(told.starts_with(front.trim_end_matches("---\n")), "{told}");
    assert!(told.contains("who: b.md"), "{told}");
    let forgot = edit_old(&told, &fields(), |view| {
        crate::RootHeader::read(view)?.without_record("x-vivarium-known-by", 0)
    })
    .ok_or("none")?;
    assert!(!forgot.contains("who: a.md"), "{forgot}");
    assert!(forgot.contains("who: b.md"), "{forgot}");
    Ok(())
}

#[test]
fn who_knows_from_the_start_is_still_from_the_start_once_converted() {
    let old = "---\ntype: Secret\nx-vivarium-known-by:\n  - { who: /roots/nora.md, since: always }\n---\n";
    let converted = convert_root(old, &fields()).front;
    assert!(!converted.contains("since"), "{converted}");
    let view = old_view(&converted, &fields(), None);
    assert!(view.contains("since") && view.contains("always"), "{view}");
}

#[test]
fn an_empty_list_of_her_own_fields_is_not_left_behind() {
    let old = "---\ntype: Character\nx-vivarium-fields:\nx-vivarium-age: 17\n---\n";
    let converted = convert_root(old, &fields());
    assert!(converted.kept.is_empty(), "{:?}", converted.kept);
    assert!(
        !converted.front.contains("x-vivarium-fields"),
        "{}",
        converted.front
    );
}

#[test]
fn who_knows_a_root_is_told_by_what_the_property_holds_whatever_it_is_called() -> Test {
    let front = "---\ntype: Secret\nx-vivarium-properties:\n  - name: Al corriente\n    holds: who-knows\n    values:\n      - who: a.md\n        value: suspects\n        since: p2\n      - who: c.md\n        value: not-yet\n---\n";
    let view = old_view(front, &fields(), None).into_owned();
    let data = read_front(&view).ok_or("none")?;
    let known = data.get("x-vivarium-known-by").ok_or("none")?.items();
    assert_eq!(known.len(), 1, "{view}");
    assert_eq!(
        known[0].get("certainty").and_then(Data::word).as_deref(),
        Some("suspects")
    );
    assert_eq!(
        data.get("x-vivarium-unknown-by").ok_or("none")?.words(),
        ["c.md"]
    );
    let columns = ["who".to_owned(), "since".to_owned()];
    let told = edit_old(front, &fields(), |view| {
        let values = [Some("b.md".to_owned()), Some("p1".to_owned())];
        crate::RootHeader::read(view)?.with_record("x-vivarium-known-by", 1, &columns, &values)
    })
    .ok_or("none")?;
    assert!(told.contains("who: b.md"), "{told}");
    assert_eq!(told.matches("holds: who-knows").count(), 1, "{told}");
    assert!(told.contains("name: Al corriente"), "{told}");
    Ok(())
}
