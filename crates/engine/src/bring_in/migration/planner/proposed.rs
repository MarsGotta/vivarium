//! What the assistants proposed and the author accepted: the relationships and the secrets, each one a
//! root with its quote of the bible.

use vivarium_core::{RootSpec, quote, relative, root_file, slug};

use super::{Planner, left};
use crate::bring_in::migration::plan::{self, accepted};
use crate::bring_in::migration::record::AiItem;
use crate::bring_in::migration::scan::Role;
use crate::bring_in::migration::units::{Make, Unit, Write};
use crate::bring_in::migration::view::{BibleKind, GroupKind};

impl Planner<'_> {
    /// The relationships and the secrets the AI proposed, one unit for each file of the bible.
    pub(super) fn proposed(&mut self, role: Role, kind: GroupKind, noun: &str) {
        let wanted = if kind == GroupKind::Relationships {
            BibleKind::Relationship
        } else {
            BibleKind::Secret
        };
        let scan = self.scan;
        for found in scan.of_roles(&[Role::Character, role]) {
            if plan::kind_of(found, self.record, self.kit) != wanted {
                continue;
            }
            let items: Vec<&AiItem> = self
                .record
                .ai
                .iter()
                .filter(|group| group.kind == kind && group.source == found.rel)
                .flat_map(|group| &group.items)
                .collect();
            if !accepted(self.record, kind) || items.is_empty() {
                self.by_hand.push(left(&found.rel));
                continue;
            }
            let writes = items
                .into_iter()
                .map(|item| self.proposed_root(kind, noun, item, &found.rel))
                .collect();
            self.units.push(Unit {
                to: Vec::new(),
                label: match kind {
                    GroupKind::Relationships => "Relaciones".to_owned(),
                    _ => "Secretos".to_owned(),
                },
                moves: vec![self.sp(&found.rel)],
                writes,
            });
        }
    }

    fn proposed_root(&mut self, kind: GroupKind, noun: &str, item: &AiItem, from: &str) -> Write {
        let name = self.record.name_of(&item.id, &item.name);
        let folder_of = if kind == GroupKind::Relationships {
            "roots/relationships"
        } else {
            "roots/secrets"
        };
        let target = self.taken.unique(format!("{folder_of}/{}.md", slug(&name)));
        if kind == GroupKind::Relationships {
            let between = self.roots_named(&item.between);
            if between.len() == 2 {
                self.proposed_between.push((between, target.clone()));
            }
        }
        self.drafts += u32::from(item.draft_from.is_some());
        let characters: Vec<(Vec<String>, String)> = self
            .characters
            .iter()
            .map(|named| (named.names.clone(), named.target.clone()))
            .collect();
        let text = ai_root(&AiRoot {
            noun,
            folder: folder_of,
            name: &name,
            item,
            label: self.record.label_of(&item.id, item.label.as_ref()),
            characters: &characters,
            parts: &self.parts,
            archived: &format!("archive/{from}"),
        });
        Write {
            target: self.sp(&target),
            make: Make::Text { text },
        }
    }
}

struct AiRoot<'a> {
    noun: &'a str,
    folder: &'a str,
    name: &'a str,
    item: &'a AiItem,
    label: Option<String>,
    characters: &'a [(Vec<String>, String)],
    parts: &'a [(String, String)],
    archived: &'a str,
}

impl AiRoot<'_> {
    /// The root made for a character of the bible, as a link from the roots' folder.
    fn resolve(&self, who: &str) -> Option<String> {
        let who = who.to_lowercase();
        self.characters
            .iter()
            .find(|(names, _)| names.contains(&who))
            .map(|(_, target)| relative(self.folder, target))
    }

    /// The branch made from a part of the manuscript, as a link from the roots' folder. A file that holds
    /// many stands for its first part.
    fn part(&self, legacy: &str) -> Option<String> {
        self.parts
            .iter()
            .find(|(known, _)| known == legacy)
            .or_else(|| {
                self.parts
                    .iter()
                    .find(|(known, _)| known.starts_with(&format!("{legacy}#")))
            })
            .map(|(_, target)| relative(self.folder, target))
    }

    /// The lines that say who knows a secret, and since which part.
    fn known_by(&self) -> Vec<String> {
        self.item
            .known_by
            .iter()
            .filter_map(|known| {
                let who = self.resolve(&known.who)?;
                let since = match known.since.as_deref() {
                    None | Some("always") => Some("always".to_owned()),
                    Some(legacy) => self.part(legacy),
                };
                Some(since.map_or_else(
                    || format!("  - who: {who}"),
                    |since| format!("  - who: {who}\n    since: {since}"),
                ))
            })
            .collect()
    }
}

fn ai_root(root: &AiRoot<'_>) -> String {
    let mut lines = Vec::new();
    if let [first, second] = root.item.between.as_slice()
        && let (Some(a), Some(b)) = (root.resolve(first), root.resolve(second))
    {
        lines.push(format!("x-vivarium-between:\n  - {a}\n  - {b}"));
    }
    if let Some(label) = &root.label {
        lines.push(format!("x-vivarium-label: {}", quote(label)));
    }
    let known = root.known_by();
    if !known.is_empty() {
        lines.push(format!("x-vivarium-known-by:\n{}", known.join("\n")));
    }
    let mut sources = Vec::new();
    if let Some(legacy) = &root.item.draft_from
        && let Some(link) = root.part(legacy)
    {
        sources.push(link);
    }
    sources.push(relative(root.folder, root.archived));
    root_file(&RootSpec {
        kind: root.noun,
        title: root.name,
        draft: root.item.draft_from.is_some(),
        lines,
        sources,
        body: &root.item.quote,
    })
}
