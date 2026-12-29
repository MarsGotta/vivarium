//! Review cards are read from the branch's leaves. Anchor placements are derived from
//! the prose, with permanent detachments and refreshed context kept by the store.

mod travel;

pub(crate) use travel::{join_notes, notes_of, record_card, take_notes};

use crate::trouble_log::Heeded;
use std::{collections::BTreeMap, ops::Range, path::Path};

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use ts_rs::TS;
use vivarium_core::{CommentProse, CommentSpan, Document, Quote};

use crate::{
    error::EngineError,
    index::{fixed_paragraphs, paragraphs_of, units},
    payload::Block,
    random,
    roots::{self, FormerNames},
    settings::Model,
    store::{
        Action, Decision, Directory, Store, hash,
        review::{self, Sidecar},
    },
};

/// Who wrote a comment or a thread message.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub enum CommentAuthor {
    /// An editorial model.
    Ai,
    /// The author of the work.
    Author,
    /// A deterministic continuity flag derived from a root’s former names.
    Vivarium,
}

/// The review lens that produced a comment.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub enum CommentLabel {
    /// Language norms.
    Norma,
    /// Craft.
    Oficio,
    /// The author's voice.
    Voz,
    /// Continuity.
    Continuidad,
    /// Taste.
    Gusto,
}

/// How the author resolved a comment.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub enum CommentStatus {
    /// Still open.
    Open,
    /// Proposal accepted.
    Accepted,
    /// Comment declined.
    Rejected,
    /// Closed by the author without applying or declining it.
    Resolved,
}

/// Optional feedback on why a comment was rejected.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub enum CommentReason {
    /// The proposal is an error.
    Error,
    /// The original is the author's style.
    Estilo,
}

/// A message saved with the comment.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
pub struct CommentMessage {
    /// Who wrote it.
    pub author: CommentAuthor,
    /// Its text.
    pub text: String,
    /// When it was written.
    pub at: String,
    /// The model that answered, for a message of the AI that says so.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub model: Option<Model>,
}

/// What the AI answers in a comment's thread.
pub(crate) struct Reply {
    pub(crate) text: String,
    pub(crate) proposal: Option<String>,
    pub(crate) model: Option<Model>,
}

/// A version 1 comment as recorded in a leaves file.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct Comment {
    /// The comment's identifier.
    pub id: String,
    /// Who wrote the comment.
    pub author: CommentAuthor,
    /// Its editorial label, if any.
    pub label: Option<CommentLabel>,
    /// The work-relative root contradicted by this comment, if supplied.
    #[serde(default)]
    pub root: Option<String>,
    /// The original quote.
    pub quote: String,
    /// Context before the quote.
    pub prefix: String,
    /// Context after the quote.
    pub suffix: String,
    /// The rationale or personal note.
    pub rationale: String,
    /// The suggested replacement, if any.
    pub proposal: Option<String>,
    /// Whether the proposal from a discussion replaced an earlier one.
    /// Absent when the proposal did not come from a discussion.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub proposal_updated: Option<bool>,
    /// Whether the author has made a decision.
    pub status: CommentStatus,
    /// Why the author declined it, if given.
    pub reason: Option<CommentReason>,
    /// When it was created.
    pub created_at: String,
    /// The model that left it, for a comment of the AI that says so.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub model: Option<Model>,
    /// Whether the second reading left it, the one made before a part is approved. Absent when it did not.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub second_reading: Option<bool>,
    /// Messages recorded with it.
    #[serde(default)]
    pub thread: Vec<CommentMessage>,
}

impl Comment {
    fn pending_reply(&self) -> Option<&str> {
        self.thread
            .last()
            .filter(|last| last.author == CommentAuthor::Author)
            .map(|last| last.text.as_str())
    }

    fn can_resend(&self) -> bool {
        self.pending_reply().is_some()
            || (self.author == CommentAuthor::Author && self.thread.is_empty())
    }

    fn original_anchor(&self) -> Quote {
        Quote {
            quote: self.quote.clone(),
            prefix: self.prefix.clone(),
            suffix: self.suffix.clone(),
        }
    }
}

/// A range in one editor paragraph, measured in UTF-16 code units.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct CommentRange {
    /// The paragraph's id.
    pub block_id: String,
    /// First code unit.
    pub start: u32,
    /// One past the last code unit.
    pub end: u32,
}

impl From<CommentSpan> for CommentRange {
    fn from(span: CommentSpan) -> Self {
        Self {
            block_id: span.block_id,
            start: span.start,
            end: span.end,
        }
    }
}

impl From<CommentRange> for CommentSpan {
    fn from(range: CommentRange) -> Self {
        Self {
            block_id: range.block_id,
            start: range.start,
            end: range.end,
        }
    }
}

/// Where a comment is after the author's editor edits. An empty set means detached.
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
pub struct CommentPlacement {
    /// The comment's id.
    pub id: String,
    /// The ranges still covering the quote.
    pub ranges: Vec<CommentRange>,
}

/// Comment positions and the acceptance checkpoint held by the editor's undo history.
#[derive(Debug, Deserialize, TS)]
pub struct CommentEditState {
    /// Where the open comments are in the edited document.
    pub placements: Vec<CommentPlacement>,
    /// The revision recorded at an acceptance boundary, when one is in the editor history.
    pub checkpoint: Option<String>,
}

/// One card as the editor and panel read it.
#[derive(Debug, Clone, Serialize, TS)]
pub struct CommentCard {
    /// The saved comment.
    pub comment: Comment,
    /// Each paragraph range it highlights. An open comment without ranges is detached.
    pub ranges: Vec<CommentRange>,
}

