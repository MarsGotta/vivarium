//! What the AI proposes of who speaks and to whom: data apart from the document, until the author decides.

use std::path::PathBuf;

use serde::{Deserialize, Serialize};

use super::{Directory, EngineError, Store, keep_local};
use crate::store;

/// One proposed attribution.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub(crate) struct Proposal {
    /// The anchor of the line.
    pub(crate) line: String,
    /// Who speaks.
    pub(crate) speaker: Option<String>,
    /// To whom.
    pub(crate) addressee: Option<String>,
    /// Why.
    pub(crate) reason: String,
}

#[derive(Default, Serialize, Deserialize)]
struct File {
    #[serde(default)]
    proposals: Vec<Proposal>,
}

fn path(id: &str) -> PathBuf {
    PathBuf::from(".vivarium/canon").join(format!("{id}.json"))
}

fn read(work: &Directory, id: &str) -> (File, Option<String>) {
    match work.read(&path(id)) {
        Ok(bytes) => (
            serde_json::from_slice(&bytes).unwrap_or_default(),
            Some(store::hash(&bytes)),
        ),
        Err(_) => (File::default(), None),
    }
}

fn save(
    store: &mut Store,
    work: &Directory,
    id: &str,
    file: &File,
    base: Option<&str>,
) -> Result<(), EngineError> {
    let bytes =
        serde_json::to_vec_pretty(file).map_err(|error| EngineError::Io(error.to_string()))?;
    let at = path(id);
    let written = match base {
        Some(base) => store
            .write_inside(work, &at, &bytes, base)
            .map_err(EngineError::from),
        None => store
            .create_inside(work, &at, &bytes, true)
            .map_err(EngineError::from),
    };
    keep_local(store, work, &at, written)
}

/// What the AI proposed of a document and the author has not decided.
pub(crate) fn proposals_of(work: &Directory, id: &str) -> Vec<Proposal> {
    read(work, id).0.proposals
}

/// Keeps the proposals the AI made, replacing an earlier one about the same line.
pub(crate) fn propose(
    store: &mut Store,
    work: &Directory,
    id: &str,
    more: Vec<Proposal>,
) -> Result<usize, EngineError> {
    let (mut file, base) = read(work, id);
    let count = more.len();
    for proposal in more {
        file.proposals.retain(|held| held.line != proposal.line);
        file.proposals.push(proposal);
    }
    save(store, work, id, &file, base.as_deref())?;
    Ok(count)
}

/// Takes away what was proposed of one line.
pub(super) fn forget(
    store: &mut Store,
    work: &Directory,
    id: &str,
    line: &str,
) -> Result<(), EngineError> {
    let (mut file, base) = read(work, id);
    let before = file.proposals.len();
    file.proposals.retain(|held| held.line != line);
    match base {
        Some(base) if file.proposals.len() != before => save(store, work, id, &file, Some(&base)),
        _ => Ok(()),
    }
}
