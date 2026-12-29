//! Health queries over the work's indexed paths, root headers and outgoing links.

use std::{collections::BTreeMap, path::Path};

use serde::Serialize;
use ts_rs::TS;
use vivarium_core::{Document, RootHeader, alias_in_name, normalize_name};

use crate::{
    decisions::PlaceKind,
    dictation::DictationModel,
    error::EngineError,
    payload::{ClaudeStatus, CodexStatus, RootField, RootType},
    roots::{link_path, reference_path, root_files},
    settings::Model,
    store::{Directory, hash},
};

pub(crate) const WORK_FILES: [&str; 5] = [
    "index.md",
    "zeed.md",
    "tone.md",
    "outline.md",
    "where-we-are.md",
];

/// A local condition the author can resolve without changing their prose automatically.
#[derive(Clone, Serialize, TS)]
#[serde(
    tag = "kind",
    rename_all = "camelCase",
    rename_all_fields = "camelCase"
)]
pub enum HealthFinding {
    /// A required work document is missing.
    MissingFile { path: String },
    /// The header image a part names is not there: it was deleted or moved outside Vivarium.
    MissingCover { branch_id: String, title: String },
    /// A root needs valid YAML and a type.
    MalformedRoot { path: String },
    /// What another program left in a text of the open work cannot be read: the last good one is shown meanwhile.
    Unreadable {
        place: PlaceKind,
        id: String,
        title: String,
    },
    /// A local link does not resolve within the work.
    BrokenLink {
        root_id: String,
        root_name: String,
        target: String,
        editable: bool,
    },
    /// A root has data in the old format that cannot be turned into properties: it stays under its
    /// old keys.
    OldKeys {
        root_id: String,
        root_name: String,
        keys: Vec<String>,
    },
    /// An alias of one root is also a whole word of other roots' names (a house called by a family's
    /// surname): the root collects mentions of the others.
    AliasInName {
        alias: String,
        /// The root that declares the alias, by its name and its id.
        root: String,
        root_id: String,
        /// The names of the other roots it is part of.
        names: Vec<String>,
    },
    /// The same alias is declared by different roots.
    RepeatedAlias {
        alias: String,
        /// The roots' names, in the order of their ids.
        roots: Vec<String>,
        /// The roots' ids (their paths in the work), one for each name.
        root_ids: Vec<String>,
    },
    /// An AI the author connected does not answer as it should.
    ConnectionDown {
        service: Model,
        problem: ConnectionProblem,
    },
    /// The dictation model was started and is not whole: its download stopped.
    DictationModelPartial { received: u32, total: u32 },
    /// A type in the work's own settings has an identifier that cannot name one, and is ignored.
    IgnoredType { id: String },
    /// The cache of mentions and craft holds rows made from text that has changed since.
    IndexStale { branches: u32 },
    /// Notes the bring-in kept in the archive are of a type the kit has now: they can become roots.
    ArchivedRoots {
        archived: crate::archived_roots::ArchivedRoots,
    },
    /// A file of the work has links to a file or a heading that is not there.
    LinksNowhere {
        /// What kind of place the file is: it says how the screen opens it.
        place: PlaceKind,
        /// The file's id in its work.
        id: String,
        /// What the file is called for the author.
        title: String,
        /// How many of its links lead nowhere.
        links: u32,
        /// Whether the main window can show the file: a branch of the tree, one of its documents, a root or
        /// a note of the notebook. A file it cannot show (an episode's notes) is shown in the Finder.
        opens: bool,
    },
}

/// What is wrong with a connection that was working.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub enum ConnectionProblem {
    /// The CLI is older than Vivarium needs.
    Outdated,
    /// The permission of the ChatGPT account ran out.
    Expired,
    /// The CLI did not answer.
    Error,
}

