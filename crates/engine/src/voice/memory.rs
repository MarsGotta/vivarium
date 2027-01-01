//! What Vivarium remembers about the voice that its Markdown does not say: each version of a trait,
//! the passages the author chose to keep as they saved them and the proposals they said were not
//! theirs. It is one plain file of the space, written through the store.

use serde::{Deserialize, Serialize};
use vivarium_core::TraitItem;

use crate::base::error::EngineError;
use crate::base::random;
use crate::store::review::space_file;
use crate::store::{self, Directory, Store};

pub(crate) const FILE: &str = ".vivarium/voice.json";

/// A trait as it was after one change.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct Version {
    pub(crate) id: String,
    pub(crate) date: String,
    /// The kind of writing.
    pub(crate) kind: String,
    /// `added`, `changed`, `removed`, `accepted`, `before`: what made the trait say this.
    pub(crate) what: String,
    pub(crate) name: String,
    /// The name it had before, when this change renamed it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) was: Option<String>,
    /// The trait's lines.
    pub(crate) lines: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) agent: Option<String>,
}

#[derive(Debug, Default, Serialize, Deserialize)]
pub(crate) struct Memory {
    #[serde(default)]
    pub(crate) versions: Vec<Version>,
    /// Passages the author keeps as saved, though their part says it otherwise.
    #[serde(default)]
    pub(crate) kept: Vec<String>,
    /// Proposals the author said were not theirs: they are not made again.
    #[serde(default)]
    pub(crate) declined: Vec<String>,
}

/// One change to a trait, as `Memory::note` records it.
pub(crate) struct Noted<'a> {
    pub(crate) date: &'a str,
    pub(crate) kind: &'a str,
    pub(crate) what: &'a str,
    pub(crate) name: &'a str,
    pub(crate) was: Option<&'a str>,
    pub(crate) lines: &'a str,
    pub(crate) agent: Option<&'a str>,
}

impl Memory {
    pub(crate) fn read(space: &Directory) -> Result<Self, EngineError> {
        Ok(space_file(space, FILE)?.decode()?.unwrap_or_default())
    }

    pub(crate) fn save(&self, store: &mut Store, space: &Directory) -> Result<(), EngineError> {
        let mut file = space_file(space, FILE)?;
        file.save(store, self)?;
        Ok(())
    }

    /// Records a change. A trait typed on the same day stays one version, so that writing is not a
    /// version for each pause. Whether it is a new one, which the log then tells.
    pub(crate) fn note(&mut self, noted: &Noted<'_>) -> Result<bool, EngineError> {
        let former = noted.was.unwrap_or(noted.name);
        let same = self
            .versions
            .iter_mut()
            .rev()
            .find(|seen| seen.kind == noted.kind && seen.name == former);
        if let Some(seen) = same {
            let typing =
                noted.what == "changed" && matches!(seen.what.as_str(), "added" | "changed");
            if typing && seen.date == noted.date {
                if let Some(was) = noted.was {
                    seen.was.get_or_insert_with(|| was.to_owned());
                }
                noted.name.clone_into(&mut seen.name);
                noted.lines.clone_into(&mut seen.lines);
                return Ok(false);
            }
        }
        self.versions.push(Version {
            id: random::uuid()?,
            date: noted.date.to_owned(),
            kind: noted.kind.to_owned(),
            what: noted.what.to_owned(),
            name: noted.name.to_owned(),
            was: noted.was.map(str::to_owned),
            lines: noted.lines.to_owned(),
            agent: noted.agent.map(str::to_owned),
        });
        Ok(true)
    }

    /// Keeps what a trait said before its first change, so that it can be brought back.
    pub(crate) fn remember(
        &mut self,
        date: &str,
        kind: &str,
        name: &str,
        lines: &str,
    ) -> Result<(), EngineError> {
        if self.history(kind, name).is_empty() {
            let before = Noted {
                date,
                kind,
                what: "before",
                name,
                was: None,
                lines,
                agent: None,
            };
            self.note(&before)?;
        }
        Ok(())
    }

    /// The versions of the trait called `name` now, newest first, through the names it had.
    pub(crate) fn history(&self, kind: &str, name: &str) -> Vec<&Version> {
        let mut wanted = name.to_owned();
        let mut out = Vec::new();
        for version in self.versions.iter().rev().filter(|seen| seen.kind == kind) {
            if version.name == wanted {
                if let Some(was) = &version.was {
                    wanted.clone_from(was);
                }
                out.push(version);
            }
        }
        out
    }

    /// The name the trait of a version has now.
    pub(crate) fn name_now(&self, version: &Version) -> String {
        let mut name = version.name.clone();
        let later = self
            .versions
            .iter()
            .skip_while(|seen| seen.id != version.id)
            .skip(1);
        for seen in later.filter(|seen| seen.kind == version.kind) {
            if seen.was.as_deref() == Some(name.as_str()) {
                name.clone_from(&seen.name);
            }
        }
        name
    }
}

/// What tells one state of a trait's lines from another.
pub(crate) fn stamp(source: &str, item: &TraitItem) -> String {
    store::hash(&source.as_bytes()[item.span.clone()])
}
