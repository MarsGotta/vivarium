use std::ops::Range;

use serde::{Deserialize, Serialize};
use vivarium_core::{CommentProse, CommentSpan, Quote};

use crate::team::payload::ReviewSelection;

/// Position in the saved prose and enough context to identify the same passage after a save.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub(crate) struct ChatAnchor {
    position: Range<usize>,
    prefix: String,
    suffix: String,
    relocatable: bool,
}

impl ChatAnchor {
    pub(crate) fn capture(
        prose: &CommentProse<'_>,
        spans: &[CommentSpan],
    ) -> Option<(String, Self)> {
        let position = prose.range(spans)?;
        let quote = prose.passage(position.clone())?;
        let relocatable = prose.resolve_passage(&quote).as_ref() == Some(&position);
        Some((
            quote.quote,
            Self {
                position,
                prefix: quote.prefix,
                suffix: quote.suffix,
                relocatable,
            },
        ))
    }

    pub(crate) fn proposal_range(
        selection: Option<&ReviewSelection>,
        anchor: Option<&Self>,
        selected: Option<&str>,
        prose: &CommentProse<'_>,
        revision: &str,
        quote: &str,
    ) -> Option<Range<usize>> {
        let Some(selection) = selection else {
            return prose.proposal_range(quote);
        };
        let within = if let Some((anchor, selected)) = anchor.zip(selected) {
            let same = selection.revision == revision;
            let Some(within) = anchor.locate(prose, same, selected) else {
                // She went on writing in the passage itself: its other words are still hers to have changed.
                return prose.once(quote).filter(|_| selected.contains(quote));
            };
            within
        } else {
            // Previous conversations only saved editor ranges and the original revision.
            if selection.revision != revision {
                return None;
            }
            let spans = selection
                .ranges
                .iter()
                .cloned()
                .map(CommentSpan::from)
                .collect::<Vec<_>>();
            let within = prose.range(&spans)?;
            (prose.quote(within.clone())?.quote == selected?).then_some(within)?
        };
        prose.proposal_in(quote, within)
    }

    fn locate(
        &self,
        prose: &CommentProse<'_>,
        same_revision: bool,
        selected: &str,
    ) -> Option<Range<usize>> {
        let quote = Quote {
            quote: selected.to_owned(),
            prefix: self.prefix.clone(),
            suffix: self.suffix.clone(),
        };
        if same_revision && prose.passage(self.position.clone()).as_ref() == Some(&quote) {
            return Some(self.position.clone());
        }
        self.relocatable
            .then(|| prose.resolve_passage(&quote))
            .flatten()
    }
}
