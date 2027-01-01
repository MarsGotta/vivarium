//! The groups of the proposal she goes through, with what the assistants proposed and what she decided.

use std::collections::BTreeMap;

use vivarium_core::{Kit, PartState, after_heading};

use super::bible::{
    BibleItem, LABEL_ROOTS, bible_items, bible_needed, character_name, profiles, row_text,
};
use super::documents::documents;
use super::graph::{GraphNote, bucket_id, graph_notes};
use super::manuscript::{Branch, branches};
use crate::bring_in::migration::record::{AiItem, Record};
use crate::bring_in::migration::scan::{Role, Scan};
use crate::bring_in::migration::view::{
    BibleKind, DraftFrom, GroupDecision, GroupKind, ItemField, ItemFieldKind, MigrationGroup,
    MigrationItem, PlaceLevel,
};
use crate::kit::payload::Gender;

/// The kinds a type of graph note can be chosen to be.
const GRAPH_KINDS: [BibleKind; 6] = [
    BibleKind::Character,
    BibleKind::Place,
    BibleKind::Object,
    BibleKind::Relationship,
    BibleKind::Reference,
    BibleKind::Archive,
];

/// The kinds a file of the bible can be chosen to be.
const BIBLE_KINDS: [BibleKind; 9] = [
    BibleKind::Character,
    BibleKind::Cast,
    BibleKind::Place,
    BibleKind::Relationship,
    BibleKind::Secret,
    BibleKind::Reference,
    BibleKind::Seed,
    BibleKind::Outline,
    BibleKind::Archive,
];

/// The kinds a section of a cast can be chosen to be.
const SECTION_KINDS: [BibleKind; 5] = [
    BibleKind::Character,
    BibleKind::Relationship,
    BibleKind::Place,
    BibleKind::Reference,
    BibleKind::Archive,
];

/// The groups the author has to go through for this folder, in the order they are shown.
pub(crate) fn required_groups(scan: &Scan, kit: &Kit) -> Vec<GroupKind> {
    let mut groups = Vec::new();
    if bible_needed(scan, kit) {
        groups.push(GroupKind::Bible);
    }
    if scan.of(Role::Graph).next().is_some() {
        groups.push(GroupKind::Graph);
    }
    groups.extend([
        GroupKind::Characters,
        GroupKind::Relationships,
        GroupKind::Secrets,
        GroupKind::Branches,
    ]);
    if !documents(scan, kit).is_empty() {
        groups.push(GroupKind::Documents);
    }
    groups
}

fn first_line(text: &str) -> String {
    let line = after_heading(text)
        .lines()
        .map(str::trim)
        .find(|line| !line.is_empty() && !line.starts_with('-'))
        .or_else(|| {
            after_heading(text)
                .lines()
                .map(|line| line.trim().trim_start_matches("- "))
                .find(|line| !line.is_empty())
        })
        .unwrap_or_default();
    line.chars().take(180).collect()
}

fn plain_item(id: String, name: String, fields: Vec<ItemField>) -> MigrationItem {
    MigrationItem {
        id,
        name,
        draft: false,
        fields,
        draft_from: None,
        kind: None,
        kinds: Vec::new(),
        section: false,
        dated: false,
        published: None,
    }
}

/// The few words that show what a file or a section of the bible says, in the proposal.
fn quote_of(scan: &Scan, item: &BibleItem) -> String {
    if let Some(row) = &item.row {
        return row_text(row).chars().take(180).collect();
    }
    let found = scan.find(&item.file);
    match (item.body, found.and_then(|found| found.text.as_deref())) {
        (Some(body), Some(text)) => text[body.0..body.1].chars().take(180).collect(),
        (None, Some(text)) => first_line(text),
        _ => String::new(),
    }
}

fn characters_group(scan: &Scan, record: &Record, kit: &Kit) -> MigrationGroup {
    MigrationGroup {
        kind: GroupKind::Characters,
        label: String::new(),
        source: None,
        by_ai: false,
        decision: record.decision(GroupKind::Characters),
        items: profiles(scan, record, kit)
            .iter()
            .map(|item| {
                let quote = quote_of(scan, item);
                plain_item(
                    item.name_id(),
                    character_name(item, record),
                    vec![ItemField {
                        kind: ItemFieldKind::FromBible,
                        value: quote,
                    }],
                )
            })
            .collect(),
    }
}

/// The relationships or the secrets the files make themselves, by a label or by their names: each one
/// with who it is between, or who knows it.
fn own_items(scan: &Scan, record: &Record, kit: &Kit, kind: GroupKind) -> Vec<MigrationItem> {
    let wanted = if kind == GroupKind::Relationships {
        BibleKind::Relationship
    } else {
        BibleKind::Secret
    };
    bible_items(scan, record, kit)
        .iter()
        .filter(|item| item.kind == wanted && item.makes_its_own())
        .map(|item| {
            let who = if wanted == BibleKind::Relationship {
                (ItemFieldKind::Between, item.between.join(" · "))
            } else {
                (ItemFieldKind::KnownBy, item.know.join(" · "))
            };
            plain_item(
                item.id.clone(),
                record.name_of(&item.id, &item.title),
                vec![
                    ItemField {
                        kind: who.0,
                        value: who.1,
                    },
                    ItemField {
                        kind: ItemFieldKind::FromBible,
                        value: quote_of(scan, item),
                    },
                ],
            )
        })
        .collect()
}

