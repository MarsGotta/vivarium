//! The folders of the space that are not in the library, and adding one of them: as it is when it is a tree already, or
//! through the plan when Vivarium can read its format. A folder from somewhere else on the computer comes into the space first.

use std::path::Path;

use crate::base::error::EngineError;
use crate::bring_in::migration::{self, WorkHow};
use crate::engine::Engine;
use crate::kit::templates::root_types_of;
use crate::library::add_tree::{
    ComeIn, FolderHolds, FolderOffer, FolderUse, PickedFolder, count_files, only_files,
    what_can_be_brought,
};
use crate::library::payload::SpaceStatus;
use crate::library::space;
use crate::roots;
use crate::store::{Directory, Moment, device, layout, whole_tree};
use crate::tree;

impl Engine {
    /// The folders of the space that are not in the library, with what each one holds. Nothing is written.
    ///
    /// # Errors
    /// If there is no space or its folder cannot be read.
    pub fn folder_offers(&self) -> Result<Vec<FolderOffer>, EngineError> {
        let (root, known) = {
            let state = self.state();
            (state.root()?.to_path_buf(), state.library.known_ids())
        };
        // While a space is arriving, a folder that is not in the library is a tree that has not come whole yet.
        if device::half_filled(&root) {
            return Ok(Vec::new());
        }
        let directory = Directory::open(&root)?;
        let mut offers: Vec<FolderOffer> = directory
            .entries(Path::new(""))?
            .into_iter()
            .filter(|(_, folder)| *folder)
            .filter_map(|(name, _)| name.into_string().ok())
            .filter(|name| !name.starts_with('.') && !known.contains(name))
            .filter(|name| !layout::is_the_authors_own(name))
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
        let name = layout::folder_name(folder);
        if migration::holds_works(&name) {
            return None;
        }
        let is_a_tree = space::is_tree(folder);
        let (can, holds) = if is_a_tree && !migration::is_still_to_bring_in(folder) {
            (FolderUse::Tree, self.what_a_tree_holds(folder))
        } else if migration::is_candidate(folder) {
            (FolderUse::Import, what_can_be_brought(folder))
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
        let roots = roots::catalogue(folder, &root_types_of(folder))
            .map_or(0, |catalogue| catalogue.roots.len());
        FolderHolds {
            files: count_files(folder),
            zeed,
            roots: u32::try_from(roots).unwrap_or(u32::MAX),
            texts: space::texts_line(&nodes),
            ..FolderHolds::default()
        }
    }

    /// Reads a folder the author picked anywhere on the computer. Nothing is written.
    ///
    /// # Errors
    /// If it cannot be read, or it is the space itself or a folder that holds it.
    pub fn look_at_folder(&self, folder: &str) -> Result<PickedFolder, EngineError> {
        let picked = space::existing_directory(folder)?;
        let (root, known) = {
            let state = self.state();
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
            place: picked
                .parent()
                .map_or_else(String::new, layout::folder_name),
            path: picked.to_string_lossy().into_owned(),
        })
    }

    /// Brings a folder from somewhere else on the computer into the space, and says what it is there.
    ///
    /// # Errors
    /// If it is not outside the space, a folder has its name already, or it cannot come in whole. Nothing is left half made.
    pub fn bring_folder(&self, folder: &str, how: ComeIn) -> Result<FolderOffer, EngineError> {
        let name = self.what_can_come_in(folder, how)?;
        let from = space::existing_directory(folder)?;
        let root = self.root()?;
        let space = Directory::open(&root)?;
        match how {
            // Copied with the state free: saves go on however much the folder holds.
            ComeIn::Copy => {
                let copy = whole_tree::copy_aside(&space, &from)?;
                self.state().store.take_in(&space, copy, &name)?;
            }
            ComeIn::Move => self.state().store.bring_in_whole(&space, &from, &name)?,
        }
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
        let mut state = self.state();
        let root = state.root()?.to_path_buf();
        let tree = state.work(folder)?;
        if !space::is_tree(&tree) {
            return Err(EngineError::Invalid("the folder is not a tree".to_owned()));
        }
        state.library.adopt(folder);
        Ok(self.library_status(&mut state, &root))
    }
}
