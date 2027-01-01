//! What a space holds, as it is read: the folders and files that are, or may be, works, what is left
//! alone whatever happens and the guides the chat can read. A path never comes from a label or from a
//! title, and every read goes through an opened [`Directory`], which refuses `..`, absolute paths and links.

use std::path::Path;

use vivarium_core::{Labels, front_field, read_labels};

use super::WorkHow;
use crate::bring_in::migration::scan;
use crate::store::{Directory, layout};

/// The folders of the space that hold works of their own, one for each subfolder.
const WORK_FOLDERS: [&str; 2] = ["obras", "works"];

/// Files of a folder of texts that are not texts of the work.
const NOT_TEXTS: [&str; 2] = ["index.md", "README.md"];

/// Whether a folder holds works, one for each folder inside it.
pub(crate) fn holds_works(name: &str) -> bool {
    WORK_FOLDERS.contains(&name)
}

/// One file of a work, read.
#[derive(Debug, Clone)]
pub(super) struct SourceFile {
    pub(super) rel: String,
    pub(super) text: String,
    pub(super) labels: Labels,
}

/// A folder or a file of the space that may be a work, as it was found.
#[derive(Debug, Clone)]
pub(super) struct Found {
    pub(super) source: String,
    pub(super) how: WorkHow,
    pub(super) files: Vec<SourceFile>,
    /// The `index.md` of a folder of texts.
    pub(super) index: Option<SourceFile>,
    /// What its own labels say: those of its index, or of its file.
    pub(super) labels: Labels,
}

fn read_file(space: &Directory, rel: &str) -> Option<SourceFile> {
    let bytes = space.read(Path::new(rel)).ok()?;
    let text = String::from_utf8(bytes).ok()?;
    let labels = read_labels(&text);
    Some(SourceFile {
        rel: rel.to_owned(),
        text,
        labels,
    })
}

pub(super) fn names(space: &Directory, rel: &str) -> Vec<(String, bool)> {
    let mut found: Vec<(String, bool)> = space
        .entries(Path::new(rel))
        .unwrap_or_default()
        .into_iter()
        .filter_map(|(name, folder)| Some((name.into_string().ok()?, folder)))
        .filter(|(name, _)| !name.starts_with('.'))
        .collect();
    found.sort();
    found
}

fn join(rel: &str, name: &str) -> String {
    if rel.is_empty() {
        name.to_owned()
    } else {
        format!("{rel}/{name}")
    }
}

/// A folder whose own files are texts: its Markdown files, but its `index.md` and its `README.md`.
fn folder_found(space: &Directory, rel: &str) -> Option<Found> {
    let index = read_file(space, &join(rel, "index.md"));
    let mut files = Vec::new();
    for (name, folder) in names(space, rel) {
        if folder || !name.ends_with(".md") || NOT_TEXTS.contains(&name.as_str()) {
            continue;
        }
        if let Some(file) = read_file(space, &join(rel, &name))
            && !file.labels.ignored()
        {
            files.push(file);
        }
    }
    (!files.is_empty()).then(|| Found {
        source: rel.to_owned(),
        how: WorkHow::Folder,
        labels: index
            .as_ref()
            .map(|index| index.labels.clone())
            .unwrap_or_default(),
        files,
        index,
    })
}

/// Every folder or file of the space that is, or may be, a work.
pub(super) fn discover(space: &Directory, root: &Path) -> Vec<Found> {
    let mut out = Vec::new();
    for (name, folder) in names(space, "") {
        if layout::is_the_authors_own(&name) {
            continue;
        }
        if !folder {
            continue;
        }
        if WORK_FOLDERS.contains(&name.as_str()) {
            out.extend(works_folder(space, &name));
        } else if scan::is_candidate(&root.join(&name)) {
            out.push(Found {
                source: name.clone(),
                how: WorkHow::Novel,
                files: Vec::new(),
                index: None,
                labels: Labels::default(),
            });
        } else if let Some(found) = folder_found(space, &name)
            && found.labels.work.is_some()
            && !already_a_work(space, &name)
        {
            out.push(found);
        }
    }
    out
}

/// Whether the folder already holds a work of Vivarium's: its index names a kit.
fn already_a_work(space: &Directory, rel: &str) -> bool {
    read_file(space, &join(rel, "index.md"))
        .is_some_and(|index| front_field(&index.text, "x-vivarium-kit").is_some())
}

/// The works a folder of works holds: each subfolder, and each file that says it is a work of its own.
fn works_folder(space: &Directory, rel: &str) -> Vec<Found> {
    let mut out = Vec::new();
    for (name, folder) in names(space, rel) {
        let path = join(rel, &name);
        if folder {
            if let Some(mut found) = folder_found(space, &path) {
                // A file of the folder that says it is a work of its own is one, and not a part of it.
                let (own, rest): (Vec<_>, Vec<_>) = found
                    .files
                    .into_iter()
                    .partition(|file| file.labels.work.is_some());
                found.files = rest;
                out.extend(own.into_iter().map(file_found));
                if !found.files.is_empty() {
                    out.push(found);
                }
            }
        } else if name.ends_with(".md")
            && !NOT_TEXTS.contains(&name.as_str())
            && let Some(file) = read_file(space, &path)
            && !file.labels.ignored()
        {
            out.push(file_found(file));
        }
    }
    out
}

fn file_found(file: SourceFile) -> Found {
    Found {
        source: file.rel.clone(),
        how: WorkHow::File,
        labels: file.labels.clone(),
        files: vec![file],
        index: None,
    }
}

/// Whether a folder of texts is a work where it stands: a top folder of the space, not one of `obras/`.
pub(super) fn in_place(work: &Found) -> bool {
    work.how == WorkHow::Folder && !work.source.contains('/')
}

pub(super) fn untouched(space: &Directory) -> Vec<String> {
    names(space, "")
        .into_iter()
        .map(|(name, folder)| if folder { format!("{name}/") } else { name })
        .chain(
            space
                .entries(Path::new(""))
                .unwrap_or_default()
                .into_iter()
                .filter_map(|(name, _)| name.into_string().ok())
                .filter(|name| name == ".remember"),
        )
        .filter(|name| {
            let bare = name.trim_end_matches('/');
            [
                "marca",
                "redes",
                "output",
                "social",
                "brand",
                "AGENTS.md",
                "CLAUDE.md",
                ".remember",
            ]
            .contains(&bare)
        })
        .collect()
}

pub(super) fn guides(space: &Directory) -> Vec<String> {
    let mut found: Vec<String> = names(space, "escritura")
        .into_iter()
        .filter(|(name, folder)| !folder && name.ends_with(".md"))
        .map(|(name, _)| format!("escritura/{name}"))
        .collect();
    if names(space, "")
        .iter()
        .any(|(name, folder)| !folder && name == "origen.md")
    {
        found.push("origen.md".to_owned());
    }
    found
}
