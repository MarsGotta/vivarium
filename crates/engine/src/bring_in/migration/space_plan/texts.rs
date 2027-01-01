//! The units of a work made of texts: each text goes to the archive as it is and a branch with its words
//! takes its place, with its scene markers when its type has scenes, and the index of the work is made last.

use std::collections::BTreeSet;

use vivarium_core::{BranchSpec, Kit, branch_file, index_file, slug};

use super::discovery::SourceFile;
use super::naming::{stem, title_of_file};
use super::{Resolved, WorkHow};
use crate::bring_in::migration::units::{Make, Unit, Write, archive_index};
use crate::kit;

/// The type whose nodes are the texts of a work: the last type that is published and is not verse.
fn leaf_of(kit: &Kit) -> String {
    kit.types
        .iter()
        .rev()
        .find(|kind| kind.publishable && !kind.verse)
        .or_else(|| kit.types.iter().rev().find(|kind| kind.publishable))
        .or_else(|| kit.types.last())
        .map_or_else(|| "part".to_owned(), |kind| kind.id.clone())
}

/// The type for a text the author wrote in lines, one line to a row: a type of the kit that is published and
/// is verse, when the leaf is not it.
fn lined_leaf_of(kit: &Kit, leaf: &str) -> Option<String> {
    kit.types
        .iter()
        .find(|kind| kind.publishable && kind.verse && kind.id != leaf)
        .map(|kind| kind.id.clone())
}

/// Whether a text has a paragraph of lines that single line breaks separate, with no hard break marked in it:
/// read as prose, those lines would run together into one.
fn is_in_lines(text: &str) -> bool {
    let body = vivarium_core::split(text).body;
    body.split("\n\n").any(|block| {
        let rows: Vec<&str> = block.lines().filter(|row| !row.trim().is_empty()).collect();
        rows.len() >= 2
            && rows.iter().all(|row| {
                let row = row.trim_start();
                !row.starts_with(['#', '>', '|', '-', '*', '+', '`'])
                    && !row.starts_with(|c: char| c.is_ascii_digit())
            })
            && !rows
                .iter()
                .any(|row| row.ends_with("  ") || row.ends_with('\\'))
    })
}

/// A name nobody in the work has, from a file name: its slug, or a number after it when taken.
fn unique(taken: &mut BTreeSet<String>, wanted: &str) -> String {
    let base = match slug(wanted) {
        base if base.is_empty() => "texto".to_owned(),
        base => base,
    };
    let mut chosen = base.clone();
    let mut n = 2;
    while !taken.insert(chosen.clone()) {
        chosen = format!("{base}-{n}");
        n += 1;
    }
    chosen
}

/// The file of a text in the archive of its work: its own name, or a number after it when taken.
fn kept_name(taken: &mut BTreeSet<String>, rel: &str) -> String {
    let original = rel.rsplit('/').next().unwrap_or(rel);
    let stem = original.strip_suffix(".md").unwrap_or(original);
    let mut chosen = original.to_owned();
    let mut count = 2;
    while !taken.insert(chosen.to_lowercase()) {
        chosen = format!("{stem}-{count}.md");
        count += 1;
    }
    chosen
}

/// Where a text of a work goes: the work's folder, the type of its branches and its place among them.
struct Text<'a> {
    id: &'a str,
    leaf: &'a str,
    order: usize,
    /// Whether that type has scenes.
    scenes: bool,
}

fn text_unit(
    file: &SourceFile,
    which: &Text<'_>,
    branches: &mut BTreeSet<String>,
    archive: &mut BTreeSet<String>,
) -> Unit {
    let title = title_of_file(file);
    let name = unique(branches, &stem(&file.rel));
    let kept = kept_name(archive, &file.rel);
    let text = branch_file(&BranchSpec {
        due: None,
        level: which.leaf,
        title: &title,
        order: u32::try_from(which.order).unwrap_or(u32::MAX),
        published: None,
        approved: false,
        planned: None,
        label: None,
        named: true,
        number: None,
        body: &file.text,
    });
    let text = if which.scenes {
        vivarium_core::mark_breaks(&text, &title)
    } else {
        text
    };
    Unit {
        label: format!("Obra · {title}"),
        moves: vec![file.rel.clone()],
        to: vec![format!("{}/archive/{kept}", which.id)],
        writes: vec![Write {
            target: format!("{}/branches/{name}.md", which.id),
            make: Make::Text { text },
        }],
    }
}

/// The index of the work, made last; the index the folder had goes to the archive with its bytes.
fn index_unit(made: &Resolved) -> Unit {
    let work = &made.work;
    let kit = &made.data.kit;
    let form = match work.how {
        WorkHow::File => kit::single_form(&kit.id),
        _ => kit::collection_form(&kit.id),
    }
    .unwrap_or_default();
    let mut index = Unit {
        label: "Índice".to_owned(),
        moves: Vec::new(),
        to: Vec::new(),
        writes: vec![Write {
            target: format!("{}/index.md", work.id),
            make: Make::Text {
                text: index_file(&work.title, &kit.id, &form),
            },
        }],
    };
    if let Some(legacy) = &made.found.index {
        index.moves.push(legacy.rel.clone());
        index
            .to
            .push(format!("{}/archive/legacy-index.md", work.id));
    }
    index
}

/// The conversion of a work made of texts: each text goes to the archive as it is, and a branch with its words
/// under its new front matter takes its place; the index of the work is made last.
pub(crate) fn units(made: &Resolved) -> Vec<Unit> {
    let leaf = leaf_of(&made.data.kit);
    let lined = lined_leaf_of(&made.data.kit, &leaf);
    let mut branches = BTreeSet::new();
    let mut archive = BTreeSet::from(["legacy-index.md".to_owned(), "index.md".to_owned()]);
    let mut files: Vec<&SourceFile> = made
        .found
        .files
        .iter()
        .filter(|file| !made.left_out.contains(&file.rel))
        .collect();
    files.sort_by_key(|file| {
        made.sort_as
            .get(&file.rel)
            .unwrap_or(&file.rel)
            .to_lowercase()
    });
    let mut units: Vec<Unit> = files
        .iter()
        .enumerate()
        .map(|(n, file)| {
            // A text written in lines is of the type that shows its lines as she wrote them, her bytes as they are.
            let kind = lined
                .as_deref()
                .filter(|_| is_in_lines(&file.text))
                .unwrap_or(&leaf);
            let which = Text {
                id: &made.work.id,
                leaf: kind,
                order: n + 1,
                scenes: made
                    .data
                    .kit
                    .node_type(kind)
                    .is_some_and(|kind| kind.has_scenes),
            };
            text_unit(file, &which, &mut branches, &mut archive)
        })
        .collect();
    units.extend(archived_units(made, &mut archive));
    let archived = archive_index(&made.work.id, &units);
    units.push(archived);
    units.push(index_unit(made));
    units
}

/// The files of the work the author decided against by name: each goes to the archive of the work.
fn archived_units(made: &Resolved, archive: &mut BTreeSet<String>) -> Vec<Unit> {
    made.found
        .files
        .iter()
        .filter(|file| made.archived.contains(&file.rel))
        .chain(&made.handed)
        .map(|file| {
            let kept = kept_name(archive, &file.rel);
            Unit {
                label: format!("Archivado · {}", title_of_file(file)),
                moves: vec![file.rel.clone()],
                to: vec![format!("{}/archive/{kept}", made.work.id)],
                writes: Vec::new(),
            }
        })
        .collect()
}
