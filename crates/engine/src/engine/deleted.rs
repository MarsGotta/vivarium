//! The branches and roots the author deleted, which the version history still holds, and bringing
//! one back to the place it had.

use std::path::{Component, Path};

use vivarium_core::{field, read_branch_header, split, yaml_text};

use super::{Engine, archived_branches, branch_node, lock};
use crate::error::EngineError;
use crate::payload::{DeletedFile, DeletedKind, TreeEdit};
use crate::store::{self, Removed};
use crate::tree;

/// How many deleted files are listed: the newest ones.
const LISTED: usize = 200;

impl Engine {
    /// The branches and roots deleted from the work, newest first, that the version history can give
    /// back. A file that something else has taken the place of is still listed: asking for it back
    /// says so then. Nothing is written.
    ///
    /// # Errors
    /// When the work is not there or the space's history cannot be read.
    pub fn deleted_files(&self, work_id: &str) -> Result<Vec<DeletedFile>, EngineError> {
        let root = self.root()?;
        let work = self.work(work_id)?;
        let removed = removed_in(&root, work_id)?;
        let directory = store::Directory::open(&work)?;
        let nodes = tree::scan_open(&directory, &self.work_kit(&work));
        Ok(removed
            .iter()
            .filter_map(|(removed, relative)| {
                let mut file = describe(&root, removed, relative, &directory)?;
                if file.kind == DeletedKind::Branch {
                    file.name = in_place(&nodes, relative, &file.name);
                }
                Some(file)
            })
            .take(LISTED)
            .collect())
    }

    /// Brings a deleted branch or root back, as its last saved text, to the path it had. It is made
    /// as a new file: nothing that is there now is replaced, and a path that is taken refuses the
    /// request.
    ///
    /// # Errors
    /// When the file is not among the deleted ones, when something is at its path now (nothing is
    /// written), or when the store cannot complete it.
    pub fn restore_deleted(&self, work_id: &str, id: &str) -> Result<TreeEdit, EngineError> {
        let relative = Path::new(id);
        let root = self.root()?;
        let bytes = deleted_bytes(&root, work_id, relative)
            .ok_or_else(|| EngineError::NotFound(id.to_owned()))?;
        let mut state = lock(&self.state);
        let work = state.work(work_id)?;
        let directory = store::Directory::open(&work)?;
        let files = store::review::lock_at(&directory)?;
        // Made as a new file: a path that is taken stays as it is and the request is refused.
        state
            .store
            .create_inside(&directory, relative, &bytes, true)?;
        let kit = self.work_kit(&work);
        let nodes = tree::scan_open(&directory, &kit);
        let edit = TreeEdit {
            nodes: nodes
                .iter()
                .enumerate()
                .map(|(index, _)| branch_node(&nodes, index, &kit))
                .collect(),
            archived: archived_branches(&directory, &kit),
        };
        drop(files);
        drop(state);
        self.refresh_mentions(&work, work_id);
        Ok(edit)
    }
}

/// The last text of a deleted branch or root of the work, when `relative` is one of those listed.
fn deleted_bytes(root: &Path, work_id: &str, relative: &Path) -> Option<Vec<u8>> {
    let plain = !relative.as_os_str().is_empty()
        && relative
            .components()
            .all(|part| matches!(part, Component::Normal(_)));
    if !plain {
        return None;
    }
    let (removed, _) = removed_in(root, work_id)
        .ok()?
        .into_iter()
        .find(|(_, path)| path == relative)?;
    let bytes = store::before_removal(root, &removed)?;
    kind_of(relative, &bytes).map(|_| bytes)
}

/// The files the work lost, with their paths from the work's folder.
fn removed_in(
    root: &Path,
    work_id: &str,
) -> Result<Vec<(Removed, std::path::PathBuf)>, EngineError> {
    let removed = store::removed_under(root, work_id)
        .ok_or_else(|| EngineError::Io("the deleted files could not be read".to_owned()))?;
    Ok(removed
        .into_iter()
        .filter_map(|removed| {
            let relative = Path::new(&removed.path)
                .strip_prefix(work_id)
                .ok()?
                .to_path_buf();
            let plain = relative
                .components()
                .all(|part| matches!(part, Component::Normal(name) if !name.as_encoded_bytes().starts_with(b".")));
            (plain && relative.extension().is_some_and(|ext| ext == "md"))
                .then_some((removed, relative))
        })
        .collect())
}

/// Whether the path holds exactly what the deleted file held: it was brought back and waits for its
/// version. Anything else there, a link or a folder included, has taken the place.
fn is_brought_back(work: &store::Directory, relative: &Path, bytes: &[u8]) -> bool {
    work.read(relative).is_ok_and(|now| now == bytes)
}

/// What the file was: a branch by its front matter, a root by where it lived.
fn kind_of(relative: &Path, bytes: &[u8]) -> Option<DeletedKind> {
    let source = std::str::from_utf8(bytes).ok()?;
    let front = split(source).front;
    if field(front, "type").as_deref() == Some("Branch") {
        Some(DeletedKind::Branch)
    } else {
        relative.starts_with("roots").then_some(DeletedKind::Root)
    }
}

/// The name with where it was: the chapter and the episode it sat in, as the tree names them now,
/// such as «8 · Anya › Parte (IV)». A branch whose container is gone keeps its name alone.
fn in_place(nodes: &[tree::Node], relative: &Path, name: &str) -> String {
    let parent = relative
        .parent()
        .map(|folder| folder.join("branch.md").to_string_lossy().into_owned());
    let at = parent.and_then(|id| nodes.iter().position(|node| node.id == id));
    let Some(at) = at else {
        return name.to_owned();
    };
    let trail = tree::trail(nodes, at);
    let from = trail.len().saturating_sub(1);
    let mut places = trail[from..].to_vec();
    places.push(name.to_owned());
    places.join(" › ")
}

fn describe(
    root: &Path,
    removed: &Removed,
    relative: &Path,
    work: &store::Directory,
) -> Option<DeletedFile> {
    let bytes = store::before_removal(root, removed)?;
    if is_brought_back(work, relative, &bytes) {
        return None;
    }
    let kind = kind_of(relative, &bytes)?;
    let source = std::str::from_utf8(&bytes).ok()?;
    let front = split(source).front;
    let stem = relative
        .file_stem()
        .map(|stem| stem.to_string_lossy().into_owned())?;
    let named = |key: &str| {
        yaml_text(front, key)
            .map(|text| text.trim().to_owned())
            .filter(|text| !text.is_empty())
    };
    let name = match kind {
        DeletedKind::Branch => read_branch_header(front)
            .and_then(|info| info.name.or(info.title).or(info.label))
            .unwrap_or(stem),
        DeletedKind::Root => named("title").unwrap_or(stem),
    };
    Some(DeletedFile {
        id: relative.to_string_lossy().into_owned(),
        kind,
        name,
        at: removed.committed,
    })
}
