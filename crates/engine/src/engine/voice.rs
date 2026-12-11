use std::path::Path;

use vivarium_core::{Passage, field, split};

use super::{Engine, lock};
use crate::ai;
use crate::error::EngineError;
use crate::payload::{VoiceChange, VoiceToward, VoiceView};
use crate::tree::{self, Node};
use crate::{store, voice};

/// Which of the two voices the author edits by hand.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum VoicePart {
    /// How the author writes today.
    Current,
    /// What the author declares for the ideal voice.
    Ideal,
}

impl Engine {
    /// Reads the author's voice from the author space.
    ///
    /// # Errors
    /// When the app was not launched on a space or the voice files cannot be read.
    pub fn voice(&self) -> Result<VoiceView, EngineError> {
        let mut state = lock(&self.state);
        let root = state.root()?.to_path_buf();
        voice::view(&root, &mut state.store, &self.voice_kind)
    }

    /// Turns "Polish my voice" on or off.
    ///
    /// # Errors
    /// When the space's settings cannot be read or written.
    pub fn set_voice_polish(&self, polish: bool) -> Result<bool, EngineError> {
        let mut state = lock(&self.state);
        let root = state.root()?.to_path_buf();
        voice::polish(&root, &mut state.store, Some(polish))
    }

    /// Adds a passage of a branch to the ideal voice, with its work and the day, through the store.
    ///
    /// # Errors
    /// When the work or branch is not there, the passage is empty or the voice cannot be written.
    pub fn mark_voice(
        &self,
        work_id: &str,
        branch_id: &str,
        quote: &str,
    ) -> Result<(), EngineError> {
        let mut state = lock(&self.state);
        let work = state.work(work_id)?;
        let root = state.root()?.to_path_buf();
        let (title, place) = self.origin(&work, work_id, branch_id)?;
        let passage = Passage {
            text: quote.trim().to_owned(),
            work: title,
            place,
            date: self.today(),
        };
        voice::mark(&mut state.store, &root, &self.voice_kind, &passage)
    }

    /// Replaces the traits of the current voice, or what is declared for the ideal one.
    ///
    /// # Errors
    /// When the voice cannot be written.
    pub fn edit_voice(&self, part: VoicePart, text: &str) -> Result<(), EngineError> {
        let mut state = lock(&self.state);
        let root = state.root()?.to_path_buf();
        let date = self.today();
        match part {
            VoicePart::Current => {
                voice::edit_current(&mut state.store, &root, &self.voice_kind, text, &date)
            }
            VoicePart::Ideal => {
                voice::edit_declared(&mut state.store, &root, &self.voice_kind, text, &date)
            }
        }
    }

    fn today(&self) -> String {
        (self.now)().chars().take(10).collect()
    }

    /// The work's title and where the branch sits in it, as the kit's compact labels give it.
    fn origin(
        &self,
        work: &Path,
        work_id: &str,
        branch_id: &str,
    ) -> Result<(String, String), EngineError> {
        let source = std::fs::read_to_string(work.join("index.md")).unwrap_or_default();
        let title = field(split(&source).front, "title").unwrap_or_else(|| work_id.to_owned());
        let nodes = tree::scan(work, &self.kit);
        let node = nodes
            .iter()
            .position(|node| node.id == branch_id)
            .ok_or_else(|| EngineError::NotFound(branch_id.to_owned()))?;
        Ok((title, place(&nodes, node)))
    }

    pub(super) fn close_voice_writer(
        &self,
        work: &store::Directory,
        branch: String,
    ) -> ai::close::VoiceWriter {
        let weak = std::sync::Arc::downgrade(&self.state);
        let this = self.clone();
        let work_path = work.path().to_path_buf();
        Box::new(move |work, proposal| {
            let state = weak.upgrade().ok_or_else(missing)?;
            let mut state = lock(&state);
            let _files = store::review::lock_at(work)?;
            if !work.is_current() {
                return Err(missing());
            }
            this.propose_voice_change(&mut state, work, &work_path, &branch, proposal)
        })
    }

    fn propose_voice_change(
        &self,
        state: &mut super::State,
        work: &store::Directory,
        work_path: &Path,
        branch: &str,
        proposal: ai::close::VoiceProposal,
    ) -> Result<String, EngineError> {
        let root = state.root()?.to_path_buf();
        let toward = match proposal.toward {
            ai::close::Toward::Current => VoiceToward::Current,
            ai::close::Toward::Ideal => VoiceToward::Ideal,
        };
        let kind = &self.voice_kind;
        let known = voice::view(&root, &mut state.store, kind)?;
        check_proposal(&known, toward, &proposal.text)?;
        let (title, place) = self.origin(work_path, &work_id(work_path), branch)?;
        let change = VoiceChange {
            toward,
            kind: kind.id.clone(),
            kind_name: kind.name.clone(),
            cut: proposal.cut,
            work: title,
            place,
        };
        crate::roots::proposals::Record::read(work, branch)?.propose_voice(
            &mut state.store,
            work,
            branch,
            &proposal.text,
            &proposal.quote,
            change,
        )
    }

    pub(super) fn close_voice_reader(&self) -> ai::close::VoiceReader {
        let weak = std::sync::Arc::downgrade(&self.state);
        let kind = self.voice_kind.clone();
        Box::new(move |_work| {
            let state = weak.upgrade().ok_or_else(missing)?;
            let mut state = lock(&state);
            let root = state.root()?.to_path_buf();
            voice::describe(&root, &mut state.store, &kind)
        })
    }
}

fn work_id(work: &Path) -> String {
    crate::space::folder_name(work)
}

fn place(nodes: &[Node], index: usize) -> String {
    let mut trail = vec![&nodes[index]];
    let mut at = nodes[index].parent;
    while let Some(parent) = at {
        trail.push(&nodes[parent]);
        at = nodes[parent].parent;
    }
    trail.reverse();
    trail
        .iter()
        .map(|node| node.level.compact_label_for(node.number))
        .collect::<Vec<_>>()
        .join(" · ")
}

fn missing() -> EngineError {
    EngineError::Invalid("the published branch or its close is no longer available".to_owned())
}

/// Why a proposal to the voice is refused before it is recorded, if it is.
fn check_proposal(known: &VoiceView, toward: VoiceToward, text: &str) -> Result<(), EngineError> {
    let refuse = |why: &str| Err(EngineError::Invalid(why.to_owned()));
    if known.blocked {
        return refuse("a work already uses the folder name of the voice");
    }
    if toward == VoiceToward::Ideal && !known.polish {
        return refuse("polish is off, so nothing is proposed toward the ideal voice");
    }
    let repeated = known
        .kinds
        .iter()
        .any(|seen| seen.traits.iter().any(|item| *item == text.trim()));
    if toward == VoiceToward::Current && repeated {
        return refuse("that trait is already in the current voice");
    }
    Ok(())
}
