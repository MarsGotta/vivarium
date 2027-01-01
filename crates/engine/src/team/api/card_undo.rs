//! Taking a card back: every change it made, or none. What each one wrote is looked at first, from the
//! last one made to the first, and the files are then written once, so that a change she made meanwhile
//! leaves the card and its files as they are and it can be tried again.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use crate::base::error::EngineError;
use crate::base::locks::lock;
use crate::base::who::CommentAuthor;
use crate::engine::{Engine, State};
use crate::roots;
use crate::store::{self, Action, Change, Decision, Directory, Moment};
use crate::team::api::proposed_changes::card_of;
use crate::team::proposals::{At, ChangeCard, DELIVERY, OUTLINE};

/// What a change wrote in one file: what the file must still hold, and what it held before.
struct Step {
    path: PathBuf,
    left: Left,
    held: Option<Vec<u8>>,
}

/// What a change left in a file, as it was kept: the bytes, or only their hash.
enum Left {
    Bytes(Option<Vec<u8>>),
    Hash(String),
}

impl Left {
    fn is(&self, now: Option<&[u8]>) -> bool {
        match self {
            Self::Bytes(left) => left.as_deref() == now,
            Self::Hash(left) => now.is_some_and(|now| store::hash(now) == *left),
        }
    }
}

impl Step {
    fn of(path: &Path, before: Option<&Vec<u8>>, after: Option<&Vec<u8>>) -> Self {
        Self {
            path: path.to_owned(),
            left: Left::Bytes(after.cloned()),
            held: before.cloned(),
        }
    }
}

/// What puts the files back as they were before the steps, the last one made first.
fn before_all(work: &Directory, steps: Vec<Step>) -> Result<Vec<Change>, EngineError> {
    let mut files: BTreeMap<PathBuf, Change> = BTreeMap::new();
    for step in steps {
        let file = files.entry(step.path).or_insert_with_key(|path| {
            let now = work.read(path).ok();
            Change {
                path: path.clone(),
                before: now.clone(),
                after: now,
                permissions: None,
            }
        });
        if !step.left.is(file.after.as_deref()) {
            return Err(EngineError::ExternalEditConflict);
        }
        file.after = step.held;
    }
    let changed = files.into_values().filter(|file| file.before != file.after);
    Ok(changed.collect())
}

/// What the change `at` of the card wrote: by the app's own token when it has one, or else the pre-image
/// the card kept of its file.
fn steps_of(
    state: &State,
    (work_id, work): (&str, &Directory),
    card: &ChangeCard,
    at: usize,
) -> Result<Vec<Step>, EngineError> {
    let token = card.items.get(at).and_then(|item| item.token.as_deref());
    let Some(token) = token else {
        let kept = roots::undo::pre_image(work, &card.undo_key(at))?;
        return Ok(vec![Step {
            path: PathBuf::from(kept.target),
            left: Left::Hash(kept.after),
            held: Some(kept.before.into_bytes()),
        }]);
    };
    if let Some(token) = token.strip_prefix(OUTLINE) {
        let written = state.outline_written(work_id, token)?.iter();
        return Ok(written
            .map(|file| Step::of(&file.path, file.before.as_ref(), file.after.as_ref()))
            .collect());
    }
    let written = state
        .journal
        .written(work, token.trim_start_matches(DELIVERY))?;
    Ok(written
        .iter()
        .map(|file| Step::of(&file.path, file.before.as_ref(), file.after.as_ref()))
        .collect())
}

impl Engine {
    /// Takes back every change of a card.
    pub(crate) fn undo_changes(
        &self,
        work_id: &str,
        work: &Directory,
        at: At<'_>,
    ) -> Result<(), EngineError> {
        let _one = lock(&self.applying);
        let card = card_of(work, at)?;
        if !card.can_reopen() {
            return Err(EngineError::Invalid(
                "the card cannot be taken back".to_owned(),
            ));
        }
        self.take_card_back(work_id, &card)?;
        self.on_card(work, at, |card| {
            card.reopen();
        })?;
        self.version(Moment::Now);
        self.refresh_mentions(work.path(), work_id);
        Ok(())
    }

    /// Writes back what every accepted change of the card wrote over, all at once, and then forgets how
    /// each was to be taken back.
    fn take_card_back(&self, work_id: &str, card: &ChangeCard) -> Result<(), EngineError> {
        let mut hold = self.hold(work_id)?;
        let (state, work) = hold.parts();
        let accepted: Vec<usize> = card.accepted().rev().collect();
        let mut steps = Vec::new();
        for &at in &accepted {
            steps.extend(steps_of(state, (work_id, work), card, at)?);
        }
        let changes = before_all(work, steps)?;
        state.write_files(work, &changes)?;
        for change in &changes {
            state.take_in(work, &change.path);
        }
        for at in accepted {
            self.forget_undo(state, work, card, at)?;
        }
        Ok(())
    }

    fn forget_undo(
        &self,
        state: &mut State,
        work: &Directory,
        card: &ChangeCard,
        at: usize,
    ) -> Result<(), EngineError> {
        let token = card.items.get(at).and_then(|item| item.token.as_deref());
        if let Some(token) = token {
            if token.starts_with(OUTLINE) {
                state.outline_undo = None;
            } else {
                state.journal.forget(token.trim_start_matches(DELIVERY));
            }
            return Ok(());
        }
        let key = card.undo_key(at);
        let target = roots::undo::spend(&mut state.store, work, &key)?;
        let date = (self.now)();
        let decision = Decision {
            date: &date,
            branch: &target,
            action: Action::UndoProposal {
                proposal_id: &key,
                target: &target,
                decided_by: CommentAuthor::Author,
            },
        };
        Ok(state.store.append_decision(work.path(), &decision)?)
    }
}
