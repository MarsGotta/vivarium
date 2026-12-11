//! Saved proposals for roots and the work's state, and their decision journal.

use std::{
    collections::BTreeMap,
    io,
    path::{Path, PathBuf},
};

use serde::{Deserialize, Serialize};
use vivarium_core::{add_practice_entry, field, new_practice_log, quoted_body_range, split};

use super::{WHERE_WE_ARE, agent_root};
use crate::ai::close::{Change, PlanProposal};
use crate::comments::CommentAuthor;
use crate::error::EngineError;
use crate::payload::{CloseDecision, CloseKind, CloseProposal, CloseStatus, RootType, VoiceChange};
use crate::store::{self, Action, Decision, Directory, Store, review::Sidecar};
use crate::voice;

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
}

impl Record {
    pub(crate) fn read(work: &Directory, branch: &str) -> io::Result<Self> {
        let file = store::review::sidecar(work, &work.path().join(branch), "close")?;
        let data = file.decode()?;
        Ok(Self { file, data })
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
                    std::iter::once(PathBuf::from(&item.target))
                        .chain(super::undo::kept(work, &item.id))
                }),
        );
        paths
    }

    pub(crate) fn prepare(&mut self, store: &mut Store) -> Result<(), EngineError> {
        self.initialize()?.prepared = true;
        self.save(store)
    }

    pub(crate) fn propose(
        &mut self,
        store: &mut Store,
        work: &Directory,
        mut change: Change,
        types: &[RootType],
    ) -> Result<String, EngineError> {
        if self.prepared() {
            return Err(invalid());
        }
        if change.path == WHERE_WE_ARE {
            change.quote = change.quote.trim().to_owned();
            change.replacement = change.replacement.trim().to_owned();
        }
        // A retried MCP request has the same receipt and leaves one card.
        if let Some(prior) = self.proposals().unwrap_or_default().iter().find(|prior| {
            prior.target == change.path
                && prior.quote == change.quote
                && prior.replacement == change.replacement
        }) {
            return Ok(prior.id.clone());
        }
        let (proposal, target) = proposal(work, change, types)?;
        let id = proposal.id.clone();
        let data = self.initialize()?;
        data.targets.insert(id.clone(), target);
        data.proposals.push(proposal);
        self.save(store)?;
        Ok(id)
    }

    /// Keeps a change to the plan of the part's episode, quoting an exact passage of its body, with
    /// what is still left to decide.
    pub(crate) fn propose_plan(
        &mut self,
        store: &mut Store,
        work: &Directory,
        plan: &str,
        change: PlanProposal,
    ) -> Result<String, EngineError> {
        if self.prepared() {
            return Err(invalid());
        }
        let source = read_plan(work, plan)?;
        let (question, range) = plan_change(&source, &change)?;
        let PlanProposal {
            quote, replacement, ..
        } = change;
        if let Some(prior) = self.prior(plan, &quote, &replacement) {
            return Ok(prior);
        }
        let body = split(&source).body;
        let at = range.start - (source.len() - body.len());
        let (section, target) = section_target(body, at);
        let id = crate::random::uuid()?;
        let data = self.initialize()?;
        data.targets.insert(id.clone(), target);
        data.proposals.push(CloseProposal {
            id: id.clone(),
            target: plan.to_owned(),
            title: None,
            root_type: None,
            section,
            quote,
            replacement,
            edited: None,
            status: CloseStatus::Pending,
            voice: None,
            kind: CloseKind::Plan,
            note: Some(question),
        });
        self.save(store)?;
        Ok(id)
    }

    /// Keeps one dated entry for the practice log of the author space, to be added when the author
    /// accepts it. `log` is the log's path in the space and `title` its heading when it is new.
    pub(crate) fn propose_practice(
        &mut self,
        store: &mut Store,
        log: &str,
        title: &str,
        entry: &str,
    ) -> Result<String, EngineError> {
        if self.prepared() {
            return Err(invalid());
        }
        let entry = entry.trim();
        if entry.is_empty() || entry.chars().count() > 1_200 {
            return Err(EngineError::Invalid(
                "a practice entry is a short note of what the part showed".to_owned(),
            ));
        }
        if let Some(prior) = self.prior(log, "", entry) {
            return Ok(prior);
        }
        let id = crate::random::uuid()?;
        self.initialize()?.proposals.push(CloseProposal {
            id: id.clone(),
            target: log.to_owned(),
            title: None,
            root_type: None,
            section: Some(title.to_owned()),
            quote: String::new(),
            replacement: entry.to_owned(),
            edited: None,
            status: CloseStatus::Pending,
            voice: None,
            kind: CloseKind::Practice,
            note: None,
        });
        self.save(store)?;
        Ok(id)
    }

    /// Whether `id` is an accepted proposal of the work that can open again.
    pub(crate) fn can_reopen(&self, id: &str) -> Result<(), EngineError> {
        let data = self.data.as_ref().ok_or_else(invalid)?;
        data.proposals
            .iter()
            .any(|item| {
                item.id == id && item.status == CloseStatus::Accepted && item.voice.is_none()
            })
            .then_some(())
            .ok_or_else(invalid)
    }

    /// Opens an accepted proposal again after its acceptance was taken back, under the next revision of its id.
    pub(crate) fn reopen(&mut self, store: &mut Store, id: &str) -> Result<String, EngineError> {
        let data = self.data_mut()?;
        let proposal = data
            .proposals
            .iter_mut()
            .find(|item| {
                item.id == id && item.status == CloseStatus::Accepted && item.voice.is_none()
            })
            .ok_or_else(invalid)?;
        let next = super::undo::next_id(id);
        proposal.id.clone_from(&next);
        proposal.status = CloseStatus::Pending;
        proposal.edited = None;
        if let Some(target) = data.targets.remove(id) {
            data.targets.insert(next.clone(), target);
        }
        self.save(store)?;
        Ok(next)
    }

    /// Keeps a voice change the agent proposes, quoting a passage of the branch's body.
    pub(crate) fn propose_voice(
        &mut self,
        store: &mut Store,
        work: &Directory,
        branch: &str,
        text: &str,
        quote: &str,
        change: VoiceChange,
    ) -> Result<String, EngineError> {
        if self.prepared() {
            return Err(invalid());
        }
        let text = text.split_whitespace().collect::<Vec<_>>().join(" ");
        let source = String::from_utf8(work.read(Path::new(branch))?).map_err(io::Error::other)?;
        if text.is_empty() || !quotes_exactly(split(&source).body, quote, change.cut.as_deref()) {
            return Err(EngineError::Invalid(
                "a voice proposal needs a text and an exact quote of the part".to_owned(),
            ));
        }
        let target = voice::target(change.toward, &change.kind)
            .to_string_lossy()
            .into_owned();
        if let Some(prior) = self.prior(&target, quote, &text) {
            return Ok(prior);
        }
        let proposal = voice_proposal(crate::random::uuid()?, target, quote, text, change);
        let id = proposal.id.clone();
        self.initialize()?.proposals.push(proposal);
        self.save(store)?;
        Ok(id)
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

    pub(crate) fn decide(
        &mut self,
        store: &mut Store,
        work: &Directory,
        branch: &str,
        id: &str,
        choice: CloseDecision,
        at: String,
    ) -> Result<(), EngineError> {
        self.recover(store, work, branch)?;
        let proposal = self.pending(id)?;
        let write = match &choice {
            CloseDecision::Accept { edited } => {
                let target = self.data.as_ref().and_then(|data| data.targets.get(id));
                Some(accepted_write(
                    work,
                    proposal,
                    target,
                    edited.as_deref(),
                    &at,
                )?)
            }
            CloseDecision::Reject { .. } => None,
        };
        let proposal = proposal.clone();
        self.data_mut()?.deciding = Some(Deciding {
            id: id.to_owned(),
            at,
            choice,
            result: write.as_ref().map(|(text, _)| store::hash(text.as_bytes())),
        });
        self.save(store)?;
        if let Some((text, base)) = write {
            write_decided(store, work, &proposal, &text, base.as_deref())?;
        }
        self.complete(store, work, branch)
    }

    /// Reconcile an interrupted decision before displaying it or attempting another one.
    pub(crate) fn recover(
        &mut self,
        store: &mut Store,
        work: &Directory,
        branch: &str,
    ) -> Result<(), EngineError> {
        let Some(deciding) = self.data.as_ref().and_then(|data| data.deciding.as_ref()) else {
            return Ok(());
        };
        let written = if let Some(result) = &deciding.result {
            let proposal = self.pending(&deciding.id)?;
            match read_decided(work, proposal) {
                Ok(bytes) => store::hash(&bytes) == *result,
                Err(error) if error.kind() == io::ErrorKind::NotFound => false,
                Err(error) => return Err(error.into()),
            }
        } else {
            true
        };
        if written {
            self.complete(store, work, branch)
        } else {
            self.data_mut()?.deciding = None;
            self.save(store)
        }
    }

    fn complete(
        &mut self,
        store: &mut Store,
        work: &Directory,
        branch: &str,
    ) -> Result<(), EngineError> {
        let data = self.data_mut()?;
        let deciding = data.deciding.take().ok_or_else(invalid)?;
        let proposal = data
            .proposals
            .iter_mut()
            .find(|item| item.id == deciding.id)
            .ok_or_else(invalid)?;
        let action = logged_action(proposal, &deciding.choice);
        let decision = Decision {
            date: &deciding.at,
            branch,
            action,
        };
        store.append_review_decision(work.path(), &decision, &proposal.id)?;
        if let (CloseDecision::Accept { edited }, Some(change)) =
            (&deciding.choice, &proposal.voice)
        {
            let text = edited.as_deref().unwrap_or(&proposal.replacement);
            voice::log_accepted(
                store,
                work,
                change,
                text,
                &deciding.at[..10.min(deciding.at.len())],
            )?;
        }
        match deciding.choice {
            CloseDecision::Accept { edited } => {
                proposal.edited = edited.filter(|text| *text != proposal.replacement);
                proposal.status = CloseStatus::Accepted;
            }
            CloseDecision::Reject { .. } => proposal.status = CloseStatus::Rejected,
        }
        self.save(store)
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

/// The open question of a plan proposal, and where its quote is in the plan: or why it cannot stand.
fn plan_change(
    source: &str,
    change: &PlanProposal,
) -> Result<(String, std::ops::Range<usize>), EngineError> {
    let question = change
        .question
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ");
    let range = quoted_body_range(source, &change.quote, false).ok_or_else(invalid)?;
    if question.is_empty()
        || change.quote == change.replacement
        || change.replacement.trim().is_empty()
    {
        return Err(invalid());
    }
    Ok((question, range))
}

/// What the file a proposal writes holds now: the voice's, the practice log's or the work's own.
fn read_decided(work: &Directory, proposal: &CloseProposal) -> io::Result<Vec<u8>> {
    match (&proposal.voice, proposal.kind) {
        (Some(change), _) => voice::read_target(work, change),
        (None, CloseKind::Practice) => voice::space_of(work)?.read(Path::new(&proposal.target)),
        (None, _) => work.read(Path::new(&proposal.target)),
    }
}

fn voice_proposal(
    id: String,
    target: String,
    quote: &str,
    replacement: String,
    change: VoiceChange,
) -> CloseProposal {
    CloseProposal {
        id,
        target,
        title: None,
        root_type: None,
        section: None,
        quote: quote.to_owned(),
        replacement,
        edited: None,
        status: CloseStatus::Pending,
        voice: Some(change),
        kind: CloseKind::Root,
        note: None,
    }
}

/// Whether the quote is in the body exactly, and the part to cut, when there is one, is in the quote.
fn quotes_exactly(body: &str, quote: &str, cut: Option<&str>) -> bool {
    !quote.trim().is_empty()
        && body.contains(quote)
        && cut.is_none_or(|cut| !cut.is_empty() && quote.contains(cut))
}

/// What accepting a proposal would write, and the hash of what the file holds now.
fn accepted_write(
    work: &Directory,
    proposal: &CloseProposal,
    target: Option<&Target>,
    edited: Option<&str>,
    at: &str,
) -> Result<(String, Option<String>), EngineError> {
    let day = at.get(..10).unwrap_or(at);
    match (&proposal.voice, proposal.kind) {
        (Some(change), _) => {
            voice::accepted(&voice::space_of(work)?, proposal, change, edited, day)
        }
        (None, CloseKind::Practice) => accepted_practice(work, proposal, edited, day),
        (None, _) => accepted_text(work, proposal, target, edited).map(|(text, base)| {
            if proposal.kind != CloseKind::Root || !proposal.target.starts_with("roots/") {
                (text, base)
            } else {
                (super::stamp_verified(&text, at), base)
            }
        }),
    }
}

/// Writes an accepted proposal through the store: into the voice, or into the work.
fn write_decided(
    store: &mut Store,
    work: &Directory,
    proposal: &CloseProposal,
    text: &str,
    base: Option<&str>,
) -> Result<(), EngineError> {
    if let Some(change) = &proposal.voice {
        return voice::write_accepted(store, work, change, text, base);
    }
    if proposal.kind == CloseKind::Practice {
        return write_practice(store, work, proposal, text, base);
    }
    keep_pre_image(store, work, proposal, text, base);
    Ok(store.write_proposal(work, Path::new(&proposal.target), text.as_bytes(), base)?)
}

/// Writes an accepted entry of the practice log into the author space.
fn write_practice(
    store: &mut Store,
    work: &Directory,
    proposal: &CloseProposal,
    text: &str,
    base: Option<&str>,
) -> Result<(), EngineError> {
    let space = voice::space_of(work)?;
    let path = Path::new(&proposal.target);
    match base {
        Some(base) => store.write_in(&space, path, text.as_bytes(), base)?,
        None => store.create_inside(&space, path, text.as_bytes(), true)?,
    }
    Ok(())
}

/// Keeps what the file holds now, so that the acceptance can be taken back. Without a pre-image the
/// acceptance stands; it just cannot be taken back.
fn keep_pre_image(
    store: &mut Store,
    work: &Directory,
    proposal: &CloseProposal,
    text: &str,
    base: Option<&str>,
) {
    let Some(base) = base else {
        return;
    };
    let Ok(before) = work.read(Path::new(&proposal.target)) else {
        return;
    };
    let Ok(before) = String::from_utf8(before) else {
        return;
    };
    if store::hash(before.as_bytes()) == base {
        drop(super::undo::keep(
            store,
            work,
            &proposal.id,
            &proposal.target,
            &before,
            &store::hash(text.as_bytes()),
        ));
    }
}

fn logged_action<'a>(proposal: &'a CloseProposal, choice: &'a CloseDecision) -> Action<'a> {
    match choice {
        CloseDecision::Accept { edited } => Action::AcceptClose {
            proposal_id: &proposal.id,
            target: &proposal.target,
            quote: &proposal.quote,
            proposal: edited.as_deref().unwrap_or(&proposal.replacement),
            original_proposal: edited
                .as_ref()
                .filter(|text| **text != proposal.replacement)
                .map(|_| proposal.replacement.as_str()),
            edited: edited
                .as_ref()
                .is_some_and(|text| *text != proposal.replacement),
            proposed_by: CommentAuthor::Ai,
            provider: "claude",
            decided_by: CommentAuthor::Author,
        },
        CloseDecision::Reject { reason } => Action::RejectClose {
            proposal_id: &proposal.id,
            target: &proposal.target,
            quote: &proposal.quote,
            proposal: &proposal.replacement,
            proposed_by: CommentAuthor::Ai,
            provider: "claude",
            decided_by: CommentAuthor::Author,
            reason: reason.as_deref().filter(|reason| !reason.trim().is_empty()),
        },
    }
}

fn proposal(
    work: &Directory,
    change: Change,
    types: &[RootType],
) -> Result<(CloseProposal, Target), EngineError> {
    let source = source(work, &change.path, false)?;
    let text = source.as_deref().unwrap_or_default();
    let parts = split(text);
    let is_root = change.path != WHERE_WE_ARE;
    let Change {
        quote, replacement, ..
    } = change;
    let range = quoted_body_range(text, &quote, !is_root).ok_or_else(invalid)?;
    if quote == replacement || replacement.trim().is_empty() {
        return Err(invalid());
    }
    let at = range.start - (text.len() - parts.body.len());
    let title = is_root.then(|| field(parts.front, "title").unwrap_or_else(|| change.path.clone()));
    let root_type = field(parts.front, "type")
        .and_then(|name| types.iter().find(|kind| kind.id == name))
        .map(|kind| kind.label.clone());
    let (section, target) = match (is_root, source.is_some()) {
        (true, _) => section_target(parts.body, at),
        (false, true) => (None, Target::State),
        (false, false) => (None, Target::Missing),
    };
    Ok((
        CloseProposal {
            id: crate::random::uuid()?,
            target: change.path,
            title,
            root_type,
            section,
            quote,
            replacement,
            edited: None,
            status: CloseStatus::Pending,
            voice: None,
            kind: CloseKind::Root,
            note: None,
        },
        target,
    ))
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

fn accepted_text(
    work: &Directory,
    proposal: &CloseProposal,
    target: Option<&Target>,
    edited: Option<&str>,
) -> Result<(String, Option<String>), EngineError> {
    let current =
        source(work, &proposal.target, proposal.kind == CloseKind::Plan).map_err(|error| {
            match error {
                EngineError::Invalid(_) | EngineError::NotFound(_) => {
                    EngineError::ExternalEditConflict
                }
                other => other,
            }
        })?;
    let replacement = edited.unwrap_or(&proposal.replacement);
    let Some(mut source) = current else {
        return if target == Some(&Target::Missing) {
            Ok((format!("---\ntype: State\n---\n\n{replacement}\n"), None))
        } else {
            Err(EngineError::ExternalEditConflict)
        };
    };
    let base = store::hash(source.as_bytes());
    let state = proposal.target == WHERE_WE_ARE;
    let range = quoted_body_range(&source, &proposal.quote, state)
        .ok_or(EngineError::ExternalEditConflict)?;
    let body = split(&source).body;
    let actual = if state {
        Target::State
    } else {
        section_target(body, range.start - (source.len() - body.len())).1
    };
    if Some(&actual) != target {
        return Err(EngineError::ExternalEditConflict);
    }
    source.replace_range(range, replacement);
    Ok((source, Some(base)))
}

/// What the practice log would hold with this entry, and the hash of what it holds now.
fn accepted_practice(
    work: &Directory,
    proposal: &CloseProposal,
    edited: Option<&str>,
    day: &str,
) -> Result<(String, Option<String>), EngineError> {
    let space = voice::space_of(work)?;
    let current = match space.read(Path::new(&proposal.target)) {
        Ok(bytes) => Some(bytes),
        Err(error) if error.kind() == io::ErrorKind::NotFound => None,
        Err(error) => return Err(error.into()),
    };
    let source = match &current {
        Some(bytes) => String::from_utf8(bytes.clone()).map_err(io::Error::other)?,
        None => new_practice_log(proposal.section.as_deref().unwrap_or("Practice log")),
    };
    let entry = edited.unwrap_or(&proposal.replacement);
    Ok((
        add_practice_entry(&source, day, entry),
        current.as_deref().map(store::hash),
    ))
}

fn new_close() -> io::Result<Proposals> {
    Ok(Proposals {
        id: crate::random::uuid()?,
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
    use super::{CloseKind, CloseProposal, CloseStatus, Directory, accepted_write, section_target};

    fn proposal(kind: CloseKind, target: &str) -> CloseProposal {
        CloseProposal {
            id: "p".to_owned(),
            target: target.to_owned(),
            title: None,
            root_type: None,
            section: None,
            quote: "Hola mundo.".to_owned(),
            replacement: "Hola faro.".to_owned(),
            edited: None,
            status: CloseStatus::Pending,
            voice: None,
            kind,
            note: None,
        }
    }

    /// The `verified:` stamp says the author confirmed a root; it is never written to a plan.
    #[test]
    fn accepting_a_plan_change_does_not_stamp_verified() -> Result<(), Box<dyn std::error::Error>> {
        let folder = tempfile::tempdir()?;
        let source = "---\ntype: Episode\ntitle: Uno\n---\n\nHola mundo.\n";
        std::fs::write(folder.path().join("episode.md"), source)?;
        let work = Directory::open(folder.path())?;
        let body = super::split(source).body;
        let at = source
            .find("Hola mundo.")
            .map_or(0, |start| start - (source.len() - body.len()));
        let target = section_target(body, at).1;
        let (text, _) = accepted_write(
            &work,
            &proposal(CloseKind::Plan, "episode.md"),
            Some(&target),
            None,
            "2026-12-11T10:00:00Z",
        )?;
        assert_eq!(text, "---\ntype: Episode\ntitle: Uno\n---\n\nHola faro.\n");
        Ok(())
    }
}
