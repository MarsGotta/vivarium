//! Saved proposals for roots and the work's state, and their decision journal.

mod discovered;

use crate::trouble_log::Heeded;
use std::{
    collections::{BTreeMap, BTreeSet},
    io,
    path::{Path, PathBuf},
};

use serde::{Deserialize, Serialize};
use vivarium_core::{
    Move, RootHeader, add_practice_entry, field, new_practice_log, quoted_body_range, read_moves,
    same_name, split, with_moves,
};

use super::{WHERE_WE_ARE, agent_root};
use crate::ai::close::{Change, FunctionProposal, PlanProposal};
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

/// A root the AI proposes to create.
pub(crate) struct NewRoot<'a> {
    /// Where it goes in the work.
    pub(crate) path: &'a str,
    /// Its name and the label of its type.
    pub(crate) title: &'a str,
    pub(crate) type_label: &'a str,
    /// What the card says it is, in a line.
    pub(crate) summary: &'a str,
    /// The whole file.
    pub(crate) text: &'a str,
}

/// What a proposal for a place that still tells a replaced version needs to know of it.
pub(crate) struct Place<'a> {
    /// What the author calls the place.
    pub(crate) name: &'a str,
    /// The decision's retired phrases.
    pub(crate) phrases: &'a [String],
}

pub(crate) struct Record {
    file: Sidecar,
    data: Option<Proposals>,
    /// The part this close is for, as a branch of the work.
    branch: String,
}

impl Record {
    pub(crate) fn read(work: &Directory, branch: &str) -> io::Result<Self> {
        Self::read_in(work, branch, "close")
    }

