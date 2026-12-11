//! The inventory, the plan and the proposal's groups: everything the first three steps show, read from
//! the folder and from what Vivarium kept of it.

use std::collections::{BTreeMap, BTreeSet};

use vivarium_core::{Kit, after_heading, heading, numbered, read_part, slug};

use super::record::Record;
use super::scan::{Found, Role, Scan};
use super::view::{
    DraftFrom, GroupDecision, GroupKind, Inventory, ItemField, ItemFieldKind, MigrationGroup,
    MigrationItem, PlaceLevel, PlanHow, PlanKind, PlanRow,
};

pub(crate) fn inventory(scan: &Scan) -> Inventory {
    let count = |roles: &[Role]| {
        let found = scan
            .files
            .iter()
            .filter(|found| roles.contains(&found.role))
            .count();
        u32::try_from(found).unwrap_or(u32::MAX)
    };
    Inventory {
        bible: count(&[Role::Character, Role::Relationships, Role::Secrets]),
        manuscript: count(&[Role::Part]),
        tone_and_skills: count(&[Role::Tone, Role::Skill]),
        unrecognized: scan
            .files
            .iter()
            .filter(|found| matches!(found.role, Role::Unrecognized | Role::Unreadable))
            .map(|found| found.rel.clone())
            .collect(),
    }
}

/// A branch of the migrated work: an episode, a chapter or a part.
#[derive(Debug, Clone)]
pub(crate) struct Branch {
    /// The folder or file of the manuscript it comes from, relative to the folder.
    pub(crate) legacy: String,
    pub(crate) level: &'static str,
    pub(crate) title: String,
    pub(crate) order: u32,
    /// The file it becomes, relative to the folder.
    pub(crate) target: String,
    /// For a part, the file it is made from.
    pub(crate) source: Option<String>,
    pub(crate) published: Option<String>,
}

/// The folders the branches made so far sit in, so that each one is made once.
struct Layout<'a> {
    record: &'a Record,
    out: Vec<Branch>,
    episodes: BTreeMap<String, String>,
    chapters: BTreeMap<String, String>,
    by_parent: BTreeMap<String, u32>,
}

impl Layout<'_> {
    /// The folder of the episode a part is in, made when it is the first part of it.
    fn episode(&mut self, parts: &[&str]) -> String {
        let at = format!("{}/{}", parts[0], parts[1]);
        if !self.episodes.contains_key(&at) {
            let (number, name) = numbered(parts[1]);
            let order = number.unwrap_or_else(|| next_among(&self.episodes));
            let title = self.record.name_of(&format!("branches:{at}"), &name);
            let dir = format!("ep{order}-{}", slug(&title));
            self.out.push(Branch {
                legacy: at.clone(),
                level: "episode",
                title,
                order,
                target: format!("branches/{dir}/branch.md"),
                source: None,
                published: None,
            });
            self.episodes.insert(at.clone(), format!("branches/{dir}"));
        }
        self.episodes[&at].clone()
    }

    /// The folder of the chapter a part is in, inside `folder`.
    fn chapter(&mut self, parts: &[&str], folder: &str) -> String {
        let at = format!("{}/{}/{}", parts[0], parts[1], parts[2]);
        if !self.chapters.contains_key(&at) {
            let (number, name) = numbered(parts[2]);
            let order = number.unwrap_or_else(|| next_among(&self.chapters));
            let title = self.record.name_of(&format!("branches:{at}"), &name);
            let dir = format!("{folder}/ch-{order:02}-{}", slug(&title));
            self.out.push(Branch {
                legacy: at.clone(),
                level: "chapter",
                title,
                order,
                target: format!("{dir}/branch.md"),
                source: None,
                published: None,
            });
            self.chapters.insert(at.clone(), dir);
        }
        self.chapters[&at].clone()
    }

    fn part(&mut self, part: &Found, folder: &str, part_label: &dyn Fn(u32) -> String) {
        let position = self.by_parent.entry(folder.to_owned()).or_insert(0);
        *position += 1;
        let name = part.rel.rsplit('/').next().unwrap_or_default();
        let order = numbered(name).0.unwrap_or(*position);
        let read = part.text.as_deref().map(read_part);
        let title = self.record.name_of(
            &format!("branches:{}", part.rel),
            &read
                .as_ref()
                .and_then(|read| read.title.clone())
                .unwrap_or_else(|| part_label(order)),
        );
        self.out.push(Branch {
            legacy: part.rel.clone(),
            level: "part",
            title,
            order,
            target: format!("{folder}/part-{order}.md"),
            source: Some(part.rel.clone()),
            published: read.and_then(|read| read.published),
        });
    }
}

/// The branches the manuscript becomes, in tree order.
pub(crate) fn branches(scan: &Scan, record: &Record, kit: &Kit) -> Vec<Branch> {
    let part_label = |n: u32| {
        kit.level("part")
            .map_or_else(String::new, |l| l.label_for(n))
    };
    let mut layout = Layout {
        record,
        out: Vec::new(),
        episodes: BTreeMap::new(),
        chapters: BTreeMap::new(),
        by_parent: BTreeMap::new(),
    };
    for part in scan.of(Role::Part) {
        let parts: Vec<&str> = part.rel.split('/').collect();
        let mut folder = "branches".to_owned();
        if parts.len() >= 3 {
            folder = layout.episode(&parts);
        }
        if parts.len() == 4 {
            folder = layout.chapter(&parts, &folder);
        }
        layout.part(part, &folder, &part_label);
    }
    layout.out
}

