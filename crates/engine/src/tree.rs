//! A work's branches on disk: which files are branches, how they nest, how they are ordered and
//! numbered, and how a new one is added. The kit decides the levels; nothing here names one.

mod edit;
mod locations;
mod reorder;
pub(crate) use edit::{archive, rename, restore};
pub(crate) use locations::{LOCATIONS, Locations};
pub(crate) use reorder::{movable, move_branch};

use std::ffi::OsString;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use vivarium_core::{
    BranchInfo, Gender, Kit, Level, Numerals, Status, new_branch_file, next_order, order_cmp,
    read_branch, read_branch_header, split, yaml_text,
};

use crate::error::EngineError;
use crate::payload::{AddOption, AddParent, DocumentKind, LevelInfo, NodeStatus, WorkDocument};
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
    pub(crate) saved_status: Option<Status>,
    pub(crate) shown: Option<NodeStatus>,
    pub(crate) planned: Option<String>,
    /// The day it was published, from its front matter.
    pub(crate) published_on: Option<String>,
    pub(crate) dir: Option<PathBuf>,
    /// The name the author gave it, besides the kit's label.
    pub(crate) name: Option<String>,
}

/// A branch the author archived: its file stays where it is, out of the tree.
#[derive(Debug, Clone)]
pub(crate) struct Archived {
    pub(crate) id: String,
    pub(crate) level: Level,
    pub(crate) label: String,
    pub(crate) name: Option<String>,
    pub(crate) archived_on: Option<String>,
    pub(crate) container: bool,
}

struct Entry {
    name: String,
    file: PathBuf,
    dir: Option<PathBuf>,
    info: BranchInfo,
    title: Option<String>,
}

/// Every branch of a work, in tree order.
pub(crate) fn scan(work: &Path, kit: &Kit) -> Vec<Node> {
    Scan {
        work,
        kit: Some(kit),
        replacement: None,
        directory: None,
    }
    .nodes()
}

/// Every branch read relative to the work's opened directory, without following links.
pub(crate) fn scan_open(work: &store::Directory, kit: &Kit) -> Vec<Node> {
    scan_package(work, Some(kit))
}

/// The branches the author archived, newest first, read relative to the work's opened directory.
pub(crate) fn scan_archived(work: &store::Directory, kit: &Kit) -> Vec<Archived> {
    let scan = Scan {
        work: work.path(),
        kit: Some(kit),
        replacement: None,
        directory: Some(work),
    };
    let mut found = Vec::new();
    scan.archived_in(&work.path().join("branches"), &mut found);
    found.sort_by(|a, b| {
        b.archived_on
            .cmp(&a.archived_on)
            .then_with(|| a.id.cmp(&b.id))
    });
    found
}

/// Reads the tree for a read-only view, using the branch's own metadata without a kit definition.
pub(crate) fn scan_package(work: &store::Directory, kit: Option<&Kit>) -> Vec<Node> {
    Scan {
        work: work.path(),
        kit,
        replacement: None,
        directory: Some(work),
    }
    .nodes()
}

/// Shows how the work's branches will look after replacing one branch's source.
pub(crate) fn scan_with_source(work: &Path, kit: &Kit, file: &Path, source: &str) -> Vec<Node> {
    Scan {
        work,
        kit: Some(kit),
        replacement: Some((file, source)),
        directory: None,
    }
    .nodes()
}

struct Scan<'a> {
    work: &'a Path,
    kit: Option<&'a Kit>,
    replacement: Option<(&'a Path, &'a str)>,
    directory: Option<&'a store::Directory>,
}

