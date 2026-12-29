use super::*;

type Test = Result<(), Box<dyn std::error::Error>>;

const FRONT: &str = "---\n# hers\ntype: Character\nzeta: 'kept'   # why\nx-vivarium-properties:\n  - name: Coche\n    holds: text\n    values:\n      - value: azul # once\n  # about the next\n  - name: Voz\n    holds: text\n    values: [{ value: grave }]\nlast: [a, \"b]\"]\n---\n";

fn path(steps: &[&str]) -> Vec<Step> {
    steps
        .iter()
        .map(|step| step.parse().map_or_else(|_| key(step), at))
        .collect()
}

/// The lines of `before` that are not in `after`, and the other way round.
fn moved(before: &str, after: &str) -> (Vec<String>, Vec<String>) {
    let only = |from: &str, other: &str| {
        let mut rest: Vec<&str> = other.lines().collect();
        from.lines()
            .filter(|line| match rest.iter().position(|one| one == line) {
                Some(found) => {
                    rest.remove(found);
                    false
                }
                None => true,
            })
            .map(str::to_owned)
            .collect()
    };
    (only(before, after), only(after, before))
}

#[test]
fn a_scalar_changes_on_its_own_line_and_keeps_its_comment() -> Test {
    let to = path(&["x-vivarium-properties", "0", "values", "0", "value"]);
    let next = set(FRONT, &to, &Data::text("gris")).ok_or("none")?;
    assert_eq!(next, FRONT.replace("value: azul #", "value: gris #"));
    Ok(())
}

#[test]
fn an_item_is_added_after_the_others_and_nothing_else_moves() -> Test {
    let to = path(&["x-vivarium-properties", "0", "values"]);
    let item = Data::Map(vec![
        ("value".to_owned(), Data::text("gris: claro")),
        ("since".to_owned(), Data::text("../../branches/part-2.md")),
    ]);
    let next = push(FRONT, &to, &item).ok_or("none")?;
    let (gone, new) = moved(FRONT, &next);
    assert!(gone.is_empty());
    assert_eq!(
        new,
        [
            "      - value: \"gris: claro\"",
            "        since: ../../branches/part-2.md"
        ]
    );
    Ok(())
}

#[test]
fn what_is_taken_out_takes_only_its_lines() -> Test {
    let next = remove(FRONT, &path(&["x-vivarium-properties", "0"])).ok_or("none")?;
    let (gone, new) = moved(FRONT, &next);
    assert_eq!(gone.len(), 4);
    assert!(new.is_empty());
    assert!(next.contains("# about the next\n  - name: Voz"));
    Ok(())
}

#[test]
fn the_first_key_of_an_item_hands_its_dash_on() -> Test {
    let next = remove(FRONT, &path(&["x-vivarium-properties", "0", "name"])).ok_or("none")?;
    assert!(next.contains("  - holds: text\n    values:\n      - value: azul"));
    Ok(())
}

#[test]
fn a_flow_collection_is_written_again_where_it_is() -> Test {
    let to = path(&["x-vivarium-properties", "1", "values", "0", "since"]);
    let next = set(FRONT, &to, &Data::text("p.md")).ok_or("none")?;
    assert_eq!(
        next,
        FRONT.replace("[{ value: grave }]", "[{ value: grave, since: p.md }]")
    );
    let next = push(FRONT, &path(&["last"]), &Data::text("c")).ok_or("none")?;
    assert_eq!(next, FRONT.replace("[a, \"b]\"]", "[a, \"b]\", c]"));
    Ok(())
}

#[test]
fn a_missing_key_is_made_at_the_end() -> Test {
    let next = set(FRONT, &path(&["x-vivarium-label"]), &Data::text("so")).ok_or("none")?;
    assert_eq!(
        next,
        FRONT.replace("\"b]\"]\n", "\"b]\"]\nx-vivarium-label: so\n")
    );
    let crlf = "---\r\ntype: A\r\n---\r\n";
    let next = push(crlf, &path(&["list"]), &Data::Int(3)).ok_or("none")?;
    assert_eq!(next, "---\r\ntype: A\r\nlist: [3]\r\n---\r\n");
    Ok(())
}

#[test]
fn the_last_item_leaves_an_empty_list_and_a_scalar_can_become_one() -> Test {
    let front = "---\ntype: A\nl:\n  - a\nk: one\n---\n";
    let emptied = remove(front, &path(&["l", "0"])).ok_or("none")?;
    assert_eq!(emptied, "---\ntype: A\nl: []\nk: one\n---\n");
    let listed = set(front, &path(&["k"]), &Data::List(vec![Data::text("x\ny")])).ok_or("none")?;
    assert_eq!(
        listed,
        "---\ntype: A\nl:\n  - a\nk:\n  - |-\n    x\n    y\n---\n"
    );
    Ok(())
}

#[test]
fn zero_indented_sequences_and_long_text_are_edited_in_place() -> Test {
    let front = "---\np:\n- name: a\n  v: 1\n- name: b\nz: 2\n---\n";
    assert_eq!(
        remove(front, &path(&["p", "0"])).ok_or("none")?,
        "---\np:\n- name: b\nz: 2\n---\n"
    );
    let next = push(
        front,
        &path(&["p"]),
        &Data::Map(vec![("name".to_owned(), Data::text("c"))]),
    );
    assert_eq!(
        next.ok_or("none")?,
        "---\np:\n- name: a\n  v: 1\n- name: b\n- name: c\nz: 2\n---\n"
    );
    Ok(())
}