fn bible_group(scan: &Scan, record: &Record, kit: &Kit) -> MigrationGroup {
    MigrationGroup {
        kind: GroupKind::Bible,
        label: String::new(),
        source: None,
        by_ai: false,
        decision: record.decision(GroupKind::Bible),
        items: bible_items(scan, record, kit)
            .into_iter()
            .map(|item| {
                let quote = quote_of(scan, &item);
                let name = if item.kind == BibleKind::Character {
                    character_name(&item, record)
                } else {
                    record.name_of(&item.id, &item.title)
                };
                MigrationItem {
                    kind: Some(item.kind),
                    kinds: if item.section {
                        SECTION_KINDS.to_vec()
                    } else {
                        BIBLE_KINDS.to_vec()
                    },
                    section: item.section,
                    ..plain_item(item.id.clone(), name, bible_fields(&item, quote))
                }
            })
            .collect(),
    }
}

/// The lines of an item of the bible: where it comes from, what it says, and what its label made of it.
fn bible_fields(item: &BibleItem, quote: String) -> Vec<ItemField> {
    let mut fields = vec![
        ItemField {
            kind: ItemFieldKind::Source,
            value: item.file.clone(),
        },
        ItemField {
            kind: ItemFieldKind::FromBible,
            value: quote,
        },
    ];
    let note = match (&item.root, &item.fallback) {
        (Some(root), _) => Some(format!("Raíz · {}", root_word(root))),
        (None, Some(word)) => Some(format!(
            "Una referencia: este tipo de obra no tiene «{word}»"
        )),
        _ => None,
    };
    fields.extend(note.map(|value| ItemField {
        kind: ItemFieldKind::Note,
        value,
    }));
    fields
}

/// The word of a root type a label asked for.
fn root_word(root: &str) -> &str {
    LABEL_ROOTS
        .iter()
        .find(|(_, id, _)| id == &root)
        .map_or(root, |(_, _, shown)| shown)
}

fn graph_group(scan: &Scan, record: &Record, kit: &Kit) -> MigrationGroup {
    let mut buckets: BTreeMap<String, (BibleKind, Vec<GraphNote>)> = BTreeMap::new();
    for note in graph_notes(scan, record, kit) {
        buckets
            .entry(note.bucket.clone())
            .or_insert_with(|| (note.kind, Vec::new()))
            .1
            .push(note);
    }
    MigrationGroup {
        kind: GroupKind::Graph,
        label: String::new(),
        source: None,
        by_ai: false,
        decision: record.decision(GroupKind::Graph),
        items: buckets
            .into_iter()
            .map(|(bucket, (kind, notes))| {
                let names: Vec<&str> = notes
                    .iter()
                    .take(6)
                    .map(|note| note.title.as_str())
                    .collect();
                MigrationItem {
                    kind: Some(kind),
                    kinds: GRAPH_KINDS.to_vec(),
                    ..plain_item(
                        bucket_id(&bucket),
                        format!("{bucket} · {}", notes.len()),
                        vec![ItemField {
                            kind: ItemFieldKind::FromBible,
                            value: names.join(", "),
                        }],
                    )
                }
            })
            .collect(),
    }
}

fn documents_group(scan: &Scan, record: &Record, kit: &Kit) -> MigrationGroup {
    MigrationGroup {
        kind: GroupKind::Documents,
        label: String::new(),
        source: None,
        by_ai: false,
        decision: record.decision(GroupKind::Documents),
        items: documents(scan, kit)
            .into_iter()
            .map(|document| {
                plain_item(
                    document.id.to_owned(),
                    document.to.clone(),
                    vec![
                        ItemField {
                            kind: ItemFieldKind::Source,
                            value: document.from.clone(),
                        },
                        ItemField {
                            kind: ItemFieldKind::FromBible,
                            value: document.summary,
                        },
                    ],
                )
            })
            .collect(),
    }
}

fn branch_item(branch: Branch, kit: &Kit) -> MigrationItem {
    let mut fields = vec![ItemField {
        kind: ItemFieldKind::Level,
        value: if branch.label.is_empty() {
            kit.node_type(&branch.level)
                .map(|level| level.label_for(branch.order))
                .unwrap_or_default()
        } else {
            branch.label.clone()
        },
    }];
    if let Some(day) = &branch.published {
        fields.push(ItemField {
            kind: ItemFieldKind::Published,
            value: day.clone(),
        });
    }
    if let Some(hint) = &branch.hint {
        fields.push(ItemField {
            kind: ItemFieldKind::Status,
            value: hint.clone(),
        });
    }
    MigrationItem {
        id: format!("branches:{}", branch.legacy),
        name: branch.title,
        draft: branch.level == "part" && branch.state == PartState::Draft,
        fields,
        draft_from: None,
        kind: None,
        kinds: Vec::new(),
        section: false,
        dated: true,
        published: branch.published,
    }
}

