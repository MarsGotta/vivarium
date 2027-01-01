//! What one reply holds while it runs: what its tools read and stage, and what is kept of it once it ends.

use std::sync::{Arc, Mutex};

use tokio_util::sync::CancellationToken;

use crate::base::assistants::Model;
use crate::base::locks::lock;
use crate::kit::payload::RootType;
use crate::store::Directory;
use crate::team::assistants::{ChatOutput, Ran};
use crate::team::chat::selection::ChatAnchor;
use crate::team::chat::{
    ChatBranch, ChatPlace, ChatProposal, ChatStage, ChatTurn, Conversation, moves,
};
use crate::team::drafts::DraftProposal;
use crate::team::memory::{AgentLayer, Stored};
use crate::team::payload::ReviewSelection;
use crate::team::proposals::ChangeCard;
use crate::team::tools::Receipt;
use crate::writing::comments::Place;

pub(crate) struct ProseProposal {
    pub(crate) id: String,
    /// The sentence it is about: she may write on before the reply ends.
    pub(crate) place: Place,
    pub(crate) rationale: String,
    pub(crate) replacement: String,
}

pub(crate) struct Scope {
    turn_id: String,
    /// The part the reply is about, or none when the question is about the whole work.
    pub(crate) branch: Option<ChatBranch>,
    pub(crate) root_types: Arc<[RootType]>,
    pub(crate) quote: Option<String>,
    pub(crate) selection: Option<ReviewSelection>,
    pub(crate) anchor: Option<ChatAnchor>,
    pub(crate) stop: CancellationToken,
    connected: CancellationToken,
    pub(crate) drafting: bool,
    /// The conversation this turn is in, and who writes what it proposes.
    conversation: String,
    ran: Ran,
    /// The author asked the team to prepare itself: this turn reads her notes and proposes its identity.
    pub(crate) prepare: bool,
    /// What the message of this reply already carries.
    given: Mutex<Vec<Receipt>>,
    pub(super) live: Mutex<Live>,
}

#[derive(Default)]
pub(super) struct Live {
    pub(super) sequence: usize,
    pub(super) model: Option<String>,
    answer: String,
    reading: Vec<String>,
    /// What the reply starts with, as the author is told it was read.
    carried: Vec<String>,
    reset_at: Option<u64>,
    documents: Vec<ChatProposal>,
    changes: Vec<ChangeCard>,
    prose: Vec<ProseProposal>,
    prose_refused: bool,
    pub(super) draft: Option<DraftProposal>,
    /// The place she asked to be taken to with this question.
    opens: Option<ChatPlace>,
    /// The tools called this reply, with how many times each.
    tools: Vec<(String, u32)>,
    /// The tools Claude's launch listed that are none of Vivarium's.
    unknown: Vec<String>,
    /// Whether a tool was asked for a file of the brought-in archive.
    archive: bool,
    /// Proposals for the review tray, held until the reply is kept.
    tray: Vec<(AgentLayer, Stored)>,
}

/// What the engine writes down of a turn that was not a proposal of text: the journal's facts.
pub(crate) struct TurnRecord {
    pub(crate) tools: Vec<(String, u32)>,
    pub(crate) unknown: Vec<String>,
    pub(crate) archive: bool,
    pub(crate) proposals: Vec<String>,
    /// How the reply ended, when it did not end well.
    pub(crate) ended: Option<ChatStage>,
    /// Who answered.
    pub(crate) ran: Ran,
}

/// What a finished reply leaves to be kept: the prose proposals, the tray's and the turn's facts.
pub(crate) struct Kept {
    pub(crate) prose: Vec<ProseProposal>,
    pub(crate) tray: Vec<(AgentLayer, Stored)>,
    pub(crate) record: TurnRecord,
}

impl Scope {
    pub(super) fn new(
        turn: &ChatTurn,
        root_types: Arc<[RootType]>,
        (conversation, ran): (&str, &Ran),
    ) -> Self {
        let mut scope = Self::bare(turn.branch.clone(), root_types, false);
        conversation.clone_into(&mut scope.conversation);
        scope.ran = ran.clone();
        scope.prepare = turn.prepare;
        scope.turn_id.clone_from(&turn.id);
        scope.quote.clone_from(&turn.quote);
        scope.selection.clone_from(&turn.selection);
        scope.anchor.clone_from(&turn.anchor);
        scope
    }