impl Scan<'_> {
    fn nodes(&self) -> Vec<Node> {
        let mut out = Vec::new();
        self.scan_dir(&self.work.join("branches"), None, &mut out);
        out
    }

    fn scan_dir(&self, dir: &Path, parent: Option<usize>, out: &mut Vec<Node>) {
        let mut entries: Vec<_> = self
            .entries(dir)
            .into_iter()
            .filter_map(|(name, is_dir)| self.entry(dir, name, is_dir))
            .filter(|entry| !entry.info.archived)
            .collect();
        entries.sort_by(|a, b| order_cmp((a.info.order, &a.name), (b.info.order, &b.name)));
        let depth = parent.map_or(0, |at| out[at].depth + 1);
        for (position, entry) in entries.into_iter().enumerate() {
            let index = out.len();
            let sub = entry.dir.clone();
            if let Some(node) = node(entry, position, depth, parent, self.work, self.kit) {
                out.push(node);
                if let Some(sub) = sub {
                    self.scan_dir(&sub, Some(index), out);
                    out[index].shown = derived(out, index);
                }
            }
        }
    }

    fn archived_in(&self, dir: &Path, out: &mut Vec<Archived>) {
        for (name, is_dir) in self.entries(dir) {
            let Some(entry) = self.entry(dir, name, is_dir) else {
                continue;
            };
            let sub = entry.dir.clone();
            if !entry.info.archived {
                if let Some(sub) = sub {
                    self.archived_in(&sub, out);
                }
                continue;
            }
            let Some(kit) = self.kit else { continue };
            let Some(level) = kit.level(&entry.info.level) else {
                continue;
            };
            let Ok(relative) = entry.file.strip_prefix(self.work) else {
                continue;
            };
            let id = relative
                .components()
                .map(|part| part.as_os_str().to_string_lossy())
                .collect::<Vec<_>>()
                .join("/");
            out.push(Archived {
                id,
                label: entry
                    .info
                    .label
                    .clone()
                    .unwrap_or_else(|| level.label_for(entry.info.order.unwrap_or(1))),
                level: level.clone(),
                name: entry.info.name,
                archived_on: entry.info.archived_on,
                container: sub.is_some(),
            });
        }
    }

    fn entries(&self, dir: &Path) -> Vec<(OsString, bool)> {
        if let Some(directory) = self.directory {
            return dir
                .strip_prefix(self.work)
                .ok()
                .and_then(|path| directory.entries(path).ok())
                .unwrap_or_default();
        }
        let Ok(read) = fs::read_dir(dir) else {
            return Vec::new();
        };
        read.filter_map(Result::ok)
            .filter_map(|entry| {
                let kind = entry.file_type().ok()?;
                (kind.is_dir() || kind.is_file()).then(|| (entry.file_name(), kind.is_dir()))
            })
            .collect()
    }

    fn entry(&self, parent: &Path, name: OsString, is_dir: bool) -> Option<Entry> {
        let path = parent.join(&name);
        let name = if self.directory.is_some() {
            name.into_string().ok()?
        } else {
            name.to_string_lossy().into_owned()
        };
        if name.starts_with('.') || (self.directory.is_some() && name.contains('\\')) {
            return None;
        }
        let (file, dir) = if is_dir {
            (path.join("branch.md"), Some(path))
        } else {
            let own = matches!(name.as_str(), "branch.md" | "index.md" | "log.md");
            if own || !name.ends_with(".md") {
                return None;
            }
            (path, None)
        };
        let (info, title) = self.info_of(&file)?;
        Some(Entry {
            name,
            file,
            dir,
            info,
            title,
        })
    }

    fn info_of(&self, file: &Path) -> Option<(BranchInfo, Option<String>)> {
        let source = self.source_of(file)?;
        let front = split(&source).front;
        if let Some(kit) = self.kit {
            Some((read_branch(front, kit)?, None))
        } else {
            Some((read_branch_header(front)?, yaml_text(front, "title")))
        }
    }

    fn source_of(&self, file: &Path) -> Option<std::borrow::Cow<'_, str>> {
        if let Some((_, source)) = self.replacement.filter(|(path, _)| *path == file) {
            return Some(source.into());
        }
        let source = if let Some(directory) = self.directory {
            String::from_utf8(directory.read(file.strip_prefix(self.work).ok()?).ok()?).ok()
        } else {
            fs::read_to_string(file).ok()
        };
        source.map(Into::into)
    }
}

fn node(
    entry: Entry,
    position: usize,
    depth: u32,
    parent: Option<usize>,
    work: &Path,
    kit: Option<&Kit>,
) -> Option<Node> {
    let level = kit
        .and_then(|kit| kit.level(&entry.info.level))
        .cloned()
        .unwrap_or_else(|| unconfigured_level(entry.info.level));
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
        label: entry
            .title
            .or(entry.info.label.clone())
            .unwrap_or_else(|| level.label_for(number)),
        level,
        order: entry.info.order,
        number,
        saved_status: entry.info.status,
        shown: entry.info.status.map(file_status),
        planned: entry.info.planned,
        published_on: entry.info.published_on,
        dir: entry.dir,
        name: entry.info.name,
    })
}

fn unconfigured_level(id: String) -> Level {
    Level {
        label: id.clone(),
        noun: id.clone(),
        plural: id.clone(),
        id,
        gender: Gender::Feminine,
        compact_label: None,
        numerals: Numerals::Arabic,
    }
}