    /// The record kept in the work's `.vivarium/<folder>/` for a file: a part's close, or a decision's
    /// propagation.
    pub(crate) fn read_in(work: &Directory, branch: &str, folder: &str) -> io::Result<Self> {
        let file = store::review::sidecar(work, &work.path().join(branch), folder)?;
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
                    std::iter::once(PathBuf::from(&item.target))
                        .chain(super::undo::kept(work, &item.id))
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

    /// Takes back a proposal of the run that is going on, which saw that it was wrong. Once the run has ended
    /// they are the author's to decide.
    pub(crate) fn withdraw(&mut self, store: &mut Store, id: &str) -> Result<String, EngineError> {
        let unknown = || {
            EngineError::Invalid("there is no waiting proposal of this run with that id".to_owned())
        };
        if self.prepared() || self.data.is_none() {
            return Err(unknown());
        }
        let data = self.data_mut()?;
        let at = data
            .proposals
            .iter()
            .position(|one| one.id == id && one.status == CloseStatus::Pending)
            .ok_or_else(unknown)?;
        data.proposals.remove(at);
        data.targets.remove(id);
        self.save(store)?;
        Ok(id.to_owned())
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
            found: None,
            by: None,
        });
        self.save(store)?;
        Ok(id)
    }

    /// Keeps a change to one place that still tells a version a decision replaced: the quote must tell
    /// a retired phrase, and the replacement must not. A root is proposed as a root; any other
    /// document of the work as an exact edit of its body, with the retired phrase as its note.
    pub(crate) fn propose_place(
        &mut self,
        store: &mut Store,
        work: &Directory,
        change: Change,
        types: &[RootType],
        place: &Place<'_>,
    ) -> Result<String, EngineError> {
        if self.prepared() {
            return Err(invalid());
        }
        let told = check_place_change(&change, place.phrases)?;
        if change.path.starts_with("roots/") {
            return self.propose(store, work, change, types);
        }
        let source = read_plan(work, &change.path)?;
        self.push_place(store, &source, change, (place.name, told))
    }

    /// Keeps a change to the body of a place that is not a root, quoting it exactly once.
    fn push_place(
        &mut self,
        store: &mut Store,
        source: &str,
        change: Change,
        (name, told): (&str, String),
    ) -> Result<String, EngineError> {
        let invalid_quote = || {
            EngineError::Invalid(
                "the quote is not in the body of that place exactly once".to_owned(),
            )
        };
        let range = quoted_body_range(source, &change.quote, false).ok_or_else(invalid_quote)?;
        if change.quote == change.replacement || change.replacement.trim().is_empty() {
            return Err(invalid());
        }
        if let Some(prior) = self.prior(&change.path, &change.quote, &change.replacement) {
            return Ok(prior);
        }
        let body = split(source).body;
        let at = range.start - (source.len() - body.len());
        let (section, target) = section_target(body, at);
        let id = crate::random::uuid()?;
        let data = self.initialize()?;
        data.targets.insert(id.clone(), target);
        data.proposals.push(CloseProposal {
            id: id.clone(),
            target: change.path,
            title: Some(name.to_owned()),
            root_type: None,
            section,
            quote: change.quote,
            replacement: change.replacement,
            edited: None,
            status: CloseStatus::Pending,
            voice: None,
            kind: CloseKind::Plan,
            note: Some(told),
            found: None,
            by: None,
        });
        self.save(store)?;
        Ok(id)
    }

    /// Keeps a root the work does not have yet, with its whole text, for the author to accept. Accepting
    /// creates the file; it never replaces one.
    pub(crate) fn propose_new_root(
        &mut self,
        store: &mut Store,
        work: &Directory,
        new: NewRoot<'_>,
    ) -> Result<String, EngineError> {
        if self.prepared() {
            return Err(invalid());
        }
        if work.read(Path::new(new.path)).is_ok() {
            return Err(EngineError::Invalid("that root already exists".to_owned()));
        }
        if let Some(prior) = self.prior(new.path, "", new.text) {
            return Ok(prior);
        }
        let id = crate::random::uuid()?;
        let data = self.initialize()?;
        data.targets.insert(id.clone(), Target::NewRoot);
        data.proposals.push(CloseProposal {
            id: id.clone(),
            target: new.path.to_owned(),
            title: Some(new.title.to_owned()),
            root_type: Some(new.type_label.to_owned()),
            section: None,
            quote: String::new(),
            replacement: new.text.to_owned(),
            edited: None,
            status: CloseStatus::Pending,
            voice: None,
            kind: CloseKind::Root,
            note: Some(new.summary.to_owned()),
            found: None,
            by: None,
        });
        self.save(store)?;
        Ok(id)
    }

    /// Starts a new round of proposals when every earlier one was decided, so that a decision can
    /// look for what still tells its old version once more. Returns whether a round can run.
    pub(crate) fn begin_round(&mut self, store: &mut Store) -> Result<bool, EngineError> {
        let pending = self
            .proposals()
            .unwrap_or_default()
            .iter()
            .any(|item| item.status == CloseStatus::Pending);
        if pending {
            return Ok(false);
        }
        self.data = Some(new_close()?);
        self.save(store)?;
        Ok(true)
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
            found: None,
            by: None,
        });
        self.save(store)?;
        Ok(id)
    }

    /// Keeps what one character moves in the part that is closing, to be written in the part's own
    /// front matter when the author accepts it. The character and the arc are resolved against the
    /// work's roots, and a proposal for a part the author is not closing is refused.
    pub(crate) fn propose_function(
        &mut self,
        store: &mut Store,
        work: &Directory,
        config: &crate::kit::FunctionsConfig,
        change: FunctionProposal,
    ) -> Result<String, EngineError> {
        if self.prepared() {
            return Err(invalid());
        }
        let entry = function_entry(work, config, &change)?;
        let branch = self.branch.clone();
        let line = entry.line();
        if let Some(prior) = self.prior(&branch, "", &line) {
            return Ok(prior);
        }
        let id = crate::random::uuid()?;
        self.initialize()?.proposals.push(CloseProposal {
            id: id.clone(),
            target: branch,
            title: Some(entry.who.clone()),
            root_type: None,
            section: entry.arc.clone(),
            quote: String::new(),
            replacement: line,
            edited: None,
            status: CloseStatus::Pending,
            voice: None,
            kind: CloseKind::Function,
            note: None,
            found: None,
            by: None,
        });
        self.save(store)?;
        Ok(id)
    }

    /// Keeps who finds something out in the part, for the author to decide.
    pub(crate) fn propose_discovery(
        &mut self,
        store: &mut Store,
        work: &Directory,
        kit: &vivarium_core::Kit,
        change: &crate::ai::close::DiscoveryProposal,
    ) -> Result<String, EngineError> {
        let branch = self.branch.clone();
        self.discovered(store, work, (&branch, kit), change)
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
        mut change: VoiceChange,
    ) -> Result<String, EngineError> {
        if self.prepared() {
            return Err(invalid());
        }
        let text = one_line(text);
        change.how = change.how.as_deref().map(one_line);
        let source = String::from_utf8(work.read(Path::new(branch))?).map_err(io::Error::other)?;
        if text.is_empty() || !shown_by_the_part(split(&source).body, quote, &change) {
            return Err(EngineError::Invalid(format!(
                "a voice proposal needs a text and exact quotes of the part, at most {MORE_PASSAGES} of them in `also`"
            )));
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
                    (work, branch),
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
        remember_outcome(store, work, branch, (proposal, &deciding));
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
        found: None,
        by: None,
    }
}

