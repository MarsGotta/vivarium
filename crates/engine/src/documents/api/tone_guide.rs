//! What the Tono's and the practice guide's views need beyond their own text (DocTono, DocGuia): how many findings
//! Revisar reports across the work for each «nunca» rule that names one of its checks, and what the practice log says
//! was worked on. And the two changes the guide's view makes to one of its paragraphs: «Dar por asentado» and ticking an
//! item of the list before publishing, each one write of the guide through the store over the bytes it was read from.

use std::path::Path;
use std::sync::Arc;

use vivarium_core::{Document, settle_practice, toggle_task};

use crate::base::error::EngineError;
use crate::documents::tone_guide::{Findings, saved_at};
use crate::documents::views::{
    self, DocumentView, DocumentViewReceipt, GuideViewAction, ToneFacts, ViewContext, ViewLinks,
    tone,
};
use crate::engine::Engine;
use crate::kit;
use crate::roots::payload::RootCatalogue;
use crate::store::{self, Directory};
use crate::voice::style;

impl Engine {
    /// The Tono's Vista: its text read with the roots' whole names, and what Revisar finds across the work for each
    /// «nunca» rule that names one of its checks.
    pub(crate) fn tone_document_view(
        &self,
        work: &Path,
        document: &Document,
        context: &ViewContext<'_>,
        catalogue: &RootCatalogue,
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

    /// What Revisar finds across the work's parts: the norm slips of every part, and what goes past the caps.
    pub(crate) fn work_findings(&self, work: &Path) -> Findings {
        let space = self.root().unwrap_or_default();
        let caps = style::caps_of(&space, work);
        let mut findings = Findings {
            slips: Vec::new(),
            disabled: self.norm_disabled().unwrap_or_default(),
            style: Vec::new(),
            caps,
        };
        let Ok(opened) = self.opened_work(work) else {
            return findings;
        };
        for node in opened
            .nodes()
            .iter()
            .filter(|node| opened.kit().is_publishable(&node.level.id))
        {
            let Some(text) = opened.text(&node.id) else {
                continue;
            };
            let document = Document::parse(text.to_owned());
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
    pub(crate) fn practice_log(&self, guide: &str) -> Vec<String> {
        let Some(config) = kit::preparation(&self.kit) else {
            return Vec::new();
        };
        let space = self.state().root().ok().map(Path::to_path_buf);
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
    /// guide through the store, over the bytes the view was read from (`base`). The editor that
    /// holds the guide reads it again after.
    ///
    /// # Errors
    /// When the guide changed since it was read (nothing is written), when the paragraph is not there or holds no such
    /// thing, or when the folder does not let the file be written.
    pub fn guide_view_action(
        &self,
        base: &str,
        action: &GuideViewAction,
    ) -> Result<DocumentViewReceipt, EngineError> {
        let relative = super::space_documents::guide_path(self)?;
        let words = kit::view_words(&self.kit);
        let mut state = self.state();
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
        let changed = guide_change(&document, action, &words, &self.today())?;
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
            let today =
                views::day_of(today).ok_or_else(|| EngineError::Invalid("today".to_owned()))?;
            let names = vivarium_core::MentionNames::default();
            let context = ViewContext {
                words,
                names: &names,
                threads: &[],
                links: ViewLinks::default(),
                today: None,
            };
            let parts = views::guide_parts(document, &context);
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
