//! Health queries over the work's indexed paths, root headers and outgoing links.

use std::{collections::BTreeMap, path::Path};

use serde::Serialize;
use ts_rs::TS;
use vivarium_core::{Document, RootHeader, normalize_name};

use crate::{
    error::EngineError,
    payload::{RootField, RootType},
    roots::{link_path, reference_path, root_files},
    store::{Directory, hash},
};

const WORK_FILES: [&str; 5] = [
    "index.md",
    "zeed.md",
    "tone.md",
    "outline.md",
    "where-we-are.md",
];

/// A local condition the author can resolve without changing their prose automatically.
#[derive(Serialize, TS)]
#[serde(
    tag = "kind",
    rename_all = "camelCase",
    rename_all_fields = "camelCase"
)]
pub enum HealthFinding {
    /// A required work document is missing.
    MissingFile { path: String },
    /// A root needs valid YAML and a type.
    MalformedRoot { path: String },
    /// A local link does not resolve within the work.
    BrokenLink {
        root_id: String,
        root_name: String,
        target: String,
        editable: bool,
    },
    /// The same alias is declared by different roots.
    RepeatedAlias { alias: String, roots: Vec<String> },
}

type Aliases = BTreeMap<String, (String, BTreeMap<String, String>)>;

/// The current roots' headers and outgoing paths, rebuilt from files when their bytes change.
#[derive(Default)]
pub(crate) struct HealthIndex(BTreeMap<String, IndexedRoot>);

struct IndexedRoot {
    revision: String,
    facts: Option<RootFacts>,
}

struct RootFacts {
    name: String,
    aliases: Vec<(String, String)>,
    targets: BTreeMap<String, bool>,
}

impl HealthIndex {
    pub(crate) fn query(
        &mut self,
        work: &Directory,
        types: &[RootType],
    ) -> Result<Vec<HealthFinding>, EngineError> {
        self.refresh(work, types)?;
        let mut findings: Vec<_> = WORK_FILES
            .into_iter()
            .filter(|file| work.open_regular(Path::new(file)).is_err())
            .map(|path| HealthFinding::MissingFile {
                path: path.to_owned(),
            })
            .collect();
        let mut aliases = Aliases::new();
        for (id, root) in &self.0 {
            if let Some(facts) = &root.facts {
                collect_issues(work, id, facts, &mut aliases, &mut findings);
            } else {
                findings.push(HealthFinding::MalformedRoot { path: id.clone() });
            }
        }
        findings.extend(aliases.into_values().filter_map(|(alias, roots)| {
            (roots.len() > 1).then(|| HealthFinding::RepeatedAlias {
                alias,
                roots: roots.into_values().collect(),
            })
        }));
        if !work.is_current() {
            return Err(EngineError::NotFound("the work moved".to_owned()));
        }
        Ok(findings)
    }

    fn refresh(&mut self, work: &Directory, types: &[RootType]) -> Result<(), EngineError> {
        let mut next = BTreeMap::new();
        for file in root_files(work.path())? {
            let Some(id) = file.strip_prefix(work.path()).ok().and_then(Path::to_str) else {
                continue;
            };
            let bytes = match work.read(Path::new(id)) {
                Ok(bytes) => bytes,
                Err(error) if error.kind() == std::io::ErrorKind::NotFound => continue,
                Err(error) => return Err(error.into()),
            };
            let revision = hash(&bytes);
            let root = self
                .0
                .remove(id)
                .filter(|root| root.revision == revision)
                .unwrap_or_else(|| IndexedRoot {
                    revision,
                    facts: root_facts(id, &bytes, types),
                });
            next.insert(id.to_owned(), root);
        }
        self.0 = next;
        Ok(())
    }
}

