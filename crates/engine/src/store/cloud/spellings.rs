//! A copy that holds one name spelled two ways, which the store keeps as one file on every volume, is folded into one before
//! it is joined:
//! under the name this device has it by, with what each of the two says, or with the second beside it when one file cannot say both.

use std::collections::BTreeMap;

use vivarium_core::normalize_name;

use super::super::git::{Git, Writing};
use super::both::{Both, beside, said_by_both};
use super::join::{Tree, Unread, read_blob};

/// The names of a version that are one name, each group of two or more.
fn doubled(tree: &Tree) -> Vec<Vec<String>> {
    let mut groups: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for path in tree.keys() {
        groups
            .entry(normalize_name(path))
            .or_default()
            .push(path.clone());
    }
    groups
        .into_values()
        .filter(|group| group.len() > 1)
        .collect()
}

/// The first name beside `path` that no version takes, as a file or as a folder, or that holds `id` already.
fn free(tree: &Tree, here: &Tree, path: &str, id: &str) -> Option<String> {
    let again = beside(path).flat_map(|name| beside(&name).collect::<Vec<_>>());
    beside(path).chain(again).find(|name| {
        let taken = [tree, here].map(|files| files.get(name));
        let folder = format!("{name}/");
        let below = [tree, here].map(|files| files.range(folder.clone()..).next());
        let is_folder =
            |first: &Option<(&String, _)>| first.is_some_and(|(held, _)| held.starts_with(&folder));
        !below.iter().any(is_folder) && taken.iter().all(|held| held.is_none_or(|held| held == id))
    })
}

/// Has `kept` of the version say what `other` says too, or keeps `other` beside it.
fn take_in(
    git: &Git,
    tree: &mut Tree,
    here: &Tree,
    kept: &str,
    other: String,
) -> Result<(), Unread> {
    let held = tree.get(kept).ok_or(Unread)?;
    if *held == other {
        return Ok(());
    }
    let (ours, theirs) = (read_blob(git, held)?, read_blob(git, &other)?);
    match said_by_both(kept, [&ours, &theirs], 0) {
        Both::One(bytes) => {
            let writing = Writing {
                input: Some(&bytes),
                ..Writing::default()
            };
            let args = ["hash-object", "-w", "--no-filters", "--stdin"];
            let id = git.write(&args, &[], writing).ok_or(Unread)?;
            let id = String::from_utf8_lossy(&id).trim().to_owned();
            tree.insert(kept.to_owned(), id);
        }
        Both::Apart => {
            let name = free(tree, here, kept, &other).ok_or(Unread)?;
            tree.insert(name, other);
        }
    }
    Ok(())
}

/// The name a group goes by: this device's, else one that was made since `base`.
fn kept_of(group: &[String], base: &Tree, here: &Tree) -> String {
    group
        .iter()
        .find(|path| here.contains_key(*path))
        .or_else(|| group.iter().find(|path| !base.contains_key(*path)))
        .unwrap_or(&group[0])
        .clone()
}

/// Folds each name the version of a side holds twice, and says the names that were folded.
pub(super) fn fold(
    git: &Git,
    tree: &mut Tree,
    base: &Tree,
    here: &Tree,
) -> Result<Vec<String>, Unread> {
    let groups = doubled(tree);
    if groups.is_empty() {
        return Ok(Vec::new());
    }
    let mut folded = Vec::new();
    for group in groups {
        let kept = kept_of(&group, base, here);
        for path in group.iter().filter(|path| **path != kept) {
            let other = tree.remove(path).ok_or(Unread)?;
            if tree.contains_key(&kept) {
                take_in(git, tree, here, &kept, other)?;
            } else {
                tree.insert(kept.clone(), other);
            }
        }
        folded.push(kept);
    }
    Ok(folded)
}

/// The version both started from has each name once, under the one the sides go by: it only says what changed.
pub(super) fn fold_base(base: &mut Tree, here: &Tree) {
    let before = base.clone();
    for group in doubled(&before) {
        let kept = kept_of(&group, &before, here);
        for path in group.iter().filter(|path| **path != kept) {
            base.remove(path);
        }
    }
}
