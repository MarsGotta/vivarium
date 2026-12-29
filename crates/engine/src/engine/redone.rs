//! What happens beside a save when the author changes text she had given for good: an approved part
//! goes back to being written and says why, unless she only put a misspelt word right; a published one has
//! what was redone noted.

use crate::trouble_log::Heeded;
use std::path::Path;

use vivarium_core::{Status, changed_prose, corrected_words, split};

use super::outside_files::{self, OutsidePassage};
use super::{Engine, Open, State, lock};
use crate::error::EngineError;
use crate::language::{Speller, SpellingParagraph};
use crate::payload::{BranchStatus, SaveReceipt};
use crate::publication::StateReceipt;
use crate::rewrites::{self, Redone};
use crate::store::{self, Directory, Store};
use crate::{deliveries, tree};

/// How many versions of a part are looked through for the text she approved.
const LOOKED: usize = 200;

impl Engine {
    /// Hands over the Mac's spelling checker, which tells a misspelt word put right from another change.
    pub fn set_speller(&self, speller: Speller) {
        drop(self.speller.set(speller));
    }

    /// Follows up a save of the open branch whose text changed from `held`: what was redone in a published
    /// part is noted. Says whether the part is one she had approved, whose state is still to be settled.
    pub(super) fn after_redoing(&self, state: &mut State, work: &Path, held: &str) -> bool {
        let today = self.today();
        let day = today.get(..10).unwrap_or(&today);
        let State { open, store, .. } = state;
        let Some(open) = open.as_mut().filter(|open| open.unlocked) else {
            return false;
        };
        if split(held).body == open.document.body() {
            return false;
        }
        if let Some(from) = open.redone_from.clone() {
            self.note_redone(store, work, open, day, &from);
            return false;
        }
        open.approved_from.is_some()
    }

    /// The receipt of a save with the state the part she had approved has after it. The text is saved whatever comes of its
    /// state: one that cannot be written is settled with the next save.
    pub(super) fn settled(
        &self,
        mut receipt: SaveReceipt,
        work_id: &str,
        branch_id: &str,
    ) -> SaveReceipt {
        if let Ok(Some(settled)) = self.settle_approval(work_id, branch_id) {
            receipt.revision = settled.revision;
            receipt.status = Some(settled.status);
        }
        receipt
    }

    /// Settles what the open part she had approved is after a save: a draft when its text is another, and
    /// approved while it is the one she approved or only has its misspelt words put right. None when its state
    /// stays as it was. The checker is asked with nothing held: it answers from the app's main thread.
    ///
    /// # Errors
    /// When the part's state cannot be written. The text is already saved.
    fn settle_approval(
        &self,
        work_id: &str,
        branch_id: &str,
    ) -> Result<Option<StateReceipt>, EngineError> {
        let found = {
            let state = lock(&self.state);
            open_part(&state, work_id, branch_id).and_then(|open| {
                let approved = open.approved_from.clone()?;
                Some((
                    approved,
                    open.document.source().to_owned(),
                    open.hash.clone(),
                ))
            })
        };
        let Some((approved, now, hash)) = found else {
            return Ok(None);
        };
        let same = self.is_still_approved(work_id, &approved, &now);
        let today = self.today();
        let mut state = lock(&self.state);
        let _files = store::review::lock(&state.work(work_id)?)?;
        let State { open, store, .. } = &mut *state;
        let Some(open) = open.as_mut().filter(|open| {
            open.work_id == work_id && open.branch_id == branch_id && open.hash == hash
        }) else {
            return Ok(None);
        };
        settle(store, open, same, today.get(..10).unwrap_or(&today))
    }

    /// Whether `now` is the text she approved, or the same with its misspelt words put right.
    fn is_still_approved(&self, work_id: &str, approved: &str, now: &str) -> bool {
        corrected_words(approved, now).is_some_and(|words| {
            words.is_empty() || self.were_misspelt(work_id, &words).unwrap_or(false)
        })
    }

