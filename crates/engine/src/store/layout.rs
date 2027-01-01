//! Where a work keeps its things: which paths are its parts, its roots, its documents and the voice's.

use std::fs;
use std::path::{Component, Path, PathBuf};

use serde::{Deserialize, Serialize};
use ts_rs::TS;
use vivarium_core::{field, split};

use crate::base::reads;
use crate::store::layout;

/// The documents a work keeps at its root, besides its branches and roots.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub enum DocumentKind {
    /// `zeed.md`: the idea the work grows from.
    Zeed,
    /// `tone.md`: how the work sounds.
    Tone,
    /// `outline.md`: the plan of what is to come.
    Outline,
    /// `where-we-are.md`: where the work stands.
    WhereWeAre,
}

pub(crate) const DIRECTORY: &str = "roots";

pub(crate) fn concept(path: &Path) -> bool {
    path.extension().is_some_and(|extension| extension == "md")
        && path
            .file_name()
            .and_then(|name| name.to_str())
            .is_some_and(|name| !matches!(name, "index.md" | "log.md"))
}

/// Whether `path` names a root file of the work: what a checked change may delete.
pub(crate) fn is_root_file(path: &Path) -> bool {
    path.starts_with(DIRECTORY) && concept(path) && path.components().all(visible_component)
}

pub(crate) fn visible_component(component: Component<'_>) -> bool {
    matches!(component, Component::Normal(name) if name.to_str().is_some_and(|name| !name.starts_with('.') && !name.contains('\\')))
}

/// The author space's folder for the voice. A work that already has this name keeps it.
pub(crate) const VOICE: &str = "voice";
/// A work's folder for its notebook.
pub(crate) const NOTEBOOK: &str = "notebook";
/// Where the author pinned the nodes of the map.
pub(crate) const MAP_PINS: &str = ".vivarium/map-pins.json";
/// What a work said when it was last marked as published.
pub(crate) const PUBLICATION: &str = ".vivarium/publication.json";

/// Where a work keeps the types it added to the kit's or changed in them: plain JSON under `.vivarium/`.
pub(crate) const WORK_TYPES: &str = ".vivarium/types.json";

pub(crate) const LOCATIONS: &str = ".vivarium/branch-locations.json";

/// Whether an identifier names a visible Markdown path below branches.
pub(crate) fn valid_id(id: &str) -> bool {
    let mut parts = id.split('/');
    parts.next() == Some("branches")
        && id.ends_with(".md")
        && parts.all(|part| !part.is_empty() && !part.starts_with('.') && !part.contains('\\'))
}

/// The documents a work keeps at its root, in the order the navigator lists them.
pub(crate) const DOCUMENTS: [(&str, DocumentKind); 4] = [
    ("zeed.md", DocumentKind::Zeed),
    ("tone.md", DocumentKind::Tone),
    ("outline.md", DocumentKind::Outline),
    ("where-we-are.md", DocumentKind::WhereWeAre),
];

/// Which document an identifier names, when it names one of the work's root documents.
pub(crate) fn document_kind(id: &str) -> Option<DocumentKind> {
    DOCUMENTS
        .iter()
        .find_map(|(name, kind)| (*name == id).then_some(*kind))
}

/// Whether an `index.md` is the voice's own, which is typed `Voice`, and not a work's.
pub(crate) fn is_voice_index(source: &str) -> bool {
    field(split(source).front, "type").as_deref() == Some("Voice")
}

/// Whether a work already uses the voice's folder name, so the voice cannot be kept there.
pub(crate) fn blocked(root: &Path) -> bool {
    reads::read_to_string(root.join(VOICE).join("index.md"))
        .is_ok_and(|source| !is_voice_index(&source))
}

pub(crate) fn folder_name(path: &Path) -> String {
    path.file_name().map_or_else(
        || path.display().to_string(),
        |name| name.to_string_lossy().into_owned(),
    )
}

/// The author's own folders at the top of the space for social media and brand, which Vivarium does not touch.
pub(crate) const SOCIAL_AND_BRAND: [&str; 2] = ["redes", "marca"];

/// Folders of the space that are never a work: the author's own layer and what is never touched.
const NOT_WORKS: [&str; 11] = [
    "skills",
    "voice",
    "practice",
    "escritura",
    "marca",
    "redes",
    "output",
    "social",
    "brand",
    "archive",
    "notebook",
];
/// What is never touched, read or brought in, beside the folders above.
const NEVER_TOUCHED: [&str; 3] = ["AGENTS.md", "CLAUDE.md", ".remember"];

/// Whether a folder of the space is the author's own layer, or one that is never touched: it is no work to add.
pub(crate) fn is_the_authors_own(name: &str) -> bool {
    NOT_WORKS.contains(&name) || NEVER_TOUCHED.contains(&name)
}

/// The folder of a work, which must be a direct child of the space.
pub(crate) fn work_dir(root: &Path, work_id: &str) -> Option<PathBuf> {
    if work_id.is_empty() || work_id.starts_with('.') || work_id.contains(['/', '\\']) {
        return None;
    }
    let dir = fs::canonicalize(root.join(work_id)).ok()?;
    let own_voice = work_id == VOICE
        && fs::read_to_string(dir.join("index.md"))
            .is_ok_and(|source| layout::is_voice_index(&source));
    (dir.parent() == Some(root) && dir.join("index.md").is_file() && !own_voice).then_some(dir)
}

/// The largest file that travels; a bigger one stays where it is.
pub(crate) const MAX_FILE: u64 = 64 * 1024 * 1024;

/// What kind of document a place is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, serde::Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub enum PlaceKind {
    /// A branch of the work: a part, a chapter or an episode with its plan.
    Branch,
    /// A root.
    Root,
    /// One of the work's own documents: the Semilla, the tone, the outline, where we are.
    Document,
    /// An entry of the work's notebook: a note on a revision, or what the kit keeps there.
    Entry,
    /// A Markdown file of the space that is none of those: the voice, the practice guide, a skill.
    File,
}
