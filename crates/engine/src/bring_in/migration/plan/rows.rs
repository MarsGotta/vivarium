//! The rows of the plan she reads before anything moves: where each file of the folder goes.

use std::collections::{BTreeMap, BTreeSet};

use vivarium_core::{Kit, heading, numbered};

use super::bible::{BibleItem, bible_items, cast_sections};
use super::documents::documents;
use super::graph::graph_notes;
use super::manuscript::{Branch, Manuscript, manuscript};
use crate::bring_in::migration::record::Record;
use crate::bring_in::migration::scan::{Found, Role, Scan};
use crate::bring_in::migration::view::{BibleKind, PlanHow, PlanKind, PlanRow};

fn row(from: &str, to: String, kind: PlanKind, how: PlanHow) -> PlanRow {
    PlanRow {
        from: from.to_owned(),
        to,
        kind,
        how,
        detail: String::new(),
    }
}

/// One row for each file of `role`, all of them going to the same place.
fn rows_of(scan: &Scan, role: Role, to: &str, kind: PlanKind, how: PlanHow) -> Vec<PlanRow> {
    scan.of(role)
        .map(|found| row(&found.rel, to.to_owned(), kind, how))
        .collect()
}

/// The row of a file of the bible that is a document of the work or is left alone.
fn document_row(found: &Found, kind: BibleKind) -> Option<PlanRow> {
    let (to, plan, how) = match kind {
        BibleKind::Seed => ("zeed.md", PlanKind::Seed, PlanHow::NoAi),
        BibleKind::Outline => ("outline.md", PlanKind::Outline, PlanHow::NoAi),
        BibleKind::Archive => ("Sin reconocer", PlanKind::Archived, PlanHow::ByHand),
        _ => return None,
    };
    Some(row(&found.rel, to.to_owned(), plan, how))
}

/// The row of a file of the bible that becomes a root: of the kind it is, with the name it will have.
fn root_row(found: &Found, item: &BibleItem, record: &Record) -> Option<PlanRow> {
    let title = found.text.as_deref().and_then(heading).unwrap_or_default();
    let name = record.name_of(&format!("bible:{}", found.rel), &title);
    let own = || record.name_of(&item.id, &item.title);
    let (to, plan) = match item.kind {
        BibleKind::Character => (title, PlanKind::Character),
        BibleKind::Cast => (
            format!("{} secciones", cast_sections(found).len()),
            PlanKind::Cast,
        ),
        BibleKind::Place => (name, PlanKind::Place),
        BibleKind::Object => (name, PlanKind::Object),
        BibleKind::Reference => (name, PlanKind::Reference),
        BibleKind::Relationship if item.makes_its_own() => (own(), PlanKind::Relationships),
        BibleKind::Secret if item.makes_its_own() => (own(), PlanKind::Secrets),
        _ => return None,
    };
    Some(row(&found.rel, to, plan, PlanHow::NoAi))
}

/// The row of a file of the bible, by what it is. The AI's own files are listed by their role.
fn bible_row(found: &Found, item: &BibleItem, record: &Record) -> Option<PlanRow> {
    document_row(found, item.kind).or_else(|| root_row(found, item, record))
}

pub(crate) fn plan(scan: &Scan, record: &Record, kit: &Kit) -> Vec<PlanRow> {
    let mut rows: Vec<PlanRow> = bible_items(scan, record, kit)
        .iter()
        .filter(|item| !item.section)
        .filter_map(|item| bible_row(scan.find(&item.file)?, item, record))
        .collect();
    rows.extend(rows_of(
        scan,
        Role::Relationships,
        &kit_name(kit, "Relationship"),
        PlanKind::Relationships,
        PlanHow::AiSplits,
    ));
    rows.extend(rows_of(
        scan,
        Role::Secrets,
        &kit_name(kit, "Secret"),
        PlanKind::Secrets,
        PlanHow::AiExtracts,
    ));
    rows.extend(graph_rows(scan, record, kit));
    rows.extend(manuscript_rows(scan, kit, record));
    rows.extend(rows_of(
        scan,
        Role::Tone,
        "Tono",
        PlanKind::Document,
        PlanHow::NoAi,
    ));
    let skills: BTreeSet<&str> = scan
        .of(Role::Skill)
        .map(|found| found.rel.split('/').nth(1).unwrap_or_default())
        .collect();
    rows.extend(skills.into_iter().map(|name| {
        row(
            &format!("skills/{name}/"),
            numbered(name).1,
            PlanKind::Skill,
            PlanHow::NoAi,
        )
    }));
    rows.extend(
        documents(scan, kit)
            .into_iter()
            .map(|document| row(&document.from, document.to, document.plan, PlanHow::NoAi)),
    );
    rows.extend(by_hand_rows(scan));
    rows
}

/// One row for each type of the notes of a graph.
fn graph_rows(scan: &Scan, record: &Record, kit: &Kit) -> Vec<PlanRow> {
    let mut buckets: BTreeMap<String, (BibleKind, usize)> = BTreeMap::new();
    for note in graph_notes(scan, record, kit) {
        buckets.entry(note.bucket).or_insert((note.kind, 0)).1 += 1;
    }
    buckets
        .into_iter()
        .map(|(bucket, (kind, count))| {
            row(
                &format!("{bucket} · {count}"),
                match kind {
                    BibleKind::Archive => "Sin reconocer".to_owned(),
                    _ => format!("{count} raíces, con la descripción de cada nota; la nota entera queda archivada"),
                },
                PlanKind::Graph,
                PlanHow::NoAi,
            )
        })
        .collect()
}

