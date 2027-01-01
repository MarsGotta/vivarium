//! The links between roots, which wait until every character is planned: who a relationship is between,
//! who knows a secret and the links the author declared.

use std::collections::BTreeSet;

use vivarium_core::{quote, relative, slug};

use super::{Pending, Planner};
use crate::bring_in::migration::units::{Make, RootBody};
use crate::kit::{self, PreparationConfig};

/// A list of links to roots in a front matter: `x-vivarium-between:` and its two links, or the people who
/// know a secret, each one known since the beginning.
fn links(key: &str, targets: &BTreeSet<String>, folder: &str, known: bool) -> String {
    let items: Vec<String> = targets
        .iter()
        .map(|target| {
            let link = relative(folder, target);
            if known {
                format!("  - who: {link}\n    since: always")
            } else {
                format!("  - {link}")
            }
        })
        .collect();
    format!("{key}:\n{}", items.join("\n"))
}

impl Planner<'_> {
    /// Links the relationships and the secrets that name characters to the roots of those characters. A
    /// relationship that is not between two characters the folder knows is a reference.
    pub(super) fn link_pending(&mut self) {
        for mut pending in std::mem::take(&mut self.pending) {
            let (unit, at) = pending.at;
            let said = self.read_cells(&mut pending);
            let folder = format!("roots/{}", self.root_folder(pending.kind));
            let lines = if pending.kind == "Relationship" {
                self.relation_lines(pending, &folder)
            } else {
                Some(self.secret_lines(&pending, &folder))
            };
            let Some(lines) = lines else { continue };
            if let Some(Make::Root {
                lines: made, body, ..
            }) = self
                .units
                .get_mut(unit)
                .and_then(|unit| unit.writes.get_mut(at))
                .map(|write| &mut write.make)
            {
                made.extend(lines);
                if let RootBody::Text { text } = body
                    && !said.is_empty()
                {
                    *text = format!("{said}\n\n{text}").trim_end().to_owned();
                }
            }
        }
    }

    /// The line that says what a relationship is between, or none when it is not between two characters
    /// of the folder: it is then a reference, kept with its text.
    fn relation_lines(&mut self, pending: Pending, folder: &str) -> Option<Vec<String>> {
        let members = self.roots_named(&pending.between);
        if members.len() != 2 {
            self.demote(&pending, None);
            return None;
        }
        let lines = vec![links("x-vivarium-between", &members, folder, false)];
        if pending.guessed {
            self.guessed.push((pending, members));
        }
        Some(lines)
    }

    /// The lines that say who knows a secret and who does not.
    fn secret_lines(&self, pending: &Pending, folder: &str) -> Vec<String> {
        let know = self.roots_named(&pending.know);
        let not_know: BTreeSet<String> = self
            .roots_named(&pending.not_know)
            .difference(&know)
            .cloned()
            .collect();
        // The fields the knowledge ledger and the scene checks read: the kit names them.
        let keys = kit::preparation(self.kit);
        let key = |wanted: fn(&PreparationConfig) -> &str, fallback: &str| {
            keys.as_ref()
                .map(|keys| wanted(keys).to_owned())
                .filter(|key| !key.is_empty())
                .unwrap_or_else(|| fallback.to_owned())
        };
        let mut lines = Vec::new();
        if !know.is_empty() {
            let known = key(|keys| &keys.knowledge, "x-vivarium-known-by");
            lines.push(links(&known, &know, folder, true));
        }
        if !not_know.is_empty() {
            let unknown = key(|keys| &keys.unaware, "x-vivarium-unknown-by");
            lines.push(links(&unknown, &not_know, folder, false));
        }
        lines
    }

    /// A relationship the AI proposed for the same two characters as a file whose title only guessed it:
    /// the file becomes a reference linked to that relationship, since the relationship is there already.
    pub(super) fn link_to_proposed(&mut self) {
        for (pending, members) in std::mem::take(&mut self.guessed) {
            let Some((_, root)) = self
                .proposed_between
                .iter()
                .find(|(between, _)| *between == members)
            else {
                continue;
            };
            let link = relative(&format!("roots/{}", self.root_folder("Reference")), root);
            self.demote(
                &pending,
                Some(format!("x-vivarium-relation: {}", quote(&link))),
            );
        }
    }

    /// A relationship whose two characters are not both known becomes a reference, kept with its text.
    fn demote(&mut self, pending: &Pending, line: Option<String>) {
        let (unit, at) = pending.at;
        let folder = self.root_folder("Reference");
        let target = self
            .taken
            .unique(format!("roots/{folder}/{}.md", slug(&pending.name)));
        let target = self.sp(&target);
        if let Some(write) = self
            .units
            .get_mut(unit)
            .and_then(|unit| unit.writes.get_mut(at))
            && let Make::Root {
                kind,
                folder: made,
                lines,
                ..
            } = &mut write.make
        {
            "Reference".clone_into(kind);
            *made = folder;
            lines.retain(|line| !line.starts_with("x-vivarium-between"));
            lines.extend(line);
            write.target = target;
        }
    }

    /// The links the author declared («Name: label») become the root's `x-vivarium-links`, each one to the root
    /// the name stands for: by its title or one of its aliases, or else by its first name when only one root has
    /// it. A name nothing answers to is not invented: it is reported.
    pub(super) fn resolve_bonds(&mut self) {
        let index: Vec<(Vec<String>, String)> = self
            .units
            .iter()
            .flat_map(|unit| &unit.writes)
            .filter_map(|write| match &write.make {
                Make::Root { title, aliases, .. } => Some((
                    std::iter::once(title)
                        .chain(aliases)
                        .map(|name| name.trim().to_lowercase())
                        .collect(),
                    work_path(self.folder, &write.target),
                )),
                _ => None,
            })
            .collect();
        let mut unresolved = Vec::new();
        for unit in &mut self.units {
            for write in &mut unit.writes {
                let Make::Root {
                    title,
                    lines,
                    bonds,
                    ..
                } = &mut write.make
                else {
                    continue;
                };
                let mut made = Vec::new();
                for bond in std::mem::take(bonds) {
                    let (name, label) = bond.split_once(':').unwrap_or((&bond, ""));
                    match root_named(&index, name) {
                        Some(to) => made.push(format!(
                            "  - to: {}\n    label: {}",
                            quote(&to),
                            quote(label.trim())
                        )),
                        None => unresolved.push(format!("{title}: {}", name.trim())),
                    }
                }
                if !made.is_empty() {
                    lines.push(format!("x-vivarium-links:\n{}", made.join("\n")));
                }
            }
        }
        self.unresolved.extend(unresolved);
    }
}

/// A path inside the work, with the leading slash the work's own links have.
fn work_path(folder: &str, target: &str) -> String {
    format!(
        "/{}",
        target.strip_prefix(&format!("{folder}/")).unwrap_or(target)
    )
}

/// The root a name stands for: the one with that title or alias, or else the only one whose first name it is.
fn root_named(index: &[(Vec<String>, String)], name: &str) -> Option<String> {
    let name = name.trim().to_lowercase();
    let exact: Vec<&String> = index
        .iter()
        .filter(|(names, _)| names.contains(&name))
        .map(|(_, to)| to)
        .collect();
    if let [one] = exact.as_slice() {
        return Some((*one).clone());
    }
    if !exact.is_empty() {
        return None;
    }
    let first: Vec<&String> = index
        .iter()
        .filter(|(names, _)| {
            names
                .iter()
                .any(|full| full.split_whitespace().next() == Some(name.as_str()))
        })
        .map(|(_, to)| to)
        .collect();
    match first.as_slice() {
        [one] => Some((*one).clone()),
        _ => None,
    }
}