/// An action the author takes on the review.
#[derive(Debug, Deserialize, TS)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum CommentAction {
    /// Keep a private note on the selection.
    Note {
        /// The id for this note.
        id: String,
        /// The current selection.
        ranges: Vec<CommentRange>,
        /// The note.
        text: String,
    },
    /// Accept a proposed replacement at the shown anchor.
    Accept {
        /// The open comment.
        id: String,
        /// The anchor as shown.
        ranges: Vec<CommentRange>,
        /// The original text shown on the card.
        quote: String,
        /// The replacement shown on the card.
        proposal: String,
        /// The author's edited wording, when accepting from the chat card.
        #[ts(optional)]
        replacement: Option<String>,
    },
    /// Close a comment without applying or rejecting it.
    Resolve {
        /// The open comment.
        id: String,
    },
    /// Remove a comment's record from the work. The prose is never touched.
    Delete {
        /// The comment, open or not.
        id: String,
    },
    /// Reject a comment.
    Reject {
        /// The open comment.
        id: String,
        /// The replacement shown on the card, if it had one.
        proposal: Option<String>,
        /// The reason, if selected.
        reason: Option<CommentReason>,
    },
}

/// The review and branch after an action.
#[derive(Debug, Serialize, TS)]
pub struct CommentReceipt {
    /// The updated branch revision.
    pub revision: String,
    /// Reading time when acceptance changed the prose.
    pub reading_minutes: Option<u32>,
    /// Updated cards in prose order.
    pub cards: Vec<CommentCard>,
    /// The updated editor document, if acceptance changed the prose.
    pub blocks: Option<Vec<Block>>,
    /// Whether a pending decision still needs to finish writing its record.
    pub recorded: bool,
}

#[derive(Serialize, Deserialize)]
struct Leaves {
    version: u8,
    comments: Vec<Comment>,
    // A proposal and its initial placement are saved together. Later edits use the tracking sidecar.
    #[serde(default, skip_serializing_if = "Tracking::is_empty")]
    initial_anchors: Tracking,
}

pub(crate) struct Proposal<'a> {
    pub(crate) quote: &'a str,
    pub(crate) label: Option<CommentLabel>,
    pub(crate) root: Option<&'a str>,
    /// The passage the author chose to have read, which the quote has to be in.
    pub(crate) within: Option<&'a Place>,
    /// Where it was found, when it is kept later than that: the author may have written on since.
    pub(crate) place: Option<&'a Place>,
    pub(crate) rationale: &'a str,
    pub(crate) proposal: Option<&'a str>,
    /// The model that found it.
    pub(crate) model: Option<Model>,
    /// The second reading found it.
    pub(crate) second_reading: bool,
    pub(crate) at: &'a str,
}

/// Up to so many words can be written again somewhere else without being the same place.
const FEW_WORDS: usize = 3;

/// Where an agent found something. The author goes on writing while it answers, so what it found is looked for again in her text as it
/// is when it is kept.
#[derive(Clone, Debug)]
pub(crate) struct Place {
    words: vivarium_core::Quote,
    context: Context,
    /// These words were nowhere else in the text.
    alone: bool,
}

impl Place {
    pub(crate) fn of(prose: &CommentProse<'_>, range: Range<usize>, body: &str) -> Option<Self> {
        let words = prose.quote(range.clone())?;
        let alone = prose.once(&words.quote).as_ref() == Some(&range);
        Some(Self {
            context: context_at(prose, Some(range), &prose_revision(body))?,
            words,
            alone,
        })
    }

    /// Where `quote` is in the prose of a branch.
    pub(crate) fn quoted(source: String, verse: bool, quote: &str) -> Option<Self> {
        let document = Document::parse_as(source, verse);
        let prose = CommentProse::new(&document);
        Self::of(&prose, prose.proposal_range(quote)?, document.body())
    }

    pub(crate) fn words(&self) -> &str {
        &self.words.quote
    }

    /// The same words in the prose as it is now; none when she changed them, or when they could be others that read the same.
    fn find(&self, prose: &CommentProse<'_>, body_revision: &str) -> Option<Range<usize>> {
        if self.context.revision == body_revision {
            return Some(self.context.range.clone());
        }
        if self.alone {
            // A whole sentence that is still there once is the same one, whatever is around it now. A word or two could be others.
            return prose.resolve(&self.words).or_else(|| {
                prose
                    .once(&self.words.quote)
                    .filter(|_| self.words.quote.split_whitespace().count() > FEW_WORDS)
            });
        }
        self.context
            .unique
            .then(|| prose.resolve_tracked(&self.words))
            .flatten()
    }

    /// The passage as it is now, whatever she wrote around it; none when she changed it.
    pub(crate) fn passage(
        &self,
        prose: &CommentProse<'_>,
        body_revision: &str,
    ) -> Option<Range<usize>> {
        if self.context.revision == body_revision {
            return Some(self.context.range.clone());
        }
        prose.once(&self.words.quote).filter(|_| self.alone)
    }
}

