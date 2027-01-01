//! The scan of a work's folder: every branch its files say there is, read as they are.

use std::cell::RefCell;
use std::collections::BTreeMap;
use std::ffi::OsString;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use vivarium_core::{
    BranchInfo, Kit, NodeType, Status, order_cmp, read_branch_header, recognize, split, yaml_text,
};

use crate::base::reads;
use crate::kit;
use crate::kit::files::KitFiles;
use crate::store;
use crate::tree::names::{finish, number_within};
use crate::tree::node::untyped;
use crate::tree::payload::NodeStatus;
use crate::tree::{Archived, HEADLESS_FILE, Node, Written};

struct Entry {
    name: String,
    file: PathBuf,
    dir: Option<PathBuf>,
    info: BranchInfo,
    title: Option<String>,
    /// A folder with no `branch.md` of its own: it shows as a group with no type, and has no file to read or write.
    headless: bool,
    /// Whether its file holds no text.
    blank: bool,
}

/// Whether a name is no branch: a hidden one, one that is not a plain name, or the folder where a file keeps its pictures (`part-2.assets`).
fn skipped(name: &str, is_dir: bool, held: bool) -> bool {
    name.starts_with('.') || (held && name.contains('\\')) || (is_dir && name.ends_with(".assets"))
}

/// Every branch of a work, in tree order.
pub(crate) fn scan(work: &Path, kit: &Kit) -> Vec<Node> {
    Scan::new(work, Some(kit)).nodes()
}

/// Whether the branch `id` of the work at `work` is of a type that is verse: the editor, the mentions
/// and the comments read its paragraphs line by line.
pub(crate) fn is_verse(work: &Path, id: &str) -> bool {
    let files = KitFiles::new(work);
    let Some(data) = files.data() else {
        return false;
    };
    let kit = files.shape(&data.kit);
    let Ok(source) = reads::read_to_string(work.join(id)) else {
        return false;
    };
    let front = split(&source).front;
    read_branch_header(front).is_some_and(|mut info| {
        recognize(
            &mut info,
            id.rsplit('/').next().unwrap_or(id).trim_end_matches(".md"),
            &kit,
        );
        kit.type_or_generic(&info.level).verse
    })
}

/// Every branch read relative to the work's opened directory, without following links.
pub(crate) fn scan_open(work: &store::Directory, kit: &Kit) -> Vec<Node> {
    scan_package(work, Some(kit))
}

/// The branches the author archived, newest first, read relative to the work's opened directory.
pub(crate) fn scan_archived(work: &store::Directory, kit: &Kit) -> Vec<Archived> {
    let scan = Scan {
        directory: Some(work),
        ..Scan::new(work.path(), Some(kit))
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
        directory: Some(work),
        ..Scan::new(work.path(), kit)
    }
    .nodes()
}

/// Shows how the work's branches will look after replacing one branch's source.
pub(crate) fn scan_with_source(work: &Path, kit: &Kit, file: &Path, source: &str) -> Vec<Node> {
    Scan {
        replacement: Some((file, source)),
        ..Scan::new(work, Some(kit))
    }
    .nodes()
}

/// [`scan_open`] for a work as one command reads it, which knows how the work comes out: with the branches, what each of
/// their files held, by its id.
pub(super) fn scan_keeping(
    work: &store::Directory,
    kit: &Kit,
    installments: bool,
) -> (Vec<Node>, BTreeMap<String, String>) {
    let scan = Scan {
        directory: Some(work),
        installments: Some(installments),
        kept: Some(RefCell::default()),
        ..Scan::new(work.path(), Some(kit))
    };
    let nodes = scan.nodes();
    let kept = scan.kept.map(RefCell::into_inner).unwrap_or_default();
    let texts = kept.into_iter().filter_map(|(file, source)| {
        let id = file.strip_prefix(work.path()).ok()?.to_str()?;
        Some((id.to_owned(), source))
    });
    (nodes, texts.collect())
}

/// What a file held when it was last saved, for one that cannot be read now.
type Saved<'a> = &'a dyn Fn(&Path) -> Option<Vec<u8>>;

/// Every branch, with the ones whose file cannot be read now still in their place: named from what of it can be
/// read, else from the bytes `saved` last had of it.
pub(crate) fn scan_readable(
    work: &store::Directory,
    kit: &Kit,
    saved: &dyn Fn(&Path) -> Option<Vec<u8>>,
) -> Vec<Node> {
    Scan {
        directory: Some(work),
        saved: Some(saved),
        ..Scan::new(work.path(), Some(kit))
    }
    .nodes()
}

