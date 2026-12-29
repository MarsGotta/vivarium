//! A work's branches on disk: which files are branches, how they nest, how they are ordered and
//! numbered, and how a new one is added. The kit decides the levels; nothing here names one.

mod edit;
mod locations;
mod reorder;
pub(crate) use edit::{archive, delete, removal, rename, restore, set_type};
pub(crate) use locations::{LOCATIONS, Locations};
pub(crate) use reorder::{follow_references, landing, movable, move_branch, planned_move};

use std::ffi::OsString;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use vivarium_core::{
    BranchInfo, Kit, NodeType, NumberingInput, NumberingMode, Numerals, Status, new_branch_file,
    next_order, numbers, order_cmp, read_branch_header, recognize, split, yaml_text,
};

use crate::error::EngineError;
use crate::payload::{AddOption, AddParent, DocumentKind, NodeStatus, TypeInfo, WorkDocument};
use crate::store;

/// What a container without a type is called, and what a leaf without one is.
const GROUP_LABEL: &str = "Grupo";
const TEXT_LABEL: &str = "Texto";

/// A branch found on disk.
#[derive(Debug, Clone)]
pub(crate) struct Node {
    pub(crate) id: String,
    pub(crate) parent: Option<usize>,
    pub(crate) depth: u32,
    /// Its type: the kit's, or a generic one that shows the id its file says.
    pub(crate) level: NodeType,
    /// The type its file says, as it is written: empty when it says none. A type the kit
    /// recognizes at read time (an eve written before types) differs from this.
    pub(crate) stored_level: String,
    /// Whether it has a type of its own, known or not.
    pub(crate) typed: bool,
    pub(crate) order: Option<u32>,
    /// Its number, when its type numbers: counted from where it stands, or the one it kept when it
    /// was published.
    pub(crate) number: Option<u32>,
    /// The number of the branch it is counted inside, when the work writes numbers as «3.2».
    pub(crate) within: Option<String>,
    /// Whether its file holds no text yet.
    pub(crate) blank: bool,
    /// The title the author gave it: its name, a title of its own or a label of its own.
    pub(crate) title: Option<String>,
    /// What the navigator and every view call it: its number and title, or what its type generates.
    pub(crate) label: String,
    pub(crate) saved_status: Option<Status>,
    /// Whether what it says is settled ([`Status::is_firm`]); in a work that comes out together, also a
    /// branch with no text of its own whose branches all are.
    pub(crate) firm: bool,
    pub(crate) shown: Option<NodeStatus>,
    pub(crate) planned: Option<String>,
    /// The day it was published, from its front matter.
    pub(crate) published_on: Option<String>,
    pub(crate) dir: Option<PathBuf>,
    /// The name the author gave it (`x-vivarium-name`).
    pub(crate) name: Option<String>,
    /// What its front matter says: the pieces its title and number come from.
    pub(crate) written: Written,
    /// A folder with no `branch.md`: a generic group the tree shows as it is. Its file is made the
    /// first time something has to be written in it (a name, a type, an order), and it never moves.
    pub(crate) headless: bool,
}

/// What a branch file made for a folder that had none holds, before anything is written in it.
pub(crate) const HEADLESS_FILE: &str = "---\ntype: Branch\n---\n";

/// The words and numbers a branch's front matter holds, before the tree decides what they mean.
#[derive(Debug, Clone, Default)]
pub(crate) struct Written {
    pub(crate) title: Option<String>,
    pub(crate) label: Option<String>,
    pub(crate) number: Option<u32>,
}

impl Node {
    /// How a location beside a mention names it: «Cap. 3», «(II)», or its title when it has no number.
    pub(crate) fn compact_label(&self) -> String {
        match self.number {
            Some(number) => self.level.compact_label_for(number),
            None => self.label.clone(),
        }
    }

    /// Whether its text is published.
    pub(crate) fn published(&self) -> bool {
        self.saved_status == Some(Status::Stable)
    }

    /// Whether it is behind the author: approved, scheduled or published.
    pub(crate) fn done(&self) -> bool {
        matches!(
            self.saved_status,
            Some(Status::Approved | Status::Scheduled | Status::Stable)
        )
    }

    /// Whether it is published and numbered: its place cannot change without changing a label that
    /// readers already have.
    pub(crate) fn fixed(&self) -> bool {
        self.published() && self.level.numbered()
    }