fn file_status(status: Status) -> NodeStatus {
    match status {
        Status::Draft => NodeStatus::Draft,
        Status::Approved => NodeStatus::Approved,
        Status::Scheduled => NodeStatus::Scheduled,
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

/// Whether an identifier names a visible Markdown path below branches.
pub(crate) fn valid_id(id: &str) -> bool {
    let mut parts = id.split('/');
    parts.next() == Some("branches")
        && id.ends_with(".md")
        && parts.all(|part| !part.is_empty() && !part.starts_with('.') && !part.contains('\\'))
}

/// The documents a work keeps at its root, in the order the navigator lists them.
const DOCUMENTS: [(&str, DocumentKind); 4] = [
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

/// The work's documents that exist as plain files, in the order the navigator lists them.
pub(crate) fn documents(work: &Path) -> Vec<WorkDocument> {
    DOCUMENTS
        .iter()
        .filter(|(name, _)| {
            fs::symlink_metadata(work.join(name)).is_ok_and(|found| found.file_type().is_file())
        })
        .map(|(name, kind)| WorkDocument {
            id: (*name).to_owned(),
            kind: *kind,
        })
        .collect()
}

/// The file an identifier names, when it is a Markdown file inside the work's `branches/` or one of
/// the work's root documents.
pub(crate) fn resolve(work: &Path, id: &str) -> Option<PathBuf> {
    if !valid_id(id) && document_kind(id).is_none() {
        return None;
    }
    let path = fs::canonicalize(work.join(id)).ok()?;
    path.starts_with(work).then_some(path)
}

/// The branch the author last worked on, with when.
///
/// In a work a bring-in wrote, the files' times say nothing: the bring-in writes them one after
/// another. There it is the branch the author's own last version saved (a version a bring-in or a
/// close made does not count), or one saved since the bring-in was versioned and not yet in a
/// version of its own. Elsewhere it is the file that changed last. When nothing says, or several
/// files share the latest moment, it is the first part that is not published after the last one
/// that is, and the last part when all are published. None when the work has no branch.
pub(crate) fn last_changed(work: &Path, nodes: &[Node]) -> Option<(usize, u32)> {
    let stamps: Vec<(usize, store::Stamp)> = nodes
        .iter()
        .enumerate()
        .filter_map(|(at, node)| {
            let stamp = store::Stamp::of(&resolve(work, &node.id)?).ok()?;
            Some((at, stamp))
        })
        .collect();
    let seconds_of = |at: usize| {
        stamps
            .iter()
            .find(|(found, _)| *found == at)
            .map_or(0, |(_, stamp)| stamp.seconds())
    };
    let brought_in = work
        .parent()
        .zip(work.file_name().and_then(|name| name.to_str()))
        .and_then(|(root, folder)| {
            let history = store::authorship(root, folder)?;
            history.brought_in?;
            Some((history, folder))
        });
    let found = match brought_in {
        Some((history, folder)) => after_bring_in(nodes, &history, folder, &seconds_of),
        None => latest_file(&stamps),
    };
    found.or_else(|| {
        let at = after_published(nodes)?;
        Some((at, seconds_of(at)))
    })
}

/// The part whose file changed last, when one did so alone: files that share the latest moment say
/// nothing.
fn latest_file(stamps: &[(usize, store::Stamp)]) -> Option<(usize, u32)> {
    let latest = stamps.iter().map(|(_, stamp)| stamp.modified()).max()?;
    let mut tied = stamps
        .iter()
        .filter(|(_, stamp)| stamp.modified() == latest);
    let (at, stamp) = tied.next()?;
    tied.next().is_none().then_some((*at, stamp.seconds()))
}

/// The part the author's own last version saved, or one saved since the bring-in was versioned.
fn after_bring_in(
    nodes: &[Node],
    history: &store::Authorship,
    folder: &str,
    seconds_of: &dyn Fn(usize) -> u32,
) -> Option<(usize, u32)> {
    let brought_in = history.brought_in.unwrap_or(0);
    nodes
        .iter()
        .enumerate()
        .filter(|(_, node)| node.dir.is_none())
        .filter_map(|(at, node)| {
            let versioned = history.authored.get(&format!("{folder}/{}", node.id));
            let saved = Some(seconds_of(at)).filter(|&seconds| seconds > brought_in);
            Some((at, versioned.copied().into_iter().chain(saved).max()?))
        })
        .max_by_key(|&(at, time)| (time, at))
}

/// The first part that is not published after the last one that is; the first part when none is
/// published, and the last part when every one is.
fn after_published(nodes: &[Node]) -> Option<usize> {
    let parts: Vec<usize> = (0..nodes.len())
        .filter(|&at| nodes[at].dir.is_none())
        .collect();
    let published = |at: usize| nodes[at].saved_status == Some(Status::Stable);
    let from = parts
        .iter()
        .rposition(|&at| published(at))
        .map_or(0, |last| last + 1);
    parts[from..]
        .iter()
        .copied()
        .find(|&at| !published(at))
        .or_else(|| parts.last().copied())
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

/// What the «Añadir rama» menu offers around `around`: for the nearest branch that holds others, and
/// then for each branch around that one, the levels a new branch inside it may have. When nothing
/// holds branches, as in a work that has none yet, the new branch goes at the top of the work.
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
        for level in levels_inside(nodes, index, kit) {
            options.push(AddOption {
                parent: Some(AddParent {
                    id: node.id.clone(),
                    label: node.label.clone(),
                    number: node.number.to_string(),
                    level: LevelInfo::from(&node.level),
                }),
                level: LevelInfo::from(level),
            });
        }
        current = node.parent;
    }
    if options.is_empty() {
        options = kit
            .levels
            .iter()
            .map(|level| AddOption {
                parent: None,
                level: LevelInfo::from(level),
            })
            .collect();
    }
    options
}

/// The levels a new branch inside `nodes[index]` may have, in the kit's order: the one just inside
/// its own level, and each level the branches it already holds have. Levels are an order and not a
/// strict nesting, so a part may sit directly in an episode.
fn levels_inside<'a>(nodes: &[Node], index: usize, kit: &'a Kit) -> Vec<&'a Level> {
    let below = kit.level_below(&nodes[index].level.id);
    kit.levels
        .iter()
        .filter(|level| {
            below.is_some_and(|below| below.id == level.id)
                || nodes
                    .iter()
                    .any(|child| child.parent == Some(index) && child.level.id == level.id)
        })
        .collect()
}

