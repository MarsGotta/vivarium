//! Where things are on the author's computer, for the commands that show them in the Finder or open
//! them in the program the Mac assigns. The UI names what it means by an identifier; the engine
//! resolves it to a path, so the UI never builds one and never reaches outside the space.

use std::fs;
use std::path::{Component, Path, PathBuf};

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::base::error::EngineError;
use crate::store::Directory;
use crate::tree;

/// What the author asks to see: the space, a work, one of its branches or documents, or one root.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize, Serialize, TS)]
#[serde(rename_all = "camelCase", tag = "kind")]
pub enum RevealTarget {
    /// The author space's folder.
    Space,
    /// A work's folder.
    #[serde(rename_all = "camelCase")]
    Work { work_id: String },
    /// A branch of a work, or one of the work's root documents.
    #[serde(rename_all = "camelCase")]
    Branch { work_id: String, branch_id: String },
    /// A root of a work.
    #[serde(rename_all = "camelCase")]
    Root { work_id: String, root_id: String },
    /// The header image of a part: the file beside the part that its front matter names.
    #[serde(rename_all = "camelCase")]
    PartCover { work_id: String, branch_id: String },
    /// The HTML and the PDF of a part, where the author last saved them.
    #[serde(rename_all = "camelCase")]
    Outputs { work_id: String, branch_id: String },
    /// A file of the space that is in no work: the voice, a skill, a note of the author's.
    #[serde(rename_all = "camelCase")]
    File { path: String },
}

/// The page of System Settings that the app sends the author to. The names are the app's; the
/// addresses stay in the app crate, so the UI never writes one.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub enum SystemPane {
    /// Privacy and Security, where the microphone is allowed.
    Microphone,
    /// Accessibility, where the system voices are managed.
    SpokenContent,
}

/// The file of a branch or of one of the work's documents.
pub(crate) fn branch_file(work: &Path, id: &str) -> Result<PathBuf, EngineError> {
    tree::resolve(work, id).ok_or_else(|| EngineError::NotFound(id.to_owned()))
}

/// A file of the space, which must be there as a plain file and stay inside it.
pub(crate) fn space_file(root: &Path, id: &str) -> Result<PathBuf, EngineError> {
    let relative = Path::new(id);
    let inside = relative
        .components()
        .all(|part| matches!(part, Component::Normal(_)));
    if !inside || id.is_empty() {
        return Err(EngineError::NotFound(id.to_owned()));
    }
    Directory::open(root)
        .and_then(|space| space.open_regular(relative))
        .map_err(|_| EngineError::NotFound(id.to_owned()))?;
    Ok(root.join(relative))
}

/// The header image of a part, which must be a plain file beside the part, in the part's own folder of pictures.
pub(crate) fn cover_file(work: &Path, branch_id: &str) -> Result<PathBuf, EngineError> {
    let missing = || EngineError::NotFound(branch_id.to_owned());
    let part = branch_file(work, branch_id)?;
    let source = fs::read_to_string(&part).map_err(|_| missing())?;
    let cover = vivarium_core::part_cover(&source).ok_or_else(missing)?;
    let relative = Path::new(&cover.path);
    let inside = relative
        .components()
        .all(|piece| matches!(piece, Component::Normal(_)));
    let beside = relative.starts_with(
        vivarium_core::assets_folder(branch_id)
            .and_then(|folder| folder.rsplit('/').next().map(str::to_owned))
            .unwrap_or_default(),
    );
    if !inside || !beside {
        return Err(missing());
    }
    let folder = part.parent().ok_or_else(missing)?;
    let path = fs::canonicalize(folder.join(relative)).map_err(|_| missing())?;
    path.starts_with(work).then_some(path).ok_or_else(missing)
}

/// The Markdown file of a root, which must be inside the work's `roots/` folder.
pub(crate) fn root_file(work: &Path, id: &str) -> Result<PathBuf, EngineError> {
    let relative = Path::new(id);
    let inside = relative.starts_with("roots")
        && relative
            .extension()
            .is_some_and(|extension| extension == "md")
        && relative
            .components()
            .all(|part| matches!(part, Component::Normal(_)));
    if !inside {
        return Err(EngineError::NotFound(id.to_owned()));
    }
    let path =
        fs::canonicalize(work.join(relative)).map_err(|_| EngineError::NotFound(id.to_owned()))?;
    path.starts_with(work)
        .then_some(path)
        .ok_or_else(|| EngineError::NotFound(id.to_owned()))
}
