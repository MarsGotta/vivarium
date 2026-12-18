//! A branch that is one file becomes a folder when something is added inside it: its text moves to
//! `branch.md` in a folder of its name, as one change through the store.

use std::path::{Path, PathBuf};

use super::reorder::{move_metadata, push_change};
use super::{Locations, Node};
use crate::engine::refused;
use crate::error::EngineError;
use crate::store::{Directory, Store};

/// Turns the leaf `node` into a folder and returns the identifier its text now has and the folder.
/// The old identifier stays valid as an alias, and the text, its comments and its dismissed mentions go
/// with it unchanged.
pub(super) fn make(
    store: &mut Store,
    work_path: &Path,
    node: &Node,
) -> Result<(String, PathBuf), EngineError> {
    let work = Directory::open(work_path)?;
    let from = PathBuf::from(&node.id);
    let folder = from.with_extension("");
    let to = folder.join("branch.md");
    let to_id = to
        .to_str()
        .ok_or_else(|| EngineError::Invalid("branch path is not inside the work".to_owned()))?
        .to_owned();
    let mut locations = Locations::read(&work)?;
    if !locations.available(&to_id, Some(&node.id))
        || std::fs::symlink_metadata(work_path.join(&folder)).is_ok()
    {
        return Err(EngineError::Invalid(
            "the folder the branch would take is in use".to_owned(),
        ));
    }
    let before = work.read(&from)?;
    let mut changes = Vec::new();
    push_change(
        &work,
        &mut changes,
        from,
        to.clone(),
        Some(before.clone()),
        before,
    )?;
    let pictures = move_metadata(
        &work,
        &[(node.id.clone(), to_id.clone())],
        &mut locations,
        &mut changes,
    )?;
    store.reorder(&work, &changes).map_err(refused)?;
    crate::store::assets::clear_emptied(work_path, &pictures);
    Ok((to_id, work_path.join(folder)))
}
