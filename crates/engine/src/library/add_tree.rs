//! The folders of the space that are not in the library, and adding one of them: as it is when it is a tree already, or
//! through the plan when Vivarium can read its format. A folder from somewhere else on the computer comes into the space first.

use std::path::Path;

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::library::add_tree;

/// How many files are counted before a folder is just said to hold many.
pub(crate) const COUNTED: u32 = 10_000;

/// What can be done with a folder.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub enum FolderUse {
    /// It is in a format Vivarium reads: it goes through the plan.
    Import,
    /// It is a tree already: it is added as it is.
    Tree,
    /// Vivarium does not know its format yet.
    Unknown,
}

/// What a folder holds, for the author to recognise it. What is not there is zero or false.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct FolderHolds {
    pub files: u32,
    pub bible: bool,
    pub manuscript: bool,
    pub tone: bool,
    pub zeed: bool,
    pub roots: u32,
    /// How many texts it holds, in the words of its kit: «2 partes».
    pub texts: Option<String>,
}

/// A folder that is not in the library.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct FolderOffer {
    /// The folder, relative to the space.
    pub folder: String,
    /// What it is called: its folder's name.
    pub name: String,
    pub can: FolderUse,
    /// Whether it goes through the whole proposal, and not only through the plan of the space.
    pub whole: bool,
    pub holds: FolderHolds,
}

/// A folder the author picked anywhere on the computer.
#[derive(Debug, Clone, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct PickedFolder {
    pub offer: FolderOffer,
    /// Whether it is outside the space, so it has to come in first.
    pub outside: bool,
    /// Whether it is in the library already.
    pub known: bool,
    /// The name of the folder it is in.
    pub place: String,
    /// Where it is, to bring it in from there.
    pub path: String,
}

/// How a folder comes into the space.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub enum ComeIn {
    Copy,
    Move,
}

pub(crate) fn only_files(folder: &Path) -> FolderHolds {
    FolderHolds {
        files: count_files(folder),
        ..FolderHolds::default()
    }
}

/// How many files the author sees in the folder, and in the ones inside it.
pub(crate) fn count_files(folder: &Path) -> u32 {
    let mut count = 0;
    let mut folders = vec![folder.to_path_buf()];
    while let Some(folder) = folders.pop() {
        let entries = std::fs::read_dir(folder).into_iter().flatten();
        for entry in entries.filter_map(Result::ok) {
            if entry.file_name().as_encoded_bytes().starts_with(b".") {
                continue;
            }
            match entry.file_type() {
                Ok(kind) if kind.is_dir() => folders.push(entry.path()),
                Ok(kind) if kind.is_file() => count += 1,
                _ => {}
            }
        }
        if count >= COUNTED {
            break;
        }
    }
    count
}

pub(crate) fn what_can_be_brought(folder: &Path) -> FolderHolds {
    let shape = add_tree::shape_of_folder(folder);
    FolderHolds {
        files: count_files(folder),
        bible: shape.bible,
        manuscript: shape.manuscript,
        tone: shape.tone,
        ..FolderHolds::default()
    }
}

pub(crate) const BIBLE: [&str; 2] = ["bible", "biblia"];

pub(crate) const MANUSCRIPT: [&str; 2] = ["manuscript", "manuscrito"];

pub(crate) const TONE: [&str; 2] = ["tone.md", "tono.md"];

/// What of a work kept outside Vivarium a folder has, by the names it uses.
pub(crate) struct Shape {
    pub bible: bool,
    pub manuscript: bool,
    pub tone: bool,
}

pub(crate) fn shape_of_folder(folder: &Path) -> Shape {
    let holds = |names: &[&str]| names.iter().any(|name| folder.join(name).is_dir());
    Shape {
        bible: holds(&BIBLE),
        manuscript: holds(&MANUSCRIPT),
        tone: TONE.iter().any(|name| folder.join(name).is_file()),
    }
}
