//! The walk through the files and the headings of the manuscript, which says where each branch goes,
//! what it is called and how it stands.

use std::collections::BTreeMap;

use vivarium_core::{
    Kit, Node, PartState, Span, StatusRow, is_iso_date, numbered, read_part, slug,
};

use super::{Branch, BranchMade, Facts, Layout, NotesFile, Place, Walk};
use crate::bring_in::migration::scan::Found;
use crate::tree::NOTES;

/// The piece of the work a heading opens, as the rows of the guide name it.
fn slot_of(node: &Node, chapter: Option<u32>, order: u32, ordinal: u32) -> Slot {
    match &node.heading.opening {
        Some(opening) => Slot {
            opening: Some(opening.clone()),
            chapter: Some(ordinal),
            part: None,
        },
        None => Slot {
            opening: None,
            chapter,
            part: (node.heading.level == "part").then_some(order),
        },
    }
}

/// Which piece of the work a row of the guide can be about.
#[derive(Debug, Clone, Default)]
struct Slot {
    /// The type of a piece that opens with a word of its own, such as the eve.
    opening: Option<String>,
    /// The chapter's number, or how many of the pieces of its type came before, counting it.
    chapter: Option<u32>,
    /// The part of the chapter.
    part: Option<u32>,
}

fn part_label(kit: &Kit, order: u32) -> String {
    kit.node_type("part")
        .map_or_else(String::new, |level| level.label_for(order))
}

