//! What the chronology of a work with no days of its own asks: one reading of the roots and one of where each is first
//! named, whatever their number.

use std::error::Error;
use std::fs;

use crate::base::reads;
use crate::engine::Engine;
use crate::roots::api::tests::properties::{NORA, WORK, tidewater};
use crate::story::payload::Understanding;

type Test = Result<(), Box<dyn Error>>;

const PART_1: &str = "branches/ep3-harvest-festival/ch-05-iris/part-1.md";

/// A character born when `moment` says.
fn born(name: &str, moment: &str) -> String {
    format!(
        "---\ntype: Character\ntitle: {name}\nx-vivarium-properties:\n- name: Nace\n  holds: moment\n  values:\n  - value: {moment}\n---\n\nUnas líneas.\n"
    )
}

#[test]
fn the_months_of_the_roots_are_read_in_one_go_and_each_root_once() -> Test {
    let (_space, engine, work) = tidewater()?;
    for (name, moment) in [
        ("theo", "marzo"),
        ("lena", "marzo"),
        ("bruno", "cuando llovía"),
    ] {
        fs::write(
            work.join(format!("roots/characters/{name}.md")),
            born(name, moment),
        )?;
    }
    let work = work.canonicalize()?;

    let (read, times) = reads::under(&work, || engine.root_moments(WORK));
    let read = read?;

    let mut born: Vec<&str> = read.roots.iter().map(|root| root.id.as_str()).collect();
    born.sort_unstable();
    assert_eq!(
        born,
        ["bruno", "lena", "theo"].map(|name| format!("roots/characters/{name}.md"))
    );
    assert!(matches!(
        read.understood.get("marzo"),
        Some(Understanding::Date { from, .. }) if from.month == Some(3)
    ));
    assert_eq!(
        read.understood.get("cuando llovía"),
        Some(&Understanding::Text)
    );
    let again: Vec<_> = times
        .iter()
        .filter(|(file, times)| {
            file.starts_with("roots/") && *times > 1 || file.starts_with("branches/")
        })
        .collect();
    assert!(again.is_empty(), "{again:?}");
    Ok(())
}

/// Where the list of one root's appearances, which goes from the last one back, names it first.
fn named_first(engine: &Engine, root: &str) -> Result<Option<(String, usize)>, Box<dyn Error>> {
    let rows = engine.root_mentions(WORK, root, None)?.rows;
    Ok(rows
        .last()
        .map(|row| (row.branch_id.clone(), row.paragraph)))
}

#[test]
fn where_each_root_is_first_named_is_read_once_for_all_of_them() -> Test {
    let (_space, engine, work) = tidewater()?;
    fs::write(
        work.join(PART_1),
        "---\ntype: Branch\nx-vivarium-level: part\nstatus: draft\n---\n\nAmanecía.\n\nNora Vance llegó.\n\nIris Calloway y Nora Vance callaban.\n",
    )?;
    let work = work.canonicalize()?;
    let each = [NORA, "roots/characters/iris-calloway.md"];
    let wanted = [
        named_first(&engine, each[0])?,
        named_first(&engine, each[1])?,
    ];

    let (found, times) = reads::under(&work, || engine.first_mentions(WORK));
    let found = found?;

    let place = |root: &str| {
        let one = found.iter().find(|one| one.root_id == root)?;
        Some((one.branch_id.clone(), one.paragraph))
    };
    assert_eq!([place(each[0]), place(each[1])], wanted);
    let part = times.iter().find(|(file, _)| file == PART_1);
    assert!(part.is_some_and(|(_, times)| *times <= 2), "{part:?}");
    Ok(())
}
