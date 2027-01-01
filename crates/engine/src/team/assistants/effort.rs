//! How much a model thinks before it answers: the levels, and the one a run is given when the level kept is
//! not one the model that runs admits.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::base::assistants::Model;

/// How much a model thinks before it answers, from the least to the most. Which of them a model admits is
/// the tool's to say.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq, PartialOrd, Ord, Serialize, TS)]
#[serde(rename_all = "lowercase")]
pub enum Effort {
    Low,
    Medium,
    High,
    Xhigh,
    Max,
    Ultra,
}

/// What a tool is given while its list is not known.
const CLAUDE: &[Effort] = &[
    Effort::Low,
    Effort::Medium,
    Effort::High,
    Effort::Xhigh,
    Effort::Max,
];
const CODEX: &[Effort] = &[Effort::Low, Effort::Medium, Effort::High, Effort::Xhigh];

impl Effort {
    pub(crate) fn word(self) -> &'static str {
        match self {
            Effort::Low => "low",
            Effort::Medium => "medium",
            Effort::High => "high",
            Effort::Xhigh => "xhigh",
            Effort::Max => "max",
            Effort::Ultra => "ultra",
        }
    }

    /// The level a tool calls `word`; none for a word this app does not know.
    pub(crate) fn named(word: &str) -> Option<Self> {
        [CLAUDE, &[Effort::Ultra]]
            .concat()
            .into_iter()
            .find(|effort| effort.word() == word)
    }

    /// The level a run of `tool` is given for this one: the same if the model admits it, else the closest
    /// lower one, else none, and then no flag is sent. `admitted` is the model's own levels when its list is
    /// known. Claude is never given `ultra`, whatever a list says.
    pub(crate) fn fitted(self, tool: Model, admitted: Option<&[Effort]>) -> Option<Effort> {
        let ceiling = match tool {
            Model::Claude => CLAUDE,
            Model::Codex => CODEX,
        };
        admitted
            .unwrap_or(ceiling)
            .iter()
            .copied()
            .filter(|level| *level <= self && (tool == Model::Codex || *level != Effort::Ultra))
            .max()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::team::assistants::effort::Effort::High;
    use crate::team::assistants::effort::Effort::Low;
    use crate::team::assistants::effort::Effort::Max;
    use crate::team::assistants::effort::Effort::Medium;
    use crate::team::assistants::effort::Effort::Ultra;
    use crate::team::assistants::effort::Effort::Xhigh;

    #[test]
    fn a_level_the_model_admits_is_kept_and_another_goes_to_the_closest_lower_one() {
        let opus_4_6 = [Low, Medium, High, Max];
        assert_eq!(Max.fitted(Model::Claude, Some(&opus_4_6)), Some(Max));
        assert_eq!(Xhigh.fitted(Model::Claude, Some(&opus_4_6)), Some(High));
        assert_eq!(Low.fitted(Model::Codex, Some(&[Medium, High])), None);
        assert_eq!(High.fitted(Model::Claude, Some(&[])), None);
    }

    #[test]
    fn without_a_list_the_tool_says_how_far_and_claude_is_never_given_ultra() {
        assert_eq!(Ultra.fitted(Model::Claude, None), Some(Max));
        assert_eq!(Max.fitted(Model::Codex, None), Some(Xhigh));
        assert_eq!(Ultra.fitted(Model::Codex, None), Some(Xhigh));
        assert_eq!(Ultra.fitted(Model::Claude, Some(&[Low, Ultra])), Some(Low));
        assert_eq!(Ultra.fitted(Model::Codex, Some(&[Low, Ultra])), Some(Ultra));
    }

    #[test]
    fn a_level_is_read_by_the_tools_word_and_an_unknown_one_is_no_level() {
        assert_eq!(Effort::named("xhigh"), Some(Xhigh));
        assert_eq!(Effort::named("ultra"), Some(Ultra));
        assert_eq!(Effort::named("minimal"), None);
    }
}