    /// Whether every word was misspelt and the one in its place is not. None with no checker to ask.
    fn were_misspelt(&self, work_id: &str, words: &[(String, String)]) -> Option<bool> {
        let speller = self.speller.get()?;
        let context = self.spelling_context(Some(work_id)).ok()?.asked();
        let asked = words
            .iter()
            .flat_map(|(was, is)| [was, is])
            .enumerate()
            .map(|(at, word)| SpellingParagraph {
                id: at.to_string(),
                text: word.clone(),
            })
            .collect();
        let answers = speller(&context, asked).ok()?;
        let wrong = |at: usize| {
            answers
                .iter()
                .any(|answer| answer.id == at.to_string() && !answer.ranges.is_empty())
        };
        Some((0..words.len()).all(|at| wrong(at * 2) && !wrong(at * 2 + 1)))
    }

    /// What changed in the open part since she approved it, paragraph by paragraph. None when no version keeps the text she
    /// approved.
    ///
    /// # Errors
    /// When the branch is not the open one.
    pub fn approved_changes(
        &self,
        work_id: &str,
        branch_id: &str,
    ) -> Result<Option<Vec<OutsidePassage>>, EngineError> {
        let state = lock(&self.state);
        let open = open_part(&state, work_id, branch_id)
            .ok_or_else(|| EngineError::NotFound(branch_id.to_owned()))?;
        let now = open.document.source().to_owned();
        let (path, kept) = (open.path.clone(), open.approved_from.clone());
        let root = state.root()?.to_path_buf();
        drop(state);
        let approved = kept.or_else(|| last_approved(&root, &path));
        Ok(approved.map(|approved| {
            changed_prose(&approved, &now)
                .into_iter()
                .map(|passage| outside_files::shown(passage, str::to_owned))
                .collect()
        }))
    }

    /// The note is a courtesy beside the save: a notebook that cannot be written stops nothing.
    fn note_redone(&self, store: &mut Store, work: &Path, open: &Open, day: &str, from: &str) {
        let Some(keys) = crate::kit::decisions(self.kit_for(work)) else {
            return;
        };
        let Ok(folder) = Directory::open(work) else {
            return;
        };
        let nodes = tree::scan_open(&folder, &self.work_kit(work));
        let Some(at) = nodes.iter().position(|node| node.id == open.branch_id) else {
            return;
        };
        let name = tree::short_label(&nodes, at);
        let redone = Redone {
            about: &open.branch_id,
            name: &name,
            day,
            from,
            to: open.document.source(),
        };
        rewrites::record(store, &folder, &keys, &redone).noted("agent", "rewrite-not-recorded");
    }
}

fn open_part<'a>(state: &'a State, work_id: &str, branch_id: &str) -> Option<&'a Open> {
    state
        .open
        .as_ref()
        .filter(|open| open.work_id == work_id && open.branch_id == branch_id)
}

/// Writes the state that goes with the text: `same` says it is still the one she approved.
fn settle(
    store: &mut Store,
    open: &mut Open,
    same: bool,
    day: &str,
) -> Result<Option<StateReceipt>, EngineError> {
    let source = open.document.source();
    let marked = match open.status() {
        Some(Status::Approved | Status::Scheduled) if !same => deliveries::reopened(source, day),
        Some(Status::Draft) if same && deliveries::reopened_on(source).is_some() => {
            deliveries::approved(source)
        }
        _ => None,
    };
    let Some(marked) = marked else {
        return Ok(None);
    };
    let base = open.hash.clone();
    crate::publication::write_front(store, open, marked, &base).map(Some)
}

/// The last version of the part at `path` in which it was approved.
fn last_approved(root: &Path, path: &Path) -> Option<String> {
    store::list(root, path)?
        .into_iter()
        .take(LOOKED)
        .filter_map(|version| String::from_utf8(store::bytes_of(root, &version.id, path)?).ok())
        .find(|source| {
            let status = vivarium_core::read_branch_header(split(source).front)
                .and_then(|info| info.status)
                .map(super::branch_status);
            matches!(
                status,
                Some(BranchStatus::Approved | BranchStatus::Scheduled)
            )
        })
}
