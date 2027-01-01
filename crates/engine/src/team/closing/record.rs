//! The record a close keeps of its cards: what it holds, where its quotes stand and how it is read and saved.

mod accepting;
mod deciding;
mod proposing;
mod waiting;

pub(crate) use proposing::NewRoot;
pub(crate) use proposing::Place;
pub use waiting::ChatRootProposal;
pub use waiting::CloseRootProposal;
pub use waiting::RootProposals;
pub(crate) use waiting::declarations;

use std::collections::{BTreeMap, BTreeSet};
use std::io;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use vivarium_core::{field, split};

use crate::base::error::EngineError;
use crate::base::random;
use crate::roots::{WHERE_WE_ARE, agent_root, undo};
use crate::store::branch_records::BranchRecord;
use crate::store::decisions::CloseStatus;
use crate::store::layout::NOTEBOOK;
use crate::store::review::Sidecar;
use crate::store::{self, Directory, Store};
use crate::team::payload::{CloseDecision, CloseKind, CloseProposal};
use crate::tree::Locations;

#[derive(Serialize, Deserialize)]
pub(crate) struct Proposals {
    id: String,
    proposals: Vec<CloseProposal>,
    #[serde(default)]
    prepared: bool,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    targets: BTreeMap<String, Target>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    deciding: Option<Deciding>,
}

#[derive(PartialEq, Eq, Serialize, Deserialize)]
enum Target {
    Missing,
    /// A root that does not exist yet and that accepting the proposal creates.
    NewRoot,
    State,
    Root {
        section_hash: String,
        ordinal: usize,
        offset: usize,
    },
}

#[derive(Serialize, Deserialize)]
struct Deciding {
    id: String,
    at: String,
    choice: CloseDecision,
    /// The resulting file hash for an acceptance, or none for a rejection.
    result: Option<String>,
}

pub(crate) struct Record {
    file: Sidecar,
    data: Option<Proposals>,
    /// The part this close is for, as a branch of the work.
    branch: String,
}

impl Record {
    pub(crate) fn read(work: &Directory, branch: &str) -> io::Result<Self> {
        let at = work.path().join(branch);
        let file = store::review::sidecar(work, &at, BranchRecord::Close)?;
        let mut record = Self::of(branch, file)?;
        record.follow(work)?;
        Ok(record)
    }

    /// What a character moves is proposed for the part itself, named where it was then, and so is a change of plan where the
    /// part holds its own: they are read where the part is now. The moves are read only for a proposal that may name a part
    /// that moved, as the records of all the parts are read while she types.
    fn follow(&mut self, work: &Directory) -> io::Result<()> {
        let branch = &self.branch;
        let proposals = self.data.iter_mut().flat_map(|data| &mut data.proposals);
        let mut elsewhere = proposals
            .filter(|one| one.target != *branch && may_have_moved(work, one))
            .peekable();
        if elsewhere.peek().is_some() {
            let moves = Locations::read(work)?;
            for one in elsewhere.filter(|one| moves.current(&one.target) == branch) {
                one.target.clone_from(branch);
            }
        }
        Ok(())
    }

    /// The record kept in the work's `.vivarium/<folder>/` for a file: a part's close, or a decision's
    /// propagation.
    pub(crate) fn read_in(work: &Directory, branch: &str, folder: &str) -> io::Result<Self> {
        let at = PathBuf::from(format!(".vivarium/{folder}/{branch}.json"));
        Self::of(branch, store::review::read_sidecar(work, at)?)
    }

    fn of(branch: &str, file: Sidecar) -> io::Result<Self> {
        let data = file.decode()?;
        Ok(Self {
            file,
            data,
            branch: branch.to_owned(),
        })
    }

    pub(crate) fn proposals(&self) -> Option<&[CloseProposal]> {
        self.data.as_ref().map(|record| record.proposals.as_slice())
    }

    pub(crate) fn id(&self) -> Option<&str> {
        self.data.as_ref().map(|data| data.id.as_str())
    }

    pub(crate) fn prepared(&self) -> bool {
        self.data.as_ref().is_some_and(|data| data.prepared)
    }

    pub(crate) fn visible_proposals(&self, saved: bool) -> Vec<CloseProposal> {
        self.proposals()
            .unwrap_or_default()
            .iter()
            .filter(|item| !saved || item.status != CloseStatus::Pending)
            .cloned()
            .collect()
    }

    pub(crate) fn check_finish(&self, saved: bool) -> Result<(), EngineError> {
        if saved
            || (self.prepared()
                && self
                    .proposals()
                    .unwrap_or_default()
                    .iter()
                    .all(|item| item.status != CloseStatus::Pending))
        {
            return Ok(());
        }
        Err(EngineError::Invalid(
            "decide every close proposal before saving".to_owned(),
        ))
    }

    /// What a close's version holds: its record, the files its acceptances changed and the pre-images kept
    /// to take them back, which are plain files of the work like the rest.
    pub(crate) fn version_paths(&self, work: &Directory) -> Vec<PathBuf> {
        let mut paths = vec![self.file.relative().to_path_buf()];
        paths.extend(
            self.proposals()
                .unwrap_or_default()
                .iter()
                .filter(|item| {
                    item.status == CloseStatus::Accepted
                        && item.voice.is_none()
                        && item.kind != CloseKind::Practice
                })
                .flat_map(|item| {
                    std::iter::once(PathBuf::from(&item.target)).chain(undo::kept(work, &item.id))
                }),
        );
        paths
    }