fn root_facts(id: &str, bytes: &[u8], types: &[RootType]) -> Option<RootFacts> {
    let document = Document::parse(std::str::from_utf8(bytes).ok()?.to_owned());
    let header = RootHeader::read(document.front())?;
    let name = header
        .text("title")
        .filter(|name| !name.trim().is_empty())
        .unwrap_or(id)
        .to_owned();
    let aliases = header
        .aliases()
        .into_iter()
        .filter_map(|alias| {
            let key = normalize_name(alias.trim());
            (!key.is_empty()).then_some((key, alias))
        })
        .collect();
    let kind = types
        .iter()
        .find(|kind| Some(kind.id.as_str()) == header.text("type"));
    let mut targets = BTreeMap::new();
    let body_links = document.body_links().filter_map(|(url, editable)| {
        Some((link_path(url).filter(|path| !path.is_empty())?, editable))
    });
    for (path, editable) in field_links(&header, kind).chain(body_links) {
        targets
            .entry(path)
            .and_modify(|all| *all &= editable)
            .or_insert(editable);
    }
    Some(RootFacts {
        name,
        aliases,
        targets,
    })
}

fn collect_issues(
    work: &Directory,
    id: &str,
    facts: &RootFacts,
    aliases: &mut Aliases,
    findings: &mut Vec<HealthFinding>,
) {
    for (key, alias) in &facts.aliases {
        aliases
            .entry(key.clone())
            .or_insert_with(|| (alias.clone(), BTreeMap::new()))
            .1
            .insert(id.to_owned(), facts.name.clone());
    }
    let unresolved = facts.targets.iter().filter(|(target, _)| {
        reference_path(id, target).is_none_or(|path| work.open_regular(&path).is_err())
    });
    findings.extend(
        unresolved.map(|(target, &editable)| HealthFinding::BrokenLink {
            root_id: id.to_owned(),
            root_name: facts.name.clone(),
            target: target.clone(),
            editable,
        }),
    );
}

fn field_links<'a>(
    header: &'a RootHeader<'a>,
    kind: Option<&'a RootType>,
) -> impl Iterator<Item = (String, bool)> + 'a {
    let okf = header.path_values().into_iter().map(|value| (value, false));
    let kit = kind
        .into_iter()
        .flat_map(|kind| &kind.fields)
        .filter(|field| !field.references.is_empty())
        .flat_map(|field| reference_cells(header, field));
    okf.chain(kit).filter_map(|(value, editable)| {
        let path = link_path(value.to_owned())?;
        Path::new(&path)
            .extension()
            .is_some_and(|ext| ext.eq_ignore_ascii_case("md"))
            .then_some((path, editable))
    })
}

fn reference_cells<'a>(
    header: &'a RootHeader<'a>,
    field: &'a RootField,
) -> impl Iterator<Item = (&'a str, bool)> + 'a {
    header
        .records(&field.key, &field.columns)
        .into_iter()
        .enumerate()
        .flat_map(move |(row, cells)| {
            cells
                .into_iter()
                .enumerate()
                .filter_map(move |(index, value)| {
                    field.references.get(index)?;
                    let column = field.columns.get(index).map(String::as_str);
                    let editable = field.editable && header.can_edit_cell(&field.key, row, column);
                    Some((value?, editable))
                })
        })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn health_only_follows_declared_link_destinations() -> Result<(), EngineError> {
        let types = crate::kit::default_kit()?.root_types;
        let source = b"---
type: Secret
title: README.md
x-vivarium-alias: [alias.md]
x-custom: note.md
sources:
  - resource: proof.md
    title: evidence.md
x-vivarium-known-by:
  - who: ../characters/nora.md
    since: /branches/part.md
    note: context.md
---

[Inline](inline.md) and [Shared](shared.md).

[Reference][target] and [Shared][shared].

[target]: reference.md
[shared]: shared.md

> [Quoted](quote.md)
";
        let facts = root_facts("roots/secrets/current.md", source, &types)
            .ok_or_else(|| EngineError::Invalid("invalid test root".to_owned()))?;
        let expected = [
            ("../characters/nora.md", true),
            ("/branches/part.md", true),
            ("inline.md", true),
            ("proof.md", false),
            ("quote.md", false),
            ("reference.md", false),
            ("shared.md", false),
        ];
        assert_eq!(
            facts.targets,
            expected
                .map(|(path, editable)| (path.to_owned(), editable))
                .into()
        );
        Ok(())
    }
}
