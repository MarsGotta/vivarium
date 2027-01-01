//! What the hub keeps on disk of its paired phones, in the app's own data folder.

use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::base::error::EngineError;
use crate::base::trouble_log::Heeded;
use crate::phone::link::{PairedDevice, identity};
use crate::store;

#[derive(Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub(super) struct Saved {
    pub(super) port: u16,
    pub(super) devices: Vec<PairedDevice>,
}

/// The pairings kept in `file`. One that does not parse goes aside, so that no save is written over it.
pub(super) fn pairings(file: &Path) -> Result<Saved, EngineError> {
    let Some(bytes) = identity::read_private(file)? else {
        return Ok(Saved::default());
    };
    if let Some(saved) = serde_json::from_slice(&bytes).noted("device", "pairings-unreadable") {
        return Ok(saved);
    }
    store::put_unreadable_aside(file)?;
    Ok(Saved::default())
}

/// Where the host notes what it takes of a phone.
pub(super) fn noted_at(folder: &Path, fingerprint: &str) -> PathBuf {
    let name = store::hash(fingerprint.as_bytes());
    folder.join("syncs").join(format!("{name}.jsonl"))
}