/// The findings that come from what is connected and downloaded now, not from the work's files. A
/// service that is missing or not signed in is not a finding: nothing was connected to lose. A model
/// that was never downloaded is not either, because dictation is optional.
#[must_use]
pub fn live_findings(
    claude: &ClaudeStatus,
    codex: CodexStatus,
    model: &DictationModel,
) -> Vec<HealthFinding> {
    let mut found = Vec::new();
    match claude {
        ClaudeStatus::Outdated => found.push(HealthFinding::ConnectionDown {
            service: Model::Claude,
            problem: ConnectionProblem::Outdated,
        }),
        ClaudeStatus::Error => found.push(HealthFinding::ConnectionDown {
            service: Model::Claude,
            problem: ConnectionProblem::Error,
        }),
        ClaudeStatus::Missing | ClaudeStatus::SignedOut | ClaudeStatus::Connected { .. } => {}
    }
    match codex {
        CodexStatus::Expired => found.push(HealthFinding::ConnectionDown {
            service: Model::Codex,
            problem: ConnectionProblem::Expired,
        }),
        CodexStatus::Error => found.push(HealthFinding::ConnectionDown {
            service: Model::Codex,
            problem: ConnectionProblem::Error,
        }),
        CodexStatus::Missing | CodexStatus::SignedOut | CodexStatus::Connected => {}
    }
    if let DictationModel::Partial { received, total } = model {
        found.push(HealthFinding::DictationModelPartial {
            received: *received,
            total: *total,
        });
    }
    found
}

/// The work's own documents that are not there. A work keeps its index always; the other documents
/// are missing only in a work that keeps any of them: a kind of writing whose works have none (a book of
/// letters, a collection of poems) is not told it lacks them.
fn missing_documents(work: &Directory) -> Vec<&'static str> {
    let absent: Vec<&'static str> = WORK_FILES
        .into_iter()
        .filter(|file| work.open_regular(Path::new(file)).is_err())
        .collect();
    let keeps_documents = WORK_FILES[1..].iter().any(|file| !absent.contains(file));
    absent
        .into_iter()
        .filter(|file| *file == WORK_FILES[0] || keeps_documents)
        .collect()
}

/// The file of the work that keeps the aliases the author chose to keep though they are part of other names.
pub(crate) const KEPT_ALIASES: &str = ".vivarium/kept-aliases.json";

/// The aliases (folded) the author chose to keep in their root: Salud says nothing more of them.
pub(crate) fn kept_aliases(work: &Directory) -> Vec<String> {
    work.read(Path::new(KEPT_ALIASES))
        .ok()
        .and_then(|bytes| serde_json::from_slice(&bytes).ok())
        .unwrap_or_default()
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
    /// Whether it is a person, as its kit says (the type's scene role is «present»); `None` when no kit type
    /// says what it is.
    person: Option<bool>,
    aliases: Vec<(String, String)>,
    targets: BTreeMap<String, bool>,
    /// The old keys that cannot be turned into the new format.
    kept: Vec<String>,
}

impl HealthIndex {
    pub(crate) fn query(
        &mut self,
        work: &Directory,
        types: &[RootType],
    ) -> Result<Vec<HealthFinding>, EngineError> {
        self.refresh(work, types)?;
        let mut findings: Vec<_> = missing_documents(work)
            .into_iter()
            .map(|path| HealthFinding::MissingFile {
                path: path.to_owned(),
            })
            .collect();
        findings.extend(
            crate::work_types::ignored(work.path())
                .into_iter()
                .map(|id| HealthFinding::IgnoredType { id }),
        );
        findings.extend(
            crate::archived_roots::proposal(work, types)
                .map(|archived| HealthFinding::ArchivedRoots { archived }),
        );
        let mut aliases = Aliases::new();
        for (id, root) in &self.0 {
            if let Some(facts) = &root.facts {
                collect_issues(work, id, facts, &mut aliases, &mut findings);
            } else {
                findings.push(HealthFinding::MalformedRoot { path: id.clone() });
            }
        }
        let kept = kept_aliases(work);
        findings.extend(self.aliases_in_names(&aliases, &kept));
        findings.extend(aliases.into_values().filter_map(|(alias, roots)| {
            (roots.len() > 1).then(|| HealthFinding::RepeatedAlias {
                alias,
                root_ids: roots.keys().cloned().collect(),
                roots: roots.into_values().collect(),
            })
        }));
        if !work.is_current() {
            return Err(EngineError::NotFound("the work moved".to_owned()));
        }
        Ok(findings)
    }

