//! A phone holds one author space. To hold another, the one it has leaves first, with what the phone remembers of its Mac, and an empty
//! one takes its place: the next sync is a first copy of the space the Mac has open. Nothing is asked of the Mac and nothing is taken
//! off it. Before she decides she is told what is only on the phone, and what is deleted is what she was told.

use std::collections::BTreeSet;
use std::path::Path;

use serde::Serialize;
use serde_json::Value;

use crate::base::error::EngineError;
use crate::base::trouble_log::Heeded;
use crate::engine::Engine;
use crate::phone::rounds::phone::{self, changed_files};
use crate::phone::rounds::told::count;
use crate::store::places::Places;
use crate::store::{self, Directory, hash};

/// The file that makes the folder a space: it holds no words of hers.
const MARKER: &str = "vivarium.yml";

/// What the phone holds and its Mac does not: what is lost when the space leaves the phone now.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Leaving {
    /// The files whose text, notes or whole self is not on the Mac as it is here, and the ones that wait for her choice.
    pub files: Vec<String>,
    /// The versions the Mac has not recorded.
    pub versions: u32,
    /// What she asked the Mac's team and has not been sent.
    pub requests: u32,
    /// The trees she began and has not created.
    pub drafts: u32,
    /// What she decided here and the Mac's record does not have.
    pub records: u32,
    /// What all this comes to: `start_over` deletes only what it was told with.
    pub stamp: String,
}

/// How `start_over` ended.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StartedOver {
    /// The phone holds an empty space, which has to be opened.
    Done,
    /// The phone is talking to its Mac: nothing was touched.
    Busy,
    /// What is only on the phone is not what she was told: nothing was touched.
    Changed,
}

/// How many things one of the phone's own lists holds.
fn listed(bytes: &[u8]) -> u32 {
    serde_json::from_slice::<Vec<Value>>(bytes).map_or(0, |list| count(list.len()))
}

fn unread(error: &std::io::Error) -> EngineError {
    EngineError::Io(error.to_string())
}

impl Engine {
    /// The files that are not on the Mac as they are here, each with what it is here.
    fn only_here(&self, root: &Path) -> Result<BTreeSet<(String, String)>, EngineError> {
        let space = Directory::open(root).map_err(|error| unread(&error))?;
        let (base, listing) = phone::holds(&space, root).map_err(|error| unread(&error))?;
        let places = Places(&base.places);
        let changed = changed_files(&space, &base, &listing);
        let changed = changed
            .into_iter()
            .map(|file| (places.of_known(&file.path), file.hash.unwrap_or_default()));
        let stay = listing
            .left
            .iter()
            .map(|out| (out.path.clone(), out.reason.clone()));
        let held = store::held(root).noted("sync", "held-unreadable");
        let choose = held
            .unwrap_or_default()
            .into_iter()
            .map(|held| (held.path, String::new()));
        Ok(changed
            .chain(stay)
            .chain(choose)
            .chain(self.notes_only_here(root))
            .filter(|(path, _)| path != MARKER)
            .collect())
    }

    /// What would be lost if the author space left the phone now.
    ///
    /// # Errors
    /// When this is not a phone with a space open, or its files cannot be read.
    pub fn leaving(&self) -> Result<Leaving, EngineError> {
        let root = self.phone_root()?;
        let here = self.only_here(&root)?;
        let versions: Vec<String> = store::unsent(&root).into_iter().map(|one| one.id).collect();
        let lists = [
            store::ai_queue(&root),
            store::tree_drafts(&root),
            store::phone_file(&root, store::RECORDS),
            store::tree_records(&root),
        ];
        let all = serde_json::to_vec(&(&here, &versions, lists.each_ref().map(|list| hash(list))))
            .map_err(|error| EngineError::Io(error.to_string()))?;
        let files: BTreeSet<String> = here.into_iter().map(|(path, _)| path).collect();
        let [requests, drafts, records, trees] = lists.each_ref().map(|list| listed(list));
        Ok(Leaving {
            files: files.into_iter().collect(),
            versions: count(versions.len()),
            requests,
            drafts,
            records: records.saturating_add(trees),
            stamp: hash(&all),
        })
    }

    /// Takes the author space off the phone and leaves an empty one in its place, when what is only on the phone is still what she was
    /// told (`stamp`, of [`Leaving`]). The engine has no space open afterwards: what was on its way writes nothing in the new one.
    ///
    /// # Errors
    /// When this is not a phone with a space open, or the folder cannot be changed; then the space is as it was, and open.
    pub fn start_over(&self, stamp: &str) -> Result<StartedOver, EngineError> {
        let root = self.phone_root()?;
        let Some(_quiet) = self.phone_is_quiet() else {
            return Ok(StartedOver::Busy);
        };
        if self.leaving()?.stamp != stamp {
            return Ok(StartedOver::Changed);
        }
        self.close_space();
        match store::start_over(&root) {
            // What cannot be deleted now is deleted when a space is opened here again.
            Ok(()) => {
                store::clear_aside(&root).noted("space", "old-copy-not-deleted");
                Ok(StartedOver::Done)
            }
            Err(error) => {
                self.open_space(&root);
                Err(EngineError::SaveFailed(error.to_string()))
            }
        }
    }
}