    /// A scope for the tests of the tools a chat is offered, answering the turn `turn_id` about the part `branch`, or
    /// about the whole work when it is empty.
    #[cfg(test)]
    pub(crate) fn for_test(branch: &str, turn_id: &str) -> Self {
        let part = (!branch.is_empty()).then(|| ChatBranch {
            id: branch.to_owned(),
            label: branch.to_owned(),
        });
        let mut scope = Self::bare(part, Arc::from([]), false);
        scope.turn_id = turn_id.to_owned();
        scope.connected.cancel();
        scope
    }

    pub(super) fn bare(
        branch: Option<ChatBranch>,
        root_types: Arc<[RootType]>,
        drafting: bool,
    ) -> Self {
        Self {
            turn_id: String::new(),
            branch,
            root_types,
            quote: None,
            selection: None,
            anchor: None,
            drafting,
            conversation: String::new(),
            ran: Ran::chosen(Model::Claude),
            prepare: false,
            stop: CancellationToken::new(),
            connected: CancellationToken::new(),
            given: Mutex::default(),
            live: Mutex::default(),
        }
    }

    /// The id of the part the reply is about, when it is about one.
    pub(crate) fn part(&self) -> Option<&str> {
        self.branch.as_ref().map(|branch| branch.id.as_str())
    }

    /// The part the reply is about, by where it is now: she may move it while the reply runs.
    pub(crate) fn part_now(&self, work: &Directory) -> Option<String> {
        self.part().map(|part| moves(work).current(part).to_owned())
    }

    /// The turn this scope answers: what it searches in earlier conversations leaves it out.
    pub(crate) fn turn_id(&self) -> &str {
        &self.turn_id
    }

    pub(crate) async fn allows_tools(&self) -> bool {
        tokio::select! {
            biased;
            () = self.stop.cancelled() => false,
            () = self.connected.cancelled() => true,
        }
    }

    /// The conversation the reply is in.
    pub(crate) fn conversation(&self) -> &str {
        &self.conversation
    }

