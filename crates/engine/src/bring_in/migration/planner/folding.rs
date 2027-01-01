//! What two sources say of one thing is one root: which planned root another source is about, and what it
//! adds to it.

use std::collections::BTreeMap;

use super::Planner;
use crate::bring_in::migration::units::{Make, RootBody, RootMore, Write};

impl Planner<'_> {
    /// The character planned so far that these names are: one whose name is one of them, or else the only
    /// one that has a name of two words or more whose words are, in order, the words of another («Simeon Fletcher» and «Padre
    /// Simeon Fletcher», «la hermana Isolda» and «Hermana Isolda»).
    pub(super) fn same_character(&self, names: &[String]) -> Option<usize> {
        let names: Vec<String> = names.iter().map(|name| name.to_lowercase()).collect();
        if let Some(at) = self
            .characters
            .iter()
            .position(|named| names.iter().any(|name| named.names.contains(name)))
        {
            return Some(at);
        }
        // Only a name of two words or more is inside another: one word (a first name) is an alias, or nothing.
        let inside = |short: &str, long: &str| {
            let mut words = long.split_whitespace();
            short.split_whitespace().count() >= 2
                && short
                    .split_whitespace()
                    .all(|word| words.any(|next| next == word))
        };
        let like: Vec<usize> = (0..self.characters.len())
            .filter(|&at| {
                names.iter().any(|name| {
                    self.characters[at]
                        .names
                        .iter()
                        .any(|held| inside(name, held) || inside(held, name))
                })
            })
            .collect();
        match like.as_slice() {
            [one] => Some(*one),
            _ => None,
        }
    }

    /// What another source says of a thing, as the first root puts it after its own text.
    fn more_of(&self, source: String, body: RootBody) -> RootMore {
        let inside = source
            .strip_prefix(&format!("{}/", self.folder))
            .unwrap_or(&source);
        let label = format!("Del archivo «{inside}»");
        RootMore {
            source,
            body,
            label,
        }
    }

    /// Puts what a root says of a character after what the root planned first says of the same one: the
    /// source, the body and the names it answers to are the first root's now.
    pub(super) fn fold_into(&mut self, known: usize, write: Write, names: &[String]) {
        let Make::Root {
            source,
            body,
            aliases,
            title,
            bonds,
            ..
        } = write.make
        else {
            return;
        };
        let Some((unit, at)) = self.characters[known].at else {
            return;
        };
        self.characters[known]
            .names
            .extend(names.iter().chain(&aliases).map(|name| name.to_lowercase()));
        let part = self.more_of(source, body);
        if let Some(Make::Root {
            aliases: held,
            more,
            title: first,
            bonds: held_bonds,
            ..
        }) = self
            .units
            .get_mut(unit)
            .and_then(|unit| unit.writes.get_mut(at))
            .map(|write| &mut write.make)
        {
            more.push(part);
            held_bonds.extend(bonds);
            for alias in aliases.into_iter().chain([title]) {
                let said = alias.to_lowercase();
                if said != first.to_lowercase() && !held.iter().any(|h| h.to_lowercase() == said) {
                    held.push(alias);
                }
            }
        }
    }

    /// The roots two sources made of the same thing are one: the relationships between the same two
    /// characters, and the references with the same name. What the later ones say goes after what the first
    /// one says, under the name of its file, and the later ones are not made.
    pub(super) fn merge_same_roots(&mut self) {
        let mut first: BTreeMap<String, (usize, usize)> = BTreeMap::new();
        let mut folds: Vec<((usize, usize), (usize, usize))> = Vec::new();
        for (unit, step) in self.units.iter().enumerate() {
            for (at, write) in step.writes.iter().enumerate() {
                let Some(key) = same_root_key(&write.make) else {
                    continue;
                };
                match first.get(&key) {
                    Some(into) => folds.push(((unit, at), *into)),
                    None => {
                        first.insert(key, (unit, at));
                    }
                }
            }
        }
        for (from, into) in &folds {
            self.fold_root(*from, *into);
        }
        let mut gone: Vec<(usize, usize)> = folds.into_iter().map(|(from, _)| from).collect();
        gone.sort_unstable_by(|a, b| b.cmp(a));
        for (unit, at) in gone {
            self.units[unit].writes.remove(at);
        }
    }

    /// What the root at `from` says goes into the root at `into`, after what it says.
    fn fold_root(&mut self, from: (usize, usize), into: (usize, usize)) {
        let made = self
            .units
            .get(from.0)
            .and_then(|step| step.writes.get(from.1))
            .map(|write| write.make.clone());
        let Some(Make::Root {
            source,
            body,
            more,
            bonds,
            ..
        }) = made
        else {
            return;
        };
        let part = self.more_of(source, body);
        if let Some(Make::Root {
            more: held,
            bonds: held_bonds,
            ..
        }) = self
            .units
            .get_mut(into.0)
            .and_then(|step| step.writes.get_mut(into.1))
            .map(|write| &mut write.make)
        {
            held.push(part);
            held.extend(more);
            held_bonds.extend(bonds);
        }
    }
}

/// What makes two roots the same one: a relationship is its two characters, a reference is its name.
fn same_root_key(make: &Make) -> Option<String> {
    let Make::Root {
        kind, title, lines, ..
    } = make
    else {
        return None;
    };
    match kind.as_str() {
        "Relationship" => lines
            .iter()
            .find(|line| line.starts_with("x-vivarium-between"))
            .map(|line| format!("relationship:{line}")),
        "Reference" => Some(format!("reference:{}", title.trim().to_lowercase())),
        _ => None,
    }
}