    /// The number as it is written, apart from its title: «7», «II».
    pub(crate) fn number_text(&self) -> Option<String> {
        self.number.map(|number| {
            let own = self.level.number_text(number);
            match &self.within {
                Some(within) => format!("{within}.{own}"),
                None => own,
            }
        })
    }

    /// «3.2», the number that already says which branch holds it: all a narrow place needs.
    pub(crate) fn dotted_number(&self) -> Option<String> {
        self.within.as_ref().and_then(|_| self.number_text())
    }

    /// Its level and its number, for a branch with no title: «Parte (II)», «Tema 2.1».
    fn numbered_label(&self, number: u32) -> String {
        match self.within {
            Some(_) => format!(
                "{} {}",
                self.level.label,
                self.number_text().unwrap_or_default()
            ),
            None => self.level.label_for(number),
        }
    }

    /// How a button or a heading says it in a sentence: the label its type generates in lower case («parte
    /// (II)», «capítulo 7»), then its title between quotes, without the type a title of its own may begin
    /// with («víspera «Marta»» for «Víspera · Marta»).
    pub(crate) fn spoken(&self) -> String {
        let named = match self.number {
            Some(number) => {
                let label = self.numbered_label(number);
                let mut chars = label.chars();
                chars.next().map_or_else(String::new, |first| {
                    first.to_lowercase().chain(chars).collect()
                })
            }
            None if self.typed => self.level.noun.clone(),
            None if self.dir.is_some() => "group".to_owned(),
            None => "text".to_owned(),
        };
        match &self.title {
            Some(title) => format!("{named} «{}»", self.without_type(title)),
            None => named,
        }
    }

    /// A title without the label of its type at its start, when more follows it.
    fn without_type<'a>(&self, title: &'a str) -> &'a str {
        title
            .strip_prefix(self.level.label.as_str())
            .and_then(|rest| rest.trim_start().strip_prefix('·'))
            .map(str::trim)
            .filter(|rest| self.typed && !rest.is_empty())
            .unwrap_or(title)
    }

    /// How a sentence names it: its type's noun and number, then its title between quotes.
    pub(crate) fn reference(&self) -> String {
        let kind = if self.typed {
            self.level.noun.clone()
        } else if self.dir.is_some() {
            "group".to_owned()
        } else {
            "text".to_owned()
        };
        let named = match self.number_text() {
            Some(number) => format!("{kind} {number}"),
            None => kind,
        };
        match &self.title {
            Some(title) => format!("{named} «{title}»"),
            None => named,
        }
    }
}

/// A branch the author archived: its file stays where it is, out of the tree.
#[derive(Debug, Clone)]
pub(crate) struct Archived {
    pub(crate) id: String,
    pub(crate) level: NodeType,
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
    Scan {
        work,
        kit: Some(kit),
        replacement: None,
        directory: None,
        saved: None,
    }
    .nodes()
}

/// Whether the branch `id` of the work at `work` is of a type that is verse: the editor, the mentions
/// and the comments read its paragraphs line by line.
pub(crate) fn is_verse(work: &Path, id: &str) -> bool {
    let Some(data) = crate::kit::of_work(work) else {
        return false;
    };
    let kit = crate::kit::for_work(&data.kit, work);
    let Ok(source) = fs::read_to_string(work.join(id)) else {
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
        work: work.path(),
        kit: Some(kit),
        replacement: None,
        directory: Some(work),
        saved: None,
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
        saved: None,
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
        saved: None,
    }
    .nodes()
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
        work: work.path(),
        kit: Some(kit),
        replacement: None,
        directory: Some(work),
        saved: Some(saved),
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
}