    /// The proposals it holds now, to tell the ones a run adds.
    pub(crate) fn ids(&self) -> BTreeSet<String> {
        let proposals = self.proposals().unwrap_or_default();
        proposals.iter().map(|one| one.id.clone()).collect()
    }

    /// Names who proposed what a run added: everything that was not there `before` it.
    pub(crate) fn sign(&mut self, before: &BTreeSet<String>, by: &str) {
        let proposals = self.data.iter_mut().flat_map(|data| &mut data.proposals);
        for added in proposals.filter(|one| !before.contains(&one.id)) {
            added.by = Some(by.to_owned());
        }
    }

    pub(crate) fn prepare(&mut self, store: &mut Store) -> Result<(), EngineError> {
        self.initialize()?.prepared = true;
        self.save(store)
    }

    /// The card an earlier, identical request left, so that a retried request leaves one card.
    fn prior(&self, target: &str, quote: &str, replacement: &str) -> Option<String> {
        self.proposals()?
            .iter()
            .find(|prior| {
                prior.target == target && prior.quote == quote && prior.replacement == replacement
            })
            .map(|prior| prior.id.clone())
    }

    fn pending(&self, id: &str) -> Result<&CloseProposal, EngineError> {
        self.proposals()
            .unwrap_or_default()
            .iter()
            .find(|item| item.id == id && item.status == CloseStatus::Pending)
            .ok_or_else(invalid)
    }

    fn data_mut(&mut self) -> Result<&mut Proposals, EngineError> {
        self.data.as_mut().ok_or_else(invalid)
    }

    fn initialize(&mut self) -> Result<&mut Proposals, EngineError> {
        if self.data.is_none() {
            self.data = Some(new_close()?);
        }
        self.data_mut()
    }

    fn save(&mut self, store: &mut Store) -> Result<(), EngineError> {
        let data = self.data.as_ref().ok_or_else(invalid)?;
        self.file.save(store, data).map_err(EngineError::from)
    }
}

/// Whether what a proposal names may be its own part at an earlier place. A plan is nearly always the episode's, which is
/// still there: it is looked for with an opening that is not counted as a reading.
fn may_have_moved(work: &Directory, one: &CloseProposal) -> bool {
    match one.kind {
        CloseKind::Function => true,
        CloseKind::Plan => work.open_regular(Path::new(&one.target)).is_err(),
        _ => false,
    }
}

fn section_target(body: &str, at: usize) -> (Option<String>, Target) {
    let (section, ordinal, range) = vivarium_core::proposal_section(body, at);
    let offset = at - range.start;
    (
        section,
        Target::Root {
            section_hash: store::hash(&body.as_bytes()[range]),
            ordinal,
            offset,
        },
    )
}

fn read_plan(work: &Directory, plan: &str) -> Result<String, EngineError> {
    String::from_utf8(work.read(Path::new(plan))?).map_err(|error| io::Error::other(error).into())
}

fn source(work: &Directory, target: &str, plan: bool) -> Result<Option<String>, EngineError> {
    if plan {
        return read_plan(work, target).map(Some);
    }
    if target != WHERE_WE_ARE {
        return agent_root(work, target).map(Some).ok_or_else(invalid);
    }
    match work.read(Path::new(target)) {
        Ok(bytes) => {
            let source = String::from_utf8(bytes).map_err(io::Error::other)?;
            if field(split(&source).front, "type").as_deref() != Some("State") {
                return Err(invalid());
            }
            Ok(Some(source))
        }
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(None),
        Err(error) => Err(error.into()),
    }
}

/// Whether a proposal's target is a file the work keeps as a root or in its notebook, which a proposal
/// may make.
fn makes_a_root(target: &str) -> bool {
    target.starts_with("roots/") || target.starts_with(&format!("{}/", NOTEBOOK))
}

fn new_close() -> io::Result<Proposals> {
    Ok(Proposals {
        id: random::uuid()?,
        proposals: Vec::new(),
        prepared: false,
        targets: BTreeMap::new(),
        deciding: None,
    })
}

fn invalid() -> EngineError {
    EngineError::Invalid(
        "expected a pending proposal with an exact quote in a root or the work's state".to_owned(),
    )
}

#[cfg(test)]
mod tests {
    #[test]
    fn the_word_of_a_close_kind_is_the_one_its_record_holds() -> Result<(), serde_json::Error> {
        use crate::team::payload::CloseKind::Discovery;
        use crate::team::payload::CloseKind::Function;
        use crate::team::payload::CloseKind::Plan;
        use crate::team::payload::CloseKind::Practice;
        use crate::team::payload::CloseKind::Root;
        for kind in [Root, Plan, Practice, Function, Discovery] {
            assert_eq!(serde_json::to_value(kind)?, kind.word());
        }
        Ok(())
    }
}

mod discovered;