/// The files nothing recognizes and the files that cannot be read: each is archived as it is, or
/// left where it is, by the author's hand.
fn by_hand_rows(scan: &Scan) -> Vec<PlanRow> {
    let mut rows = rows_of(
        scan,
        Role::Unrecognized,
        "Sin reconocer",
        PlanKind::Archived,
        PlanHow::ByHand,
    );
    rows.extend(rows_of(
        scan,
        Role::Unreadable,
        "No se puede leer",
        PlanKind::Archived,
        PlanHow::ByHand,
    ));
    rows.extend(rows_of(
        scan,
        Role::Ignored,
        "Se queda donde está",
        PlanKind::Archived,
        PlanHow::ByHand,
    ));
    rows
}

/// "Relaciones" and "Secretos": the plural the kit gives the type, which is what the AI's roots are called.
fn kit_name(_kit: &Kit, kind: &str) -> String {
    match kind {
        "Relationship" => "Relaciones",
        _ => "Secretos",
    }
    .to_owned()
}

/// One row for each folder of the manuscript that holds parts, one for each part kept on its own, one for
/// each file that holds episodes and one for each guide.
fn manuscript_rows(scan: &Scan, kit: &Kit, record: &Record) -> Vec<PlanRow> {
    let mut folders: BTreeMap<String, Vec<&Found>> = BTreeMap::new();
    let mut rows = Vec::new();
    let all = manuscript(scan, record, kit);
    for part in scan.of(Role::Part) {
        let split = all
            .branches
            .iter()
            .any(|branch| branch.legacy.starts_with(&format!("{}#", part.rel)));
        if split {
            let notes = notes_in(&all, &part.rel);
            rows.push(split_row(&part.rel, &all.branches, kit, notes));
            continue;
        }
        let parent = part.rel.rsplit_once('/').map_or("", |(parent, _)| parent);
        folders.entry(parent.to_owned()).or_default().push(part);
    }
    rows.extend(
        folders
            .into_iter()
            .map(|(folder, parts)| folder_row(kit, &folder, parts.len())),
    );
    for guide in scan.of(Role::Guide) {
        rows.push(row(
            &guide.rel,
            "Guía del manuscrito".to_owned(),
            PlanKind::Guide,
            PlanHow::NoAi,
        ));
    }
    rows
}

/// How many editorial notes come out of the prose of a file.
fn notes_in(all: &Manuscript, file: &str) -> usize {
    all.notes
        .iter()
        .filter(|notes| notes.source == file)
        .flat_map(|notes| &notes.found)
        .map(|(_, spans)| spans.len())
        .sum()
}

/// The row of a folder of the manuscript that holds `count` parts, in the kit's words.
fn folder_row(kit: &Kit, folder: &str, count: usize) -> PlanRow {
    let depth = folder.split('/').count();
    let name = folder.rsplit('/').next().unwrap_or_default();
    let (number, _) = numbered(name);
    let part = kit.node_type("part");
    let noun = part.map_or("parte", |p| if count == 1 { &p.noun } else { &p.plural });
    let to = match (depth, number) {
        (3, Some(n)) => kit.node_type("chapter").map(|l| l.label_for(n)),
        (2, Some(n)) => kit.node_type("episode").map(|l| l.label_for(n)),
        _ => None,
    }
    .map_or_else(
        || format!("{count} {noun}"),
        |label| format!("{label} · {count} {noun}"),
    );
    PlanRow {
        from: format!("{folder}/"),
        to,
        kind: PlanKind::Branches,
        how: PlanHow::NoAi,
        detail: String::new(),
    }
}

/// The row of a file that holds an episode: what it holds, in the kit's words.
fn split_row(file: &str, branches: &[Branch], kit: &Kit, notes: usize) -> PlanRow {
    let inside: Vec<&Branch> = branches
        .iter()
        .filter(|branch| branch.legacy.starts_with(&format!("{file}#")))
        .collect();
    let count = |level: &str| inside.iter().filter(|branch| branch.level == level).count();
    let words: Vec<String> = kit
        .types
        .iter()
        .skip(1)
        .filter_map(|level| {
            let number = count(&level.id);
            (number > 0).then(|| {
                format!(
                    "{number} {}",
                    if number == 1 {
                        &level.noun
                    } else {
                        &level.plural
                    }
                )
            })
        })
        .collect();
    let first = inside
        .iter()
        .find(|branch| {
            kit.types
                .first()
                .is_some_and(|level| level.id == branch.level)
        })
        .or(inside.first());
    let head = first.map_or_else(String::new, |branch| {
        if branch.label.is_empty() {
            branch.title.clone()
        } else {
            format!("{} · {}", branch.label, branch.title)
        }
    });
    let mut to = if words.is_empty() {
        head
    } else {
        format!("{head} · {}", words.join(", "))
    };
    if notes > 0 {
        to.push_str(&format!(" · {notes} notas editoriales aparte, en notes.md"));
    }
    row(file, to, PlanKind::Branches, PlanHow::NoAi)
}