    /// Each alias that one root alone declares, when that root is not a person, and that is a whole word of the
    /// names of people (a house called by its family's surname), unless the author chose to keep it. A person's
    /// own first name or surname as her alias is natural, and the longer name wins in mentions: it is not said.
    fn aliases_in_names(&self, aliases: &Aliases, kept: &[String]) -> Vec<HealthFinding> {
        let person = |id: &str| self.0.get(id).and_then(|root| root.facts.as_ref()?.person);
        aliases
            .iter()
            .filter(|(key, (_, roots))| roots.len() == 1 && !kept.contains(key))
            .filter_map(|(key, (alias, roots))| {
                let (root_id, root) = roots.iter().next()?;
                if person(root_id) != Some(false) {
                    return None;
                }
                let names: Vec<String> = self
                    .0
                    .values()
                    .filter_map(|other| other.facts.as_ref())
                    .filter(|facts| facts.person == Some(true) && alias_in_name(key, &facts.name))
                    .map(|facts| facts.name.clone())
                    .collect();
                (!names.is_empty()).then(|| HealthFinding::AliasInName {
                    alias: alias.clone(),
                    root: root.clone(),
                    root_id: root_id.clone(),
                    names,
                })
            })
            .collect()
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
        person: kind.map(|kind| kind.scene_role.as_deref() == Some("present")),
        aliases,
        targets,
        kept: crate::roots::kept_old_keys(document.source()),
    })
}

/// Adds the aliases a root declares to those of the work, each with the roots that declare it.
fn aliases_of(id: &str, facts: &RootFacts, aliases: &mut Aliases) {
    for (key, alias) in &facts.aliases {
        aliases
            .entry(key.clone())
            .or_insert_with(|| (alias.clone(), BTreeMap::new()))
            .1
            .insert(id.to_owned(), facts.name.clone());
    }
}

