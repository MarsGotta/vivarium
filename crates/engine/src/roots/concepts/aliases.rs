//! Which other names of a root count no mentions, and which of those the author chose to keep.

use std::path::Path;

use vivarium_core::{alias_in_name, normalize_name};

use crate::kit::payload::RootType;
use crate::roots::payload::RootSummary;
use crate::store::{self, Directory};

/// Whether a root is a person, as its kit says (the type's scene role is «present»); none when no type says.
fn is_person(types: &[RootType], root: &RootSummary) -> Option<bool> {
    types
        .iter()
        .find(|kind| kind.id == root.type_id)
        .map(|kind| kind.scene_role.as_deref() == Some("present"))
}

/// How many roots declare each alias, by its folded words.
fn alias_declarations(roots: &[RootSummary]) -> std::collections::BTreeMap<String, usize> {
    let mut declared = std::collections::BTreeMap::new();
    for root in roots.iter().filter(|root| !root.malformed) {
        for key in root
            .aliases
            .iter()
            .map(|alias| normalize_name(alias.trim()))
        {
            *declared.entry(key).or_default() += 1;
        }
    }
    declared
}

/// Marks, on each root that is not a person, the aliases only it declares that are a whole word of a person's name and
/// that the author has not kept in Salud: «Atkinson» for a house, when it is the surname of three people. They count no
/// mentions until she keeps them, and the page says so.
pub(super) fn flag_uncounted_aliases(work: &Path, types: &[RootType], roots: &mut [RootSummary]) {
    let kept = store::Directory::open(work)
        .map(|directory| kept_aliases(&directory))
        .unwrap_or_default();
    let people: Vec<String> = roots
        .iter()
        .filter(|root| !root.malformed && !root.deprecated && is_person(types, root) == Some(true))
        .map(|root| root.name.clone())
        .collect();
    let declared = alias_declarations(roots);
    let ambiguous = |alias: &String| {
        let key = normalize_name(alias.trim());
        !key.is_empty()
            && declared.get(&key) == Some(&1)
            && !kept.contains(&key)
            && people.iter().any(|name| alias_in_name(&key, name))
    };
    for root in roots.iter_mut() {
        if !root.malformed && !root.deprecated && is_person(types, root) == Some(false) {
            root.uncounted_aliases = root
                .aliases
                .iter()
                .filter(|a| ambiguous(a))
                .cloned()
                .collect();
        }
    }
}

/// The file of the work that keeps the aliases the author chose to keep though they are part of other names.
pub(crate) const KEPT_ALIASES: &str = ".vivarium/kept-aliases.json";

/// The aliases (folded) the author chose to keep in their root: Salud says nothing more of them.
pub(crate) fn kept_aliases(work: &Directory) -> Vec<String> {
    work.read(Path::new(KEPT_ALIASES))
        .ok()
        .and_then(|bytes| serde_json::from_slice(&bytes).ok())
        .unwrap_or_default()
}
