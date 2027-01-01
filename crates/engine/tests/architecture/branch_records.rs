//! What a work keeps about one branch follows it wherever it goes only when `store/branch_records.rs` lists it. A new record under
//! `.vivarium/` is put there, or said here to be about no branch.

use crate::source::sources;
use std::collections::BTreeSet;
use std::error::Error;

const LIST: &str = "store/branch_records";

/// What `.vivarium/` holds that does not hang from one branch: the whole work's, the author's or this computer's.
const OF_NO_BRANCH: &[&str] = &[
    "agent",
    "archived-roots-dismissed.json",
    "branch-locations.json",
    "cache",
    "canon",
    "index.sqlite",
    "kept-aliases.json",
    "map-pins.json",
    "migration",
    "migration-space.json",
    "phone",
    "preferences-proposals.md",
    "proposals",
    "questions",
    "removed",
    "space",
    "space.json",
    "spelling-ignored.json",
    "tmp",
    "types.json",
    "voice.json",
];

/// Histories that name a branch where it was: who reads one asks the work's moves where that branch is now.
const HISTORIES: &[&str] = &["additions", "conversations", "decisions.jsonl"];

#[test]
fn every_record_of_a_branch_is_in_the_one_list() -> Result<(), Box<dyn Error>> {
    let sources = sources()?;
    let list = sources.iter().find(|file| file.name() == LIST);
    let list = &list.ok_or("the list of records is not there")?.said;
    let named = sources.iter().flat_map(|file| {
        let after = file.said.split(".vivarium/").skip(1);
        after.map(|rest| {
            rest.split(['/', '"', '*', ' ', '`', '\''])
                .next()
                .unwrap_or_default()
        })
    });
    let unlisted: BTreeSet<&str> = named
        .filter(|name| !name.is_empty() && !name.starts_with(['{', '.']))
        .filter(|name| {
            !OF_NO_BRANCH.contains(name)
                && !HISTORIES.contains(name)
                && !list.contains(&format!("\"{name}\""))
        })
        .collect();
    assert!(
        unlisted.is_empty(),
        "what hangs from a branch goes in {LIST}.rs, and what does not in this test: {unlisted:?}"
    );
    Ok(())
}
