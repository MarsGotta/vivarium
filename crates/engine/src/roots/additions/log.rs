//! What was added and from where, for the mark in the margin and «Deshacer». The record sits in
//! `.vivarium/` as plain files; the facts themselves are in the roots.

use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use super::types::AdditionSource;
use crate::base::error::EngineError;
use crate::store::review::Sidecar;
use crate::store::{self, Directory, Store};
use crate::tree;

const FOLDER: &str = ".vivarium/additions";

/// One thing that was kept.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub(crate) struct Entry {
    pub(crate) id: String,
    /// The document the words were in.
    pub(crate) document: Option<String>,
    /// The words as selected.
    pub(crate) words: String,
    pub(crate) root: String,
    /// The field or heading; empty for an alias or a new root.
    pub(crate) field: String,
    /// What was written.
    pub(crate) saved: String,
    /// Who learnt it, for a line of who knows.
    #[serde(default)]
    pub(crate) who: Option<String>,
    /// The `since` of that line.
    #[serde(default)]
    pub(crate) since: Option<String>,
}

fn sidecar(work: &Directory, name: &str) -> Result<Sidecar, EngineError> {
    let relative: PathBuf = Path::new(FOLDER).join(name);
    Ok(store::review::read_sidecar(work, relative)?)
}

/// Every thing that was kept, oldest first.
pub(crate) struct Log {
    file: Sidecar,
    pub(crate) entries: Vec<Entry>,
}

impl Log {
    pub(crate) fn read(work: &Directory) -> Result<Self, EngineError> {
        let file = sidecar(work, "log.json")?;
        let mut entries = file.decode::<Vec<Entry>>()?.unwrap_or_default();
        // A text that moved since is called by where it is now.
        let moves = tree::Locations::read(work)?;
        let named = entries
            .iter_mut()
            .flat_map(|entry| [&mut entry.document, &mut entry.since]);
        for part in named.flatten() {
            *part = moves.current(part).to_owned();
        }
        Ok(Self { file, entries })
    }

    pub(crate) fn save(&mut self, store: &mut Store) -> Result<(), EngineError> {
        Ok(self.file.save(store, &self.entries)?)
    }
}

/// What a file held before an addition and the hash of what it left.
#[derive(Serialize, Deserialize)]
struct Undo {
    target: String,
    /// None when the addition made the file.
    before: Option<String>,
    after: String,
    used: bool,
}

fn undo_file(work: &Directory, id: &str) -> Result<Sidecar, EngineError> {
    if id.is_empty()
        || !id
            .bytes()
            .all(|byte| byte.is_ascii_hexdigit() || byte == b'-')
    {
        return Err(EngineError::Invalid("invalid addition id".to_owned()));
    }
    sidecar(work, &format!("undo-{id}.json"))
}

pub(crate) fn keep_undo(
    store: &mut Store,
    work: &Directory,
    id: &str,
    target: &str,
    (before, after): (Option<&str>, &str),
) -> Result<(), EngineError> {
    let data = Undo {
        target: target.to_owned(),
        before: before.map(str::to_owned),
        after: store::hash(after.as_bytes()),
        used: false,
    };
    Ok(undo_file(work, id)?.save(store, &data)?)
}

/// Puts back what the file held, or removes the file the addition made, only while it still holds
/// exactly what the addition left.
pub(crate) fn take_back(store: &mut Store, work: &Directory, id: &str) -> Result<(), EngineError> {
    let mut file = undo_file(work, id)?;
    let mut data = file
        .decode::<Undo>()?
        .filter(|data| !data.used)
        .ok_or_else(|| EngineError::NotFound(id.to_owned()))?;
    let target = Path::new(&data.target);
    let current = work
        .read(target)
        .map_err(|_| EngineError::ExternalEditConflict)?;
    if store::hash(&current) != data.after {
        return Err(EngineError::ExternalEditConflict);
    }
    match &data.before {
        Some(before) => store
            .write_inside(work, target, before.as_bytes(), &data.after)
            .map_err(|_| EngineError::ExternalEditConflict)?,
        None => store
            .remove(&work.path().join(target), &data.after)
            .map_err(|_| EngineError::ExternalEditConflict)?,
    }
    data.used = true;
    file.save(store, &data)?;
    Ok(())
}

impl Entry {
    /// What was kept from `source` in a root.
    pub(crate) fn of(
        source: &AdditionSource,
        (id, root): (&str, &str),
        (field, saved): (String, String),
        who: Option<String>,
    ) -> Self {
        Self {
            id: id.to_owned(),
            document: source.document.clone(),
            words: source.words.clone(),
            root: root.to_owned(),
            field,
            saved,
            who,
            since: source.document.clone(),
        }
    }
}