    /// Who writes what this reply proposes: `ai:claude` or `ai:codex`.
    pub(crate) fn by(&self) -> &'static str {
        self.ran.author()
    }

    /// A tool of the server was called: the journal counts it, and a file of the archive marks the reply.
    pub(crate) fn tool_called(&self, name: &str, archive: bool) {
        let mut live = lock(&self.live);
        match live.tools.iter_mut().find(|(called, _)| called == name) {
            Some((_, times)) => *times += 1,
            None => live.tools.push((name.to_owned(), 1)),
        }
        live.archive |= archive;
    }

    /// The message of the reply carries `names`: they are read, however often the reply starts again.
    pub(super) fn carries(&self, names: &[String]) {
        lock(&self.live).carried = names.to_vec();
        self.reading(names.iter().cloned());
    }

    /// What the reply starts with holds a file of the archive: it marks it as reading one would.
    pub(super) fn started_from_archive(&self) {
        lock(&self.live).archive = true;
    }

    /// Whether the reply has read a file of the archive, for the tests of the tools.
    #[cfg(test)]
    pub(crate) fn reads_archive(&self) -> bool {
        lock(&self.live).archive
    }

    /// What the reply holds for the tray, for the tests of the tools.
    #[cfg(test)]
    pub(crate) fn held_tray(&self) -> Vec<(AgentLayer, Stored)> {
        lock(&self.live).tray.clone()
    }

    /// The rationales of the prose held for the branch, for the tests of the tools.
    #[cfg(test)]
    pub(crate) fn held_prose(&self) -> Vec<String> {
        lock(&self.live)
            .prose
            .iter()
            .map(|card| card.rationale.clone())
            .collect()
    }

    /// Holds a proposal for the review tray until the reply is kept.
    pub(crate) fn stage_tray(&self, layer: AgentLayer, proposal: Stored) {
        lock(&self.live).tray.push((layer, proposal));
    }

    /// The tray proposals this reply has made so far.
    pub(crate) fn staged_tray(&self) -> Vec<Stored> {
        lock(&self.live)
            .tray
            .iter()
            .map(|(_, proposal)| proposal.clone())
            .collect()
    }

    /// The team read `names`: the author is told each once, and no more that it was read in part.
    pub(crate) fn reading(&self, names: impl IntoIterator<Item = String>) {
        let mut live = lock(&self.live);
        for name in names {
            let part = partly(&name);
            live.reading.retain(|read| *read != part);
            live.note_reading(name);
        }
    }

    /// The team has begun to read `names`, which did not fit in one answer.
    pub(crate) fn reading_partly(&self, names: &[String]) {
        let mut live = lock(&self.live);
        for name in names {
            if !live.reading.contains(name) {
                live.note_reading(partly(name));
            }
        }
    }

    /// What the author has been told was read, for the tests.
    #[cfg(test)]
    pub(crate) fn read_so_far(&self) -> Vec<String> {
        lock(&self.live).reading.clone()
    }

    /// The message of this reply carries `receipts`: the tools take them for read.
    pub(crate) fn give(&self, receipts: Vec<Receipt>) {
        *lock(&self.given) = receipts;
    }

    pub(crate) fn was_given(&self, receipt: &Receipt) -> bool {
        lock(&self.given).contains(receipt)
    }

    /// Whether the message of this reply carried `what`, or one before it in the same conversation did.
    pub(crate) fn had_been_given(&self, what: &str) -> bool {
        lock(&self.given).iter().any(|receipt| receipt.what == what)
    }

    pub(crate) fn stage_document(&self, proposal: ChatProposal) {
        lock(&self.live).documents.push(proposal);
    }

    pub(crate) fn stage_changes(&self, card: ChangeCard) {
        lock(&self.live).changes.push(card);
    }

    /// The cards this reply has staged so far.
    pub(crate) fn staged_changes(&self) -> Vec<ChangeCard> {
        lock(&self.live).changes.clone()
    }

    pub(crate) fn staged_documents(&self) -> Vec<ChatProposal> {
        lock(&self.live).documents.clone()
    }

    /// One place a reply: the last one asked for is where she goes.
    pub(crate) fn open(&self, place: ChatPlace) {
        let mut live = lock(&self.live);
        live.opens = Some(place);
        live.sequence += 1;
    }

    /// The place this reply takes her to, for the tests of the tools.
    #[cfg(test)]
    pub(crate) fn opened(&self) -> Option<ChatPlace> {
        lock(&self.live).opens.clone()
    }

    pub(crate) fn stage_prose(&self, proposal: ProseProposal) {
        lock(&self.live).prose.push(proposal);
    }

    pub(crate) fn prose_refused(&self) {
        lock(&self.live).prose_refused = true;
    }

    pub(crate) fn stage_draft(&self, proposal: DraftProposal) -> bool {
        let mut live = lock(&self.live);
        if live.draft.is_some() {
            return false;
        }
        live.draft = Some(proposal);
        true
    }

    pub(super) fn output(&self, output: ChatOutput<'_>) {
        let mut live = lock(&self.live);
        match output {
            ChatOutput::Connected(model) => {
                live.model = model.map(str::to_owned);
                self.connected.cancel();
            }
            ChatOutput::Text(text) if !self.drafting => live.answer.push_str(text),
            ChatOutput::ResultText(text) if !self.drafting && live.answer.is_empty() => {
                live.answer.push_str(text)
            }
            ChatOutput::Text(_) | ChatOutput::ResultText(_) => {}
            ChatOutput::ResetAt(at) => live.reset_at = at,
            ChatOutput::Unknown(tools) => live.unknown = tools,
            ChatOutput::Restart => live.restart(),
        }
        live.sequence += 1;
    }
}

/// How the author is told that something was read only in part.
fn partly(name: &str) -> String {
    format!("{name} (en parte)")
}

impl Live {
    fn note_reading(&mut self, name: String) {
        if !self.reading.contains(&name) {
            self.reading.push(name);
            self.sequence += 1;
        }
    }