fn collect_issues(
    work: &Directory,
    id: &str,
    facts: &RootFacts,
    aliases: &mut Aliases,
    findings: &mut Vec<HealthFinding>,
) {
    aliases_of(id, facts, aliases);
    if !facts.kept.is_empty() {
        findings.push(HealthFinding::OldKeys {
            root_id: id.to_owned(),
            root_name: facts.name.clone(),
            keys: facts.kept.clone(),
        });
    }
    let unresolved = facts.targets.iter().filter(|(target, _)| {
        !leads_outside(id, target)
            && reference_path(id, target).is_none_or(|path| {
                !crate::material::names_a_thing(&path) && work.open_regular(&path).is_err()
            })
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

/// The folders of the author's own, beside the works, that stay outside Vivarium: their social-media
/// and brand files are not looked at, so a link into one of them is not checked either.
const OUTSIDE: [&str; 2] = ["redes", "marca"];

/// Whether a root's link climbs out of the work and goes into one of the folders that stay outside.
fn leads_outside(id: &str, target: &str) -> bool {
    let decoded = percent_encoding::percent_decode_str(target).decode_utf8_lossy();
    let path = Path::new(id)
        .parent()
        .unwrap_or_else(|| Path::new(""))
        .join(decoded.as_ref());
    let mut depth = 0_usize;
    let mut out = false;
    for part in path.components() {
        match part {
            std::path::Component::Normal(name) if out => {
                return name.to_str().is_some_and(|name| OUTSIDE.contains(&name));
            }
            std::path::Component::Normal(_) => depth += 1,
            std::path::Component::ParentDir if depth == 0 => out = true,
            std::path::Component::ParentDir => depth -= 1,
            _ => {}
        }
    }
    false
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

    /// A health index of the given roots, each read with the default kit's types.
    fn index_of(roots: &[(&str, &str)]) -> Result<HealthIndex, EngineError> {
        let types = crate::kit::default_kit()?.root_types;
        let mut index = BTreeMap::new();
        for (id, source) in roots {
            let facts = root_facts(id, source.as_bytes(), &types)
                .ok_or_else(|| EngineError::Invalid("invalid test root".to_owned()))?;
            let revision = String::new();
            index.insert(
                (*id).to_owned(),
                IndexedRoot {
                    revision,
                    facts: Some(facts),
                },
            );
        }
        Ok(HealthIndex(index))
    }

    /// The aliases in names the index finds: each alias with the names it is part of.
    fn clashes(index: &HealthIndex, kept: &[String]) -> Vec<(String, Vec<String>)> {
        let mut aliases = Aliases::new();
        for (id, entry) in &index.0 {
            if let Some(facts) = &entry.facts {
                aliases_of(id, facts, &mut aliases);
            }
        }
        let found = index.aliases_in_names(&aliases, kept).into_iter();
        found
            .filter_map(|finding| match finding {
                HealthFinding::AliasInName { alias, names, .. } => Some((alias, names)),
                _ => None,
            })
            .collect()
    }

    #[test]
    fn an_alias_of_a_thing_clashes_with_peoples_names_and_a_persons_own_name_does_not()
    -> Result<(), EngineError> {
        let index = index_of(&[
            (
                "roots/places/casa.md",
                "---\ntype: Place\ntitle: Casa de los Atkinson\nx-vivarium-alias: [Atkinson]\n---\n",
            ),
            (
                "roots/characters/lucinda.md",
                "---\ntype: Character\ntitle: Lucinda Atkinson\n---\n",
            ),
            (
                "roots/relationships/familia.md",
                "---\ntype: Relationship\ntitle: Los Atkinson y Nora\n---\n",
            ),
            (
                "roots/characters/aida.md",
                "---\ntype: Character\ntitle: Aida Barnes\nx-vivarium-alias: [Aida]\n---\n",
            ),
            (
                "roots/arcs/secreto.md",
                "---\ntype: Secret\ntitle: El secreto de Aida\n---\n",
            ),
            (
                "roots/characters/edith.md",
                "---\ntype: Character\ntitle: Edith Zapater\nx-vivarium-alias: [Edith]\n---\n",
            ),
            (
                "roots/characters/madre.md",
                "---\ntype: Character\ntitle: Madre de Edith\n---\n",
            ),
            (
                "roots/places/coche.md",
                "---\ntype: Place\ntitle: Coche de Edith\n---\n",
            ),
        ])?;
        let atkinson = ("Atkinson".to_owned(), vec!["Lucinda Atkinson".to_owned()]);
        assert_eq!(clashes(&index, &[]), [atkinson]);
        assert!(
            clashes(&index, &["atkinson".to_owned()]).is_empty(),
            "kept, it is said no more"
        );
        Ok(())
    }

    #[test]
    fn a_link_that_leaves_the_work_for_redes_or_marca_is_not_checked() {
        let id = "roots/references/plan.md";
        for target in [
            "../../../redes/calendario.md",
            "../../../marca/lienzo/README.md",
            "../../../../redes/plan.md",
            "../../../redes/plan%20de%20redes.md",
        ] {
            assert!(
                leads_outside(id, target),
                "{target} goes into a folder outside Vivarium"
            );
        }
        for target in [
            "../../outline.md",
            "../../redes/plan.md",
            "../../../otra-obra/redes.md",
            "../../../archive/redes/plan.md",
            "redes/plan.md",
        ] {
            assert!(
                !leads_outside(id, target),
                "{target} stays where health looks"
            );
        }
    }

    #[test]
    fn only_a_connection_that_stopped_working_or_a_stopped_download_is_a_finding() {
        let whole = DictationModel::Ready { total: 10 };
        assert!(
            live_findings(
                &ClaudeStatus::Connected { account: None },
                CodexStatus::Connected,
                &whole
            )
            .is_empty()
        );
        // Nothing was connected to lose, and the model is optional.
        assert!(
            live_findings(
                &ClaudeStatus::Missing,
                CodexStatus::SignedOut,
                &DictationModel::Absent { total: 10 }
            )
            .is_empty()
        );
        let found = live_findings(
            &ClaudeStatus::Outdated,
            CodexStatus::Expired,
            &DictationModel::Partial {
                received: 4,
                total: 10,
            },
        );
        assert_eq!(found.len(), 3);
        assert!(matches!(
            found[0],
            HealthFinding::ConnectionDown {
                service: Model::Claude,
                problem: ConnectionProblem::Outdated
            }
        ));
        assert!(matches!(
            found[1],
            HealthFinding::ConnectionDown {
                service: Model::Codex,
                problem: ConnectionProblem::Expired
            }
        ));
        assert!(matches!(
            found[2],
            HealthFinding::DictationModelPartial {
                received: 4,
                total: 10
            }
        ));
    }
}
