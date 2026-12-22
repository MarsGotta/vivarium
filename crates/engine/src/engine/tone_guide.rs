//! What the Tono's and the practice guide's views need beyond their own text (DocTono, DocGuia): how many findings
//! Comprobar reports across the work for each «nunca» rule that names one of its checks, and what the practice log says
//! was worked on. And the two changes the guide's view makes to one of its paragraphs: «Dar por asentado» and ticking an
//! item of the list before publishing, each one write of the guide through the store over the bytes it was read from.

use std::path::Path;
use std::sync::Arc;

use vivarium_core::{
    Caps, Document, NeverRule, SlipKind, StyleFinding, StyleKind, settle_practice, toggle_task,
};

use super::{Engine, lock};
use crate::document_views::{
    DocumentView, DocumentViewReceipt, GuideViewAction, ToneFacts, ViewContext, ViewLinks, tone,
};
use crate::error::EngineError;
use crate::payload::NormKind;
use crate::store::{self, Directory};
use crate::{kit, tree};

/// What Comprobar finds across the work's parts, for the counts of the Tono's «nunca» rules.
pub(super) struct Findings {
    slips: Vec<SlipKind>,
    disabled: Vec<NormKind>,
    style: Vec<StyleFinding>,
    caps: Caps,
}

impl Findings {
    /// How many findings Comprobar reports for `rule` across the work, when it makes that check: a norm rule the author
    /// left on, a cap the author set, or a word the author forbade or capped. None for any other rule.
    pub(super) fn count(&self, rule: &NeverRule) -> Option<u32> {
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

impl Engine {
    /// The Tono's Vista: its text read with the roots' whole names, and what Comprobar finds across the work for each
    /// «nunca» rule that names one of its checks.
    pub(super) fn tone_document_view(
        &self,
        work: &Path,
        document: &Document,
        context: &ViewContext<'_>,
        catalogue: &crate::payload::RootCatalogue,
    ) -> DocumentView {
        let names: Vec<(String, String)> = catalogue
            .roots
            .iter()
            .map(|root| (root.id.clone(), root.name.clone()))
            .collect();
        let findings = self.work_findings(work);
        let facts = ToneFacts {
            names: &names,
            found: &|rule| findings.count(rule),
        };
        DocumentView::Tone {
            tone: Box::new(tone(document, context, &facts)),
        }
    }

    /// What Comprobar finds across the work's parts: the norm slips of every part, and what goes past the caps.
    pub(super) fn work_findings(&self, work: &Path) -> Findings {
        let kit = self.work_kit(work);
        let space = self.root().unwrap_or_default();
        let caps = crate::style::caps_of(&space, work);
        let mut findings = Findings {
            slips: Vec::new(),
            disabled: self.norm_disabled().unwrap_or_default(),
            style: Vec::new(),
            caps,
        };
        let Ok(directory) = Directory::open(work) else {
            return findings;
        };
        for node in tree::scan_open(&directory, &kit)
            .iter()
            .filter(|node| kit.is_publishable(&node.level.id))
        {
            let Some(text) = directory
                .read(Path::new(&node.id))
                .ok()
                .and_then(|bytes| String::from_utf8(bytes).ok())
            else {
                continue;
            };
            let document = Document::parse(text);
            findings
                .slips
                .extend(vivarium_core::check(&document).iter().map(|slip| slip.kind));
            findings
                .style
                .extend(vivarium_core::style_findings(&document, &findings.caps));
        }
        findings
    }

    /// The practice log's entries, newest first: the space's log, or, when it holds none, the rows of the guide's own
    /// table of it.
    pub(super) fn practice_log(&self, guide: &str) -> Vec<String> {
        let Some(config) = kit::preparation(&self.kit) else {
            return Vec::new();
        };
        let space = lock(&self.state).root().ok().map(Path::to_path_buf);
        let log = space
            .and_then(|space| Directory::open(&space).ok())
            .and_then(|space| space.read(Path::new(&config.practice_log)).ok())
            .and_then(|bytes| String::from_utf8(bytes).ok())
            .map(|log| vivarium_core::practice_log_entries(&log))
            .unwrap_or_default();
        if log.is_empty() {
            vivarium_core::table_entries(guide, &[config.practice_log_title])
        } else {
            log
        }
    }

    /// «Dar por asentado» or ticking an item of the list before publishing, from the guide's view: one write of the
    /// guide through the store, over the bytes the view was read from (`base`); `today` is `YYYY-MM-DD`. The editor that
    /// holds the guide reads it again after.
    ///
    /// # Errors
    /// When the guide changed since it was read (nothing is written), when the paragraph is not there or holds no such
    /// thing, or when the folder does not let the file be written.
    pub fn guide_view_action(
        &self,
        base: &str,
        action: &GuideViewAction,
        today: &str,
    ) -> Result<DocumentViewReceipt, EngineError> {
        let relative = super::space_documents::guide_path(self)?;
        let words = kit::view_words(&self.kit);
        let mut state = lock(&self.state);
        let space = Directory::open(state.root()?)?;
        let _files = store::review::lock_at(&space)?;
        let source = saved_at(&space, &relative, base)?;
        // The ids the view named are the editor's when the guide is open in it, and the file's own otherwise; on the phone
        // always the file's own.
        let editors = state.space_open.as_ref().filter(|_| !self.phone);
        let document = match editors.and_then(|open| open.guide()) {
            Some((open, hash)) if hash == base => open,
            _ => Arc::new(Document::parse(source)),
        };
        let changed = guide_change(&document, action, &words, today)?;
        state
            .store
            .write_in(&space, &relative, changed.as_bytes(), base)?;
        // The phone's writing screen keeps the guide: its next save finds another file and asks her.
        state.space_open = state.space_open.take().filter(|_| self.phone);
        Ok(DocumentViewReceipt {
            revision: store::hash(changed.as_bytes()),
        })
    }
}

/// The file's text, when it is still the bytes `base` names; otherwise someone changed it since it was read.
fn saved_at(space: &Directory, relative: &Path, base: &str) -> Result<String, EngineError> {
    let source = String::from_utf8(space.read(relative)?)
        .map_err(|_| EngineError::Invalid("the file is not UTF-8 text".to_owned()))?;
    if store::hash(source.as_bytes()) == base {
        Ok(source)
    } else {
        Err(EngineError::ExternalEditConflict)
    }
}

/// The guide's text after the change its view asks of one paragraph, found by the id the view gave it.
fn guide_change(
    document: &Document,
    action: &GuideViewAction,
    words: &vivarium_core::ViewWords,
    today: &str,
) -> Result<String, EngineError> {
    let index = document
        .blocks()
        .iter()
        .position(|block| block.id == action.block_id())
        .ok_or(EngineError::ExternalEditConflict)?;
    let changed = match action {
        GuideViewAction::Settle { .. } => {
            let today = super::document_views::day_of(today)
                .ok_or_else(|| EngineError::Invalid("today".to_owned()))?;
            let names = vivarium_core::MentionNames::default();
            let context = ViewContext {
                words,
                names: &names,
                threads: &[],
                links: ViewLinks::default(),
                today: None,
            };
            let parts = crate::document_views::guide_parts(document, &context);
            settle_practice(document, &parts, index, words, today)
        }
        GuideViewAction::Check { item, checked, .. } => toggle_task(
            document,
            index,
            usize::try_from(*item).unwrap_or(usize::MAX),
            *checked,
        ),
    };
    changed.map_err(|error| EngineError::Invalid(error.to_string()))
}
