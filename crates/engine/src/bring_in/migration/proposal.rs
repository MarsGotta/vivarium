//! What the assistants propose for the groups the folder does not spell out: an earlier proposal is cleared,
//! and what they say of each file of the bible is kept in the record only when it is made of what the
//! folder holds.

use std::path::Path;

use vivarium_core::Kit;

use crate::base::error::EngineError;
use crate::bring_in::migration::record::{AiGroup, AiItem, KnownBy, Record};
use crate::bring_in::migration::scan::{self, Role};
use crate::bring_in::migration::view::{BibleKind, GroupKind};
use crate::bring_in::migration::{folder_dir, invalid, load, plan, save};
use crate::store::Store;
use crate::team::proposals;

/// Clears an earlier proposal before the AI makes another.
pub(crate) fn start_proposal(
    store: &mut Store,
    space: &Path,
    folder: &str,
    kit: &Kit,
) -> Result<Vec<(String, &'static str)>, EngineError> {
    let dir = folder_dir(space, folder)?;
    let mut record = load(space, folder)?;
    if record.applying.is_some() {
        return Err(invalid("the conversion already started"));
    }
    record.ai.clear();
    record.proposed = false;
    record.decisions.clear();
    record.corrections.clear();
    save(store, space, folder, &record)?;
    Ok(scan::scan(&dir, kit)?
        .files
        .iter()
        .map(|found| (found.rel.clone(), role_name(found.role)))
        .collect())
}

/// What the AI is told each kind of file is.
const ROLE_NAMES: [(Role, &str); 11] = [
    (Role::Character, "character"),
    (Role::Relationships, "relationships"),
    (Role::Secrets, "secrets"),
    (Role::Part, "part"),
    (Role::Tone, "tone"),
    (Role::Guide, "guide"),
    (Role::Graph, "graph"),
    (Role::Skill, "skill"),
    (Role::InTree, "in-tree"),
    (Role::Unrecognized, "unrecognized"),
    (Role::Unreadable, "unreadable"),
];

fn role_name(role: Role) -> &'static str {
    ROLE_NAMES
        .iter()
        .find(|(known, _)| *known == role)
        .map_or("unrecognized", |(_, name)| name)
}

/// Whether a character of the bible's profiles, or of the notes of its graph, has this name.
fn is_character(scan: &scan::Scan, record: &Record, kit: &Kit, name: &str) -> bool {
    let name = name.to_lowercase();
    plan::profiles(scan, record, kit)
        .iter()
        .any(|item| plan::character_name(item, record).to_lowercase() == name)
        || plan::graph_notes(scan, record, kit)
            .iter()
            .filter(|note| note.kind == BibleKind::Character)
            .any(|note| {
                note.title.to_lowercase() == name
                    || note
                        .aliases
                        .iter()
                        .any(|alias| alias.to_lowercase() == name)
            })
}

/// Whether a path is a part of the manuscript: a file of it, or a place in a file that holds many.
fn is_part(scan: &scan::Scan, path: &str) -> bool {
    let file = path.split('#').next().unwrap_or(path);
    scan.find(file)
        .is_some_and(|found| found.role == Role::Part)
}

/// Whether an item is made of what the bible says and of what the folder holds.
fn check_item(
    scan: &scan::Scan,
    record: &Record,
    kit: &Kit,
    kind: GroupKind,
    text: &str,
    item: &proposals::MigrationItem,
) -> Result<(), EngineError> {
    if item.name.trim().is_empty() || item.quote.trim().is_empty() {
        return Err(invalid("every item needs a name and the bible's words"));
    }
    if !text.contains(&item.quote) {
        return Err(invalid("the quote is not in that file of the bible"));
    }
    if let Some(path) = &item.draft_from
        && !is_part(scan, path)
    {
        return Err(invalid("draft_from is not a part of the manuscript"));
    }
    if kind == GroupKind::Relationships {
        check_relationship(scan, record, kit, item)
    } else {
        check_secret(scan, record, kit, item)
    }
}