impl Layout<'_> {
    /// The row of the guide that is about a piece: a chapter, one of its parts, or the nth piece that
    /// opens with a word of its own («Víspera 2»).
    fn row_of(&self, slot: &Slot) -> Option<&StatusRow> {
        let number = slot.chapter?;
        if slot.opening.is_some() {
            return self
                .rows
                .iter()
                .find(|row| row.opening == slot.opening && row.chapter == number);
        }
        self.rows
            .iter()
            .filter(|row| row.opening.is_none() && row.chapter == number)
            .find(|row| slot.part.is_some() && row.part == slot.part)
            .or_else(|| {
                self.rows.iter().find(|row| {
                    row.opening.is_none() && row.chapter == number && row.part.is_none()
                })
            })
    }

    /// The day a branch was published and what the guide says of it: the author's word first, then
    /// what the manuscript says of itself, then the guide's table.
    fn published(
        &self,
        chain: &[String],
        own: Option<String>,
        slot: &Slot,
    ) -> (Option<String>, Option<String>) {
        let row = self.row_of(slot);
        let hint = row.map(|row| row.text.clone());
        for id in chain {
            if let Some(said) = self.record.said_published(id) {
                return (said.clone().filter(|day| is_iso_date(day)), hint);
            }
        }
        let day = own.or_else(|| {
            row.filter(|row| row.published)
                .and_then(|row| row.date.clone())
        });
        (day, hint)
    }

    /// Where a branch stands and the day it is scheduled for. A published one is published; one the
    /// author said is not published is a draft; else the guide's word counts, and a scheduled row with
    /// no day is only approved, since a scheduled part always has its day.
    fn standing(
        &self,
        chain: &[String],
        published: &Option<String>,
        slot: &Slot,
    ) -> (PartState, Option<String>) {
        if published.is_some() {
            return (PartState::Published, None);
        }
        if chain
            .iter()
            .any(|id| self.record.said_published(id).is_some())
        {
            return (PartState::Draft, None);
        }
        match self.row_of(slot) {
            Some(row) if row.state == PartState::Scheduled && row.date.is_some() => {
                (PartState::Scheduled, row.date.clone())
            }
            Some(row) if matches!(row.state, PartState::Scheduled | PartState::Approved) => {
                (PartState::Approved, None)
            }
            // A draft keeps the day it is due: it is not scheduled for that.
            Some(row) => (PartState::Draft, row.date.clone()),
            None => (PartState::Draft, None),
        }
    }

    /// Who the guide says tells a piece.
    fn teller(&self, slot: &Slot) -> Option<String> {
        self.row_of(slot).and_then(|row| row.point_of_view.clone())
    }

    /// The folder of the episode a part is in, made when it is the first part of it.
    pub(super) fn episode(&mut self, parts: &[&str]) -> String {
        let at = format!("{}/{}", parts[0], parts[1]);
        if !self.episodes.contains_key(&at) {
            let (number, name) = numbered(parts[1]);
            let order = number.unwrap_or_else(|| next_among(&self.episodes));
            let title = self.record.name_of(&format!("branches:{at}"), &name);
            let dir = format!("ep{order}-{}", slug(&title));
            let (published, hint) =
                self.published(std::slice::from_ref(&at), None, &Slot::default());
            self.out.push(Branch {
                state: if published.is_some() {
                    PartState::Published
                } else {
                    PartState::Draft
                },
                planned: None,
                narrator: None,
                opening: false,
                legacy: at.clone(),
                level: "episode".to_owned(),
                label: self.label("episode", order),
                title,
                order,
                target: format!("branches/{dir}/branch.md"),
                made: BranchMade::Level,
                parent: None,
                published,
                hint,
            });
            self.episodes.insert(at.clone(), format!("branches/{dir}"));
        }
        self.episodes[&at].clone()
    }

    fn label(&self, level: &str, order: u32) -> String {
        self.kit
            .node_type(level)
            .map_or_else(String::new, |level| level.label_for(order))
    }

    /// The folder of the chapter a part is in, inside `folder`.
    pub(super) fn chapter(&mut self, parts: &[&str], folder: &str) -> String {
        let at = format!("{}/{}/{}", parts[0], parts[1], parts[2]);
        if !self.chapters.contains_key(&at) {
            let (number, name) = numbered(parts[2]);
            let order = number.unwrap_or_else(|| next_among(&self.chapters));
            let title = self.record.name_of(&format!("branches:{at}"), &name);
            let dir = format!("{folder}/ch-{order:02}-{}", slug(&title));
            let parent = format!("{}/{}", parts[0], parts[1]);
            let (published, hint) =
                self.published(&[at.clone(), parent.clone()], None, &Slot::default());
            self.out.push(Branch {
                state: if published.is_some() {
                    PartState::Published
                } else {
                    PartState::Draft
                },
                planned: None,
                narrator: None,
                opening: false,
                legacy: at.clone(),
                level: "chapter".to_owned(),
                label: self.label("chapter", order),
                title,
                order,
                target: format!("{dir}/branch.md"),
                made: BranchMade::Level,
                parent: Some(parent),
                published,
                hint,
            });
            self.chapters.insert(at.clone(), dir);
        }
        self.chapters[&at].clone()
    }

    pub(super) fn part(
        &mut self,
        part: &Found,
        folder: &str,
        parent: Option<String>,
        chain: Vec<String>,
    ) {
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
                .unwrap_or_else(|| part_label(self.kit, order)),
        );
        let mut ids = vec![part.rel.clone()];
        ids.extend(chain);
        let (published, hint) =
            self.published(&ids, read.and_then(|read| read.published), &Slot::default());
        self.out.push(Branch {
            state: if published.is_some() {
                PartState::Published
            } else {
                PartState::Draft
            },
            planned: None,
            narrator: None,
            opening: false,
            legacy: part.rel.clone(),
            level: "part".to_owned(),
            label: self.label("part", order),
            title,
            order,
            target: format!("{folder}/part-{order}.md"),
            made: BranchMade::Part(part.rel.clone()),
            parent,
            published,
            hint,
        });
    }

    /// A file that holds episodes, chapters and parts, split by its headings.
    pub(super) fn split(&mut self, found: &Found, nodes: &[Node]) {
        let mut walk = Walk::default();
        for (n, node) in nodes.iter().enumerate() {
            walk.notes.clear();
            let place = self.node(found, node, &n.to_string(), None, &mut walk);
            let notes = std::mem::take(&mut walk.notes);
            if !notes.is_empty() {
                self.notes.push(NotesFile {
                    source: found.rel.clone(),
                    target: format!("{}/{}", place.dir, NOTES),
                    title: self
                        .out
                        .iter()
                        .find(|branch| branch.legacy == place.id)
                        .map(|branch| branch.title.clone())
                        .unwrap_or_default(),
                    found: notes,
                });
            }
        }
    }

    /// What a heading of a file that holds many branches says of the branch it opens.
    fn facts(
        &self,
        found: &Found,
        node: &Node,
        path: &str,
        parent: Option<&Place>,
        position: u32,
        ordinal: u32,
    ) -> Facts {
        let id = format!("{}#{path}", found.rel);
        let level = node.heading.level.clone();
        let order = match (&node.heading.opening, node.heading.number) {
            (Some(_), _) => 0,
            (None, Some(number)) => number,
            (None, None) => position,
        };
        let label = match &node.heading.opening {
            Some(_) => node.heading.title.clone().unwrap_or_default(),
            None => self.label(&level, order),
        };
        let title = self.record.name_of(
            &format!("branches:{id}"),
            &node.heading.title.clone().unwrap_or_else(|| label.clone()),
        );
        let chapter = match (level.as_str(), node.heading.number) {
            ("chapter", Some(number)) => Some(number),
            _ => parent.and_then(|parent| parent.chapter),
        };
        let mut chain = vec![id.clone()];
        chain.extend(
            parent
                .map(|parent| parent.chain.clone())
                .unwrap_or_default(),
        );
        let slot = slot_of(node, chapter, order, ordinal);
        let (published, hint) = self.published(&chain, None, &slot);
        let (state, planned) = self.standing(&chain, &published, &slot);
        Facts {
            state,
            planned,
            narrator: node.point_of_view.clone().or_else(|| self.teller(&slot)),
            id,
            level,
            order,
            label,
            title,
            chapter,
            chain,
            published,
            hint,
            base: parent.map_or_else(|| "branches".to_owned(), |parent| parent.dir.clone()),
            parent: parent.map(|parent| parent.id.clone()),
        }
    }

    fn node(
        &mut self,
        found: &Found,
        node: &Node,
        path: &str,
        parent: Option<&Place>,
        walk: &mut Walk,
    ) -> Place {
        let key = format!(
            "{}|{}",
            parent.map_or("", |parent| parent.id.as_str()),
            node.heading.level
        );
        let position = walk.siblings.entry(key).or_insert(0);
        *position += 1;
        let position = *position;
        let ordinal = match &node.heading.opening {
            Some(opening) => {
                let seen = self.openings.entry(opening.clone()).or_insert(0);
                *seen += 1;
                *seen
            }
            None => 0,
        };
        let facts = self.facts(found, node, path, parent, position, ordinal);
        let is_part = self
            .kit
            .node_type(&facts.level)
            .is_some_and(|kind| kind.has_scenes);
        if is_part {
            return self.part_branch(found, node, facts, parent, walk);
        }
        let place = self.container_branch(found, node, facts, walk);
        for (n, child) in node.children.iter().enumerate() {
            self.node(found, child, &format!("{path}.{n}"), Some(&place), walk);
        }
        place
    }

    /// A branch of the deepest level: a part, kept in a file of its own.
    fn part_branch(
        &mut self,
        found: &Found,
        node: &Node,
        facts: Facts,
        parent: Option<&Place>,
        walk: &mut Walk,
    ) -> Place {
        let target = match &node.heading.opening {
            Some(file) => {
                let name = facts
                    .title
                    .rsplit_once('·')
                    .map_or(facts.title.as_str(), |(_, rest)| rest);
                format!("{}/{file}-{}.md", facts.base, slug(name))
            }
            None => format!("{}/part-{}.md", facts.base, facts.order),
        };
        self.out.push(Branch {
            opening: node.heading.opening.is_some(),
            legacy: facts.id.clone(),
            level: facts.level.clone(),
            title: facts.title.clone(),
            label: facts.label.clone(),
            order: facts.order,
            target,
            made: BranchMade::Slice {
                source: found.rel.clone(),
                spans: node.body.clone(),
            },
            parent: facts.parent.clone(),
            published: facts.published.clone(),
            state: facts.state,
            planned: facts.planned.clone(),
            narrator: facts.narrator.clone(),
            hint: facts.hint.clone(),
        });
        if !node.notes.is_empty() {
            let place = parent.map_or_else(String::new, |parent| format!("{} · ", parent.label));
            walk.notes
                .push((format!("{place}{}", facts.label), node.notes.clone()));
        }
        Place {
            id: facts.id,
            dir: facts.base,
            chain: facts.chain,
            chapter: facts.chapter,
            label: facts.label,
        }
    }

    /// A branch that holds others: an episode or a chapter, a folder with its own `branch.md`.
    fn container_branch(
        &mut self,
        found: &Found,
        node: &Node,
        facts: Facts,
        walk: &mut Walk,
    ) -> Place {
        let dir = match facts.level.as_str() {
            "episode" => format!("{}/ep{}-{}", facts.base, facts.order, slug(&facts.title)),
            _ => format!(
                "{}/ch-{:02}-{}",
                facts.base,
                facts.order,
                slug(&facts.title)
            ),
        };
        let dir = self.free_dir(dir);
        let lone = self.is_whole_chapter(node);
        self.out.push(Branch {
            opening: false,
            legacy: facts.id.clone(),
            level: facts.level.clone(),
            title: facts.title.clone(),
            label: facts.label.clone(),
            order: facts.order,
            target: format!("{dir}/branch.md"),
            made: BranchMade::Slice {
                source: found.rel.clone(),
                spans: if lone { Vec::new() } else { node.body.clone() },
            },
            parent: facts.parent.clone(),
            published: facts.published.clone(),
            state: facts.state,
            planned: facts.planned.clone(),
            narrator: facts.narrator.clone(),
            hint: facts.hint.clone(),
        });
        let place = Place {
            id: facts.id,
            dir,
            chain: facts.chain,
            chapter: facts.chapter,
            label: facts.label,
        };
        if let Some(number) = place.chapter.filter(|_| self.holds_parts(&facts.level)) {
            self.chapters_made
                .insert(number, (place.clone(), found.rel.clone()));
        }
        if lone {
            self.implicit_part(found, node, &place, &mut walk.notes);
        } else if !node.notes.is_empty() {
            walk.notes.push((place.label.clone(), node.notes.clone()));
        }
        place
    }

    /// A folder no other branch of the file has: a number after the name when it is taken.
    fn free_dir(&mut self, dir: String) -> String {
        let key = |dir: &str| dir.to_lowercase();
        let mut chosen = dir.clone();
        let mut n = 2;
        while !self.dirs.insert(key(&chosen)) {
            chosen = format!("{dir}-{n}");
            n += 1;
        }
        chosen
    }

    /// Whether a level is the one that holds parts of the text, such as a chapter.
    fn holds_parts(&self, level: &str) -> bool {
        self.kit.node_type(level).is_some_and(|kind| kind.groups)
            && self
                .kit
                .suggested_inside(level)
                .iter()
                .any(|below| below.has_scenes)
    }

    /// The parts the guide lists for a chapter that the manuscript does not have, as empty drafts in their
    /// place, with the day they are due and who tells them.
    pub(super) fn fill_parts(&mut self) {
        let wanted: Vec<(u32, u32)> = self
            .rows
            .iter()
            .filter(|row| row.labelled && row.opening.is_none())
            .filter_map(|row| Some((row.chapter, row.part?)))
            .collect();
        for (number, part) in wanted {
            let Some((place, source)) = self.chapters_made.get(&number).cloned() else {
                continue;
            };
            let there = self.has_part(&place, part);
            let implicit_first = part == 1
                && self
                    .out
                    .iter()
                    .any(|branch| branch.legacy == format!("{}.0", place.id));
            if !there && !implicit_first {
                self.empty_part(&place, &source, part);
            }
        }
    }

    /// Whether a chapter has the part already, from a heading or as the whole of a chapter without parts.
    fn has_part(&self, place: &Place, part: u32) -> bool {
        self.out.iter().any(|branch| {
            (branch.level == "part"
                && branch.order == part
                && branch.parent.as_deref() == Some(place.id.as_str()))
                || branch.legacy == format!("{}.{part}", place.id)
        })
    }

    /// One empty draft part of a chapter.
    fn empty_part(&mut self, place: &Place, source: &str, part: u32) {
        let id = format!("{}.{part}", place.id);
        let label = part_label(self.kit, part);
        let title = self.record.name_of(&format!("branches:{id}"), &label);
        let mut chain = vec![id.clone()];
        chain.extend(place.chain.clone());
        let slot = Slot {
            opening: None,
            chapter: place.chapter,
            part: Some(part),
        };
        let (published, hint) = self.published(&chain, None, &slot);
        let (state, planned) = self.standing(&chain, &published, &slot);
        self.out.push(Branch {
            state,
            planned,
            narrator: self.teller(&slot),
            opening: false,
            legacy: id,
            level: "part".to_owned(),
            title,
            label,
            order: part,
            target: format!("{}/part-{part}.md", place.dir),
            made: BranchMade::Slice {
                source: source.to_owned(),
                spans: Vec::new(),
            },
            parent: Some(place.id.clone()),
            published,
            hint,
        });
    }

    /// A chapter that holds no parts is one part: its text is the part's.
    fn is_whole_chapter(&self, node: &Node) -> bool {
        node.children.is_empty()
            && self
                .kit
                .node_type(&node.heading.level)
                .is_some_and(|kind| kind.groups)
            && self
                .kit
                .suggested_inside(&node.heading.level)
                .iter()
                .any(|below| below.has_scenes)
    }

    fn implicit_part(
        &mut self,
        found: &Found,
        node: &Node,
        place: &Place,
        notes: &mut Vec<(String, Vec<Span>)>,
    ) {
        let id = format!("{}.0", place.id);
        let label = part_label(self.kit, 1);
        let title = self.record.name_of(&format!("branches:{id}"), &label);
        let mut chain = vec![id.clone()];
        chain.extend(place.chain.clone());
        let slot = Slot {
            opening: None,
            chapter: place.chapter,
            part: Some(1),
        };
        let (published, hint) = self.published(&chain, None, &slot);
        let (state, planned) = self.standing(&chain, &published, &slot);
        self.out.push(Branch {
            state,
            planned,
            narrator: self.teller(&slot),
            opening: false,
            legacy: id,
            level: "part".to_owned(),
            title,
            label: label.clone(),
            order: 1,
            target: format!("{}/part-1.md", place.dir),
            made: BranchMade::Slice {
                source: found.rel.clone(),
                spans: node.body.clone(),
            },
            parent: Some(place.id.clone()),
            published,
            hint,
        });
        if !node.notes.is_empty() {
            notes.push((format!("{} · {label}", place.label), node.notes.clone()));
        }
    }
}

fn next_among(known: &BTreeMap<String, String>) -> u32 {
    u32::try_from(known.len() + 1).unwrap_or(u32::MAX)
}
