//! A work's branches on disk: which files are branches, how they nest, how they are ordered and
//! numbered, and how a new one is added. The kit decides the levels; nothing here names one.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use vivarium_core::{
    BranchInfo, Kit, Level, Status, new_branch_file, next_order, order_cmp, read_branch, split,
};

use crate::error::EngineError;
use crate::payload::{AddOption, LevelInfo, NodeStatus};
use crate::store;

/// A branch found on disk.
#[derive(Debug, Clone)]
pub(crate) struct Node {
    pub(crate) id: String,
    pub(crate) parent: Option<usize>,
    pub(crate) depth: u32,
    pub(crate) level: Level,
    pub(crate) order: Option<u32>,
    pub(crate) number: u32,
    pub(crate) label: String,
    pub(crate) shown: Option<NodeStatus>,
    pub(crate) dir: Option<PathBuf>,
}

struct Entry {
    name: String,
    file: PathBuf,
    dir: Option<PathBuf>,
    info: BranchInfo,
}

/// Every branch of a work, in tree order.
pub(crate) fn scan(work: &Path, kit: &Kit) -> Vec<Node> {
    let mut out = Vec::new();
    scan_dir(&work.join("branches"), work, None, kit, &mut out);
    out
}

fn scan_dir(dir: &Path, work: &Path, parent: Option<usize>, kit: &Kit, out: &mut Vec<Node>) {
    let mut entries = entries(dir, kit);
    entries.sort_by(|a, b| order_cmp((a.info.order, &a.name), (b.info.order, &b.name)));
    let depth = parent.map_or(0, |at| out[at].depth + 1);
    for (position, entry) in entries.into_iter().enumerate() {
        let index = out.len();
        let sub = entry.dir.clone();
        if let Some(node) = node(entry, position, depth, parent, work, kit) {
            out.push(node);
            if let Some(sub) = sub {
                scan_dir(&sub, work, Some(index), kit, out);
                out[index].shown = derived(out, index);
            }
        }
    }
}

fn node(
    entry: Entry,
    position: usize,
    depth: u32,
    parent: Option<usize>,
    work: &Path,
    kit: &Kit,
) -> Option<Node> {
    let level = kit.level(&entry.info.level)?.clone();
    let number = entry
        .info
        .order
        .unwrap_or_else(|| u32::try_from(position + 1).unwrap_or(u32::MAX));
    let relative = entry.file.strip_prefix(work).ok()?;
    let id = relative
        .components()
        .map(|part| part.as_os_str().to_string_lossy())
        .collect::<Vec<_>>()
        .join("/");
    Some(Node {
        id,
        parent,
        depth,
        label: level.label_for(number),
        level,
        order: entry.info.order,
        number,
        shown: entry.info.status.map(file_status),
        dir: entry.dir,
    })
}

fn file_status(status: Status) -> NodeStatus {
    match status {
        Status::Draft => NodeStatus::Draft,
        Status::Stable => NodeStatus::Published,
    }
}

fn derived(nodes: &[Node], index: usize) -> Option<NodeStatus> {
    let mut children = nodes
        .iter()
        .filter(|node| node.parent == Some(index))
        .peekable();
    if children.peek().is_none() {
        return Some(NodeStatus::Empty);
    }
    children
        .all(|child| child.shown == Some(NodeStatus::Published))
        .then_some(NodeStatus::Published)
}

fn entries(dir: &Path, kit: &Kit) -> Vec<Entry> {
    let Ok(read) = fs::read_dir(dir) else {
        return Vec::new();
    };
    read.filter_map(Result::ok)
        .filter_map(|item| entry(&item, kit))
        .collect()
}

fn entry(item: &fs::DirEntry, kit: &Kit) -> Option<Entry> {
    let name = item.file_name().to_string_lossy().into_owned();
    if name.starts_with('.') {
        return None;
    }
    let kind = item.file_type().ok()?;
    if kind.is_dir() {
        let dir = item.path();
        let file = dir.join("branch.md");
        let info = info_of(&file, kit)?;
        return Some(Entry {
            name,
            file,
            dir: Some(dir),
            info,
        });
    }
    let own = matches!(name.as_str(), "branch.md" | "index.md" | "log.md");
    if !kind.is_file() || own || !name.ends_with(".md") {
        return None;
    }
    let file = item.path();
    let info = info_of(&file, kit)?;
    Some(Entry {
        name,
        file,
        dir: None,
        info,
    })
}

