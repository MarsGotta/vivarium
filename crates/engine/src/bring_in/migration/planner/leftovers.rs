//! What nothing else claims: a text of hers that comes in as a reference or a canon document, and what
//! is archived or left where it is.

use std::fs;

use vivarium_core::slug;

use super::{Planner, left};
use crate::bring_in::migration::plan::accepted;
use crate::bring_in::migration::scan::{self, Role};
use crate::bring_in::migration::units::{Make, RootBody, Unit, Write, archive_of};
use crate::bring_in::migration::view::{FileDecision, GroupKind};

impl Planner<'_> {
    pub(super) fn unrecognized(&mut self) {
        for found in self.scan.of(Role::Unrecognized) {
            if !self.as_reference(found) {
                self.archive_as_it_is(&found.rel);
            }
        }
        for found in self.scan.of(Role::Ignored) {
            self.by_hand.push(left(&found.rel));
        }
        for found in self.scan.of(Role::Unreadable) {
            match self.record.unreadable_decision(&found.rel) {
                Some(FileDecision::Archive) => self.archive_as_it_is(&found.rel),
                Some(FileDecision::Canon) => self.canon_of(&found.rel),
                Some(FileDecision::Skip) | None => self.by_hand.push(left(&found.rel)),
            }
        }
        let kept = self.scan.left.iter().map(|rel| left(rel));
        self.by_hand.extend(kept);
    }

    /// A text of her own that nothing recognizes comes in as a reference of the work, once the author
    /// accepted the bible; a README, the folder's own index, her guides and the typed notes of a graph that the
    /// kit does not map stay archived.
    fn as_reference(&mut self, found: &scan::Found) -> bool {
        let name = found.rel.rsplit('/').next().unwrap_or_default();
        let is_extra = self
            .scan
            .extras
            .iter()
            .any(|extra| extra.rel == self.sp(&found.rel));
        let Some(text) = found.text.as_deref() else {
            return false;
        };
        if !found.rel.ends_with(".md")
            || found.rel == "index.md"
            || name.to_lowercase().starts_with("readme")
            || is_extra
            // A note of a graph the kit does not map (its front matter has a type) is not a text of hers.
            || vivarium_core::front_field(text, "type").is_some()
            || !accepted(self.record, GroupKind::Bible)
        {
            return false;
        }
        let title = vivarium_core::front_field(text, "title")
            .or_else(|| vivarium_core::heading(text))
            .unwrap_or_else(|| vivarium_core::work_title(name.strip_suffix(".md").unwrap_or(name)));
        let name = self.record.name_of(&format!("bible:{}", found.rel), &title);
        let (_, write) = self.root_write("Reference", &name, &found.rel, RootBody::AfterHeading);
        // The original goes to the archive in a step of its own, before anything is made, so that a text
        // named like something the conversion makes (an old `outline.md`) is out of the way first.
        self.units.push(Unit {
            to: Vec::new(),
            label: format!("Referencias · {name}"),
            moves: vec![self.sp(&found.rel)],
            writes: Vec::new(),
        });
        self.units.push(Unit {
            to: Vec::new(),
            label: format!("Referencias · {name}"),
            moves: Vec::new(),
            writes: vec![write],
        });
        true
    }

    /// A transcript becomes a canon document of the work, and its original goes to the archive as it is.
    /// What cannot be read as a transcript is archived and left for the author's hand, as any other file.
    fn canon_of(&mut self, rel: &str) {
        let read = fs::read(self.space.join(self.sp(rel)))
            .ok()
            .and_then(|bytes| String::from_utf8(bytes).ok());
        let (Some(text), Some(format)) = (read, vivarium_core::CanonFormat::of(rel)) else {
            return self.archive_as_it_is(rel);
        };
        let stem = std::path::Path::new(rel)
            .file_stem()
            .and_then(|stem| stem.to_str())
            .map(slug)
            .filter(|stem| !stem.is_empty())
            .unwrap_or_else(|| "canon".to_owned());
        let kept = archive_of(self.folder, &self.sp(rel));
        let kept = kept
            .strip_prefix(&format!("{}/", self.folder))
            .unwrap_or(&kept);
        let made = vivarium_core::import_canon(&text, format, &stem.replace('-', " "), Some(kept));
        let target = self.taken.unique(format!("canon/{stem}.md"));
        self.units.push(Unit {
            to: Vec::new(),
            label: format!("Canon · {stem}"),
            moves: vec![self.sp(rel)],
            writes: vec![Write {
                target: self.sp(&target),
                make: Make::Text {
                    text: made.markdown,
                },
            }],
        });
    }
}
