//! Review cards are read from the branch's leaves. Anchor placements are derived from
//! the prose, with permanent detachments and refreshed context kept by the store.

use std::{collections::BTreeMap, ops::Range, path::Path};

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use ts_rs::TS;
use vivarium_core::{CommentProse, CommentSpan, Document, Quote};

use crate::{
    error::EngineError,
    payload::Block,
    random,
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
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
pub struct CommentMessage {
    /// Who wrote it.
    pub author: CommentAuthor,
    /// Its text.
    pub text: String,
    /// When it was written.
    pub at: String,
}

/// A version 1 comment as recorded in a leaves file.
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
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
    /// Whether the author has made a decision.
    pub status: CommentStatus,
    /// Why the author declined it, if given.
    pub reason: Option<CommentReason>,
    /// When it was created.
    pub created_at: String,
    /// Messages recorded with it.
    pub thread: Vec<CommentMessage>,
}

impl Comment {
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
    },
    /// Reject a comment.
    Reject {
        /// The open comment.
        id: String,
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
    pub(crate) selection: Option<(&'a str, &'a [CommentSpan])>,
    pub(crate) rationale: &'a str,
    pub(crate) proposal: Option<&'a str>,
    pub(crate) at: &'a str,
}

/// Keeps an agent's comment on saved prose under the same review lock and store as author notes.
pub(crate) fn propose(
    store: &mut Store,
    work: &Directory,
    branch: &Path,
    proposal: &Proposal<'_>,
) -> Result<Comment, EngineError> {
    let relative = branch
        .strip_prefix(work.path())
        .map_err(std::io::Error::other)?;
    let source = String::from_utf8(work.read(relative)?).map_err(std::io::Error::other)?;
    let revision = hash(source.as_bytes());
    let document = Document::parse(source);
    let prose = CommentProse::new(&document);
    let body_revision = prose_revision(document.body());
    let range = proposal_range(&prose, &body_revision, proposal).ok_or_else(missing_quote)?;
    let anchor = prose.quote(range.clone()).ok_or_else(missing_quote)?;
    let mut review = Review::read_at(work, branch, &revision)?;
    let comment = Comment {
        id: random::uuid()?,
        author: CommentAuthor::Ai,
        label: proposal.label,
        root: proposal.root.map(str::to_owned),
        quote: anchor.quote,
        prefix: anchor.prefix,
        suffix: anchor.suffix,
        rationale: proposal.rationale.to_owned(),
        proposal: proposal.proposal.map(str::to_owned),
        status: CommentStatus::Open,
        reason: None,
        created_at: proposal.at.to_owned(),
        thread: Vec::new(),
    };
    review.initial_anchors.insert(
        comment.id.clone(),
        context_at(&prose, Some(range), &body_revision),
    );
    review.comments.push(comment.clone());
    review.save_leaves(store)?;
    Ok(comment)
}

fn proposal_range(
    prose: &CommentProse<'_>,
    body_revision: &str,
    proposal: &Proposal<'_>,
) -> Option<Range<usize>> {
    match proposal.selection {
        Some((base, spans)) if base == body_revision => {
            prose.proposal_in(proposal.quote, prose.range(spans)?)
        }
        Some(_) => None,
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
    #[serde(default)]
    applied: bool,
}

impl Pending {
    pub(crate) fn new(target: String, date: &str, comment: Comment) -> Self {
        Self {
            target,
            date: date.to_owned(),
            comment,
            applied: false,
        }
    }

    fn action(&self) -> Action<'_> {
        let comment = &self.comment;
        if comment.status == CommentStatus::Accepted {
            Action::AcceptComment {
                comment_id: &comment.id,
                quote: &comment.quote,
                proposal: comment.proposal.as_deref().unwrap_or_default(),
                proposed_by: comment.author,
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

    fn read_at(work: &Directory, branch: &Path, revision: &str) -> Result<Self, EngineError> {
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
        let Some(pending) = self.pending.decode::<Pending>()? else {
            return Ok(());
        };
        if pending.applied || pending.target == revision {
            return self.finish(store, work, branch, pending);
        }
        // A different revision supplies no proof that an unconfirmed splice was installed.
        self.cancel(store)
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
        self.record(store, pending.comment)?;
        self.cancel(store)
    }

    pub(crate) fn cards(&self, document: &Document) -> Vec<CommentCard> {
        let prose = CommentProse::new(document);
        let body = prose_revision(document.body());
        let mut cards: Vec<_> = self
            .comments
            .iter()
            .map(|comment| {
                let at = self.resolve(&prose, comment, &body);
                let ranges = at.clone().map_or_else(Vec::new, |range| {
                    prose
                        .spans(range)
                        .into_iter()
                        .map(CommentRange::from)
                        .collect()
                });
                (
                    at.map_or(usize::MAX, |range| range.start),
                    CommentCard {
                        comment: comment.clone(),
                        ranges,
                    },
                )
            })
            .collect();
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
                quote_matches(prose, &context.range, comment).then(|| context.range.clone())
            }
            Some(Some(context)) if context.unique => prose.resolve_tracked(&Quote {
                quote: comment.quote.clone(),
                prefix: context.prefix.clone(),
                suffix: context.suffix.clone(),
            }),
            Some(_) => None,
            None => prose.resolve(&comment.original_anchor()),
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
            label: None,
            root: None,
            quote: anchor.quote,
            prefix: anchor.prefix,
            suffix: anchor.suffix,
            rationale: text,
            proposal: None,
            status: CommentStatus::Open,
            reason: None,
            created_at: at.to_owned(),
            thread: Vec::new(),
        });
        self.save_leaves(store)
    }

    pub(crate) fn plan_accept(
        &self,
        document: &Document,
        id: &str,
        ranges: Vec<CommentRange>,
        quote: &str,
        proposal: &str,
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
        let document = if quote == proposal {
            document.clone()
        } else {
            prose
                .splice(range.clone(), proposal)
                .ok_or(EngineError::StaleComment)?
        };
        Ok(AcceptedSplice {
            document,
            replaced: range,
        })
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

    fn record(&mut self, store: &mut Store, updated: Comment) -> Result<(), EngineError> {
        let Some(saved) = self
            .comments
            .iter_mut()
            .find(|comment| comment.id == updated.id)
        else {
            return Ok(());
        };
        if saved.status != CommentStatus::Open
            || saved.quote != updated.quote
            || saved.proposal != updated.proposal
        {
            return Ok(());
        }
        saved.status = updated.status;
        saved.reason = updated.reason;
        self.save_leaves(store)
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
    let unique = prose.resolve_tracked(&quote).as_ref() == Some(&range);
    Some(Context {
        prefix: quote.prefix,
        suffix: quote.suffix,
        revision: revision.to_owned(),
        range,
        unique,
    })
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

    #[test]
    fn a_branch_without_leaves_has_no_open_comments() -> Result<(), EngineError> {
        let work = tempfile::tempdir()?;
        let branch = work.path().join("branches/part-2.md");
        assert_eq!(open_comments(work.path(), &branch), 0);
        Ok(())
    }
}
