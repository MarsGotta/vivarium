//! A relationship root between two roots, made from the author's choice of the pair and a label.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

use vivarium_core::{RootHeader, quote, relation_title, split};

use super::{
    OpenRoot, create_text, groups, kept_from_team, live_id, read_root_source, reference_path,
    root_sources,
};
use crate::base::error::EngineError;
use crate::kit::PreparationConfig;
use crate::kit::payload::RootType;
use crate::store::{self, Store};

/// Makes the relationship root between two roots, or opens the one the pair already has.
///
/// The kit says which type joins roots and which types can be joined, and which keys hold the pair
/// and the label. A root cannot be related to itself, and a pair has one relationship.
pub(crate) fn create_relation(
    store: &mut Store,
    work: &Path,
    types: &[RootType],
    config: &PreparationConfig,
    pair: (&str, &str),
    label: &str,
    date: &str,
) -> Result<(OpenRoot, bool), EngineError> {
    let kind = types
        .iter()
        .find(|kind| kind.relation)
        .ok_or_else(|| EngineError::Invalid("this kit has no relationships".to_owned()))?;
    let directory = store::Directory::open(work)?;
    let (first, second) = distinct_members(&directory, types, pair)?;
    if let Some(id) = existing(&directory, kind, config, &first.id, &second.id) {
        return Ok((OpenRoot::read(work, &id)?, true));
    }
    let label = label.trim();
    if label.chars().any(char::is_control) {
        return Err(EngineError::Invalid(
            "invalid relationship label".to_owned(),
        ));
    }
    // What either of the two keeps back from the team, the relationship keeps back from its birth.
    // Asked of the ids as they came: that covers the ones that replaced them.
    let kept = [pair.0, pair.1]
        .iter()
        .any(|id| kept_from_team(&directory, id));
    let title = relation_title(&first.name, &second.name);
    let folder = groups::folder_for(&directory, kind, None)?;
    let text = text(
        kind,
        config,
        &title,
        &[&first.id, &second.id],
        &folder,
        label,
        date,
    );
    let text = if kept { kept_back(&text) } else { text };
    let root = create_text(store, work, kind, None, &title, text)?;
    Ok((root, false))
}

fn kept_back(text: &str) -> String {
    text.replacen(
        "\nstatus: draft\n",
        "\nstatus: draft\nx-vivarium-context: \"never\"\n",
        1,
    )
}

fn distinct_members(
    directory: &store::Directory,
    types: &[RootType],
    pair: (&str, &str),
) -> Result<(Member, Member), EngineError> {
    let first = member(directory, types, pair.0)?;
    let second = member(directory, types, pair.1)?;
    if first.id == second.id {
        return Err(EngineError::Invalid(
            "a root cannot be related to itself".to_owned(),
        ));
    }
    Ok((first, second))
}

struct Member {
    id: String,
    name: String,
}

fn member(
    directory: &store::Directory,
    types: &[RootType],
    id: &str,
) -> Result<Member, EngineError> {
    let id = live_id(directory, id).ok_or_else(|| EngineError::NotFound(id.to_owned()))?;
    let root = read_root_source(directory, &id).ok_or_else(|| EngineError::NotFound(id.clone()))?;
    let source = split(root.seen());
    let header = RootHeader::read(source.front).ok_or_else(|| EngineError::NotFound(id.clone()))?;
    let allowed = types
        .iter()
        .any(|kind| kind.relation_member && header.text("type") == Some(kind.id.as_str()));
    if !allowed || header.status() == "deprecated" {
        return Err(EngineError::Invalid(
            "this root cannot be part of a relationship".to_owned(),
        ));
    }
    Ok(Member {
        id,
        name: root.name.clone(),
    })
}

pub(super) fn existing(
    directory: &store::Directory,
    kind: &RootType,
    config: &PreparationConfig,
    first: &str,
    second: &str,
) -> Option<String> {
    let wanted: BTreeSet<&str> = [first, second].into();
    root_sources(directory).into_iter().find_map(|root| {
        let header = RootHeader::read(split(root.seen()).front)?;
        if header.text("type") != Some(kind.id.as_str()) {
            return None;
        }
        let members: Option<BTreeSet<String>> = header
            .values(&config.relationship_members)
            .iter()
            .map(|path| {
                let target = reference_path(&root.id, path)?;
                live_id(directory, target.to_str()?)
            })
            .collect();
        let members = members?;
        (members.iter().map(String::as_str).collect::<BTreeSet<_>>() == wanted)
            .then_some(root.id.clone())
    })
}

/// The relationship roots of a work with the roots each joins, as live root ids.
///
/// A relationship that is obsolete, or whose members cannot be found, is left out.
pub(crate) fn relation_pairs(
    directory: &store::Directory,
    types: &[RootType],
    config: &PreparationConfig,
) -> Vec<(String, Vec<String>)> {
    let Some(kind) = types.iter().find(|kind| kind.relation) else {
        return Vec::new();
    };
    root_sources(directory)
        .into_iter()
        .filter_map(|root| {
            let header = RootHeader::read(split(root.seen()).front)?;
            if header.text("type") != Some(kind.id.as_str()) || header.status() == "deprecated" {
                return None;
            }
            let members: Vec<String> = header
                .values(&config.relationship_members)
                .iter()
                .filter_map(|path| {
                    let target = reference_path(&root.id, path)?;
                    live_id(directory, target.to_str()?)
                })
                .collect();
            Some((root.id.clone(), members))
        })
        .collect()
}

fn text(
    kind: &RootType,
    config: &PreparationConfig,
    title: &str,
    members: &[&str],
    folder: &Path,
    label: &str,
    date: &str,
) -> String {
    let mut text = format!(
        "---\ntype: {}\ntitle: {}\nx-vivarium-alias: []\nstatus: draft\ngenerated: {{ by: \"human:author\", at: {} }}\n",
        quote(&kind.id),
        quote(title),
        quote(date),
    );
    for field in &kind.fields {
        let key = &field.key;
        if *key == config.relationship_members {
            text.push_str(&format!("{key}:\n"));
            for member in members {
                text.push_str(&format!("  - {}\n", relative(folder, member)));
            }
        } else if *key == config.relationship_label {
            text.push_str(&format!("{key}: {}\n", quote(label)));
        } else {
            let empty = if field.structured { "[]" } else { "\"\"" };
            text.push_str(&format!("{key}: {empty}\n"));
        }
    }
    text.push_str("---\n\n");
    text
}

/// The path of `target` as written from a file inside `folder`: `../characters/nora.md`.
pub(crate) fn relative(folder: &Path, target: &str) -> String {
    let target = Path::new(target);
    let common = folder
        .components()
        .zip(target.components())
        .take_while(|(left, right)| left == right)
        .count();
    let up = folder.components().count() - common;
    let down: PathBuf = target.components().skip(common).collect();
    let mut path = "../".repeat(up);
    path.push_str(&down.to_string_lossy());
    path
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_member_is_written_relative_to_the_folder_of_the_relationship() {
        let folder = Path::new("roots/relationships");
        assert_eq!(
            relative(folder, "roots/characters/nora-vance.md"),
            "../characters/nora-vance.md"
        );
        assert_eq!(
            relative(folder, "roots/characters/crew/theo.md"),
            "../characters/crew/theo.md"
        );
    }
}
