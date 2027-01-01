//! What the AI proposes of who speaks and to whom: data apart from the document, until the author decides.

use std::io;
use std::path::PathBuf;

use serde::{Deserialize, Serialize};

use super::keep_local;
use crate::base::error::EngineError;
use crate::base::trouble_log::Heeded;
use crate::store::{self, Directory, Store};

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

const AT: &str = ".vivarium/canon";

fn path(id: &str) -> PathBuf {
    PathBuf::from(AT).join(format!("{id}.json"))
}

fn read(work: &Directory, id: &str) -> io::Result<(File, Option<String>)> {
    store::review::read_record(work, &format!("{AT}/{id}.json"))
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
    // The document opens over proposals that cannot be read, and they stay as they are.
    let read = read(work, id).noted("material", "attributions-unreadable");
    read.unwrap_or_default().0.proposals
}

/// Keeps the proposals the AI made, replacing an earlier one about the same line.
pub(crate) fn propose(
    store: &mut Store,
    work: &Directory,
    id: &str,
    more: Vec<Proposal>,
) -> Result<usize, EngineError> {
    let (mut file, base) = read(work, id)?;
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
    let (mut file, base) = read(work, id)?;
    let before = file.proposals.len();
    file.proposals.retain(|held| held.line != line);
    match base {
        Some(base) if file.proposals.len() != before => save(store, work, id, &file, Some(&base)),
        _ => Ok(()),
    }
}