/// Creates an empty branch of `level_id` inside the container `parent_id`, or at the top of the work
/// when there is none, and returns its identifier.
pub(crate) fn add_branch(
    store: &mut store::Store,
    work: &Path,
    nodes: &[Node],
    parent_id: Option<&str>,
    level_id: &str,
    kit: &Kit,
) -> Result<String, EngineError> {
    let (parent, dir) = match parent_id {
        Some(id) => container(nodes, id)?,
        None => (None, work.join("branches")),
    };
    let level = kit
        .level(level_id)
        .ok_or_else(|| EngineError::Invalid(format!("unknown level {level_id}")))?;
    let siblings: Vec<Option<u32>> = nodes
        .iter()
        .filter(|node| node.parent == parent && node.level.id == level.id)
        .map(|node| node.order)
        .collect();
    let order = next_order(&siblings);
    inside_work(work, &dir)?;
    store::create_dir(&dir).map_err(|error| EngineError::SaveFailed(error.to_string()))?;
    let file = create_file(store, work, &dir, level, order)?;
    let relative = file
        .strip_prefix(work)
        .map_err(|_| EngineError::Invalid("the new branch is outside the work".to_owned()))?;
    Ok(relative
        .components()
        .map(|part| part.as_os_str().to_string_lossy())
        .collect::<Vec<_>>()
        .join("/"))
}

/// Refuses a folder that leads out of the work, before anything is written in it: a work may keep
/// its `branches` folder behind a link, and a link that leads elsewhere is not the work's folder.
/// A folder that is not there yet is the work's own to create.
fn inside_work(work: &Path, dir: &Path) -> Result<(), EngineError> {
    match fs::canonicalize(dir) {
        Ok(real) if real.starts_with(work) && real.is_dir() => Ok(()),
        Ok(_) => Err(EngineError::Invalid(
            "the folder of the new branch is outside the work".to_owned(),
        )),
        Err(error)
            if error.kind() == io::ErrorKind::NotFound && fs::symlink_metadata(dir).is_err() =>
        {
            Ok(())
        }
        Err(error) => Err(EngineError::Invalid(format!(
            "the folder of the new branch cannot be used: {error}"
        ))),
    }
}

/// The branch `id` and its folder, when it holds other branches.
fn container(nodes: &[Node], id: &str) -> Result<(Option<usize>, PathBuf), EngineError> {
    let at = nodes
        .iter()
        .position(|node| node.id == id)
        .ok_or_else(|| EngineError::NotFound(id.to_owned()))?;
    let dir = nodes[at]
        .dir
        .clone()
        .ok_or_else(|| EngineError::Invalid("the branch holds no other branches".to_owned()))?;
    Ok((Some(at), dir))
}

fn create_file(
    store: &mut store::Store,
    work: &Path,
    dir: &Path,
    level: &Level,
    order: u32,
) -> Result<PathBuf, EngineError> {
    let locations = Locations::read(&store::Directory::open(work)?)?;
    let bytes = new_branch_file(level, order);
    for n in order..order.saturating_add(1000) {
        let file = dir.join(format!("{}-{n}.md", level.id));
        let id = file
            .strip_prefix(work)
            .ok()
            .and_then(Path::to_str)
            .ok_or_else(|| EngineError::Invalid("branch path is not inside the work".to_owned()))?;
        if !locations.available(id, None) {
            continue;
        }
        match store.create(&file, bytes.as_bytes()) {
            Ok(()) => return Ok(file),
            Err(error) if error.kind() == io::ErrorKind::AlreadyExists => {}
            Err(error) => return Err(EngineError::SaveFailed(error.to_string())),
        }
    }
    Err(EngineError::Invalid(
        "no free name for the new branch".to_owned(),
    ))
}
