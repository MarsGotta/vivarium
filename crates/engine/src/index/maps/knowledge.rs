//! What a root knows at the end of each scope of the work, read from the declarations of the roots.

use std::{collections::BTreeMap, path::Path};

use vivarium_core::{Knowledge, READER, split};

use super::{
    KnowledgeFact, RootKnowledge, Scope,
    declared::{Declared, Readers, Root, read_declared},
};
use crate::{
    EngineError,
    kit::matches_kit,
    roots::root_sources,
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
    each_scope(space, work, kit, |declared, scope, row| {
        let mut row = row(root_id);
        for fact in &declared.roots {
            fill(declared, fact, scope, root_id, &mut row);
        }
        row
    })
}

/// The two ways a root has to do with knowing, told apart for each scope: who knows it, and what it
/// knows. The reader is in the first like anybody else, and `reader` may be asked about.
pub(crate) fn read_knowledge_sides(
    space: &Path,
    work: &Path,
    kit: &vivarium_core::Kit,
    root_id: &str,
) -> Result<Vec<(RootKnowledge, RootKnowledge)>, EngineError> {
    let readers: BTreeMap<String, Readers> = root_sources(&Directory::open(work)?)
        .iter()
        .map(|source| (source.id.clone(), Readers::of(source)))
        .filter(|(_, readers)| !readers.says_nothing())
        .collect();
    each_scope(space, work, kit, |declared, scope, row| {
        let (mut about, mut of) = (row(root_id), row(root_id));
        for fact in &declared.roots {
            if fact.summary.id == root_id {
                fill(declared, fact, scope, root_id, &mut about);
            } else {
                fill(declared, fact, scope, root_id, &mut of);
            }
        }
        of_the_reader(declared, &readers, (root_id, scope), (&mut about, &mut of));
        (about, of)
    })
}

/// Adds the reader to who knows the root asked about, or, when the reader is asked about, the roots
/// the reader knows.
fn of_the_reader(
    declared: &Declared,
    readers: &BTreeMap<String, Readers>,
    (root_id, scope): (&str, &Scope<'_>),
    (about, of): (&mut RootKnowledge, &mut RootKnowledge),
) {
    if let Some(own) = readers.get(root_id) {
        about.declares = true;
        let reader = |state| {
            Some(KnowledgeFact {
                root_id: READER.to_owned(),
                name: READER.to_owned(),
                type_id: String::new(),
                draft: state == Knowledge::Draft,
            })
        };
        place(about, own.at(scope), reader);
    }
    if root_id == READER {
        for (id, readers) in readers {
            place(of, readers.at(scope), |state| named(declared, id, state));
        }
    }
}

fn place(
    row: &mut RootKnowledge,
    (known, suspected): (Option<Knowledge>, Option<Knowledge>),
    fact: impl Fn(Knowledge) -> Option<KnowledgeFact>,
) {
    row.suspects.extend(suspected.and_then(&fact));
    match known {
        Some(state @ Knowledge::Unknown) => row.unaware.extend(fact(state)),
        Some(state) => row.knows.extend(fact(state)),
        None => {}
    }
}

fn each_scope<T>(
    space: &Path,
    work: &Path,
    kit: &vivarium_core::Kit,
    read: impl Fn(&Declared, &Scope<'_>, &dyn Fn(&str) -> RootKnowledge) -> T,
) -> Result<Vec<T>, EngineError> {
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
        let row = |root_id: &str| RootKnowledge {
            group_id: group.id.clone(),
            label: group.label.clone(),
            parent_label: group.parent_label.clone(),
            declares: declared
                .roots
                .iter()
                .any(|fact| fact.summary.id == root_id && fact.declares_knowledge()),
            knows: Vec::new(),
            unaware: Vec::new(),
            suspects: Vec::new(),
        };
        rows.push(read(&declared, &scope, &row));
    }
    Ok(rows)
}

fn fill(
    declared: &Declared,
    fact: &Root,
    scope: &Scope<'_>,
    root_id: &str,
    row: &mut RootKnowledge,
) {
    sort(declared, fact, &fact.known_by(scope), root_id, row);
    suspicions(declared, fact, &fact.suspected_by(scope), root_id, row);
}

fn named(declared: &Declared, id: &str, state: Knowledge) -> Option<KnowledgeFact> {
    let other = declared.roots.iter().find(|root| root.summary.id == id)?;
    Some(KnowledgeFact {
        root_id: other.summary.id.clone(),
        name: other.summary.name.clone(),
        type_id: other.summary.type_id.clone(),
        draft: state == Knowledge::Draft,
    })
}

fn sort(
    declared: &Declared,
    fact: &Root,
    states: &BTreeMap<&str, Knowledge>,
    root_id: &str,
    row: &mut RootKnowledge,
) {
    let about = |id: &str, state: Knowledge, row: &mut RootKnowledge| {
        let Some(item) = named(declared, id, state) else {
            return;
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

/// Who suspects the root, or what the root suspects.
fn suspicions(
    declared: &Declared,
    fact: &Root,
    states: &BTreeMap<&str, Knowledge>,
    root_id: &str,
    row: &mut RootKnowledge,
) {
    if fact.summary.id == root_id {
        row.suspects.extend(
            states
                .iter()
                .filter_map(|(who, state)| named(declared, who, *state)),
        );
    } else if let Some(state) = states.get(root_id) {
        row.suspects
            .extend(named(declared, &fact.summary.id, *state));
    }
}
