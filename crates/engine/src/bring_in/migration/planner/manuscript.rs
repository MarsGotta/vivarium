//! What the manuscript becomes: the units of its branches, of the editorial notes their prose gave up and
//! of the guides that are not a part.

use std::collections::BTreeMap;

use vivarium_core::{
    BranchSpec, PartState, Span, branch_file, document_file, quote, section_named,
    with_point_of_view,
};

use super::{Planner, left};
use crate::bring_in::migration::plan::{self, BranchMade, accepted};
use crate::bring_in::migration::scan::Role;
use crate::bring_in::migration::units::{Make, Piece, Unit, Write, hash_of};
use crate::bring_in::migration::view::{GroupKind, HandFile, HandReason};

impl Planner<'_> {
    /// The manuscript: branches, the files of a guide that is not a part, and the notes the prose gave up.
    pub(super) fn branches(&mut self, manuscript: &plan::Manuscript) {
        if !accepted(self.record, GroupKind::Branches) {
            let parts = self
                .scan
                .files
                .iter()
                .filter(|found| matches!(found.role, Role::Part | Role::Guide))
                .map(|found| left(&found.rel));
            self.by_hand.extend(parts);
            return;
        }
        let mut file_units: BTreeMap<String, usize> = BTreeMap::new();
        for branch in &manuscript.branches {
            self.branch(branch, &mut file_units);
        }
        for notes in &manuscript.notes {
            let write = self.notes_write(notes);
            if let Some(unit) = file_units.get(&notes.source) {
                self.units[*unit].writes.push(write);
            }
        }
        let guides: Vec<String> = self
            .scan
            .of(Role::Guide)
            .map(|found| found.rel.clone())
            .collect();
        for guide in guides {
            self.guide(&guide);
        }
    }

    /// One branch: a unit of its own, or a write in the unit of the file that holds it with many others.
    fn branch(&mut self, branch: &plan::Branch, file_units: &mut BTreeMap<String, usize>) {
        let target = self.taken.unique(branch.target.clone());
        let unit = match &branch.made {
            BranchMade::Part(source) => {
                self.parts.push((branch.legacy.clone(), target.clone()));
                self.part_unit(branch, source, &target)
            }
            BranchMade::Level => self.level_unit(branch, &target),
            BranchMade::Slice { source, spans } => {
                self.parts.push((branch.legacy.clone(), target.clone()));
                let write = self.slice_write(branch, source, spans, &target);
                let unit = *file_units.entry(source.clone()).or_insert_with(|| {
                    self.units.push(Unit {
                        to: Vec::new(),
                        label: format!("Ramas · {}", branch.title),
                        moves: vec![self.sp(source)],
                        writes: Vec::new(),
                    });
                    self.units.len() - 1
                });
                self.units[unit].writes.push(write);
                return;
            }
        };
        self.units.push(unit);
    }

    fn slice_write(
        &self,
        branch: &plan::Branch,
        source: &str,
        spans: &[Span],
        target: &str,
    ) -> Write {
        let text = self
            .scan
            .find(source)
            .and_then(|found| found.text.clone())
            .unwrap_or_default();
        let head = branch_file(&BranchSpec {
            due: branch
                .planned
                .as_deref()
                .filter(|_| branch.state == PartState::Draft),
            level: &branch.level,
            title: &branch.title,
            order: branch.order,
            published: branch.published.as_deref(),
            approved: branch.state == PartState::Approved,
            planned: branch
                .planned
                .as_deref()
                .filter(|_| branch.state != PartState::Draft),
            label: branch.opening.then_some(branch.label.as_str()),
            named: self.is_named(branch),
            number: self.numbered(branch),
            body: "",
        });
        let head = self.with_narrator(branch, head);
        let mut pieces = vec![Piece::Text { text: head }];
        pieces.extend(
            spans
                .iter()
                .map(|&(start, end)| Piece::Source { start, end }),
        );
        Write {
            target: self.sp(target),
            make: Make::Compose {
                source: self.sp(source),
                hash: hash_of(&text),
                pieces,
                // The plan of an episode or a chapter follows the links; the prose of a part is hers as it is.
                links: !self
                    .kit
                    .node_type(&branch.level)
                    .is_some_and(|kind| kind.has_scenes),
            },
        }
    }

    /// The editorial notes of a file, kept whole beside the branches they came out of.
    fn notes_write(&mut self, notes: &plan::NotesFile) -> Write {
        let text = self
            .scan
            .find(&notes.source)
            .and_then(|found| found.text.clone())
            .unwrap_or_default();
        let target = self.taken.unique(notes.target.clone());
        let mut pieces = vec![Piece::Text {
            text: format!(
                "---\ntype: Reference\ntitle: {}\n---\n",
                quote(&format!("Notas editoriales · {}", notes.title))
            ),
        }];
        for (label, spans) in &notes.found {
            pieces.push(Piece::Text {
                text: format!("\n## {label}\n\n"),
            });
            pieces.extend(spans.iter().map(|&(start, end)| {
                if text[start..end].trim_start().starts_with("<!--") {
                    Piece::Plain { start, end }
                } else {
                    Piece::Source { start, end }
                }
            }));
        }
        Write {
            target: self.sp(&target),
            make: Make::Compose {
                source: self.sp(&notes.source),
                hash: hash_of(&text),
                pieces,
                links: true,
            },
        }
    }

    /// A guide of the manuscript is archived as it is, and what it says of where the work stands is made a
    /// document when the author accepts it.
    fn guide(&mut self, rel: &str) {
        let text = self
            .scan
            .find(rel)
            .and_then(|found| found.text.clone())
            .unwrap_or_default();
        let mut writes = Vec::new();
        let first = self.scan.of(Role::Guide).find_map(|found| {
            found
                .text
                .as_deref()
                .and_then(|text| section_named(text, &self.kit.bring_in.where_we_are))
                .map(|_| found.rel.clone())
        });
        if first.as_deref() == Some(rel)
            && accepted(self.record, GroupKind::Documents)
            && let Some(section) = section_named(&text, &self.kit.bring_in.where_we_are)
        {
            let target = self.taken.unique("where-we-are.md".to_owned());
            let body = format!(
                "{}\n",
                text[section.body.0..section.body.1].trim_matches('\n')
            );
            writes.push(Write {
                target: self.sp(&target),
                make: Make::Moved {
                    text: document_file("State", &body),
                    source: self.sp(rel),
                    whole: false,
                    claims: Vec::new(),
                },
            });
        }
        self.units.push(Unit {
            to: Vec::new(),
            label: "Guía".to_owned(),
            moves: vec![self.sp(rel)],
            writes,
        });
        self.by_hand.push(HandFile {
            path: rel.to_owned(),
            reason: HandReason::Archived,
        });
    }

    /// The number the author gave a branch that her type counts across the whole work (an episode, a chapter),
    /// so it keeps it: the brought-in folder reads as it did.
    fn numbered(&self, branch: &plan::Branch) -> Option<u32> {
        let counts = self
            .kit
            .node_type(&branch.level)
            .is_some_and(|kind| kind.numbering.mode == vivarium_core::NumberingMode::Work);
        (counts && !branch.opening).then_some(branch.order)
    }

    /// Whether the branch's title is the author's own words, and not a label its type generates.
    fn is_named(&self, branch: &plan::Branch) -> bool {
        !branch.title.is_empty()
            && !self
                .kit
                .node_type(&branch.level)
                .is_some_and(|kind| kind.is_generated(&branch.title))
    }

    fn part_unit(&self, branch: &plan::Branch, source: &str, target: &str) -> Unit {
        Unit {
            to: Vec::new(),
            label: format!("Ramas · {}", branch.title),
            moves: vec![self.sp(source)],
            writes: vec![Write {
                target: self.sp(target),
                make: Make::Part {
                    source: self.sp(source),
                    title: branch.title.clone(),
                    order: branch.order,
                    published: branch.published.clone(),
                    label: branch.opening.then(|| branch.label.clone()),
                    level: branch.level.clone(),
                    named: self.is_named(branch),
                    approved: branch.state == PartState::Approved,
                    planned: branch.planned.clone(),
                },
            }],
        }
    }

    /// The chapter's point of view: the character the author named under its heading, or else the one its
    /// title ends in («Cap. 7 · Edith») when the name cannot mean anyone else.
    fn with_narrator(&self, branch: &plan::Branch, text: String) -> String {
        let root = match &branch.narrator {
            Some(who) => self.character_named(who),
            None if branch.level == "chapter" => {
                self.character_named(branch.title.rsplit('·').next().unwrap_or_default())
            }
            None => None,
        };
        match root {
            Some(root) => with_point_of_view(&text, Some(&format!("/{root}"))).unwrap_or(text),
            None => text,
        }
    }

    fn level_unit(&self, branch: &plan::Branch, target: &str) -> Unit {
        let text = branch_file(&BranchSpec {
            due: None,
            level: &branch.level,
            title: &branch.title,
            order: branch.order,
            published: None,
            approved: false,
            planned: None,
            label: None,
            named: self.is_named(branch),
            number: self.numbered(branch),
            body: "",
        });
        let text = self.with_narrator(branch, text);
        Unit {
            to: Vec::new(),
            label: format!("Ramas · {}", branch.title),
            moves: Vec::new(),
            writes: vec![Write {
                target: self.sp(target),
                make: Make::Text { text },
            }],
        }
    }
}