/// The groups of the proposal, with what the AI proposed and what the author decided.
pub(crate) fn groups(scan: &Scan, record: &Record, kit: &Kit) -> Vec<MigrationGroup> {
    let all = branches(scan, record, kit);
    let mut out = Vec::new();
    let needed = required_groups(scan, kit);
    if needed.contains(&GroupKind::Bible) {
        out.push(bible_group(scan, record, kit));
    }
    if needed.contains(&GroupKind::Graph) {
        out.push(graph_group(scan, record, kit));
    }
    out.push(characters_group(scan, record, kit));
    for kind in [GroupKind::Relationships, GroupKind::Secrets] {
        let ai: Vec<_> = record
            .ai
            .iter()
            .filter(|group| group.kind == kind)
            .collect();
        out.push(MigrationGroup {
            kind,
            label: String::new(),
            source: ai.first().map(|group| group.source.clone()),
            by_ai: true,
            decision: record.decision(kind),
            items: own_items(scan, record, kit, kind)
                .into_iter()
                .chain(
                    ai.iter()
                        .flat_map(|group| &group.items)
                        .map(|item| ai_item(item, kind, record, &all, kit)),
                )
                .collect(),
        });
    }
    out.push(MigrationGroup {
        kind: GroupKind::Branches,
        label: String::new(),
        source: None,
        by_ai: false,
        decision: record.decision(GroupKind::Branches),
        items: all
            .into_iter()
            .map(|branch| branch_item(branch, kit))
            .collect(),
    });
    if needed.contains(&GroupKind::Documents) {
        out.push(documents_group(scan, record, kit));
    }
    out
}

/// The branch a path of the manuscript stands for: the part or the folder it names, or the first part of the
/// file that holds many.
fn branch_of<'a>(path: &str, all: &'a [Branch]) -> Option<&'a Branch> {
    all.iter()
        .find(|branch| branch.legacy == path)
        .or_else(|| {
            all.iter().find(|branch| {
                branch.legacy.starts_with(&format!("{path}#")) && branch.level == "part"
            })
        })
        .or_else(|| {
            all.iter()
                .find(|branch| path.starts_with(&format!("{}/", branch.legacy)))
        })
}

fn draft_from(path: &str, all: &[Branch], kit: &Kit) -> DraftFrom {
    let mut chain = Vec::new();
    let mut at = branch_of(path, all);
    while let Some(branch) = at {
        chain.push(branch);
        at = branch
            .parent
            .as_deref()
            .and_then(|parent| all.iter().find(|known| known.legacy == parent));
    }
    chain.reverse();
    let mut place: Vec<PlaceLevel> = chain
        .iter()
        .filter_map(|branch| {
            let level = kit.node_type(&branch.level)?;
            let label = level.label_for(branch.order);
            Some(PlaceLevel {
                noun: level.noun.clone(),
                number: label
                    .strip_prefix(&level.label)
                    .unwrap_or(&label)
                    .trim()
                    .to_owned(),
                gender: match level.gender {
                    vivarium_core::Gender::Masculine => Gender::Masculine,
                    vivarium_core::Gender::Feminine => Gender::Feminine,
                },
            })
        })
        .collect();
    if place.len() > 2 {
        place.remove(0);
    }
    DraftFrom {
        path: path.to_owned(),
        place,
    }
}

fn ai_item(
    item: &AiItem,
    kind: GroupKind,
    record: &Record,
    all: &[Branch],
    kit: &Kit,
) -> MigrationItem {
    let mut fields = Vec::new();
    if kind == GroupKind::Relationships {
        fields.push(ItemField {
            kind: ItemFieldKind::Between,
            value: item.between.join(" · "),
        });
        if let Some(label) = record.label_of(&item.id, item.label.as_ref()) {
            fields.push(ItemField {
                kind: ItemFieldKind::Label,
                value: label,
            });
        }
    } else {
        fields.push(ItemField {
            kind: ItemFieldKind::KnownBy,
            value: item
                .known_by
                .iter()
                .map(|known| known.who.as_str())
                .collect::<Vec<_>>()
                .join(" · "),
        });
    }
    fields.push(ItemField {
        kind: ItemFieldKind::FromBible,
        value: item.quote.clone(),
    });
    MigrationItem {
        draft: item.draft_from.is_some(),
        draft_from: item
            .draft_from
            .as_deref()
            .map(|path| draft_from(path, all, kit)),
        ..plain_item(
            item.id.clone(),
            record.name_of(&item.id, &item.name),
            fields,
        )
    }
}

/// Whether a group has been decided as accepted.
pub(crate) fn accepted(record: &Record, kind: GroupKind) -> bool {
    record.decision(kind) == GroupDecision::Accepted
}