fn check_relationship(
    scan: &scan::Scan,
    record: &Record,
    kit: &Kit,
    item: &proposals::MigrationItem,
) -> Result<(), EngineError> {
    let between = item.between.as_deref().unwrap_or_default();
    if between.len() == 2
        && between
            .iter()
            .all(|name| is_character(scan, record, kit, name))
    {
        Ok(())
    } else {
        Err(invalid(
            "a relationship is between two characters of the bible's profiles",
        ))
    }
}

fn check_secret(
    scan: &scan::Scan,
    record: &Record,
    kit: &Kit,
    item: &proposals::MigrationItem,
) -> Result<(), EngineError> {
    let since_ok = |since: &Option<String>| {
        since
            .as_deref()
            .is_none_or(|since| since == "always" || is_part(scan, since))
    };
    let valid = item
        .known_by
        .iter()
        .flatten()
        .all(|who| is_character(scan, record, kit, &who.who) && since_ok(&who.since));
    if valid {
        Ok(())
    } else {
        Err(invalid(
            "a secret is known by characters of the bible's profiles, since a part",
        ))
    }
}

fn kept_item(kind: GroupKind, source: &str, n: usize, item: &proposals::MigrationItem) -> AiItem {
    AiItem {
        id: format!("{kind:?}:{source}:{n}").to_lowercase(),
        name: item.name.trim().to_owned(),
        between: item.between.clone().unwrap_or_default(),
        label: item.label.clone().filter(|label| !label.trim().is_empty()),
        known_by: item
            .known_by
            .iter()
            .flatten()
            .map(|who| KnownBy {
                who: who.who.clone(),
                since: who.since.clone(),
            })
            .collect(),
        quote: item.quote.clone(),
        draft_from: item.draft_from.clone(),
    }
}

/// Keeps what the AI proposed for one file of the bible, when it is made of what the bible says.
pub(crate) fn propose(
    store: &mut Store,
    space: &Path,
    folder: &str,
    kit: &Kit,
    proposal: proposals::MigrationProposal,
) -> Result<String, EngineError> {
    let dir = folder_dir(space, folder)?;
    let scan = scan::scan(&dir, kit)?;
    let record = load(space, folder)?;
    let (kind, role) = match proposal.group {
        proposals::MigrationGroup::Relationships => (GroupKind::Relationships, Role::Relationships),
        proposals::MigrationGroup::Secrets => (GroupKind::Secrets, Role::Secrets),
    };
    let source = scan
        .find(&proposal.source)
        .filter(|found| found.role == role)
        .ok_or_else(|| invalid("that file is not a file of this group in the bible"))?;
    if proposal.items.is_empty() {
        return Err(invalid("a group needs at least one item"));
    }
    let text = source.text.as_deref().unwrap_or_default();
    let mut items = Vec::new();
    for (n, item) in proposal.items.iter().enumerate() {
        check_item(&scan, &record, kit, kind, text, item)?;
        items.push(kept_item(kind, &source.rel, n, item));
    }
    keep_group(store, space, folder, kind, source.rel.clone(), items)
}

/// Keeps the items of one file of the bible, in place of what the AI proposed for it before.
fn keep_group(
    store: &mut Store,
    space: &Path,
    folder: &str,
    kind: GroupKind,
    source: String,
    items: Vec<AiItem>,
) -> Result<String, EngineError> {
    let mut record = load(space, folder)?;
    record
        .ai
        .retain(|group| !(group.kind == kind && group.source == source));
    let said = format!("{} items of {source}", items.len());
    record.ai.push(AiGroup {
        kind,
        source,
        items,
    });
    save(store, space, folder, &record)?;
    Ok(said)
}

/// The proposal arrived whole.
pub(crate) fn finish_proposal(
    store: &mut Store,
    space: &Path,
    folder: &str,
) -> Result<(), EngineError> {
    let mut record = load(space, folder)?;
    record.proposed = true;
    save(store, space, folder, &record)
}
