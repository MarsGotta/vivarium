//! What the bible becomes: a root, a cast of roots or a document of the work for each of its files and
//! sections, as the author chose.

use vivarium_core::after_heading;

use super::{Named, Pending, Planner, left};
use crate::bring_in::migration::plan::{self, accepted};
use crate::bring_in::migration::sheet::sheet_lines;
use crate::bring_in::migration::units::{Make, RootBody, Unit, Write, hash_of};
use crate::bring_in::migration::view::{BibleKind, GroupKind};

impl Planner<'_> {
    /// Whether the author accepted what a file of the bible becomes: the group of that kind and, for a cast
    /// with characters, the group of characters too.
    fn bible_accepted(&self, file: &plan::BibleItem, items: &[plan::BibleItem]) -> bool {
        let group = match file.kind {
            BibleKind::Character => GroupKind::Characters,
            BibleKind::Relationship => GroupKind::Relationships,
            BibleKind::Secret => GroupKind::Secrets,
            _ => GroupKind::Bible,
        };
        let characters = file.kind == BibleKind::Cast
            && items.iter().any(|item| {
                item.section && item.file == file.file && item.kind == BibleKind::Character
            });
        accepted(self.record, group)
            && (!characters || accepted(self.record, GroupKind::Characters))
    }

    /// The bible: a root, a cast of roots, the Zeed or the outline for each file, as the author chose.
    pub(super) fn bible(&mut self) {
        let items = plan::bible_items(self.scan, self.record, self.kit);
        for file in items.iter().filter(|item| !item.section) {
            match file.kind {
                BibleKind::Relationship | BibleKind::Secret if !file.makes_its_own() => {}
                _ if !self.bible_accepted(file, &items) => self.by_hand.push(left(&file.file)),
                BibleKind::Seed | BibleKind::Outline | BibleKind::Archive => {
                    self.bible_document(file);
                }
                _ => self.bible_roots(file, &items),
            }
        }
    }

    /// A file of the bible that is a root, or a cast of them.
    fn bible_roots(&mut self, file: &plan::BibleItem, items: &[plan::BibleItem]) {
        match file.kind {
            BibleKind::Character => self.profile(file),
            BibleKind::Cast => self.cast(file, items),
            BibleKind::Place => self.single(file, "Place"),
            BibleKind::Object => self.single(file, "Object"),
            BibleKind::Relationship => self.own_root(file, "Relationship"),
            BibleKind::Secret => self.own_root(file, "Secret"),
            _ => self.single(file, file.root.as_deref().unwrap_or("Reference")),
        }
    }

    /// A relationship or a secret a file is, by its label or by the names in its title: a root that is
    /// linked to the characters it names once they are all planned.
    fn own_root(&mut self, item: &plan::BibleItem, kind: &'static str) {
        let name = self.record.name_of(&item.id, &item.title);
        let (_, mut write) = self.root_write(kind, &name, &item.file, RootBody::AfterHeading);
        if let Make::Root { aliases, bonds, .. } = &mut write.make {
            aliases.extend(item.aliases.clone());
            bonds.extend(item.bonds.clone());
        }
        self.pending.push(Pending {
            at: (self.units.len(), 0),
            kind,
            between: item.between.clone(),
            know: item.know.clone(),
            not_know: item.not_know.clone(),
            cells: Vec::new(),
            name: name.clone(),
            guessed: item.said == plan::Said::Guess,
        });
        self.units.push(Unit {
            to: Vec::new(),
            label: format!("Biblia · {name}"),
            moves: vec![self.sp(&item.file)],
            writes: vec![write],
        });
    }

    /// A file of the bible that is the Zeed or the outline of the work, or is left out.
    fn bible_document(&mut self, file: &plan::BibleItem) {
        let source = file.file.as_str();
        match file.kind {
            BibleKind::Seed => self.document(source, "Zeed", "zeed.md", "Zeed"),
            BibleKind::Outline => self.document(source, "Outline", "outline.md", "Escaleta"),
            _ => self.archive_as_it_is(source),
        }
    }

    fn profile(&mut self, item: &plan::BibleItem) {
        let name = plan::character_name(item, self.record);
        let (target, mut write) =
            self.root_write("Character", &name, &item.file, RootBody::AfterHeading);
        let said = self
            .scan
            .find(&item.file)
            .and_then(|found| found.text.as_deref())
            .map(after_heading)
            .map(|text| sheet_lines(&self.kit.id, "Character", text))
            .unwrap_or_default();
        if let Make::Root {
            aliases,
            bonds,
            lines,
            ..
        } = &mut write.make
        {
            aliases.extend(item.aliases.clone());
            bonds.extend(item.bonds.clone());
            lines.extend(said);
        }
        let names: Vec<String> = std::iter::once(name.clone())
            .chain(item.aliases.iter().cloned())
            .collect();
        if let Some(known) = self.same_character(&names) {
            self.fold_into(known, write, &names);
            return self.archived_only(format!("Personajes · {name}"), vec![self.sp(&item.file)]);
        }
        self.characters.push(Named {
            names: names.iter().map(|name| name.to_lowercase()).collect(),
            target,
            at: Some((self.units.len(), 0)),
        });
        self.units.push(Unit {
            to: Vec::new(),
            label: format!("Personajes · {name}"),
            moves: vec![self.sp(&item.file)],
            writes: vec![write],
        });
    }

    fn single(&mut self, item: &plan::BibleItem, kind: &str) {
        let name = self.record.name_of(&item.id, &item.title);
        let (_, mut write) = self.root_write(kind, &name, &item.file, RootBody::AfterHeading);
        if let Make::Root { aliases, bonds, .. } = &mut write.make {
            aliases.extend(item.aliases.clone());
            bonds.extend(item.bonds.clone());
        }
        self.units.push(Unit {
            to: Vec::new(),
            label: format!("Biblia · {name}"),
            moves: vec![self.sp(&item.file)],
            writes: vec![write],
        });
    }

    /// The root a section of a cast, or a row of a table in one, becomes, when the author kept it and
    /// accepted its group.
    fn section_root(
        &mut self,
        section: &plan::BibleItem,
        hash: &str,
    ) -> Option<(&'static str, String, String, Write)> {
        let (kind, group) = match section.kind {
            BibleKind::Character => ("Character", GroupKind::Characters),
            BibleKind::Relationship => ("Relationship", GroupKind::Relationships),
            BibleKind::Place => ("Place", GroupKind::Bible),
            BibleKind::Reference => ("Reference", GroupKind::Bible),
            _ => return None,
        };
        if !accepted(self.record, group) {
            return None;
        }
        let body = match &section.row {
            Some(row) => RootBody::Text {
                text: plan::row_text(row),
            },
            None => {
                let (start, end) = section.body?;
                RootBody::Span {
                    start,
                    end,
                    hash: hash.to_owned(),
                }
            }
        };
        let name = if kind == "Character" {
            plan::character_name(section, self.record)
        } else {
            self.record.name_of(&section.id, &section.title)
        };
        let said = self.sheet_of(kind, &section.file, &body);
        let (target, mut write) = self.root_write(kind, &name, &section.file, body);
        if let Make::Root { lines, .. } = &mut write.make {
            lines.extend(said);
        }
        Some((kind, name, target, write))
    }

    /// The header lines the data sheet a section's text opens with gives its root.
    fn sheet_of(&self, kind: &str, file: &str, body: &RootBody) -> Vec<String> {
        let text = match body {
            RootBody::Text { text } => Some(text.as_str()),
            RootBody::Span { start, end, .. } => self
                .scan
                .find(file)
                .and_then(|found| found.text.as_deref())
                .and_then(|text| text.get(*start..*end)),
            _ => None,
        };
        text.map_or_else(Vec::new, |text| sheet_lines(&self.kit.id, kind, text))
    }

    /// A cast: the file is archived once and each of its sections becomes the root the author chose.
    fn cast(&mut self, file: &plan::BibleItem, items: &[plan::BibleItem]) {
        let text = self
            .scan
            .find(&file.file)
            .and_then(|found| found.text.clone())
            .unwrap_or_default();
        let hash = hash_of(&text);
        let mut writes = Vec::new();
        let first = self.units.len();
        for section in items
            .iter()
            .filter(|item| item.section && item.file == file.file)
        {
            let Some((kind, name, target, write)) = self.section_root(section, &hash) else {
                continue;
            };
            if kind == "Character" {
                let names = vec![name.clone()];
                if let Some(known) = self.same_character(&names) {
                    self.fold_into(known, write, &names);
                    continue;
                }
                self.characters.push(Named {
                    names: vec![name.to_lowercase()],
                    target,
                    at: Some((first, writes.len())),
                });
            } else if kind == "Relationship" {
                self.pending.push(Pending {
                    at: (first, writes.len()),
                    kind: "Relationship",
                    between: section.between.clone(),
                    know: Vec::new(),
                    not_know: Vec::new(),
                    cells: Vec::new(),
                    name,
                    guessed: section.said == plan::Said::Guess,
                });
            }
            writes.push(write);
        }
        self.units.push(Unit {
            to: Vec::new(),
            label: format!("Reparto · {}", file.title),
            moves: vec![self.sp(&file.file)],
            writes,
        });
        self.knowledge_entries(&file.file, &text);
    }

    /// A whole file that becomes a document of the work.
    fn document(&mut self, source: &str, kind: &str, target: &str, label: &str) {
        let target = self.taken.unique(target.to_owned());
        self.units.push(Unit {
            to: Vec::new(),
            label: label.to_owned(),
            moves: vec![self.sp(source)],
            writes: vec![Write {
                target: self.sp(&target),
                make: Make::Document {
                    kind: kind.to_owned(),
                    source: self.sp(source),
                },
            }],
        });
    }
}