impl Scan<'_> {
    fn nodes(&self) -> Vec<Node> {
        let mut out = Vec::new();
        self.scan_dir(&self.work.join("branches"), None, &mut out);
        settle(&mut out, self.installments());
        finish(&mut out);
        if self
            .kit
            .is_some_and(|kit| kit.id == crate::species_kit::FREE_KIT)
        {
            number_within(&mut out);
        }
        out
    }

    fn installments(&self) -> bool {
        match self.kit {
            Some(kit) => crate::kit::installments(kit, self.work),
            None => crate::kit::species_word(self.work, "x-vivarium-released")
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
        for (position, entry) in entries.into_iter().enumerate() {
            let index = out.len();
            let sub = entry.dir.clone();
            let headless = entry.headless;
            if let Some(node) = node(entry, position, depth, parent, self.work, self.kit) {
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
            let level = self.kind_of(&entry.info.level);
            let Ok(relative) = entry.file.strip_prefix(self.work) else {
                continue;
            };
            let id = relative
                .components()
                .map(|part| part.as_os_str().to_string_lossy())
                .collect::<Vec<_>>()
                .join("/");
            let title = entry
                .info
                .name
                .clone()
                .or_else(|| {
                    entry
                        .info
                        .title
                        .clone()
                        .filter(|title| !level.is_generated(title))
                })
                .or_else(|| entry.info.label.clone());
            out.push(Archived {
                id,
                label: title.unwrap_or_else(|| {
                    if level.numbered() {
                        level.label_for(entry.info.number.or(entry.info.order).unwrap_or(1))
                    } else if entry.info.level.is_empty() {
                        TEXT_LABEL.to_owned()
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
        let (info, title, headless) = self.entry_info(&file, &name, dir.is_some())?;
        let blank = self
            .source_of(&file)
            .is_none_or(|source| split(&source).body.trim().is_empty());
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
        file: &Path,
        name: &str,
        is_dir: bool,
    ) -> Option<(BranchInfo, Option<String>, bool)> {
        if let Some((info, title)) = self.info_of(file, name) {
            return Some((info, title, false));
        }
        if !is_dir || self.source_of(file).is_some() {
            return None;
        }
        let (info, title) = self.info_of_header(name)?;
        Some((info, title, true))
    }

    fn info_of(&self, file: &Path, name: &str) -> Option<(BranchInfo, Option<String>)> {
        let source = self.source_of(file)?;
        let front = split(&source).front;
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
    let stored_level = entry.info.level.clone();
    let level = match kit {
        Some(kit) => kit.type_or_generic(&entry.info.level),
        None => NodeType::generic(&entry.info.level),
    };
    let relative = entry.file.strip_prefix(work).ok()?;
    let id = relative
        .components()
        .map(|part| part.as_os_str().to_string_lossy())
        .collect::<Vec<_>>()
        .join("/");
    let _ = position;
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

/// Writes each number with the one of the branch it is counted inside, «3.2», and leaves a text nobody
/// has written yet with no state. A branch comes after the one that holds it, so that one is done.
fn number_within(nodes: &mut [Node]) {
    for at in 0..nodes.len() {
        // Only a number counted afresh inside its parent says the parent's: a chapter that runs through the
        // whole work, or a part written «(II)», is read by itself.
        let numbering = &nodes[at].level.numbering;
        let afresh =
            numbering.mode == NumberingMode::Siblings && numbering.numerals == Numerals::Arabic;
        nodes[at].within = nodes[at]
            .number
            .filter(|_| afresh)
            .and(nodes[at].parent)
            .and_then(|up| nodes[up].number_text());
        nodes[at].label = display_label(&nodes[at]);
        if nodes[at].blank
            && nodes[at].saved_status == Some(Status::Draft)
            && nodes[at].dir.is_none()
        {
            nodes[at].shown = None;
        }
    }
}

/// Works out each branch's number, its title and its label, once the whole tree is known: a number
/// depends on what comes before.
fn finish(nodes: &mut [Node]) {
    let frozen: Vec<Option<u32>> = nodes
        .iter()
        .map(|node| {
            // A number the file writes is the author's own and wins over the count; a published branch
            // that never had one keeps the order it was numbered by before numbers were written.
            node.written.number.or_else(|| {
                node.published()
                    .then(|| node.order.filter(|order| *order >= 1))
                    .flatten()
            })
        })
        .collect();
    let counted = {
        let inputs: Vec<NumberingInput<'_>> = nodes
            .iter()
            .zip(&frozen)
            .map(|(node, frozen)| NumberingInput {
                parent: node.parent,
                kind: &node.level.id,
                mode: node.level.numbering.mode,
                frozen: *frozen,
            })
            .collect();
        numbers(&inputs)
    };
    for (node, number) in nodes.iter_mut().zip(counted) {
        node.number = number;
        node.title = free_title(node);
    }
    for node in nodes {
        node.label = display_label(node);
    }
}

/// The title the author gave a branch, by what outranks what: the name she gave it, a `title:` that is
/// not only the label its type generates, then a label of its own.
fn free_title(node: &Node) -> Option<String> {
    node.name
        .clone()
        .or_else(|| {
            node.written
                .title
                .clone()
                .map(|title| title.trim().to_owned())
                .filter(|title| !title.is_empty() && !node.level.is_generated(title))
        })
        .or_else(|| node.written.label.clone())
}

/// What a branch is called: its number as a quiet prefix to its title, the label its type generates
/// when it has a number and no title, its title alone when its type does not number, and what its type
/// is called when it has neither.
fn display_label(node: &Node) -> String {
    match (node.number, &node.title) {
        (Some(_), Some(title)) => format!("{} · {title}", node.number_text().unwrap_or_default()),
        (Some(number), None) => node.numbered_label(number),
        (None, Some(title)) => title.clone(),
        (None, None) if !node.typed => if node.dir.is_some() {
            GROUP_LABEL
        } else {
            TEXT_LABEL
        }
        .to_owned(),
        (None, None) => node.level.label.clone(),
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

/// Whether an identifier names a Markdown file beside the branches, such as an episode's notes: inside `branches/`, never in
/// an archive. It is a document to read and edit, and no part of the tree.
pub(crate) fn is_notes(id: &str) -> bool {
    valid_id(id) && !id.split('/').any(|part| part == "archive")
}

/// Whether a file that is no part of the tree opens in the editor: one of the work's root documents, or notes.
pub(crate) fn opens_apart_from_the_tree(id: &str) -> bool {
    document_kind(id).is_some() || is_notes(id)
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
            name: None,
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

/// Where the work goes on, with when: where the author is writing. That is the draft she touched last, a text
/// that is written and neither approved, scheduled nor published; with no draft, the first text after the last
/// she finished that is not finished, then the first one left behind. A finished one is the answer only when
/// nothing is left to write.
///
/// In a work a bring-in wrote, the files' times say nothing: the bring-in writes them one after
/// another. There a draft was touched by the author's own last version (a version a bring-in made
/// does not count), or written in since the bring-in was versioned and not yet in a version of its
/// own. Elsewhere it is the file that changed last. When nothing says, or several drafts share the
/// latest moment, it is the next one in reading order. None when the work has no branch.
pub(crate) fn last_changed(work: &Path, nodes: &[Node], kit: &Kit) -> Option<(usize, u32)> {
    let resumable = resumable(nodes, kit);
    let files = stamped(work, nodes, &resumable);
    let drafts: Vec<_> = files
        .iter()
        .filter(|(at, ..)| !nodes[*at].blank && !nodes[*at].done())
        .cloned()
        .collect();
    if drafts.is_empty() {
        let next = after_published(nodes, kit)?;
        let when = files.iter().find(|(at, ..)| *at == next);
        return Some((next, when.map_or(0, |(.., stamp)| stamp.seconds())));
    }
    let brought = brought_in(work);
    let said = match &brought {
        Some((history, folder)) => last_written(history, folder, nodes, &drafts),
        // Files that share the newest moment say nothing, whatever they hold.
        None => latest_file(&files).and_then(|_| latest_file(&drafts)),
    };
    // A bring-in wrote every file at once: with nothing written since, the next one to publish is the answer.
    said.or_else(|| {
        if brought.is_some() {
            let next = after_published(nodes, kit)?;
            let when = files.iter().find(|(at, ..)| *at == next);
            return Some((next, when.map_or(0, |(.., stamp)| stamp.seconds())));
        }
        // Several share the latest moment: the first draft after what is already out, else the first one.
        let out = nodes.iter().rposition(Node::published);
        let next = drafts
            .iter()
            .find(|(at, ..)| out.is_none_or(|last| *at > last))
            .or(drafts.first())?;
        Some((next.0, next.2.seconds()))
    })
}

type Stamped = (usize, PathBuf, store::Stamp);

fn stamped(work: &Path, nodes: &[Node], wanted: &[bool]) -> Vec<Stamped> {
    nodes
        .iter()
        .enumerate()
        .filter(|(at, _)| wanted[*at])
        .filter_map(|(at, node)| {
            let file = resolve(work, &node.id)?;
            let stamp = store::Stamp::of(&file).ok()?;
            Some((at, file, stamp))
        })
        .collect()
}

/// What a bring-in left of this work's history, with its folder, when one wrote it.
fn brought_in(work: &Path) -> Option<(store::Authorship, &str)> {
    let folder = work.file_name()?.to_str()?;
    let history = store::authorship(work.parent()?, folder)?;
    history.brought_in?;
    Some((history, folder))
}

/// The one of these the author's own last version wrote in, or one written since and not yet in a version.
fn last_written(
    history: &store::Authorship,
    folder: &str,
    nodes: &[Node],
    files: &[Stamped],
) -> Option<(usize, u32)> {
    let texts: Vec<store::Text> = files
        .iter()
        .map(|(at, file, stamp)| store::Text {
            path: format!("{folder}/{}", nodes[*at].id),
            file: file.clone(),
            changed: stamp.seconds(),
        })
        .collect();
    let written = history.last_written(&texts);
    written.map(|(text, when)| (files[text].0, when))
}

/// The branches the thread can be picked up at: the texts that are not firm yet, whatever their type; when every
/// one is published, those of a publishable type; and, when the work publishes nothing, any text.
fn resumable(nodes: &[Node], kit: &Kit) -> Vec<bool> {
    let tiers: [fn(&Node, &Kit) -> bool; 3] = [
        |node, kit| kit.is_publishable(&node.level.id) && !node.firm,
        |node, kit| kit.is_publishable(&node.level.id),
        |_, _| true,
    ];
    tiers
        .iter()
        .map(|belongs| {
            nodes
                .iter()
                .map(|node| node.dir.is_none() && belongs(node, kit))
                .collect::<Vec<_>>()
        })
        .find(|mask| mask.iter().any(|&on| on))
        .unwrap_or_else(|| vec![false; nodes.len()])
}

/// The part whose file changed last, when one did so alone: files that share the latest moment say
/// nothing.
fn latest_file(files: &[(usize, PathBuf, store::Stamp)]) -> Option<(usize, u32)> {
    let latest = files.iter().map(|(.., stamp)| stamp.modified()).max()?;
    let mut tied = files
        .iter()
        .filter(|(.., stamp)| stamp.modified() == latest);
    let (at, _, stamp) = tied.next()?;
    tied.next().is_none().then_some((*at, stamp.seconds()))
}

/// The next unit to write, in reading order: the first one after the last that is done that is not done; else
/// the first one that was left behind; and the last unit when every one is done.
///
/// What counts as a unit goes by the type's flag and never by depth: the nodes of a publishable type,
/// numbered or not, and when the work publishes nothing, its text leaves.
fn after_published(nodes: &[Node], kit: &Kit) -> Option<usize> {
    let publishes = nodes.iter().any(|node| kit.is_publishable(&node.level.id));
    let units: Vec<usize> = nodes
        .iter()
        .enumerate()
        .filter(|(_, node)| {
            if publishes {
                kit.is_publishable(&node.level.id)
            } else {
                node.dir.is_none()
            }
        })
        .map(|(at, _)| at)
        .collect();
    let next = units
        .iter()
        .rposition(|&at| nodes[at].done())
        .map_or(0, |last| last + 1);
    units[next..]
        .iter()
        .find(|&&at| !nodes[at].done())
        .or_else(|| units.iter().find(|&&at| !nodes[at].done()))
        .or(units.last())
        .copied()
}

/// What the outline's reader needs of each branch to recognise it in words.
pub(crate) fn outline_known(nodes: &[Node]) -> Vec<vivarium_core::OutlineNode> {
    nodes
        .iter()
        .map(|node| vivarium_core::OutlineNode {
            noun: node.level.noun.clone(),
            number: node.number,
            by_siblings: node.level.numbering.mode == vivarium_core::NumberingMode::Siblings,
            title: node.title.clone(),
            parent: node.parent,
        })
        .collect()
}

/// The plan of the branch at `index`: itself or the nearest branch around it whose type holds a plan.
pub(crate) fn plan_of(nodes: &[Node], index: usize) -> Option<usize> {
    std::iter::successors(Some(index), |&at| nodes[at].parent)
        .find(|&at| nodes[at].level.holds_plan)
}

/// The plan around the branch at `index`, not counting the branch itself.
pub(crate) fn plan_around(nodes: &[Node], index: usize) -> Option<usize> {
    plan_of(nodes, nodes[index].parent?)
}

/// Which branches are the groups that metrics, mentions and relation counts are columns of: those whose
/// type groups, or, when none does, the branch that holds each text leaf.
pub(crate) fn groups_of(nodes: &[Node]) -> Vec<bool> {
    if nodes.iter().any(|node| node.level.groups) {
        return nodes.iter().map(|node| node.level.groups).collect();
    }
    let mut groups = vec![false; nodes.len()];
    for node in nodes.iter().filter(|node| node.dir.is_none()) {
        if let Some(parent) = node.parent {
            groups[parent] = true;
        }
    }
    groups
}

/// The group each branch belongs to: itself when it is one, else the nearest one around it.
pub(crate) fn group_owners(nodes: &[Node]) -> Vec<Option<usize>> {
    let groups = groups_of(nodes);
    let mut owners: Vec<Option<usize>> = Vec::with_capacity(nodes.len());
    for (index, node) in nodes.iter().enumerate() {
        owners.push(if groups[index] {
            Some(index)
        } else {
            node.parent.and_then(|parent| owners[parent])
        });
    }
    owners
}

/// The type of the first group, which names the columns: «capítulos».
pub(crate) fn grouping_type(nodes: &[Node]) -> Option<&NodeType> {
    let groups = groups_of(nodes);
    nodes
        .iter()
        .zip(groups)
        .find_map(|(node, is_group)| is_group.then_some(&node.level))
}

/// The author's working notes on what a plan holds, in a file beside it.
pub(crate) const NOTES: &str = "notes.md";

/// How a short place names the branch at `index`, on one line: a branch its type numbers with the bare
/// number and that has no title of its own goes with the label of the branch it sits in, «8 · Aida (IV)»;
/// any other keeps its own label, «Víspera · Kelly», «Un largo invierno».
pub(crate) fn short_label(nodes: &[Node], index: usize) -> String {
    let node = &nodes[index];
    let bare = node.level.compact_label.as_deref() == Some("");
    match (node.number, &node.title, node.parent) {
        (Some(_), None, Some(parent)) if bare => {
            format!("{} {}", nodes[parent].label, node.compact_label())
        }
        _ => node.label.clone(),
    }
}

/// How the page of a root names the branch at `index` where it has little room: «8 (III)» for a
/// part written in roman numerals inside a numbered branch, «3.2» for a number that carries its
/// holder's, and its short name otherwise.
pub(crate) fn code_label(nodes: &[Node], index: usize) -> String {
    let node = &nodes[index];
    if let Some(dotted) = node.dotted_number() {
        return dotted;
    }
    let group = node.parent.and_then(|parent| nodes[parent].number_text());
    let (Some(group), Some(number)) = (group, node.number) else {
        return short_label(nodes, index);
    };
    match node.level.numbering.numerals {
        Numerals::RomanParenthesized => format!("{group} ({})", node.level.number_text(number)),
        Numerals::Arabic => short_label(nodes, index),
    }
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

/// What the «Añadir» menu offers around `around`: inside it and next to it. In each place the types the
/// kit suggests there come first, then the work's other types, then a node with no type.
pub(crate) fn add_options(nodes: &[Node], around: Option<&str>, kit: &Kit) -> Vec<AddOption> {
    let at = around
        .and_then(|id| nodes.iter().position(|node| node.id == id))
        .or(nodes.len().checked_sub(1));
    let mut places: Vec<Option<usize>> = Vec::new();
    if let Some(at) = at {
        // Next to a text first, inside a branch that holds others first.
        if nodes[at].dir.is_some() {
            places.extend([Some(at), nodes[at].parent]);
        } else {
            places.extend([nodes[at].parent, Some(at)]);
        }
    } else {
        places.push(None);
    }
    places.dedup();
    places
        .into_iter()
        .flat_map(|place| options_at(nodes, place, kit))
        .collect()
}

/// What the menu offers in one place: the types the kit suggests there, the work's other types, and a branch
/// with no type.
fn options_at(nodes: &[Node], place: Option<usize>, kit: &Kit) -> Vec<AddOption> {
    let parent = place.map(|index| {
        let node = &nodes[index];
        AddParent {
            id: node.id.clone(),
            label: node.label.clone(),
            number: node.number_text().unwrap_or_default(),
            level: TypeInfo::from(&node.level),
            folder: node.dir.is_some(),
        }
    });
    let suggested: Vec<&NodeType> = match place {
        Some(index) => kit.suggested_inside(&nodes[index].level.id),
        None => kit.suggested_top(),
    };
    let others = kit
        .types
        .iter()
        .filter(|kind| !suggested.iter().any(|known| known.id == kind.id));
    let typed = suggested
        .iter()
        .copied()
        .map(|kind| (kind, true))
        .chain(others.map(|kind| (kind, false)))
        .map(|(kind, is_suggested)| AddOption {
            parent: parent.clone(),
            level: Some(TypeInfo::from(kind)),
            suggested: is_suggested,
        });
    typed
        .chain(std::iter::once(AddOption {
            parent: parent.clone(),
            level: None,
            suggested: false,
        }))
        .collect()
}

/// Creates an empty branch of type `type_id` (or of none) inside `parent_id`, or at the top of the work
/// when there is none, and returns its identifier and the identifier its parent now has.
///
/// A parent that is a single file becomes a folder with its text in `branch.md`: it is one change
/// through the store, it keeps the parent's identifier as an alias, and nothing of its text changes.
pub(crate) fn add_branch(
    store: &mut store::Store,
    work: &Path,
    nodes: &[Node],
    parent_id: Option<&str>,
    type_id: Option<&str>,
    kit: &Kit,
) -> Result<(String, Option<String>), EngineError> {
    let kind = type_id
        .map(|id| {
            kit.node_type(id)
                .ok_or_else(|| EngineError::Invalid(format!("unknown type {id}")))
        })
        .transpose()?;
    let (parent, dir, parent_now) = match parent_id {
        Some(id) => holder(store, work, nodes, id)?,
        None => (None, work.join("branches"), None),
    };
    let siblings: Vec<Option<u32>> = nodes
        .iter()
        .filter(|node| node.parent == parent)
        .map(|node| node.order)
        .collect();
    let order = next_order(&siblings);
    inside_work(work, &dir)?;
    store::create_dir(&dir).map_err(|error| EngineError::SaveFailed(error.to_string()))?;
    let file = create_file(store, work, &dir, kind, order)?;
    let relative = file
        .strip_prefix(work)
        .map_err(|_| EngineError::Invalid("the new branch is outside the work".to_owned()))?;
    let id = relative
        .components()
        .map(|part| part.as_os_str().to_string_lossy())
        .collect::<Vec<_>>()
        .join("/");
    Ok((id, parent_now))
}

mod folder;

/// The branch a new one goes into, the folder it keeps its branches in and the identifier it has now: a
/// branch that is one file becomes a folder first.
fn holder(
    store: &mut store::Store,
    work: &Path,
    nodes: &[Node],
    id: &str,
) -> Result<(Option<usize>, PathBuf, Option<String>), EngineError> {
    let at = nodes
        .iter()
        .position(|node| node.id == id)
        .ok_or_else(|| EngineError::NotFound(id.to_owned()))?;
    match nodes[at].dir.clone() {
        Some(dir) => Ok((Some(at), dir, Some(id.to_owned()))),
        None => {
            let (now, dir) = folder::make(store, work, &nodes[at])?;
            Ok((Some(at), dir, Some(now)))
        }
    }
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

/// Creates a top-level branch of a given type in a work, for checks of what a type's id may do.
#[cfg(test)]
pub(crate) fn add_branch_of(
    store: &mut store::Store,
    work: &Path,
    kind: &NodeType,
) -> Result<PathBuf, EngineError> {
    create_file(store, work, &work.join("branches"), Some(kind), 1)
}

/// The identifier of a file inside the work, once each part of its path is checked to be a plain name:
/// nothing that goes up, starts at the root or stands for the folder itself.
fn plain_id<'a>(work: &Path, file: &'a Path) -> Result<&'a str, EngineError> {
    let relative = file
        .strip_prefix(work)
        .map_err(|_| EngineError::Invalid("branch path is not inside the work".to_owned()))?;
    relative
        .components()
        .all(|part| matches!(part, std::path::Component::Normal(_)))
        .then(|| relative.to_str())
        .flatten()
        .ok_or_else(|| EngineError::Invalid("branch path is not inside the work".to_owned()))
}

fn create_file(
    store: &mut store::Store,
    work: &Path,
    dir: &Path,
    kind: Option<&NodeType>,
    order: u32,
) -> Result<PathBuf, EngineError> {
    let locations = Locations::read(&store::Directory::open(work)?)?;
    let bytes = new_branch_file(kind, order);
    let stem = kind.map_or("node", |kind| kind.id.as_str());
    if !kind.is_none_or(|kind| vivarium_core::valid_type_id(&kind.id)) {
        return Err(EngineError::Invalid(
            "the type's identifier is not valid".to_owned(),
        ));
    }
    for n in order..order.saturating_add(1000) {
        let file = dir.join(format!("{stem}-{n}.md"));
        let id = plain_id(work, &file)?;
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