/// How many passages may explain a voice proposal, besides its quote.
const MORE_PASSAGES: usize = 5;

fn one_line(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// Whether every passage a voice proposal shows as the author's is in the part word for word.
fn shown_by_the_part(body: &str, quote: &str, change: &VoiceChange) -> bool {
    quotes_exactly(body, quote, change.cut.as_deref())
        && change.also.len() <= MORE_PASSAGES
        && change
            .also
            .iter()
            .all(|more| quotes_exactly(body, &more.quote, more.cut.as_deref()))
}

/// Whether the quote is in the body exactly, and the part to cut, when there is one, is in the quote.
fn quotes_exactly(body: &str, quote: &str, cut: Option<&str>) -> bool {
    !quote.trim().is_empty()
        && body.contains(quote)
        && cut.is_none_or(|cut| !cut.is_empty() && quote.contains(cut))
}

/// What accepting a proposal would write, and the hash of what the file holds now.
fn accepted_write(
    (work, branch): (&Directory, &str),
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
        (None, CloseKind::Function) => accepted_function(work, proposal, edited),
        (None, CloseKind::Discovery) => discovered::accepted(work, branch, proposal, edited),
        (None, _) => accepted_text(work, proposal, target, edited).map(|(text, base)| {
            if proposal.kind != CloseKind::Root || !makes_a_root(&proposal.target) {
                return (text, base);
            }
            let text = super::stamp_verified(&text, at);
            // Only a root the proposal makes is born in the new format. One that is there is converted
            // by her own saves, which keep a version first.
            if base.is_none() && proposal.target.starts_with("roots/") {
                (super::new_format(&text), base)
            } else {
                (text, base)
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
    if base.is_none() && proposal.quote.is_empty() && makes_a_root(&proposal.target) {
        // A root the proposal makes: its folder may not be there yet.
        store.create_inside(work, Path::new(&proposal.target), text.as_bytes(), true)?;
        return Ok(());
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
        super::undo::keep(
            store,
            work,
            &proposal.id,
            &proposal.target,
            &before,
            &store::hash(text.as_bytes()),
        )
        .noted("roots", "undo-not-kept");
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
    let source = source(work, &change.path, false).map_err(|_| unchangeable(&change.path))?;
    let text = source.as_deref().unwrap_or_default();
    let parts = split(text);
    let is_root = change.path != WHERE_WE_ARE;
    let Change {
        quote,
        replacement,
        note,
        ..
    } = change;
    let range = quoted_body_range(text, &quote, !is_root).ok_or_else(not_quoted)?;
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
            note,
            found: None,
            by: None,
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

/// Whether a proposal's target is a file the work keeps as a root or in its notebook, which a proposal
/// may make.
fn makes_a_root(target: &str) -> bool {
    target.starts_with("roots/") || target.starts_with(&format!("{}/", crate::notebook::FOLDER))
}

fn accepted_text(
    work: &Directory,
    proposal: &CloseProposal,
    target: Option<&Target>,
    edited: Option<&str>,
) -> Result<(String, Option<String>), EngineError> {
    if target == Some(&Target::NewRoot) {
        return new_root_text(work, proposal, edited);
    }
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
    let state = proposal.target == WHERE_WE_ARE && proposal.kind != CloseKind::Plan;
    let range = quoted_body_range(&source, &proposal.quote, state)
        .ok_or(EngineError::ExternalEditConflict)?;
    let body = split(&source).body;
    let (section, actual) = if state {
        (None, Target::State)
    } else {
        section_target(body, range.start - (source.len() - body.len()))
    };
    if !still_there(proposal, section.as_deref(), &actual, target) {
        return Err(EngineError::ExternalEditConflict);
    }
    source.replace_range(range, replacement);
    Ok((source, Some(base)))
}

/// Whether the words a proposal quotes are where they were, though the text around them has changed since:
/// accepting another proposal of the same section changes it, and so does the author's own hand. `section`
/// and `actual` say where the quote is now, and `target` where it was.
fn still_there(
    proposal: &CloseProposal,
    section: Option<&str>,
    actual: &Target,
    target: Option<&Target>,
) -> bool {
    let (Target::Root { ordinal: now, .. }, Some(Target::Root { ordinal: then, .. })) =
        (actual, target)
    else {
        return Some(actual) == target;
    };
    if Some(actual) == target {
        return true;
    }
    let same_section = now == then || (section.is_some() && section == proposal.section.as_deref());
    same_section && vivarium_core::tells_its_passage(&proposal.quote)
}

/// The text of a root the proposal makes. The file is made only if nobody made one of that name since: a
/// root is never replaced.
fn new_root_text(
    work: &Directory,
    proposal: &CloseProposal,
    edited: Option<&str>,
) -> Result<(String, Option<String>), EngineError> {
    if work.read(Path::new(&proposal.target)).is_ok() {
        return Err(EngineError::ExternalEditConflict);
    }
    Ok((edited.unwrap_or(&proposal.replacement).to_owned(), None))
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

/// The move a proposal names, with the character and the arc written as the work's roots call them.
fn function_entry(
    work: &Directory,
    config: &crate::kit::FunctionsConfig,
    change: &FunctionProposal,
) -> Result<Move, EngineError> {
    let moves = change
        .moves
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ");
    let (who, arc) = named_roots(work, config, change);
    let (Some(who), true) = (who, change.arc.is_none() || arc.is_some()) else {
        return Err(EngineError::Invalid(
            "a function names a character and an arc that are roots of the work (see list_roots) and says what it moves"
                .to_owned(),
        ));
    };
    let entry = Move {
        who,
        arc,
        text: moves,
    };
    Move::parse(&entry.line())
        .filter(|parsed| *parsed == entry)
        .ok_or_else(|| {
            EngineError::Invalid("what a character moves is one sentence of text".to_owned())
        })
}

/// The names of the character and of the arc a proposal asks for, when the work has roots that answer
/// to them by name, alias or root id.
fn named_roots(
    work: &Directory,
    config: &crate::kit::FunctionsConfig,
    change: &FunctionProposal,
) -> (Option<String>, Option<String>) {
    let (mut who, mut arc) = (None, None);
    for source in crate::roots::root_sources(work) {
        let Some(header) = RootHeader::read(split(source.seen()).front) else {
            continue;
        };
        let root = source.summary(&header);
        if root.deprecated || root.malformed {
            continue;
        }
        let answers = |asked: &str| {
            root.id == asked
                || std::iter::once(&root.name)
                    .chain(&root.aliases)
                    .any(|name| same_name(name, asked))
        };
        if config.character_types.contains(&root.type_id) && answers(&change.character) {
            who = who.or(Some(root.name.clone()));
        } else if root.type_id == config.arc_type && change.arc.as_deref().is_some_and(answers) {
            arc = arc.or(Some(root.name.clone()));
        }
    }
    (who, arc)
}

/// What the part would hold with this move written in its front matter, and the hash of what it holds
/// now. A move for the same character and the same arc replaces the earlier one.
fn accepted_function(
    work: &Directory,
    proposal: &CloseProposal,
    edited: Option<&str>,
) -> Result<(String, Option<String>), EngineError> {
    let bytes = work.read(Path::new(&proposal.target))?;
    let source = String::from_utf8(bytes).map_err(io::Error::other)?;
    let base = store::hash(source.as_bytes());
    let line = edited.unwrap_or(&proposal.replacement);
    let entry = Move::parse(line.trim()).ok_or_else(|| {
        EngineError::Invalid("a function reads «personaje > arco: lo que mueve»".to_owned())
    })?;
    let mut moves = read_moves(&source).unwrap_or_default();
    match moves.iter().position(|old| {
        same_name(&old.who, &entry.who)
            && old.arc.as_deref().map(vivarium_core::normalize_name)
                == entry.arc.as_deref().map(vivarium_core::normalize_name)
    }) {
        Some(at) => moves[at] = entry,
        None => moves.push(entry),
    }
    let text = with_moves(&source, &moves).ok_or_else(|| {
        EngineError::Invalid(
            "the part's front matter cannot hold what its characters move".to_owned(),
        )
    })?;
    Ok((text, Some(base)))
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

/// What `propose_change` can change.
const CHANGEABLE: &str = "propose_change changes the body of a root that exists, or where-we-are.md: it makes no new root and changes no property";

fn unchangeable(path: &str) -> EngineError {
    EngineError::Invalid(format!("{path} cannot be changed: {CHANGEABLE}"))
}

fn not_quoted() -> EngineError {
    EngineError::Invalid(format!(
        "the quote must be in the body exactly once (all of it, for where-we-are.md): {CHANGEABLE}"
    ))
}

fn invalid() -> EngineError {
    EngineError::Invalid(
        "expected a pending proposal with an exact quote in a root or the work's state".to_owned(),
    )
}

/// The retired phrase a change to a place tells away: its quote must tell one, and its replacement none.
fn check_place_change(change: &Change, phrases: &[String]) -> Result<String, EngineError> {
    let Some(told) = vivarium_core::find_retired(&change.quote, phrases)
        .into_iter()
        .next()
    else {
        return Err(EngineError::Invalid(
            "the quote does not tell any retired phrase of the decision".to_owned(),
        ));
    };
    if !vivarium_core::find_retired(&change.replacement, phrases).is_empty() {
        return Err(EngineError::Invalid(
            "the replacement still tells a retired phrase of the decision".to_owned(),
        ));
    }
    Ok(told.phrase)
}

/// Writes down that the author accepted, edited or rejected a proposal of the close (proposal:decided).
fn remember_outcome(
    store: &mut Store,
    work: &Directory,
    branch: &str,
    (proposal, deciding): (&CloseProposal, &Deciding),
) {
    use crate::agent::{Decided, Verdict, decided};
    let outcome = match &deciding.choice {
        CloseDecision::Accept { edited: Some(text) } if *text != proposal.replacement => {
            Decided::Edited
        }
        CloseDecision::Accept { .. } => Decided::Accepted,
        CloseDecision::Reject { .. } => Decided::Rejected,
    };
    let label = if proposal.voice.is_some() {
        "voz".to_owned()
    } else {
        serde_json::to_value(proposal.kind)
            .ok()
            .and_then(|value| value.as_str().map(str::to_owned))
            .unwrap_or_default()
    };
    decided(
        store,
        work,
        &deciding.at,
        &Verdict {
            kind: "close",
            label: &label,
            outcome,
            id: &proposal.id,
            part: Some(branch),
            quote: &proposal.quote,
            proposed: &proposal.replacement,
        },
    );
}

#[cfg(test)]
mod tests {
    use super::{
        CloseKind, CloseProposal, CloseStatus, Directory, MORE_PASSAGES, VoiceChange,
        accepted_write, section_target, shown_by_the_part,
    };
    use crate::payload::{VoiceQuote, VoiceToward};

    #[test]
    fn every_passage_shown_as_the_authors_is_in_the_part_word_for_word() {
        let body = "Nora amarró la barca despacio, por no volver aún a casa. No dijo nada.\n";
        let with = |also: &[(&str, Option<&str>)]| VoiceChange {
            toward: VoiceToward::Current,
            kind: "narrative".to_owned(),
            kind_name: String::new(),
            cut: None,
            work: "Tidewater".to_owned(),
            place: String::new(),
            how: None,
            replaces: None,
            also: also
                .iter()
                .map(|(quote, cut)| VoiceQuote {
                    quote: (*quote).to_owned(),
                    cut: cut.map(str::to_owned),
                })
                .collect(),
            agent: None,
        };
        let quote = "No dijo nada.";
        let real = (
            "despacio, por no volver aún a casa",
            Some(", por no volver aún a casa"),
        );
        assert!(shown_by_the_part(body, quote, &with(&[real])));
        for invented in [
            ("Nora lloró.", None),
            ("No dijo nada.", Some("lloró")),
            ("  ", None),
        ] {
            assert!(!shown_by_the_part(body, quote, &with(&[real, invented])));
        }
        assert!(!shown_by_the_part(
            body,
            quote,
            &with(&[real; MORE_PASSAGES + 1])
        ));
    }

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
            found: None,
            by: None,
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
            (&work, ""),
            &proposal(CloseKind::Plan, "episode.md"),
            Some(&target),
            None,
            "2026-12-11T10:00:00Z",
        )?;
        assert_eq!(text, "---\ntype: Episode\ntitle: Uno\n---\n\nHola faro.\n");
        Ok(())
    }

    type Test = Result<(), Box<dyn std::error::Error>>;
    const ROOT: &str = "roots/characters/iris.md";
    const FARO: (&str, &str) = ("Iris guarda el farol en casa.", "Iris ha perdido el farol.");
    const BARCA: (&str, &str) = ("Nora no sospecha de ella.", "Nora ya sospecha de ella.");

    /// A close with one card for each change of `body`, and the way to accept or write in the root.
    struct Close {
        folder: tempfile::TempDir,
        work: Directory,
        store: super::Store,
        ids: Vec<String>,
    }

    impl Close {
        fn of(body: &str, changes: &[(&str, &str)]) -> Result<Self, Box<dyn std::error::Error>> {
            let source = format!("---\ntype: Character\ntitle: Iris\n---\n\n{body}");
            Self::over(&source, changes)
        }

        fn over(
            source: &str,
            changes: &[(&str, &str)],
        ) -> Result<Self, Box<dyn std::error::Error>> {
            let folder = tempfile::tempdir()?;
            std::fs::create_dir_all(folder.path().join("roots/characters"))?;
            std::fs::write(folder.path().join(ROOT), source)?;
            let work = Directory::open(folder.path())?;
            let mut store = super::Store::default();
            let mut ids = Vec::new();
            for (quote, replacement) in changes {
                let change = super::Change {
                    path: ROOT.to_owned(),
                    quote: (*quote).to_owned(),
                    replacement: (*replacement).to_owned(),
                    note: None,
                };
                let mut record = super::Record::read(&work, "part.md")?;
                ids.push(record.propose(&mut store, &work, change, &[])?);
            }
            Ok(Self {
                folder,
                work,
                store,
                ids,
            })
        }

        fn accept(&mut self, at: usize) -> Result<(), super::EngineError> {
            super::Record::read(&self.work, "part.md")?.decide(
                &mut self.store,
                &self.work,
                "part.md",
                &self.ids[at],
                super::CloseDecision::Accept { edited: None },
                "2026-12-23T23:29:00Z".to_owned(),
            )
        }

        fn text(&self) -> std::io::Result<String> {
            std::fs::read_to_string(self.folder.path().join(ROOT))
        }

        fn write(&self, from: &str, to: &str) -> std::io::Result<()> {
            std::fs::write(
                self.folder.path().join(ROOT),
                self.text()?.replacen(from, to, 1),
            )
        }
    }

    #[test]
    fn e134_accepting_a_close_adds_no_key_to_a_root_that_is_there() -> Test {
        for front in [
            "type: Character\r\n# hers\r\ntitle: Iris\r\n",
            "type: Character\r\ntitle: Iris\r\nx-vivarium-role: Vigía\r\n",
            "type: Character\r\ntitle: Iris\r\nx-vivarium-properties: []\r\n",
        ] {
            let source = format!("---\r\n{front}---\r\n\r\nIris mira el faro.\r\n");
            let mut close = Close::over(&source, &[("el faro", "la barca")])?;
            close.accept(0)?;
            let stamp = "verified: { by: \"human:author\", at: \"2026-12-23\" }\r\n";
            let wanted = source.replace("el faro", "la barca");
            assert_eq!(close.text()?.replacen(stamp, "", 1), wanted);
        }
        Ok(())
    }

    /// Accepting one change of a root changes the text around the others: they are still accepted.
    #[test]
    fn every_change_of_one_root_can_be_accepted_one_after_the_other() -> Test {
        for body in [
            format!("{} {}\n", FARO.0, BARCA.0),
            format!(
                "## Hechos\n\n{}\n\n{}\n\n## Notas\n\nNada.\n",
                FARO.0, BARCA.0
            ),
        ] {
            for order in [[0, 1], [1, 0]] {
                let mut close = Close::of(&body, &[FARO, BARCA])?;
                close.accept(order[0])?;
                close.accept(order[1])?;
                let text = close.text()?;
                assert!(text.contains(FARO.1) && text.contains(BARCA.1), "{text}");
                assert!(!text.contains(FARO.0) && !text.contains(BARCA.0), "{text}");
            }
        }
        Ok(())
    }

    /// The author writes beside the quoted words, or under a heading of hers before them: they are where they were.
    #[test]
    fn a_change_stands_when_she_writes_around_the_words_it_quotes() -> Test {
        let body = format!("## Hechos\n\n{}\n", BARCA.0);
        for (from, to) in [
            ("## Hechos\n\n", "## Hechos\n\nLlueve en el puerto. "),
            ("## Hechos", "## Antes\n\nLlueve.\n\n## Hechos"),
        ] {
            let mut close = Close::of(&body, &[BARCA])?;
            close.write(from, to)?;
            close.accept(0)?;
            let text = close.text()?;
            assert!(text.contains(to) && text.contains(BARCA.1), "{text}");
        }
        Ok(())
    }

    /// Words that changed, that are said twice or in another section, or too few to say which they are: the
    /// change is not made and the root stays as she left it.
    #[test]
    fn a_change_does_not_stand_when_its_words_may_be_others() -> Test {
        let body = format!("## Hechos\n\n{} Hoy no.\n\n## Notas\n\nNada.\n", BARCA.0);
        let again = format!("Nada. {}", BARCA.0);
        for (change, from, to) in [
            (BARCA, "sospecha de", "se fía de"),
            (BARCA, "Nada.", again.as_str()),
            (BARCA, "Hechos", "Otros\n\nUno.\n\n## Más"),
            (("Hoy no.", "Hoy sí."), "Nora", "Theo"),
        ] {
            let mut close = Close::of(&body, &[change])?;
            close.write(from, to)?;
            let left = close.text()?;
            let refused = close.accept(0);
            assert!(
                matches!(refused, Err(super::EngineError::ExternalEditConflict)),
                "{from} → {to}: {refused:?}"
            );
            assert_eq!(close.text()?, left);
        }
        Ok(())
    }

    /// The run that sees it was wrong takes its proposal back. Once it has ended, they are hers to decide.
    #[test]
    fn a_run_takes_back_only_a_waiting_proposal_and_only_while_it_goes_on() -> Test {
        let mut close = Close::of(&format!("{} {}\n", FARO.0, BARCA.0), &[FARO, BARCA])?;
        let mut record = super::Record::read(&close.work, "part.md")?;
        assert!(record.withdraw(&mut close.store, "another").is_err());
        record.withdraw(&mut close.store, &close.ids[0])?;
        let mut left = super::Record::read(&close.work, "part.md")?;
        assert_eq!(left.ids(), [close.ids[1].clone()].into());
        close.accept(1)?;
        left = super::Record::read(&close.work, "part.md")?;
        assert!(left.withdraw(&mut close.store, &close.ids[1]).is_err());
        let mut ended = Close::of(&format!("{}\n", FARO.0), &[FARO])?;
        let mut record = super::Record::read(&ended.work, "part.md")?;
        record.prepare(&mut ended.store)?;
        assert!(record.withdraw(&mut ended.store, &ended.ids[0]).is_err());
        Ok(())
    }

    #[test]
    fn a_close_names_who_proposed_only_what_its_run_added() -> Result<(), Box<dyn std::error::Error>>
    {
        let mut close = Close::of("Nora enciende el faro.", &[("enciende", "apaga")])?;
        let mut record = super::Record::read(&close.work, "part.md")?;
        let before = record.ids();
        let change = super::Change {
            path: ROOT.to_owned(),
            quote: "faro".to_owned(),
            replacement: "farol".to_owned(),
            note: None,
        };
        record.propose(&mut close.store, &close.work, change, &[])?;
        record.sign(&before, "Codex");
        let by = record.proposals().unwrap_or_default();
        let by = by.iter().map(|one| one.by.as_deref()).collect::<Vec<_>>();
        assert_eq!(by, [None, Some("Codex")]);
        Ok(())
    }
}
