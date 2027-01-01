//! What the page of a root reads: it asks for it again after every save of the page, so each file is read for it once.

use crate::base::reads;
use crate::roots::api::tests::properties::{NORA, WORK, tidewater};

type Test = Result<(), Box<dyn std::error::Error>>;

#[test]
fn the_page_of_a_root_reads_each_root_once() -> Test {
    let (_space, engine, work) = tidewater()?;
    let work = work.canonicalize()?;

    let (page, times) = reads::under(&work, || engine.root_page(WORK, NORA));
    page?;

    let again: Vec<_> = times
        .iter()
        .filter(|(file, times)| file.starts_with("roots/") && *times > 1)
        .collect();
    assert!(again.is_empty(), "{again:?}");
    Ok(())
}

#[test]
fn a_root_that_dates_nothing_is_read_without_the_tree() -> Test {
    let (_space, engine, work) = tidewater()?;
    engine.create_root(WORK, "Character", "Lena", None)?;
    let work = work.canonicalize()?;

    let (told, times) = reads::under(&work, || {
        engine.root_properties(WORK, "roots/characters/lena.md")
    });
    told?;

    let branches: Vec<_> = times
        .iter()
        .filter(|(file, _)| file.starts_with("branches/"))
        .collect();
    assert!(branches.is_empty(), "{branches:?}");
    Ok(())
}
