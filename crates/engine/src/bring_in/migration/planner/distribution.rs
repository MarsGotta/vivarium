//! A reference made of one part for each character gives each part to the character it is about, so that what
//! is said of someone is in one place.

use vivarium_core::{relative, slug};

use super::Planner;
use crate::bring_in::migration::per_character;
use crate::bring_in::migration::units::{Make, RootBody, RootMore};

impl Planner<'_> {
    /// A reference made of one part for each character gives each part to its character, so that what is said
    /// of someone is in one place: its rows and subsections go into the character's root under the name of the
    /// reference, and the reference keeps the rest and a link to each.
    pub(super) fn distribute_per_character(&mut self) {
        let mut found: Vec<(usize, usize)> = Vec::new();
        for (unit, step) in self.units.iter().enumerate() {
            for (at, write) in step.writes.iter().enumerate() {
                if matches!(&write.make, Make::Root { kind, body: RootBody::Span { .. }, .. } if kind == "Reference")
                {
                    found.push((unit, at));
                }
            }
        }
        for (unit, at) in found {
            self.distribute_one(unit, at);
        }
    }

    /// The character a name is among those planned, by one of its names or else by its first name when
    /// no other has it: one only.
    fn character_exactly(&self, name: &str) -> Option<usize> {
        let name = name.trim().to_lowercase();
        let planned = |at: &usize| self.characters[*at].at.is_some();
        let only = |found: Vec<usize>| match found.as_slice() {
            [one] => Some(*one),
            _ => None,
        };
        let by_name: Vec<usize> = (0..self.characters.len())
            .filter(planned)
            .filter(|&at| self.characters[at].names.contains(&name))
            .collect();
        if !by_name.is_empty() {
            return only(by_name);
        }
        only(
            (0..self.characters.len())
                .filter(planned)
                .filter(|&at| {
                    self.characters[at]
                        .names
                        .iter()
                        .any(|full| full.split_whitespace().next() == Some(name.as_str()))
                })
                .collect(),
        )
    }

    /// The source, the title and the text of a reference that is a range of a file.
    fn reference_range(&self, unit: usize, at: usize) -> Option<(String, String, String)> {
        let Some(Make::Root {
            source,
            title,
            body: RootBody::Span { start, end, .. },
            ..
        }) = self.units[unit]
            .writes
            .get(at)
            .map(|write| write.make.clone())
        else {
            return None;
        };
        let rel = source
            .strip_prefix(&format!("{}/", self.folder))
            .unwrap_or(&source);
        let span = self
            .scan
            .find(rel)
            .and_then(|found| found.text.as_deref())
            .and_then(|text| text.get(start..end))?
            .to_owned();
        Some((source, title, span))
    }

    fn distribute_one(&mut self, unit: usize, at: usize) {
        let Some((source, title, span)) = self.reference_range(unit, at) else {
            return;
        };
        let out = per_character::split(&span, &|name| self.character_exactly(name));
        if out.parts.len() < 2 {
            return;
        }
        let mut who: Vec<usize> = Vec::new();
        for (character, content) in &out.parts {
            self.give_to(*character, &source, &title, content);
            if !who.contains(character) {
                who.push(*character);
            }
        }
        let rest = format!(
            "{}\n\n**En cada personaje, «{title}»:**\n\n{}\n",
            out.rest.trim_end(),
            self.links_to(&who, &title).join("\n")
        );
        if let Some(Make::Root { body, .. }) = self.units[unit]
            .writes
            .get_mut(at)
            .map(|write| &mut write.make)
        {
            *body = RootBody::Text { text: rest };
        }
    }

    /// A line for each character, linking to what the reference says of it.
    fn links_to(&self, who: &[usize], title: &str) -> Vec<String> {
        who.iter()
            .map(|&character| {
                let to = relative("roots/references", &self.characters[character].target);
                let name = self.characters[character]
                    .names
                    .first()
                    .cloned()
                    .unwrap_or_default();
                format!("- [{name}]({to}#{})", slug(title))
            })
            .collect()
    }

    /// Adds what a reference says of a character to the character's root, under a heading of its own.
    fn give_to(&mut self, character: usize, source: &str, title: &str, content: &str) {
        let Some((unit, at)) = self.characters[character].at else {
            return;
        };
        let heading = format!("\n\n## {title}\n\n");
        if let Some(Make::Root { more, .. }) = self
            .units
            .get_mut(unit)
            .and_then(|step| step.writes.get_mut(at))
            .map(|write| &mut write.make)
        {
            // What the same reference says again of the same character goes under the same heading.
            let held = more.iter_mut().find_map(|part| match &mut part.body {
                RootBody::Text { text } if part.source == source && text.starts_with(&heading) => {
                    Some(text)
                }
                _ => None,
            });
            match held {
                Some(text) => text.push_str(&format!("\n{content}\n")),
                None => more.push(RootMore {
                    source: source.to_owned(),
                    body: RootBody::Text {
                        text: format!("{heading}{content}\n"),
                    },
                    label: String::new(),
                }),
            }
        }
    }
}