/// A branch's file for a scan that loses none: whatever its bytes say, or what it last said when they are
/// no text any more.
fn whatever_reads(
    directory: &store::Directory,
    file: &Path,
    saved: &dyn Fn(&Path) -> Option<Vec<u8>>,
) -> Option<String> {
    let damaged = match directory.read(file).map(String::from_utf8) {
        Ok(Ok(text)) => return Some(text),
        Ok(Err(bytes)) => Some(bytes.into_bytes()),
        Err(error) if error.kind() == io::ErrorKind::NotFound => return None,
        Err(_) => None,
    };
    let names_a_branch = |bytes: Vec<u8>| {
        let text = String::from_utf8_lossy(&bytes).into_owned();
        read_branch_header(split(&text).front).map(|_| text)
    };
    let found = damaged
        .and_then(names_a_branch)
        .or_else(|| saved(file).and_then(names_a_branch));
    Some(found.unwrap_or_else(|| HEADLESS_FILE.to_owned()))
}

struct Scan<'a> {
    work: &'a Path,
    kit: Option<&'a Kit>,
    replacement: Option<(&'a Path, &'a str)>,
    directory: Option<&'a store::Directory>,
    saved: Option<Saved<'a>>,
    /// How the work comes out, when the caller knows it.
    installments: Option<bool>,
    /// What each branch's file held, for a caller that goes on to read the texts.
    kept: Option<RefCell<BTreeMap<PathBuf, String>>>,
}

impl<'a> Scan<'a> {
    fn new(work: &'a Path, kit: Option<&'a Kit>) -> Self {
        Self {
            work,
            kit,
            replacement: None,
            directory: None,
            saved: None,
            installments: None,
            kept: None,
        }
    }

    fn nodes(&self) -> Vec<Node> {
        let mut out = Vec::new();
        self.scan_dir(&self.work.join("branches"), None, &mut out);
        settle(&mut out, self.installments());
        finish(&mut out);
        if self.kit.is_some_and(|kit| kit::traits(&kit.id).own_levels) {
            number_within(&mut out);
        }
        out
    }

