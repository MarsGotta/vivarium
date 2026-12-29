//! The folders of the space that are not in the library, and adding one of them: as it is when it is a tree already, or
//! through the plan when Vivarium can read its format. A folder from somewhere else on the computer comes into the space first.

use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::{Engine, lock};
use crate::error::EngineError;
use crate::migration::{self, WorkHow};
use crate::payload::SpaceStatus;
use crate::store::{Directory, Moment, whole_tree};
use crate::{roots, space, tree};

/// How many files are counted before a folder is just said to hold many.
const COUNTED: u32 = 10_000;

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

impl Engine {
    /// The folders of the space that are not in the library, with what each one holds. Nothing is written.
    ///
    /// # Errors
    /// If there is no space or its folder cannot be read.
    pub fn folder_offers(&self) -> Result<Vec<FolderOffer>, EngineError> {
        let (root, known) = {
            let state = lock(&self.state);
            (state.root()?.to_path_buf(), state.library.known_ids())
        };
        let directory = Directory::open(&root)?;
        let mut offers: Vec<FolderOffer> = directory
            .entries(Path::new(""))?
            .into_iter()
            .filter(|(_, folder)| *folder)
            .filter_map(|(name, _)| name.into_string().ok())
            .filter(|name| !name.starts_with('.') && !known.contains(name))
            .filter(|name| !migration::is_the_authors_own(name))
            .filter_map(|name| self.offer(&root.join(&name)))
            .collect();
        offers.extend(self.offers_of_the_plan(&offers));
        offers.sort_by(|a, b| a.folder.cmp(&b.folder));
        Ok(offers)
    }

    /// The works made of texts that the plan of the space found and no folder at the top says.
    fn offers_of_the_plan(&self, found: &[FolderOffer]) -> Vec<FolderOffer> {
        let Ok(plan) = self.space_plan() else {
            return Vec::new();
        };
        plan.works
            .into_iter()
            .filter(|work| work.how != WorkHow::Novel)
            .filter(|work| !found.iter().any(|offer| offer.folder == work.source))
            .map(|work| FolderOffer {
                name: work
                    .source
                    .rsplit('/')
                    .next()
                    .unwrap_or_default()
                    .to_owned(),
                folder: work.source,
                can: FolderUse::Import,
                whole: false,
                holds: FolderHolds {
                    files: work.files,
                    ..FolderHolds::default()
                },
            })
            .collect()
    }

    /// What one folder is. None for a folder that holds works of its own, which the plan of the space reads one by one.
    fn offer(&self, folder: &Path) -> Option<FolderOffer> {
        let name = space::folder_name(folder);
        if migration::holds_works(&name) {
            return None;
        }
        let is_a_tree = space::summary(folder, &self.kit).is_some();
        let (can, holds) = if is_a_tree && !migration::is_still_to_bring_in(folder) {
            (FolderUse::Tree, self.what_a_tree_holds(folder))
        } else if migration::is_candidate(folder) {
            (FolderUse::Import, Self::what_can_be_brought(folder))
        } else {
            (FolderUse::Unknown, only_files(folder))
        };
        Some(FolderOffer {
            folder: name.clone(),
            name,
            can,
            whole: can == FolderUse::Import,
            holds,
        })
    }

    fn what_a_tree_holds(&self, folder: &Path) -> FolderHolds {
        let kit = self.work_kit(folder);
        let nodes = tree::scan(folder, &kit);
        let zeed = std::fs::read_to_string(folder.join("zeed.md"))
            .is_ok_and(|source| !vivarium_core::split(&source).body.trim().is_empty());
        let roots = roots::catalogue(folder, &self.root_types_for(folder))
            .map_or(0, |catalogue| catalogue.roots.len());
        FolderHolds {
            files: count_files(folder),
            zeed,
            roots: u32::try_from(roots).unwrap_or(u32::MAX),
            texts: space::texts_line(&nodes),
            ..FolderHolds::default()
        }
    }

