//! The review of one part: its cards are read from the branch's leaves, each where it is now in the text, and written
//! back through the store.

mod anchors;
mod continuity;
mod decisions;
mod discussion;
mod learned;
pub(crate) mod merge;
mod noted;
mod proposals;
mod records;
mod travel;

pub(crate) use anchors::prose_revision;
pub(crate) use decisions::{AcceptedSplice, Pending};
pub(crate) use discussion::Reply;
pub(crate) use noted::{is_private_note, open_comments, said_of};
pub(crate) use proposals::{Place, Proposal, propose, propose_with_id};
pub use records::{
    Comment, CommentAction, CommentCard, CommentEditState, CommentMessage, CommentPlacement,
    CommentRange, CommentReceipt, CommentStatus,
};
pub(crate) use travel::{join_notes, notes_of, record_card, take_notes};

use std::collections::BTreeMap;
use std::path::Path;

use anchors::{Context, Tracking, TrackingFile, context_at, range_of};
use serde::{Deserialize, Serialize};
use vivarium_core::{CommentProse, Document};

use crate::base::error::EngineError;
use crate::base::who::CommentAuthor;
use crate::kit::CommentLabel;
use crate::roots;
use crate::store::review::{self, Sidecar};
use crate::store::{Directory, Store};

#[derive(Serialize, Deserialize)]
struct Leaves {
    version: u8,
    comments: Vec<Comment>,
    // A proposal and its initial placement are saved together. Later edits use the tracking sidecar.
    #[serde(default, skip_serializing_if = "Tracking::is_empty")]
    initial_anchors: Tracking,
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

    /// The cards a view of the part shows, in the order of its prose: its comments where they are now, and the cards of
    /// continuity.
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
                let ranges = self.ranges_in(&prose, comment, &body);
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
        cards.extend(continuity::cards(&self.work, document));
        cards.sort_by_key(|(start, _)| *start);
        cards.into_iter().map(|(_, card)| card).collect()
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

fn valid_uuid(id: &str) -> bool {
    id.len() == 36
        && id.bytes().enumerate().all(|(index, ch)| match index {
            8 | 13 | 18 | 23 => ch == b'-',
            _ => ch.is_ascii_hexdigit(),
        })
}
