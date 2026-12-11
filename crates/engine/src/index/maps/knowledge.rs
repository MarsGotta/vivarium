//! What a root knows at the end of each scope of the work, read from the declarations of the roots.

use std::{collections::BTreeMap, path::Path};

use vivarium_core::{Knowledge, split};

use super::{
    KnowledgeFact, RootKnowledge, Scope,
    declared::{Declared, Root, read_declared},
};
use crate::{
    EngineError,
    kit::matches_kit,
    store::{Directory, index::Cache},
    tree::scan_package,
};

/// For each scope in the order of the work, what the root knows and what it does not, or for a
/// root others know, who knows it and who does not yet.
pub(crate) fn read_knowledge(
    space: &Path,
    work: &Path,
    kit: &vivarium_core::Kit,
    root_id: &str,
) -> Result<Vec<RootKnowledge>, EngineError> {
    let directory = Directory::open(work)?;
    let kit = directory
        .read(Path::new("index.md"))
        .ok()
        .and_then(|bytes| String::from_utf8(bytes).ok())
        .is_some_and(|source| matches_kit(split(&source).front, kit))
        .then_some(kit);
    let cache = Cache::open(space, &directory);
    let declared = read_declared(&directory, cache.as_ref());
    let branches = scan_package(&directory, kit);
    let everything = Scope::new(&branches, kit, None, None)?;
    let mut rows = Vec::new();
    for group in everything.options(&std::collections::BTreeSet::new()) {
        let scope = Scope::new(&branches, kit, Some(&group.id), None)?;
        let mut row = RootKnowledge {
            group_id: group.id,
            label: group.label,
            parent_label: group.parent_label,
            declares: declared
                .roots
                .iter()
                .any(|fact| fact.summary.id == root_id && fact.declares_knowledge()),
            knows: Vec::new(),
            unaware: Vec::new(),
        };
        for fact in &declared.roots {
            sort(&declared, fact, &fact.known_by(&scope), root_id, &mut row);
        }
        rows.push(row);
    }
    Ok(rows)
}

fn sort(
    declared: &Declared,
    fact: &Root,
    states: &BTreeMap<&str, Knowledge>,
    root_id: &str,
    row: &mut RootKnowledge,
) {
    let about = |id: &str, state: Knowledge, row: &mut RootKnowledge| {
        let Some(other) = declared.roots.iter().find(|root| root.summary.id == id) else {
            return;
        };
        let item = KnowledgeFact {
            root_id: other.summary.id.clone(),
            name: other.summary.name.clone(),
            type_id: other.summary.type_id.clone(),
            draft: state == Knowledge::Draft,
        };
        if state == Knowledge::Unknown {
            row.unaware.push(item);
        } else {
            row.knows.push(item);
        }
    };
    if fact.summary.id == root_id {
        for (who, state) in states {
            about(who, *state, row);
        }
    } else if let Some(state) = states.get(root_id) {
        about(&fact.summary.id, *state, row);
    }
}
