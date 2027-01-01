//! What an assistant found in the text of a part: looked for again when it is kept, and kept with where it is.

use std::ops::Range;
use std::path::Path;

use vivarium_core::{CommentProse, Document};

use crate::base::assistants::Model;
use crate::base::error::EngineError;
use crate::base::random;
use crate::base::who::CommentAuthor;
use crate::kit::CommentLabel;
use crate::store::{Directory, Store, hash};
use crate::tree;
use crate::writing::comments::{
    Comment, CommentStatus, Context, Review, context_at, prose_revision,
};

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

/// Where an assistant found something. The author goes on writing while it answers, so what it found is looked for again in her text as it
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

/// Keeps an assistant's comments on saved prose in one write under the review lock.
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
    let verse = tree::is_verse(work.path(), &relative.to_string_lossy());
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