fn next_among(known: &BTreeMap<String, String>) -> u32 {
    u32::try_from(known.len() + 1).unwrap_or(u32::MAX)
}

pub(crate) fn character_name(found: &Found, record: &Record) -> String {
    let title = found.text.as_deref().and_then(heading).unwrap_or_default();
    record.name_of(&format!("characters:{}", found.rel), &title)
}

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

pub(crate) fn plan(scan: &Scan, kit: &Kit) -> Vec<PlanRow> {
    let mut rows: Vec<PlanRow> = scan
        .of(Role::Character)
        .map(|found| {
            let name = found.text.as_deref().and_then(heading).unwrap_or_default();
            row(&found.rel, name, PlanKind::Character, PlanHow::NoAi)
        })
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
    rows.extend(manuscript_rows(scan, kit));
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
    rows.extend(by_hand_rows(scan));
    rows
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

/// One row for each folder of the manuscript that holds parts, and one for each part kept on its own.
fn manuscript_rows(scan: &Scan, kit: &Kit) -> Vec<PlanRow> {
    let mut folders: BTreeMap<String, Vec<&Found>> = BTreeMap::new();
    for part in scan.of(Role::Part) {
        let parent = part.rel.rsplit_once('/').map_or("", |(parent, _)| parent);
        folders.entry(parent.to_owned()).or_default().push(part);
    }
    let level = |id: &str| kit.level(id);
    let mut rows = Vec::new();
    for (folder, parts) in folders {
        let depth = folder.split('/').count();
        let name = folder.rsplit('/').next().unwrap_or_default();
        let (number, _) = numbered(name);
        let part = level("part");
        let count = parts.len();
        let noun = part.map_or("parte", |p| if count == 1 { &p.noun } else { &p.plural });
        let to = match (depth, number) {
            (3, Some(n)) => level("chapter").map(|l| l.label_for(n)),
            (2, Some(n)) => level("episode").map(|l| l.label_for(n)),
            _ => None,
        }
        .map_or_else(
            || format!("{count} {noun}"),
            |label| format!("{label} · {count} {noun}"),
        );
        rows.push(PlanRow {
            from: format!("{folder}/"),
            to,
            kind: PlanKind::Branches,
            how: PlanHow::NoAi,
            detail: String::new(),
        });
    }
    rows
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

fn characters_group(scan: &Scan, record: &Record) -> MigrationGroup {
    MigrationGroup {
        kind: GroupKind::Characters,
        label: String::new(),
        source: None,
        by_ai: false,
        decision: record.decision(GroupKind::Characters),
        items: scan
            .of(Role::Character)
            .map(|found| MigrationItem {
                id: format!("characters:{}", found.rel),
                name: character_name(found, record),
                draft: false,
                fields: vec![ItemField {
                    kind: ItemFieldKind::FromBible,
                    value: found.text.as_deref().map(first_line).unwrap_or_default(),
                }],
                draft_from: None,
            })
            .collect(),
    }
}

fn branch_item(branch: Branch, kit: &Kit) -> MigrationItem {
    let mut fields = vec![ItemField {
        kind: ItemFieldKind::Level,
        value: kit
            .level(branch.level)
            .map(|level| level.label_for(branch.order))
            .unwrap_or_default(),
    }];
    if let Some(day) = &branch.published {
        fields.push(ItemField {
            kind: ItemFieldKind::Published,
            value: day.clone(),
        });
    }
    MigrationItem {
        id: format!("branches:{}", branch.legacy),
        name: branch.title,
        draft: branch.level == "part" && branch.published.is_none(),
        fields,
        draft_from: None,
    }
}

/// The groups of the proposal, with what the AI proposed and what the author decided.
pub(crate) fn groups(scan: &Scan, record: &Record, kit: &Kit) -> Vec<MigrationGroup> {
    let all = branches(scan, record, kit);
    let mut out = vec![characters_group(scan, record)];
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
            items: ai
                .iter()
                .flat_map(|group| &group.items)
                .map(|item| ai_item(item, kind, record, &all, kit))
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
    out
}

fn draft_from(path: &str, all: &[Branch], kit: &Kit) -> DraftFrom {
    let mut place: Vec<PlaceLevel> = all
        .iter()
        .filter(|branch| branch.legacy == path || path.starts_with(&format!("{}/", branch.legacy)))
        .filter_map(|branch| {
            let level = kit.level(branch.level)?;
            let label = level.label_for(branch.order);
            Some(PlaceLevel {
                noun: level.noun.clone(),
                number: label
                    .strip_prefix(&level.label)
                    .unwrap_or(&label)
                    .trim()
                    .to_owned(),
                gender: match level.gender {
                    vivarium_core::Gender::Masculine => crate::payload::Gender::Masculine,
                    vivarium_core::Gender::Feminine => crate::payload::Gender::Feminine,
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
    item: &super::record::AiItem,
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
        id: item.id.clone(),
        name: record.name_of(&item.id, &item.name),
        draft: item.draft_from.is_some(),
        fields,
        draft_from: item
            .draft_from
            .as_deref()
            .map(|path| draft_from(path, all, kit)),
    }
}

/// Whether a group has been decided as accepted.
pub(crate) fn accepted(record: &Record, kind: GroupKind) -> bool {
    record.decision(kind) == GroupDecision::Accepted
}