/// Keeps an agent's comments on saved prose in one write under the review lock.
pub(crate) fn propose(
    store: &mut Store,
    work: &Directory,
    branch: &Path,
    proposals: &[Proposal<'_>],
) -> Result<Vec<Comment>, EngineError> {
    let mut named = Vec::with_capacity(proposals.len());
    for proposal in proposals {
        named.push((proposal, random::uuid()?));
    }
    propose_named(store, work, branch, named)
}

/// Keeps one comment under a given identifier, so that a repeated request finds it again.
pub(crate) fn propose_with_id(
    store: &mut Store,
    work: &Directory,
    branch: &Path,
    proposal: &Proposal<'_>,
    id: String,
) -> Result<Comment, EngineError> {
    propose_named(store, work, branch, vec![(proposal, id)])?
        .pop()
        .ok_or_else(missing_quote)
}

fn propose_named(
    store: &mut Store,
    work: &Directory,
    branch: &Path,
    proposals: Vec<(&Proposal<'_>, String)>,
) -> Result<Vec<Comment>, EngineError> {
    let relative = branch
        .strip_prefix(work.path())
        .map_err(std::io::Error::other)?;
    let source = String::from_utf8(work.read(relative)?).map_err(std::io::Error::other)?;
    let revision = hash(source.as_bytes());
    let verse = crate::tree::is_verse(work.path(), &relative.to_string_lossy());
    let document = Document::parse_as(source, verse);
    let prose = CommentProse::new(&document);
    let body_revision = prose_revision(document.body());
    let mut review = Review::read_at(work, branch, &revision)?;
    let comments = proposals
        .into_iter()
        .map(|(proposal, id)| add_proposal(&mut review, &prose, &body_revision, proposal, id))
        .collect::<Result<Vec<_>, _>>()?;
    review.save_leaves(store)?;
    Ok(comments)
}

fn add_proposal(
    review: &mut Review,
    prose: &CommentProse<'_>,
    body_revision: &str,
    proposal: &Proposal<'_>,
    id: String,
) -> Result<Comment, EngineError> {
    if let Some(comment) = review.comments.iter().find(|comment| comment.id == id) {
        return Ok(comment.clone());
    }
    let (anchor, range) = anchored(prose, body_revision, proposal).ok_or_else(missing_quote)?;
    let comment = Comment {
        id,
        author: CommentAuthor::Ai,
        label: proposal.label,
        root: proposal.root.map(str::to_owned),
        quote: anchor.quote,
        prefix: anchor.prefix,
        suffix: anchor.suffix,
        rationale: proposal.rationale.to_owned(),
        proposal: proposal.proposal.map(str::to_owned),
        proposal_updated: None,
        status: CommentStatus::Open,
        reason: None,
        created_at: proposal.at.to_owned(),
        model: proposal.model,
        second_reading: proposal.second_reading.then_some(true),
        thread: Vec::new(),
    };
    review
        .initial_anchors
        .insert(comment.id.clone(), context_at(prose, range, body_revision));
    review.comments.push(comment.clone());
    Ok(comment)
}

/// The words a proposal is about and where they are now. One found earlier whose sentence she changed since has no place: it is kept
/// detached, with the words it was made on.
fn anchored(
    prose: &CommentProse<'_>,
    body_revision: &str,
    proposal: &Proposal<'_>,
) -> Option<(vivarium_core::Quote, Option<Range<usize>>)> {
    let Some(place) = proposal.place else {
        let range = proposal_range(prose, body_revision, proposal)?;
        return Some((prose.quote(range.clone())?, Some(range)));
    };
    let now = place
        .find(prose, body_revision)
        .filter(|range| writable(prose, range, proposal.proposal));
    let words = now.clone().and_then(|range| prose.quote(range));
    Some((words.unwrap_or_else(|| place.words.clone()), now))
}

/// Whether the suggested text, if there is one, can be written over the range.
fn writable(prose: &CommentProse<'_>, range: &Range<usize>, proposal: Option<&str>) -> bool {
    proposal.is_none_or(|text| prose.splice(range.clone(), text).is_some())
}

fn proposal_range(
    prose: &CommentProse<'_>,
    body_revision: &str,
    proposal: &Proposal<'_>,
) -> Option<Range<usize>> {
    match proposal.within {
        Some(passage) => prose.proposal_in(proposal.quote, passage.passage(prose, body_revision)?),
        None => prose.proposal_range(proposal.quote),
    }
}

fn missing_quote() -> EngineError {
    EngineError::Invalid("the quote could not be located in the saved prose".to_owned())
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
struct Context {
    prefix: String,
    suffix: String,
    revision: String,
    range: Range<usize>,
    // An outside edit cannot distinguish placements that already shared this context.
    #[serde(default)]
    unique: bool,
    // The range counts the words of headings, lists, quotes and tables, which earlier files left out:
    // a range without this was counted in the prose before them and is carried over when it is read.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    rich: bool,
}

/// A null context is a permanent detachment. Imported comments retain their original
/// quote context in the leaves; tracked placements follow the editor in this sidecar.
type Tracking = BTreeMap<String, Option<Context>>;

#[derive(Default, Serialize, Deserialize)]
struct TrackingFile {
    anchors: Tracking,
    pending: Option<PendingTracking>,
}

#[derive(Serialize, Deserialize)]
struct PendingTracking {
    target: String,
    anchors: Tracking,
}

impl TrackingFile {
    fn at_revision(self, revision: &str) -> Tracking {
        match self.pending {
            Some(pending) if pending.target == revision => pending.anchors,
            _ => self.anchors,
        }
    }
}

pub(crate) struct AcceptedSplice {
    pub(crate) document: Document,
    pub(crate) replaced: Range<usize>,
}

#[derive(Serialize, Deserialize)]
pub(crate) struct Pending {
    target: String,
    date: String,
    comment: Comment,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    proposed: Option<String>,
    #[serde(default)]
    applied: bool,
}

impl Pending {
    pub(crate) fn new(
        target: String,
        date: &str,
        comment: Comment,
        proposed: Option<String>,
    ) -> Self {
        Self {
            target,
            date: date.to_owned(),
            comment,
            proposed,
            applied: false,
        }
    }

    fn action(&self) -> Action<'_> {
        let comment = &self.comment;
        if let Some(proposed) = &self.proposed {
            return Action::AcceptChatProposal {
                proposal_id: &comment.id,
                quote: &comment.quote,
                proposed,
                accepted: comment.proposal.as_deref().unwrap_or_default(),
                rewritten: true,
                proposed_by: comment.author,
                decided_by: CommentAuthor::Author,
            };
        }
        if comment.status == CommentStatus::Accepted {
            Action::AcceptComment {
                comment_id: &comment.id,
                quote: &comment.quote,
                proposal: comment.proposal.as_deref().unwrap_or_default(),
                proposed_by: if comment.proposal_updated.is_some() {
                    CommentAuthor::Ai
                } else {
                    comment.author
                },
                decided_by: CommentAuthor::Author,
            }
        } else if comment.status == CommentStatus::Resolved {
            Action::ResolveComment {
                comment_id: &comment.id,
                quote: &comment.quote,
                decided_by: CommentAuthor::Author,
            }
        } else {
            Action::RejectComment {
                comment_id: &comment.id,
                quote: &comment.quote,
                reason: comment.reason,
                decided_by: CommentAuthor::Author,
            }
        }
    }
}

pub(crate) struct Review {
    work: Directory,
    pending: Sidecar,
    leaves: Sidecar,
    tracking: Sidecar,
    comments: Vec<Comment>,
    initial_anchors: Tracking,
    anchors: Tracking,
    revision: String,
}

impl Review {
    pub(crate) fn read(work: &Path, branch: &Path, revision: &str) -> Result<Self, EngineError> {
        Self::read_at(&Directory::open(work)?, branch, revision)
    }

    pub(crate) fn read_at(
        work: &Directory,
        branch: &Path,
        revision: &str,
    ) -> Result<Self, EngineError> {
        let leaves = review::leaves(work, branch)?;
        let tracking = review::tracking(work, branch)?;
        let saved = leaves.decode::<Leaves>()?.unwrap_or(Leaves {
            version: 1,
            comments: vec![],
            initial_anchors: Tracking::new(),
        });
        if saved.version != 1 {
            return Err(EngineError::Invalid("unknown leaves version".to_owned()));
        }
        let anchors = tracking
            .decode::<TrackingFile>()?
            .unwrap_or_default()
            .at_revision(revision);
        Ok(Self {
            work: work.clone(),
            pending: review::pending(work, branch)?,
            leaves,
            tracking,
            comments: saved.comments,
            initial_anchors: saved.initial_anchors,
            anchors,
            revision: revision.to_owned(),
        })
    }

    pub(crate) fn prepare(
        &mut self,
        store: &mut Store,
        pending: &Pending,
    ) -> Result<(), EngineError> {
        self.pending.save(store, pending)?;
        Ok(())
    }

    pub(crate) fn cancel(&mut self, store: &Store) -> Result<(), EngineError> {
        self.pending.clear(store)?;
        Ok(())
    }

    pub(crate) fn mark_applied(
        &mut self,
        store: &mut Store,
        pending: &mut Pending,
    ) -> Result<(), EngineError> {
        pending.applied = true;
        self.prepare(store, pending)
    }

    pub(crate) fn recover(
        &mut self,
        store: &mut Store,
        work: &Path,
        branch: &str,
        revision: &str,
    ) -> Result<(), EngineError> {
        let Some(mut pending) = self.pending.decode::<Pending>()? else {
            return Ok(());
        };
        if !pending.applied && pending.target == revision {
            // The text holds what the decision wrote: that proof is kept before the text can change
            // again, so a log that cannot be written now does not lose the decision later.
            self.mark_applied(store, &mut pending)
                .noted("comments", "applied-not-marked");
        }
        if pending.applied || pending.target == revision {
            return self.finish(store, work, branch, pending);
        }
        // A different revision supplies no proof that an unconfirmed splice was installed.
        self.cancel(store)
    }

    /// Whether a decision waits whose proof would be lost if the text changed now: one that the
    /// journal does not hold as applied yet.
    pub(crate) fn unsettled(&self) -> bool {
        self.pending.decode::<Pending>().map_or(true, |pending| {
            pending.is_some_and(|pending| !pending.applied)
        })
    }

    pub(crate) fn finish(
        &mut self,
        store: &mut Store,
        work: &Path,
        branch: &str,
        pending: Pending,
    ) -> Result<(), EngineError> {
        store.append_review_decision(
            work,
            &Decision {
                date: &pending.date,
                branch,
                action: pending.action(),
            },
            &pending.comment.id,
        )?;
        remember_outcome(store, work, branch, &pending);
        self.record(store, pending.comment, pending.proposed.as_deref())?;
        self.cancel(store)
    }

    pub(crate) fn cards(&self, document: &Document) -> Vec<CommentCard> {
        let prose = CommentProse::new(document);
        let body = prose_revision(document.body());
        let order: BTreeMap<_, _> = document
            .blocks()
            .iter()
            .enumerate()
            .map(|(index, block)| (block.id.as_str(), index))
            .collect();
        let mut live_roots = BTreeMap::new();
        let mut cards: Vec<_> = self
            .comments
            .iter()
            .map(|comment| {
                let ranges: Vec<_> =
                    self.resolve(&prose, comment, &body)
                        .map_or_else(Vec::new, |range| {
                            prose
                                .spans(range)
                                .into_iter()
                                .map(CommentRange::from)
                                .collect()
                        });
                let at = ranges
                    .first()
                    .and_then(|range| Some((*order.get(range.block_id.as_str())?, range.start)));
                let mut comment = comment.clone();
                if let Some(id) = &comment.root {
                    let live = live_roots
                        .entry(id.clone())
                        .or_insert_with(|| roots::live_id(&self.work, id));
                    if let Some(live) = live {
                        comment.root = Some(live.clone());
                    }
                }
                (
                    at.unwrap_or((usize::MAX, 0)),
                    CommentCard { comment, ranges },
                )
            })
            .collect();
        cards.extend(continuity_cards(&self.work, document));
        cards.sort_by_key(|(start, _)| *start);
        cards.into_iter().map(|(_, card)| card).collect()
    }

    pub(crate) fn track_open(
        &mut self,
        store: &mut Store,
        document: &Document,
    ) -> Result<(), EngineError> {
        self.anchors = self.placements_at(document);
        self.save_tracking(store)
    }

    pub(crate) fn stage_revision(
        &mut self,
        store: &mut Store,
        document: &Document,
        target: &str,
    ) -> Result<(), EngineError> {
        let anchors = self.placements_at(document);
        self.stage_tracking(store, target, anchors)
    }

    fn placements_at(&self, document: &Document) -> Tracking {
        let prose = CommentProse::new(document);
        let body = prose_revision(document.body());
        let mut anchors = self.anchors.clone();
        anchors.extend(
            self.comments
                .iter()
                .filter(|comment| comment.status == CommentStatus::Open)
                .map(|comment| {
                    let at = self.resolve(&prose, comment, &body);
                    (comment.id.clone(), context_at(&prose, at, &body))
                }),
        );
        anchors
    }

    pub(crate) fn stage_edits(
        &mut self,
        store: &mut Store,
        document: &Document,
        target: &str,
        placements: Vec<CommentPlacement>,
    ) -> Result<(), EngineError> {
        let prose = CommentProse::new(document);
        let body = prose_revision(document.body());
        let mut anchors = self.anchors.clone();
        for place in placements {
            let Some(comment) = self
                .comments
                .iter()
                .find(|comment| comment.id == place.id && comment.status == CommentStatus::Open)
            else {
                continue;
            };
            if self.anchors.get(&place.id).is_some_and(Option::is_none) {
                continue;
            }
            let at = range_of(&prose, place.ranges).filter(|at| quote_matches(&prose, at, comment));
            anchors.insert(place.id, context_at(&prose, at, &body));
        }
        self.stage_tracking(store, target, anchors)
    }

    pub(crate) fn stage_splice(
        &mut self,
        store: &mut Store,
        before: &Document,
        splice: &AcceptedSplice,
        target: &str,
        accepted: &str,
    ) -> Result<(), EngineError> {
        let old = CommentProse::new(before);
        let next = CommentProse::new(&splice.document);
        let old_body = prose_revision(before.body());
        let next_body = prose_revision(splice.document.body());
        let mut anchors = self.anchors.clone();
        for comment in self
            .comments
            .iter()
            .filter(|comment| comment.status == CommentStatus::Open && comment.id != accepted)
        {
            let range = self
                .resolve(&old, comment, &old_body)
                .and_then(|range| {
                    move_through_splice(range, &splice.replaced, old.len(), next.len())
                })
                .filter(|at| quote_matches(&next, at, comment));
            anchors.insert(comment.id.clone(), context_at(&next, range, &next_body));
        }
        self.stage_tracking(store, target, anchors)
    }

    fn stage_tracking(
        &mut self,
        store: &mut Store,
        target: &str,
        anchors: Tracking,
    ) -> Result<(), EngineError> {
        if anchors != self.anchors {
            let pending = PendingTracking {
                target: target.to_owned(),
                anchors,
            };
            self.tracking.save(
                store,
                &TrackingFile {
                    anchors: self.anchors.clone(),
                    pending: Some(pending),
                },
            )?;
        }
        Ok(())
    }

    pub(crate) fn advance(&mut self, store: &mut Store, target: &str) -> Result<(), EngineError> {
        self.anchors = self
            .tracking
            .decode::<TrackingFile>()?
            .unwrap_or_default()
            .at_revision(target);
        self.revision = target.to_owned();
        self.save_tracking(store)
    }

    fn save_tracking(&mut self, store: &mut Store) -> Result<(), EngineError> {
        if !self.anchors.is_empty() || self.tracking.exists() {
            self.tracking.save(
                store,
                &TrackingFile {
                    anchors: self.anchors.clone(),
                    pending: None,
                },
            )?;
        }
        Ok(())
    }

    fn resolve(
        &self,
        prose: &CommentProse<'_>,
        comment: &Comment,
        body: &str,
    ) -> Option<Range<usize>> {
        match self
            .anchors
            .get(&comment.id)
            .or_else(|| self.initial_anchors.get(&comment.id))
        {
            Some(Some(context))
                if context.revision == body || context.revision == self.revision =>
            {
                let range = if context.rich {
                    context.range.clone()
                } else {
                    prose.from_legacy(context.range.clone())?
                };
                quote_matches(prose, &range, comment).then_some(range)
            }
            Some(Some(context)) if context.unique => prose.resolve_tracked(&Quote {
                quote: comment.quote.clone(),
                prefix: context.prefix.clone(),
                suffix: context.suffix.clone(),
            }),
            Some(_) => None,
            None => prose.resolve_whole(&comment.original_anchor()),
        }
    }

    pub(crate) fn note(
        &mut self,
        store: &mut Store,
        document: &Document,
        id: String,
        ranges: Vec<CommentRange>,
        text: String,
        at: &str,
    ) -> Result<(), EngineError> {
        let prose = CommentProse::new(document);
        let at_range = range_of(&prose, ranges).ok_or(EngineError::StaleComment)?;
        let anchor = prose
            .quote(at_range.clone())
            .ok_or(EngineError::StaleComment)?;
        if !valid_uuid(&id)
            || text.trim().is_empty()
            || self.comments.iter().any(|comment| comment.id == id)
        {
            return Err(EngineError::Invalid("invalid or duplicate note".to_owned()));
        }
        self.anchors.insert(
            id.clone(),
            context_at(&prose, Some(at_range), &prose_revision(document.body())),
        );
        self.save_tracking(store)?;
        self.comments.push(Comment {
            id,
            author: CommentAuthor::Author,
            label: Some(CommentLabel::Gusto),
            root: None,
            quote: anchor.quote,
            prefix: anchor.prefix,
            suffix: anchor.suffix,
            rationale: text,
            proposal: None,
            proposal_updated: None,
            status: CommentStatus::Open,
            reason: None,
            created_at: at.to_owned(),
            model: None,
            second_reading: None,
            thread: Vec::new(),
        });
        self.save_leaves(store)
    }

    pub(crate) fn begin_discussion(
        &mut self,
        store: &mut Store,
        document: &Document,
        id: &str,
        text: Option<String>,
        at: &str,
    ) -> Result<Comment, EngineError> {
        let comment = self.open(id)?;
        self.resolve(
            &CommentProse::new(document),
            comment,
            &prose_revision(document.body()),
        )
        .ok_or(EngineError::StaleComment)?;
        match text {
            None if comment.can_resend() => Ok(comment.clone()),
            Some(text) if comment.pending_reply() == Some(text.as_str()) => Ok(comment.clone()),
            Some(text) if !text.trim().is_empty() && text.len() <= 16_384 => {
                let mut comment = comment.clone();
                comment.thread.push(CommentMessage {
                    author: CommentAuthor::Author,
                    text,
                    at: at.to_owned(),
                    model: None,
                });
                self.save_discussion(store, comment)
            }
            _ => Err(EngineError::Invalid(
                "there is no message to send".to_owned(),
            )),
        }
    }

    pub(crate) fn finish_discussion(
        &mut self,
        store: &mut Store,
        document: &Document,
        sent: &Comment,
        reply: Reply,
        at: &str,
    ) -> Result<Comment, EngineError> {
        let Reply {
            text,
            proposal,
            model,
        } = reply;
        let comment = self.open(&sent.id)?;
        if comment != sent {
            return Err(EngineError::StaleComment);
        }
        let mut comment = comment.clone();
        if let Some(proposal) = proposal.filter(|proposal| {
            let prose = CommentProse::new(document);
            self.resolve(&prose, &comment, &prose_revision(document.body()))
                .and_then(|range| prose.splice(range, proposal))
                .is_some()
        }) && comment.proposal.as_ref() != Some(&proposal)
        {
            comment.proposal_updated = Some(comment.proposal.is_some());
            comment.proposal = Some(proposal);
        }
        comment.thread.push(CommentMessage {
            author: CommentAuthor::Ai,
            text,
            at: at.to_owned(),
            model,
        });
        self.save_discussion(store, comment)
    }

    fn save_discussion(
        &mut self,
        store: &mut Store,
        updated: Comment,
    ) -> Result<Comment, EngineError> {
        let comment = self
            .comments
            .iter_mut()
            .find(|comment| comment.id == updated.id)
            .ok_or(EngineError::StaleComment)?;
        *comment = updated.clone();
        self.save_leaves(store)?;
        Ok(updated)
    }

    pub(crate) fn plan_accept(
        &self,
        document: &Document,
        id: &str,
        ranges: Vec<CommentRange>,
        quote: &str,
        proposal: &str,
        replacement: &str,
    ) -> Result<AcceptedSplice, EngineError> {
        let comment = self.open(id)?;
        if comment.quote != quote || comment.proposal.as_deref() != Some(proposal) {
            return Err(EngineError::StaleComment);
        }
        let prose = CommentProse::new(document);
        let range = self
            .resolve(&prose, comment, &prose_revision(document.body()))
            .ok_or(EngineError::StaleComment)?;
        if !prose
            .spans(range.clone())
            .into_iter()
            .map(CommentRange::from)
            .eq(ranges)
        {
            return Err(EngineError::StaleComment);
        }
        let document = if quote == replacement {
            document.clone()
        } else {
            prose
                .splice(range.clone(), replacement)
                .ok_or(EngineError::StaleComment)?
        };
        Ok(AcceptedSplice {
            document,
            replaced: range,
        })
    }

    /// The comment as it is once the author rejects it, or closes it as resolved.
    pub(crate) fn plan_close(&self, action: &CommentAction) -> Result<Comment, EngineError> {
        match action {
            CommentAction::Reject {
                id,
                proposal,
                reason,
            } => self.plan_reject(id, proposal.as_deref(), *reason),
            CommentAction::Resolve { id } => self.decide(id, CommentStatus::Resolved, None),
            _ => Err(EngineError::StaleComment),
        }
    }

    pub(crate) fn plan_reject(
        &self,
        id: &str,
        proposal: Option<&str>,
        reason: Option<CommentReason>,
    ) -> Result<Comment, EngineError> {
        if self.open(id)?.proposal.as_deref() != proposal {
            return Err(EngineError::StaleComment);
        }
        self.decide(id, CommentStatus::Rejected, reason)
    }

    /// Removes a comment's record, and where it was anchored, and keeps the quote for the decision log.
    pub(crate) fn delete(&mut self, store: &mut Store, id: &str) -> Result<String, EngineError> {
        let at = self
            .comments
            .iter()
            .position(|comment| comment.id == id)
            .ok_or(EngineError::StaleComment)?;
        let removed = self.comments.remove(at);
        self.initial_anchors.remove(id);
        self.save_leaves(store)?;
        Ok(removed.quote)
    }

    pub(crate) fn decide(
        &self,
        id: &str,
        status: CommentStatus,
        reason: Option<CommentReason>,
    ) -> Result<Comment, EngineError> {
        let mut comment = self.open(id)?.clone();
        comment.status = status;
        comment.reason = reason;
        Ok(comment)
    }

    fn record(
        &mut self,
        store: &mut Store,
        updated: Comment,
        proposed: Option<&str>,
    ) -> Result<(), EngineError> {
        let Some(saved) = self
            .comments
            .iter_mut()
            .find(|comment| comment.id == updated.id)
        else {
            return Ok(());
        };
        if saved.status != CommentStatus::Open
            || saved.quote != updated.quote
            || saved.proposal.as_deref() != proposed.or(updated.proposal.as_deref())
        {
            return Ok(());
        }
        saved.status = updated.status;
        saved.reason = updated.reason;
        saved.proposal = updated.proposal;
        self.save_leaves(store)
    }

    /// A comment of the part, open or not.
    pub(crate) fn comment(&self, id: &str) -> Option<&Comment> {
        self.comments.iter().find(|comment| comment.id == id)
    }

    fn open(&self, id: &str) -> Result<&Comment, EngineError> {
        self.comments
            .iter()
            .find(|comment| comment.id == id && comment.status == CommentStatus::Open)
            .ok_or(EngineError::StaleComment)
    }

    fn save_leaves(&mut self, store: &mut Store) -> Result<(), EngineError> {
        self.leaves.save(
            store,
            &Leaves {
                version: 1,
                comments: self.comments.clone(),
                initial_anchors: self.initial_anchors.clone(),
            },
        )?;
        Ok(())
    }
}

/// Writes down that the author accepted, edited or rejected the comment (proposal:decided).
fn remember_outcome(store: &mut Store, work: &Path, branch: &str, pending: &Pending) {
    use crate::agent::{Decided, Verdict, decided};
    let outcome = match pending.action() {
        Action::AcceptComment { .. } => Decided::Accepted,
        Action::RejectComment { .. } => Decided::Rejected,
        Action::AcceptChatProposal { rewritten, .. } if rewritten => Decided::Edited,
        Action::AcceptChatProposal { .. } => Decided::Accepted,
        _ => return,
    };
    let comment = &pending.comment;
    let label = serde_json::to_value(comment.label)
        .ok()
        .and_then(|value| value.as_str().map(str::to_owned))
        .unwrap_or_default();
    if let Ok(directory) = crate::store::Directory::open(work) {
        decided(
            store,
            &directory,
            &pending.date,
            &Verdict {
                kind: "comment",
                label: &label,
                outcome,
                id: &comment.id,
                part: Some(branch),
                quote: &comment.quote,
                proposed: comment.proposal.as_deref().unwrap_or_default(),
            },
        );
        keep_correction(store, &directory, pending, (branch, &label));
    }
}

/// The words she chose for why a comment's proposal does not fit, as the comment card offers them.
fn reason_words(reason: CommentReason) -> &'static str {
    match reason {
        CommentReason::Error => "Es un error",
        CommentReason::Estilo => "Es mi estilo",
    }
}

/// Writes down her own hand on a comment's proposal: rejected with a reason, or accepted with her words.
fn keep_correction(
    store: &mut Store,
    work: &Directory,
    pending: &Pending,
    (part, label): (&str, &str),
) {
    let comment = &pending.comment;
    let (proposed, kept, reason) = match (pending.action(), &pending.proposed) {
        (
            Action::RejectComment {
                reason: Some(reason),
                ..
            },
            _,
        ) => (
            comment.proposal.as_deref().unwrap_or_default(),
            None,
            Some(reason_words(reason)),
        ),
        (
            Action::AcceptChatProposal {
                rewritten: true, ..
            },
            Some(original),
        ) => (original.as_str(), comment.proposal.as_deref(), None),
        _ => return,
    };
    crate::agent::keep_correction(
        store,
        work,
        &crate::agent::Correction {
            at: &pending.date,
            id: &comment.id,
            kind: "comment",
            label,
            part: Some(part),
            quote: &comment.quote,
            proposed,
            kept,
            reason,
        },
    );
}

fn continuity_cards(work: &Directory, document: &Document) -> Vec<((usize, u32), CommentCard)> {
    let Ok(catalogue) = roots::catalogue(work.path(), &[]) else {
        return Vec::new();
    };
    let names = FormerNames::new(&catalogue.roots);
    if names.entries().is_empty() {
        return Vec::new();
    }
    let mut cards = Vec::new();
    for paragraph in paragraphs_of(document)
        .into_iter()
        .chain(fixed_paragraphs(document))
    {
        cards.extend(names.appearances(&paragraph.text).map(|(hit, root, _)| {
            let span = CommentSpan {
                block_id: paragraph.block_id.clone(),
                start: units(&paragraph.text[..hit.range.start]),
                end: units(&paragraph.text[..hit.range.end]),
            };
            let quote = paragraph.text[hit.range].to_owned();
            let id = format!(
                "former:{root}:{}:{}:{}",
                span.block_id, span.start, span.end
            );
            (
                (paragraph.index, span.start),
                continuity_card(id, root, quote, span),
            )
        }));
    }
    cards
}

fn continuity_card(id: String, root: &str, quote: String, span: CommentSpan) -> CommentCard {
    CommentCard {
        comment: Comment {
            id,
            author: CommentAuthor::Vivarium,
            label: Some(CommentLabel::Continuidad),
            root: Some(root.to_owned()),
            quote,
            prefix: String::new(),
            suffix: String::new(),
            rationale: String::new(),
            proposal: None,
            proposal_updated: None,
            status: CommentStatus::Open,
            reason: None,
            created_at: String::new(),
            model: None,
            second_reading: None,
            thread: Vec::new(),
        },
        ranges: vec![CommentRange::from(span)],
    }
}

fn valid_uuid(id: &str) -> bool {
    id.len() == 36
        && id.bytes().enumerate().all(|(index, ch)| match index {
            8 | 13 | 18 | 23 => ch == b'-',
            _ => ch.is_ascii_hexdigit(),
        })
}

fn range_of(prose: &CommentProse<'_>, ranges: Vec<CommentRange>) -> Option<Range<usize>> {
    let spans = ranges
        .into_iter()
        .map(CommentSpan::from)
        .collect::<Vec<_>>();
    prose.range(&spans)
}

// Anchor coordinates are relative to the prose. The prefix distinguishes these hashes from
// the full-file revisions in older anchors, which are still recognized when the branch opens.
pub(crate) fn prose_revision(body: &str) -> String {
    format!("body:{}", hash(body.as_bytes()))
}

fn context_at(
    prose: &CommentProse<'_>,
    range: Option<Range<usize>>,
    revision: &str,
) -> Option<Context> {
    let range = range?;
    let quote = prose.quote(range.clone())?;
    let unique = prose.resolve_tracked(&quote).as_ref() == Some(&range) && !in_a_run(&quote);
    Some(Context {
        prefix: quote.prefix,
        suffix: quote.suffix,
        revision: revision.to_owned(),
        range,
        unique,
        rich: prose.has_rich(),
    })
}

/// Whether a quote is one word, or that word repeated, with the same word right beside it: in a run of
/// one word, the quote moved one word along reads the same and so does its context, so after an edit
/// there is no telling which of them it was on.
fn in_a_run(quote: &vivarium_core::Quote) -> bool {
    let words = |text: &str| -> Vec<String> {
        text.split(|c: char| !c.is_alphanumeric())
            .filter(|word| !word.is_empty())
            .map(str::to_owned)
            .collect()
    };
    let inside = words(&quote.quote);
    let Some(word) = inside.first() else {
        return false;
    };
    let alone = inside.iter().all(|other| other == word);
    // The quote begins and ends where words do, so the word beside it is a whole word.
    let starts_clean = !quote.prefix.ends_with(char::is_alphanumeric)
        || !quote.quote.starts_with(char::is_alphanumeric);
    let ends_clean = !quote.suffix.starts_with(char::is_alphanumeric)
        || !quote.quote.ends_with(char::is_alphanumeric);
    alone
        && ((starts_clean && words(&quote.prefix).last() == Some(word))
            || (ends_clean && words(&quote.suffix).first() == Some(word)))
}

fn quote_matches(prose: &CommentProse<'_>, range: &Range<usize>, comment: &Comment) -> bool {
    prose
        .quote(range.clone())
        .is_some_and(|quote| quote.quote == comment.quote)
}

fn move_through_splice(
    range: Range<usize>,
    replaced: &Range<usize>,
    before: usize,
    after: usize,
) -> Option<Range<usize>> {
    if range.end <= replaced.start {
        return Some(range);
    }
    if range.start >= replaced.end {
        return Some(
            after.checked_sub(before - range.start)?..after.checked_sub(before - range.end)?,
        );
    }
    None
}

/// A comment the branch already has on a quote, open or decided.
pub(crate) struct Said {
    pub(crate) id: String,
    /// The root it says the quote contradicts, when it names one.
    pub(crate) root: Option<String>,
    pub(crate) open: bool,
    /// The second reading left it.
    pub(crate) second_reading: bool,
}

/// Whether a saved comment is a note the author keeps for herself on a passage: hers, of taste and never
/// answered. The assistants read it, and it waits for no answer.
pub(crate) fn is_private_note(comment: &serde_json::Value) -> bool {
    comment["author"] == "author"
        && comment["label"] == "gusto"
        && comment["proposal"].is_null()
        && comment["thread"].as_array().is_none_or(Vec::is_empty)
}

/// What the branch already says of a quote: reading the same text again does not say the same thing twice. A note the author
/// keeps for herself says nothing to a reader, so it holds nobody back.
pub(crate) fn said_of(work: &Directory, branch: &Path, quote: &str) -> Vec<Said> {
    review::leaves(work, branch)
        .ok()
        .and_then(|file| file.decode::<serde_json::Value>().ok())
        .flatten()
        .and_then(|value| value["comments"].as_array().cloned())
        .unwrap_or_default()
        .into_iter()
        .filter(|comment| comment["quote"] == quote && !is_private_note(comment))
        .map(|comment| Said {
            open: comment["status"] == "open",
            id: comment["id"].as_str().unwrap_or_default().to_owned(),
            root: comment["root"].as_str().map(str::to_owned),
            second_reading: comment["secondReading"] == true,
        })
        .collect()
}

/// Publication also understands leaves written by earlier fixtures holding only status.
pub(crate) fn open_comments(work: &Path, branch: &Path) -> u32 {
    let value = Directory::open(work)
        .and_then(|work| review::leaves(&work, branch))
        .ok()
        .and_then(|file| file.decode::<serde_json::Value>().ok())
        .flatten();
    let count = value
        .as_ref()
        .and_then(|value| value["comments"].as_array())
        .map_or(0, |comments| {
            comments
                .iter()
                .filter(|comment| comment["status"] == "open")
                .count()
        });
    u32::try_from(count).unwrap_or(u32::MAX)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn publishing_counts_existing_open_leaves_with_status_only() -> Result<(), EngineError> {
        let work = tempfile::tempdir()?;
        let path = work.path().join("branches/part-2.md");
        review::leaves(&Directory::open(work.path())?, &path)?.save(
            &mut Store::default(),
            &serde_json::json!({
                "comments": [{ "status": "open" }, { "status": "open" }, { "status": "resolved" }]
            }),
        )?;
        assert_eq!(open_comments(work.path(), &path), 2);
        Ok(())
    }

    /// tools-edges: a proposal on a word inside a run of the same word, taken away before the editor
    /// first loads the part, detaches instead of moving to the next of them.
    #[test]
    fn a_proposal_inside_a_run_of_one_word_detaches_rather_than_moving_to_the_next()
    -> Result<(), Box<dyn std::error::Error>> {
        let folder = tempfile::tempdir()?;
        let work = Directory::open(folder.path())?;
        let branch = folder.path().join("branches/part-2.md");
        std::fs::create_dir_all(branch.parent().ok_or("no folder")?)?;
        let run = vec!["no"; 20].join(" ");
        let head = "---\ntype: Branch\nx-vivarium-level: part\n---\n\n";
        std::fs::write(&branch, format!("{head}Empieza aquí. {run}. Termina.\n"))?;
        let proposal = Proposal {
            quote: "no",
            label: Some(CommentLabel::Gusto),
            root: None,
            within: None,
            place: None,
            rationale: "Sobra uno.",
            proposal: None,
            model: None,
            second_reading: false,
            at: "2026-12-19T10:00:00Z",
        };
        let made = propose_with_id(
            &mut Store::default(),
            &work,
            &branch,
            &proposal,
            "c1".to_owned(),
        )?;
        assert_eq!(made.quote, "no");

        // The word it was on goes, outside Vivarium, before the editor ever opens the part.
        let shorter = vec!["no"; 19].join(" ");
        let source = format!("{head}Empieza aquí. {shorter}. Termina.\n");
        std::fs::write(&branch, &source)?;
        let document = Document::parse(source.clone());
        let review = Review::read_at(&work, &branch, &hash(source.as_bytes()))?;

        let cards = review.cards(&document);
        let card = cards
            .iter()
            .find(|card| card.comment.id == "c1")
            .ok_or("no card")?;
        assert!(
            card.ranges.is_empty(),
            "the comment moved to another word: {:?}",
            card.ranges
        );
        Ok(())
    }

    #[test]
    fn a_branch_without_leaves_has_no_open_comments() -> Result<(), EngineError> {
        let work = tempfile::tempdir()?;
        let branch = work.path().join("branches/part-2.md");
        assert_eq!(open_comments(work.path(), &branch), 0);
        Ok(())
    }
}
