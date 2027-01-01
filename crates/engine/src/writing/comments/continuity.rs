//! The cards of continuity: where the text still calls a root by a name it had before. No comment is saved for them; they
//! are read from the roots each time the cards of a part are shown.

use vivarium_core::{CommentSpan, Document};

use super::{Comment, CommentCard, CommentRange, CommentStatus};
use crate::base::who::CommentAuthor;
use crate::kit::CommentLabel;
use crate::roots::{self, FormerNames};
use crate::store::Directory;
use crate::text::paragraphs::{fixed_paragraphs, paragraphs_of, units};

/// One card for each former name the text holds, with the paragraph and the place where it starts.
pub(super) fn cards(work: &Directory, document: &Document) -> Vec<((usize, u32), CommentCard)> {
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
            ((paragraph.index, span.start), card(id, root, quote, span))
        }));
    }
    cards
}

fn card(id: String, root: &str, quote: String, span: CommentSpan) -> CommentCard {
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