    /// What a reply held before its process was lost is not kept: the reply is asked again. The message it
    /// starts with is the same, so what it carries is still read and an original of the archive in it
    /// still marks the reply.
    fn restart(&mut self) {
        *self = Self {
            reading: self.carried.clone(),
            carried: std::mem::take(&mut self.carried),
            archive: self.archive,
            sequence: self.sequence,
            model: self.model.take(),
            ..Self::default()
        };
    }

    pub(super) fn show(&self, turn: &mut ChatTurn) {
        turn.model.clone_from(&self.model);
        turn.answer.clone_from(&self.answer);
        turn.reading.clone_from(&self.reading);
        turn.reset_at = self.reset_at;
        turn.opens.clone_from(&self.opens);
    }
}

pub(super) fn complete(
    scope: &Scope,
    conversation: &mut Conversation,
    (stage, ran): (ChatStage, Ran),
) -> Kept {
    let Some(turn) = conversation.turns.last_mut() else {
        return Kept::empty(ran);
    };
    let mut live = lock(&scope.live);
    // A retry that fails before receiving new text leaves the previous partial reply visible.
    if live.answer.is_empty() && stage != ChatStage::Done {
        live.answer = std::mem::take(&mut turn.answer);
    }
    live.show(turn);
    turn.stage = if stage == ChatStage::Done && live.prose_refused && live.prose.is_empty() {
        ChatStage::Error
    } else {
        stage
    };
    let done = turn.stage == ChatStage::Done;
    let (prose, tray) = live.release(turn, done);
    let proposals = described(turn, &tray, prose.len());
    Kept {
        prose,
        tray,
        record: TurnRecord {
            tools: std::mem::take(&mut live.tools),
            unknown: std::mem::take(&mut live.unknown),
            archive: live.archive,
            ran,
            proposals,
            ended: (!done).then_some(turn.stage),
        },
    }
}

impl Live {
    /// What a reply that ended well leaves to be kept: the cards go to the turn, the rest is returned.
    fn release(
        &mut self,
        turn: &mut ChatTurn,
        done: bool,
    ) -> (Vec<ProseProposal>, Vec<(AgentLayer, Stored)>) {
        if !done {
            return (Vec::new(), Vec::new());
        }
        turn.proposals = std::mem::take(&mut self.documents);
        turn.changes = std::mem::take(&mut self.changes);
        let archive = self.archive;
        let tray = std::mem::take(&mut self.tray)
            .into_iter()
            .map(|(layer, mut item)| {
                item.from_archive |= archive;
                (layer, item)
            })
            .collect();
        (std::mem::take(&mut self.prose), tray)
    }
}

/// What the turn proposed, each as a short phrase for the journal.
fn described(turn: &ChatTurn, tray: &[(AgentLayer, Stored)], prose: usize) -> Vec<String> {
    let memories = tray.iter().map(|(_, item)| {
        format!("{:?} {:?} {}", item.kind, item.operation, item.target).to_lowercase()
    });
    let cards = turn
        .proposals
        .iter()
        .map(|card| format!("document {}", card.target));
    let changes = turn
        .changes
        .iter()
        .flat_map(|card| &card.items)
        .map(|item| format!("change {}", item.summary()));
    let prose = (0..prose).map(|_| format!("prose on {}", turn.part().unwrap_or_default()));
    memories.chain(cards).chain(changes).chain(prose).collect()
}

impl Kept {
    fn empty(ran: Ran) -> Self {
        Self {
            prose: Vec::new(),
            tray: Vec::new(),
            record: TurnRecord {
                tools: Vec::new(),
                unknown: Vec::new(),
                archive: false,
                proposals: Vec::new(),
                ended: None,
                ran,
            },
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_reply_that_starts_again_still_reads_what_its_message_carries() {
        let scope = Scope::for_test("branches/part-2.md", "turn");
        scope.carries(&["Parte (II)".to_owned()]);
        scope.reading(["Nora Vance".to_owned()]);
        scope.output(ChatOutput::Restart);
        assert_eq!(scope.read_so_far(), ["Parte (II)"]);
        scope.output(ChatOutput::Restart);
        assert_eq!(scope.read_so_far(), ["Parte (II)"], "as often as it starts");
    }
}