    fn installments(&self) -> bool {
        if let Some(installments) = self.installments {
            return installments;
        }
        match self.kit {
            Some(kit) => kit::installments(kit, self.work),
            None => kit::species_word(self.work, "x-vivarium-released")
                .is_none_or(|word| word == "installments"),
        }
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
        for entry in entries {
            let index = out.len();
            let sub = entry.dir.clone();
            let headless = entry.headless;
            if let Some(node) = node(entry, depth, parent, self.work, self.kit) {
                out.push(node);
                if let Some(sub) = sub {
                    self.scan_dir(&sub, Some(index), out);
                    if headless && out.len() == index + 1 {
                        out.pop();
                        continue;
                    }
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
            let typed = !entry.info.level.is_empty();
            let level = if typed {
                self.kind_of(&entry.info.level)
            } else {
                untyped(sub.is_some())
            };
            let Some(id) = id_in(self.work, &entry.file) else {
                continue;
            };
            let title = entry
                .info
                .name
                .clone()
                .or_else(|| {
                    entry
                        .info
                        .title
                        .clone()
                        .filter(|title| !typed || !level.is_generated(title))
                })
                .or_else(|| entry.info.label.clone());
            out.push(Archived {
                id,
                label: title.unwrap_or_else(|| {
                    if level.numbered() {
                        level.label_for(entry.info.number.or(entry.info.order).unwrap_or(1))
                    } else {
                        level.label.clone()
                    }
                }),
                level,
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
        if skipped(&name, is_dir, self.directory.is_some()) {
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
        // Read once: what the header says and whether there is text come from the same state of the file.
        let source = self.read_and_keep(&file);
        let (info, title, headless) = self.entry_info(source.as_deref(), &name, dir.is_some())?;
        let blank = source
            .as_deref()
            .is_none_or(|source| split(source).body.trim().is_empty());
        Some(Entry {
            blank,
            name,
            file,
            dir,
            info,
            title,
            headless,
        })
    }

    /// What a branch's file says, and whether the file is missing altogether. Nothing vanishes from the
    /// tree: a folder with no `branch.md` is a generic group, and the caller drops it only when it
    /// holds no branch at all.
    fn entry_info(
        &self,
        source: Option<&str>,
        name: &str,
        is_dir: bool,
    ) -> Option<(BranchInfo, Option<String>, bool)> {
        if let Some(source) = source {
            let (info, title) = self.info_of(source, name)?;
            return Some((info, title, false));
        }
        if !is_dir {
            return None;
        }
        let (info, title) = self.info_of_header(name)?;
        Some((info, title, true))
    }

    fn info_of(&self, source: &str, name: &str) -> Option<(BranchInfo, Option<String>)> {
        let front = split(source).front;
        let mut info = read_branch_header(front)?;
        if let Some(kit) = self.kit {
            recognize(&mut info, name.strip_suffix(".md").unwrap_or(name), kit);
        }
        Some((info, yaml_text(front, "title")))
    }

    /// What a folder with no `branch.md` says about itself: nothing, so it takes no type and no number.
    fn info_of_header(&self, name: &str) -> Option<(BranchInfo, Option<String>)> {
        let mut info = read_branch_header(split(HEADLESS_FILE).front)?;
        if let Some(kit) = self.kit {
            recognize(&mut info, name, kit);
        }
        Some((info, None))
    }

    /// The type a branch's file names: the kit's when it has one, or a generic one that shows the
    /// words the file says.
    fn kind_of(&self, id: &str) -> NodeType {
        match self.kit {
            Some(kit) => kit.type_or_generic(id),
            None => NodeType::generic(id),
        }
    }

    fn read_and_keep(&self, file: &Path) -> Option<std::borrow::Cow<'_, str>> {
        let source = self.source_of(file);
        if let (Some(kept), Some(source)) = (&self.kept, &source) {
            kept.borrow_mut()
                .insert(file.to_path_buf(), source.to_string());
        }
        source
    }

    fn source_of(&self, file: &Path) -> Option<std::borrow::Cow<'_, str>> {
        if let Some((_, source)) = self.replacement.filter(|(path, _)| *path == file) {
            return Some(source.into());
        }
        let source = if let Some(directory) = self.directory {
            let relative = file.strip_prefix(self.work).ok()?;
            match self.saved {
                Some(saved) => whatever_reads(directory, relative, saved),
                None => String::from_utf8(directory.read(relative).ok()?).ok(),
            }
        } else {
            reads::read_to_string(file).ok()
        };
        source.map(Into::into)
    }
}

/// The id of a file of `work`: its path there, with a slash between its parts.
fn id_in(work: &Path, file: &Path) -> Option<String> {
    let relative = file.strip_prefix(work).ok()?;
    let parts = relative
        .components()
        .map(|part| part.as_os_str().to_string_lossy());
    Some(parts.collect::<Vec<_>>().join("/"))
}

fn node(
    entry: Entry,
    depth: u32,
    parent: Option<usize>,
    work: &Path,
    kit: Option<&Kit>,
) -> Option<Node> {
    let stored_level = entry.info.level.clone();
    let level = match kit {
        _ if stored_level.is_empty() => untyped(entry.dir.is_some()),
        Some(kit) => kit.type_or_generic(&stored_level),
        None => NodeType::generic(&stored_level),
    };
    let id = id_in(work, &entry.file)?;
    Some(Node {
        id,
        parent,
        depth,
        typed: !stored_level.is_empty(),
        stored_level,
        label: String::new(),
        title: None,
        number: None,
        within: None,
        blank: entry.blank,
        level,
        order: entry.info.order,
        saved_status: entry.info.status,
        firm: false,
        shown: entry.info.status.map(file_status),
        planned: entry.info.planned,
        published_on: entry.info.published_on,
        dir: entry.dir,
        name: entry.info.name,
        written: Written {
            title: entry.title.or(entry.info.title),
            label: entry.info.label,
            number: entry.info.number,
        },
        headless: entry.headless,
    })
}

/// Says which branches are firm, the ones inside first: a branch comes before what it holds.
fn settle(nodes: &mut [Node], installments: bool) {
    let mut inside: Vec<Option<bool>> = vec![None; nodes.len()];
    for at in (0..nodes.len()).rev() {
        let node = &mut nodes[at];
        let own = node
            .saved_status
            .is_some_and(|status| status.is_firm(installments));
        let held = !installments && node.blank && inside[at] == Some(true);
        node.firm = own || held;
        if let Some(up) = node.parent {
            inside[up] = Some(inside[up].unwrap_or(true) && node.firm);
        }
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

#[cfg(test)]
mod tests {
    use std::fs;

    use super::*;

    #[test]
    fn a_scan_reads_each_branch_file_once() -> Result<(), Box<dyn std::error::Error>> {
        let folder = tempfile::tempdir()?;
        let chapter = folder.path().join("branches/ch-01");
        fs::create_dir_all(&chapter)?;
        fs::write(
            chapter.join("part-1.md"),
            "---\ntype: Branch\n---\n\nNora.\n",
        )?;
        let kit = kit::default_kit()?.kit;
        let work = store::Directory::open(folder.path())?;
        for scanned in [true, false] {
            let (nodes, reads) = reads::under(folder.path(), || {
                if scanned {
                    scan(folder.path(), &kit)
                } else {
                    scan_open(&work, &kit)
                }
            });
            assert_eq!(nodes.len(), 2);
            let once = |name: &str| (name.to_owned(), 1);
            // Besides the branches, whether the work comes out in installments: its two files of settings, once each.
            assert_eq!(
                reads,
                [
                    once("branches/ch-01/branch.md"),
                    once("branches/ch-01/part-1.md"),
                    once("index.md"),
                    once("species.md")
                ]
            );
        }
        Ok(())
    }
}
