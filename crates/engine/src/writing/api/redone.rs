//! What happens beside a save when the author changes text she had given for good: an approved part
//! goes back to being written and says why, unless she only put a misspelt word right; a published one has
//! what was redone noted.

use std::path::Path;

use vivarium_core::{Status, changed_prose, corrected_words, split};

use crate::base::error::EngineError;
use crate::base::trouble_log::Heeded;
use crate::engine::Engine;
use crate::kit;
use crate::language::SpellingParagraph;
use crate::notebook::rewrites::{self, Redone};
use crate::publishing::publication::{self, StateReceipt};
use crate::store::{self, Directory, Store};
use crate::tree::payload::BranchStatus;
use crate::tree::{self, nodes};
use crate::writing::open_part::Open;
use crate::writing::outside_files;
use crate::writing::payload::{OutsidePassage, SaveReceipt};

/// How many versions of a part are looked through for the text she approved.
const LOOKED: usize = 200;

impl Engine {
    /// Follows up a save of the open branch whose text changed from `held`: what was redone in a published
    /// part is noted. Says whether the part is one she had approved, whose state is still to be settled.
    pub(crate) fn after_redoing(
        &self,
        (open, store): (&Open, &mut Store),
        work: &Path,
        held: &str,
    ) -> bool {
        if !open.unlocked() || split(held).body == open.document().body() {
            return false;
        }
        let today = self.today();
        let day = today.get(..10).unwrap_or(&today);
        if let Some(from) = open.redone_from() {
            self.note_redone(store, work, open, day, from);
            return false;
        }
        open.approved_from().is_some()
    }

    /// The receipt of a save with the state the part she had approved has after it. The text is saved whatever comes of its
    /// state: one that cannot be written is settled with the next save.
    pub(crate) fn settled(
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
            let state = self.state();
            state.opened(work_id, branch_id).ok().and_then(|open| {
                Some((
                    open.approved_from()?.to_owned(),
                    open.document().source().to_owned(),
                    open.hash().to_owned(),
                ))
            })
        };
        let Some((approved, now, hash)) = found else {
            return Ok(None);
        };
        let same = self.is_still_approved(work_id, &approved, &now);
        let today = self.today();
        let mut state = self.state();
        let _files = store::review::lock(&state.work(work_id)?)?;
        match state.editing(work_id, branch_id) {
            Ok((open, store)) if open.hash() == hash => {
                settle(store, open, same, today.get(..10).unwrap_or(&today))
            }
            _ => Ok(None),
        }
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
        let context = self.spelling_context(Some(work_id)).ok()?;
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
        let state = self.state();
        let open = state
            .opened(work_id, branch_id)
            .map_err(|_| EngineError::NotFound(branch_id.to_owned()))?;
        let now = open.document().source().to_owned();
        let path = open.path().to_owned();
        let kept = open.approved_from().map(str::to_owned);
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
        let Some(keys) = kit::decisions(self.kit_for(work)) else {
            return;
        };
        let Ok(folder) = Directory::open(work) else {
            return;
        };
        let nodes = tree::scan_open(&folder, &self.work_kit(work));
        let Some(at) = nodes.iter().position(|node| node.id == open.branch_id()) else {
            return;
        };
        let name = tree::short_label(&nodes, at);
        let redone = Redone {
            about: open.branch_id(),
            name: &name,
            day,
            from,
            to: open.document().source(),
        };
        rewrites::record(store, &folder, &keys, &redone).noted("agent", "rewrite-not-recorded");
    }
}

/// Writes the state that goes with the text: `same` says it is still the one she approved.
fn settle(
    store: &mut Store,
    open: &mut Open,
    same: bool,
    day: &str,
) -> Result<Option<StateReceipt>, EngineError> {
    let source = open.document().source();
    let marked = match open.status() {
        Some(Status::Approved | Status::Scheduled) if !same => publication::reopened(source, day),
        Some(Status::Draft) if same && nodes::reopened_on(source).is_some() => {
            publication::approved(source, None)
        }
        _ => None,
    };
    let Some(marked) = marked else {
        return Ok(None);
    };
    let base = open.hash().to_owned();
    open.change_front(store, &base, |_| Some(marked))?;
    Ok(Some(publication::state_of(open)))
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
                .map(nodes::branch_status);
            matches!(
                status,
                Some(BranchStatus::Approved | BranchStatus::Scheduled)
            )
        })
}