fn info_of(file: &Path, kit: &Kit) -> Option<BranchInfo> {
    let source = fs::read_to_string(file).ok()?;
    read_branch(split(&source).front, kit)
}

/// The file a branch identifier names, when it is a Markdown file inside the work's `branches/`.
pub(crate) fn resolve(work: &Path, id: &str) -> Option<PathBuf> {
    let parts: Vec<&str> = id.split('/').collect();
    let clean = parts
        .iter()
        .all(|part| !part.is_empty() && !part.starts_with('.') && !part.contains('\\'));
    if !clean || parts.first() != Some(&"branches") || !id.ends_with(".md") {
        return None;
    }
    let path = fs::canonicalize(work.join(id)).ok()?;
    path.starts_with(work).then_some(path)
}

/// The labels from the outermost branch down to `index`.
pub(crate) fn trail(nodes: &[Node], index: usize) -> Vec<String> {
    let mut labels = Vec::new();
    let mut current = Some(index);
    while let Some(at) = current {
        labels.push(nodes[at].label.clone());
        current = nodes[at].parent;
    }
    labels.reverse();
    labels
}

/// What the «Añadir rama» menu offers around `around`: a new branch of the level just inside the
/// nearest branch that holds others, then the same for each branch around that one.
pub(crate) fn add_options(nodes: &[Node], around: Option<&str>, kit: &Kit) -> Vec<AddOption> {
    let at = around
        .and_then(|id| nodes.iter().position(|node| node.id == id))
        .or(nodes.len().checked_sub(1));
    let mut current = at.and_then(|at| {
        if nodes[at].dir.is_some() {
            Some(at)
        } else {
            nodes[at].parent
        }
    });
    let mut options = Vec::new();
    while let Some(index) = current {
        let node = &nodes[index];
        if let Some(level) = kit.level_below(&node.level.id) {
            options.push(AddOption {
                parent_id: node.id.clone(),
                parent_label: node.label.clone(),
                parent_number: node.number.to_string(),
                parent_level: LevelInfo::from(&node.level),
                level: LevelInfo::from(level),
            });
        }
        current = node.parent;
    }
    options
}

/// Creates an empty branch of `level_id` inside the container `parent_id`, and returns its identifier.
pub(crate) fn add_branch(
    work: &Path,
    nodes: &[Node],
    parent_id: &str,
    level_id: &str,
    kit: &Kit,
) -> Result<String, EngineError> {
    let parent = nodes
        .iter()
        .position(|node| node.id == parent_id)
        .ok_or_else(|| EngineError::NotFound(parent_id.to_owned()))?;
    let dir = nodes[parent]
        .dir
        .clone()
        .ok_or_else(|| EngineError::Invalid("the branch holds no other branches".to_owned()))?;
    let level = kit
        .level(level_id)
        .ok_or_else(|| EngineError::Invalid(format!("unknown level {level_id}")))?;
    let siblings: Vec<Option<u32>> = nodes
        .iter()
        .filter(|node| node.parent == Some(parent) && node.level.id == level.id)
        .map(|node| node.order)
        .collect();
    let order = next_order(&siblings);
    let file = create_file(&dir, level, order)?;
    let relative = file
        .strip_prefix(work)
        .map_err(|_| EngineError::Invalid("the new branch is outside the work".to_owned()))?;
    Ok(relative
        .components()
        .map(|part| part.as_os_str().to_string_lossy())
        .collect::<Vec<_>>()
        .join("/"))
}

fn create_file(dir: &Path, level: &Level, order: u32) -> Result<PathBuf, EngineError> {
    let bytes = new_branch_file(level, order);
    for n in order..order.saturating_add(1000) {
        let file = dir.join(format!("{}-{n}.md", level.id));
        match store::create_new(&file, bytes.as_bytes()) {
            Ok(()) => return Ok(file),
            Err(error) if error.kind() == io::ErrorKind::AlreadyExists => {}
            Err(error) => return Err(EngineError::SaveFailed(error.to_string())),
        }
    }
    Err(EngineError::Invalid(
        "no free name for the new branch".to_owned(),
    ))
}