    fn what_can_be_brought(folder: &Path) -> FolderHolds {
        let shape = migration::shape_of_folder(folder);
        FolderHolds {
            files: count_files(folder),
            bible: shape.bible,
            manuscript: shape.manuscript,
            tone: shape.tone,
            ..FolderHolds::default()
        }
    }

    /// Reads a folder the author picked anywhere on the computer. Nothing is written.
    ///
    /// # Errors
    /// If it cannot be read, or it is the space itself or a folder that holds it.
    pub fn look_at_folder(&self, folder: &str) -> Result<PickedFolder, EngineError> {
        let picked = super::library::existing_directory(folder)?;
        let (root, known) = {
            let state = lock(&self.state);
            (state.root()?.to_path_buf(), state.library.known_ids())
        };
        if root.starts_with(&picked) {
            return Err(EngineError::Invalid("the space is inside it".to_owned()));
        }
        let outside = picked.parent() != Some(root.as_path());
        if outside && picked.starts_with(&root) {
            return Err(EngineError::Invalid(
                "it is inside another folder of the space".to_owned(),
            ));
        }
        let offer = self.offer(&picked).ok_or_else(|| {
            EngineError::Invalid("the folder holds works, and is not one".to_owned())
        })?;
        Ok(PickedFolder {
            known: !outside && known.contains(&offer.folder),
            offer,
            outside,
            place: picked.parent().map_or_else(String::new, space::folder_name),
            path: picked.to_string_lossy().into_owned(),
        })
    }

    /// Brings a folder from somewhere else on the computer into the space, and says what it is there.
    ///
    /// # Errors
    /// If it is not outside the space, a folder has its name already, or it cannot come in whole. Nothing is left half made.
    pub fn bring_folder(&self, folder: &str, how: ComeIn) -> Result<FolderOffer, EngineError> {
        let name = self.what_can_come_in(folder, how)?;
        let from = super::library::existing_directory(folder)?;
        let root = {
            let mut state = lock(&self.state);
            let root: PathBuf = state.root()?.to_path_buf();
            let space = Directory::open(&root)?;
            match how {
                ComeIn::Copy => state.store.copy_in_whole(&space, &from, &name)?,
                ComeIn::Move => state.store.bring_in_whole(&space, &from, &name)?,
            }
            root
        };
        self.version(Moment::Now);
        self.offer(&root.join(&name))
            .ok_or(EngineError::NotFound(name))
    }

    /// The name a folder from somewhere else would have in the space, once it is sure that it can come in that way.
    fn what_can_come_in(&self, folder: &str, how: ComeIn) -> Result<String, EngineError> {
        let picked = self.look_at_folder(folder)?;
        if !picked.outside {
            return Err(EngineError::Invalid(
                "it is in the space already".to_owned(),
            ));
        }
        if how == ComeIn::Move && whole_tree::holds_a_repository(Path::new(&picked.path))? {
            return Err(EngineError::Invalid(
                "it holds a repository of its own".to_owned(),
            ));
        }
        Ok(picked.offer.folder)
    }

    /// Adds to the library a folder of the space that is a tree already. Nothing in it changes.
    ///
    /// # Errors
    /// If the folder is not a tree.
    pub fn add_tree(&self, folder: &str) -> Result<SpaceStatus, EngineError> {
        let mut state = lock(&self.state);
        let root = state.root()?.to_path_buf();
        let tree = state.work(folder)?;
        if space::summary(&tree, &self.kit).is_none() {
            return Err(EngineError::Invalid("the folder is not a tree".to_owned()));
        }
        state.library.adopt(folder);
        Ok(self.library_status(&mut state, &root))
    }
}

fn only_files(folder: &Path) -> FolderHolds {
    FolderHolds {
        files: count_files(folder),
        ..FolderHolds::default()
    }
}

/// How many files the author sees in the folder, and in the ones inside it.
fn count_files(folder: &Path) -> u32 {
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
