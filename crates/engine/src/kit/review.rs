//! What the AI reads a text for, and the label each of its comments carries.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::kit::payload::ReviewLens;

#[derive(Clone, Deserialize)]
pub(crate) struct ReviewCriterion {
    #[serde(flatten)]
    pub(crate) lens: ReviewLens,
    pub(crate) labels: Vec<CommentLabel>,
    pub(crate) criteria: String,
    /// The lens is offered only while the author has «Pulir mi voz» on.
    #[serde(default, rename = "needsPolish")]
    pub(crate) needs_polish: bool,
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

impl CommentLabel {
    /// The word the files and the assistants' records hold for it.
    pub(crate) fn word(self) -> &'static str {
        match self {
            Self::Norma => "norma",
            Self::Oficio => "oficio",
            Self::Voz => "voz",
            Self::Continuidad => "continuidad",
            Self::Gusto => "gusto",
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_word_of_a_comment_label_is_the_one_its_file_holds() -> Result<(), serde_json::Error> {
        use CommentLabel::{Continuidad, Gusto, Norma, Oficio, Voz};
        for label in [Norma, Oficio, Voz, Continuidad, Gusto] {
            assert_eq!(serde_json::to_value(label)?, label.word());
        }
        Ok(())
    }
}
