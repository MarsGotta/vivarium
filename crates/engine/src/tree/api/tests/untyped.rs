//! A branch with no type is called a text, or a group when it holds others, in the words of the author's language.

use crate::kit::payload::Gender;
use crate::roots::api::tests::relation_scenes::{Test, WORK};
use crate::team::api::tests::graph_search::Tidewater;

const TEXT: &str = "branches/apuntes/marea.md";

/// A folder with no file of its own holding a named text and one whose title is a year, neither of a type.
fn loose() -> Result<Tidewater, Box<dyn std::error::Error>> {
    let work = Tidewater::new()?;
    work.write(
        TEXT,
        "---\ntype: Branch\nx-vivarium-name: La marea\n---\n\nUno.\n",
    )?;
    work.write(
        "branches/apuntes/year.md",
        "---\ntype: Branch\ntitle: \"1984\"\n---\n\nDos.\n",
    )?;
    Ok(work)
}

#[test]
fn a_branch_with_no_type_is_named_in_the_authors_language() -> Test {
    let work = loose()?;
    assert_eq!(
        work.engine().open_branch(WORK, TEXT)?.reference,
        "texto «La marea»"
    );
    let nodes = work.engine().open_work(WORK)?.nodes;
    let group = nodes
        .iter()
        .find(|node| node.id == "branches/apuntes/branch.md")
        .ok_or("the group")?;
    assert_eq!(
        (group.label.as_str(), group.level.noun.as_str()),
        ("Grupo", "grupo")
    );
    assert!(matches!(group.level.gender, Gender::Masculine));
    Ok(())
}

#[test]
fn a_title_of_a_branch_with_no_type_is_never_taken_for_a_generated_one() -> Test {
    let nodes = loose()?.engine().open_work(WORK)?.nodes;
    let year = nodes
        .iter()
        .find(|node| node.id == "branches/apuntes/year.md")
        .ok_or("the text")?;
    assert_eq!(year.label, "1984");
    Ok(())
}
