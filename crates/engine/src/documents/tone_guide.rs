//! What the Tono's and the practice guide's views need beyond their own text (DocTono, DocGuia): how many findings
//! Revisar reports across the work for each «nunca» rule that names one of its checks, and what the practice log says
//! was worked on. And the two changes the guide's view makes to one of its paragraphs: «Dar por asentado» and ticking an
//! item of the list before publishing, each one write of the guide through the store over the bytes it was read from.

use std::path::Path;

use vivarium_core::{Caps, NeverRule, SlipKind, StyleFinding, StyleKind};

use crate::base::error::EngineError;
use crate::store::{self, Directory};
use crate::text::payload::NormKind;

/// What Revisar finds across the work's parts, for the counts of the Tono's «nunca» rules.
pub(crate) struct Findings {
    pub(crate) slips: Vec<SlipKind>,
    pub(crate) disabled: Vec<NormKind>,
    pub(crate) style: Vec<StyleFinding>,
    pub(crate) caps: Caps,
}

impl Findings {
    /// How many findings Revisar reports for `rule` across the work, when it makes that check: a norm rule the author
    /// left on, a cap the author set, or a word the author forbade or capped. None for any other rule.
    pub(crate) fn count(&self, rule: &NeverRule) -> Option<u32> {
        let found = match rule {
            NeverRule::Dash => self.slips(SlipKind::Dash, NormKind::Dash),
            NeverRule::Quotes => self.slips(SlipKind::Quotes, NormKind::Quotes),
            NeverRule::Opening => self.slips(SlipKind::Opening, NormKind::Opening),
            NeverRule::Dots => self.slips(SlipKind::Dots, NormKind::Dots),
            NeverRule::Space => self.slips(SlipKind::Space, NormKind::Space),
            NeverRule::MeanSentence => {
                self.capped(self.caps.sentence_mean, StyleKind::MeanSentence)
            }
            NeverRule::Comparison => self.capped(self.caps.comparisons, StyleKind::Comparison),
            NeverRule::Chained => self.capped(self.caps.chained, StyleKind::Chained),
            NeverRule::Term(term) => self.term(term),
        }?;
        u32::try_from(found).ok()
    }

    fn slips(&self, kind: SlipKind, rule: NormKind) -> Option<usize> {
        (!self.disabled.contains(&rule))
            .then(|| self.slips.iter().filter(|slip| **slip == kind).count())
    }

    fn capped(&self, cap: Option<usize>, kind: StyleKind) -> Option<usize> {
        cap.map(|_| self.style.iter().filter(|found| found.kind == kind).count())
    }

    fn term(&self, term: &str) -> Option<usize> {
        let key = term.to_lowercase();
        let capped = self
            .caps
            .forbidden
            .iter()
            .any(|word| word.to_lowercase() == key)
            || self
                .caps
                .limits
                .iter()
                .any(|(word, _)| word.to_lowercase() == key);
        capped.then(|| {
            self.style
                .iter()
                .filter(|found| {
                    found
                        .term
                        .as_deref()
                        .is_some_and(|word| word.to_lowercase() == key)
                })
                .count()
        })
    }
}

/// The file's text, when it is still the bytes `base` names; otherwise someone changed it since it was read.
pub(crate) fn saved_at(
    space: &Directory,
    relative: &Path,
    base: &str,
) -> Result<String, EngineError> {
    let source = String::from_utf8(space.read(relative)?)
        .map_err(|_| EngineError::Invalid("the file is not UTF-8 text".to_owned()))?;
    if store::hash(source.as_bytes()) == base {
        Ok(source)
    } else {
        Err(EngineError::ExternalEditConflict)
    }
}
