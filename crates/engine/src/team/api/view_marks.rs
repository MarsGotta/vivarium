//! «Preparar para la vista»: the AI proposes the marks a document's view recognises and the block
//! lacks, and the author accepts each one. What a run would read, the run itself (on demand only, and
//! stoppable), the proposals waiting for the author, and accepting one or setting it aside.
//!
//! The proposals are paragraphs for a document (`proposals::paragraphs`): accepting one writes
//! that block, and only that block, through the store, over the revision it was read at.

use std::path::Path;
use std::sync::{Arc, mpsc};

use vivarium_core::{Document, has_view_marks, holds_paragraphs};

use crate::base::assistants::Model;
use crate::base::error::EngineError;
use crate::base::random;
use crate::base::trouble_log::Heeded;
use crate::base::who::CommentAuthor;
use crate::engine::{Engine, lock_state};
use crate::kit;
use crate::store::{self, Action, Decision, Directory, Store, layout};
use crate::story::api::presence;
use crate::team::api::room::Lane;
use crate::team::assistants::Task;
use crate::team::payload::ReviewStage;
use crate::team::proposals::{
    self, Held, MarksTarget as Target, ParagraphChange, ParagraphProposal, ProposalKind,
    ViewDocument, ViewMarksOutcome, ViewMarksReading, applied_marks as applied, capitalized,
    head_name, judged_example, judged_marks as judged, marked_source as source_of,
    marks_reader as reader, rewrite_space_document, view_name as name_of,
};
use crate::team::runs::{Ending, Errand, Launch};

#[cfg(test)]
use crate::team::tools;

impl Engine {
    /// The model that marks a document: the work's own choice for its documents, the space's for the guide.
    fn model_for_view(&self, target: &Target) -> Result<Model, EngineError> {
        match &target.work {
            Some(_) => self.model_for_work(Task::Migration, &target.home),
            None => self.model_for(Task::Migration),
        }
    }

    /// Where `document` is. Only the work's four documents and the space's practice guide are.
    fn view_target(&self, document: &ViewDocument) -> Result<Target, EngineError> {
        match document {
            ViewDocument::Work { work_id, id } => {
                let kind =
                    layout::document_kind(id).ok_or_else(|| EngineError::NotFound(id.clone()))?;
                let work = self.state().work(work_id)?;
                let home = Directory::open(&work)?;
                Ok(Target {
                    audit: home.clone(),
                    home,
                    file: id.clone(),
                    work: Some((work_id.clone(), work)),
                    name: name_of(kind),
                })
            }
            ViewDocument::PracticeGuide => {
                let space = self.state().root()?.to_path_buf();
                let file = kit::preparation(&self.kit)
                    .ok_or_else(|| EngineError::Invalid("the kit has no practice".to_owned()))?
                    .practice_guide;
                let folder = Path::new(&file)
                    .parent()
                    .map_or_else(|| space.clone(), |parent| space.join(parent));
                Ok(Target {
                    home: Directory::open(&space)?,
                    audit: Directory::open(&folder)?,
                    file,
                    work: None,
                    name: "practice guide (what they practise as a writer, and how)",
                })
            }
        }
    }

    /// What a run on `document` would read: how many of its paragraphs and lists carry no mark its view
    /// recognises. Nothing is asked of the AI and nothing is written.
    ///
    /// # Errors
    /// If the document is not there or is not text.
    pub fn view_marks_reading(
        &self,
        document: &ViewDocument,
    ) -> Result<ViewMarksReading, EngineError> {
        let target = self.view_target(document)?;
        let parsed = Document::parse(source_of(&target.home, &target.file)?);
        let unmarked = parsed
            .blocks()
            .iter()
            .filter(|block| {
                holds_paragraphs(&parsed, block) && !has_view_marks(parsed.text_of(block))
            })
            .count();
        Ok(ViewMarksReading {
            unmarked: u32::try_from(unmarked).unwrap_or(u32::MAX),
        })
    }

    /// Asks Claude Code, through Vivarium's tools, for the marks the document's view recognises and its
    /// paragraphs lack, and waits for the run to end. What it proposes and the engine keeps waits for
    /// the author in `proposals::paragraphs`; what changes more than the marks is refused and counted.
    ///
    /// # Errors
    /// If the document is not there, another editorial run is active or a worker cannot start.
    pub fn run_view_marks(&self, document: &ViewDocument) -> Result<ViewMarksOutcome, EngineError> {
        self.run_paragraphs(document, proposals::MarksAsk::Marks)
    }

    /// Asks Claude Code, through Vivarium's tools, for one example paragraph of the head of the Tono at `block`, and
    /// waits for the run to end. What it proposes and the engine keeps (exactly one paragraph the view reads as an
    /// example, to go right after the head's) waits for the author with the other proposals of the document.
    ///
    /// # Errors
    /// If the document is not there, the block is not a paragraph with a name in bold, another editorial run is active
    /// or a worker cannot start.
    pub fn run_head_example(
        &self,
        document: &ViewDocument,
        block: u32,
    ) -> Result<ViewMarksOutcome, EngineError> {
        let target = self.view_target(document)?;
        let words = self.target_words(&target);
        let source = source_of(&target.home, &target.file)?;
        let name = head_name(&source, block, &words).ok_or_else(|| {
            EngineError::Invalid(format!(
                "block {block} is not a paragraph with a name in bold"
            ))
        })?;
        let lead = words
            .tone
            .example
            .first()
            .map(|word| capitalized(word))
            .unwrap_or_default();
        self.run_paragraphs(document, proposals::MarksAsk::Example { block, name, lead })
    }

    fn run_paragraphs(
        &self,
        document: &ViewDocument,
        ask: proposals::MarksAsk,
    ) -> Result<ViewMarksOutcome, EngineError> {
        let (receive, tally) = self.start_view_marks(document, ask)?;
        let stage = receive.recv().map_err(std::io::Error::other)?;
        Ok(ViewMarksOutcome {
            stage,
            proposed: tally.proposed(),
            refused: tally.refused(),
        })
    }

    /// Stops the run that is proposing marks, if any. What it already proposed stays.
    pub fn stop_view_marks(&self) {
        self.stop_run(|server| server.runs.of(&Lane::ViewMarks));
    }

    fn start_view_marks(
        &self,
        document: &ViewDocument,
        ask: proposals::MarksAsk,
    ) -> Result<(mpsc::Receiver<ReviewStage>, Arc<proposals::MarksTally>), EngineError> {
        let mut server = self.room_for_a_run()?;
        let target = self.view_target(document)?;
        source_of(&target.home, &target.file)?;
        let model = self.model_for_view(&target)?;
        let assistant = match &target.work {
            Some(_) => self.assistant_for(model, &target.home),
            None => self.assistant_in_space(model, target.home.path()),
        }
        .noting(self.task_note(&target.home, "view marks", target.name));
        let audit = self.state().store.review_integrity(target.audit.clone());
        let tally = Arc::new(proposals::MarksTally::default());
        let errand = Errand::Marks(proposals::MarksScope {
            name: target.name.to_owned(),
            write: self.paragraph_writer(&target, &ask),
            ask,
            read: reader(&target),
            tally: tally.clone(),
        });
        let launch = Launch {
            errand,
            audit,
            ending: Ending::Nothing,
        };
        let tools = self.tools_apart(target.home.clone())?;
        let receive = server.runs.start(tools, assistant, launch)?;
        Ok((receive, tally))
    }

    /// The view's words for the document's kit.
    fn target_words(&self, target: &Target) -> vivarium_core::ViewWords {
        match &target.work {
            Some((_, work)) => kit::view_words(&self.work_kit(work)),
            None => kit::view_words(&self.kit),
        }
    }

    /// Judges and keeps what the model proposes, over the revision the document has now: for marks, only a block that
    /// gains or moves the view's marks and changes nothing else; for an example, exactly one paragraph the Tono reads as
    /// an example, right after the head the run is about.
    fn paragraph_writer(
        &self,
        target: &Target,
        ask: &proposals::MarksAsk,
    ) -> proposals::MarksWriter {
        let weak = Arc::downgrade(&self.state);
        let home = target.home.clone();
        let file = target.file.clone();
        let ask = ask.clone();
        let words = self.target_words(target);
        Box::new(move |asked| {
            let source = source_of(&home, &file)?;
            let judgement = match &ask {
                proposals::MarksAsk::Marks => judged(&source, &asked).map(|(before, text)| {
                    (ProposalKind::Marks, ParagraphChange::Replace, before, text)
                }),
                proposals::MarksAsk::Example { block, .. } => {
                    judged_example(&source, &asked, *block, &words).map(|(before, text)| {
                        (
                            ProposalKind::Example,
                            ParagraphChange::InsertAfter,
                            before,
                            text,
                        )
                    })
                }
            };
            let (kind, change, before, text) = match judgement {
                Ok(found) => found,
                Err(why) => return Ok(proposals::MarksOutcome::Refused(why)),
            };
            let held = Held {
                id: random::uuid()?,
                file: file.clone(),
                block: asked.block,
                revision: asked.revision,
                kind,
                change,
                before,
                text,
            };
            if proposals::set_aside(&home, &held)? {
                return Ok(proposals::MarksOutcome::SetAside);
            }
            let state = weak
                .upgrade()
                .ok_or_else(|| EngineError::Invalid("the engine is closing".to_owned()))?;
            let mut state = lock_state(&state);
            let _files = store::review::lock_at(&home)?;
            proposals::keep(&mut state.store, &home, held)?;
            Ok(proposals::MarksOutcome::Queued)
        })
    }

    /// What the AI proposed for `document` and the author has not decided, in the order of the blocks.
    /// A proposal that no longer fits the document says it is out of date.
    ///
    /// # Errors
    /// If the document is not there, or what waits cannot be read.
    pub fn paragraph_proposals(
        &self,
        document: &ViewDocument,
    ) -> Result<Vec<ParagraphProposal>, EngineError> {
        let target = self.view_target(document)?;
        // A document that cannot be read fits no proposal.
        let now = Document::parse(source_of(&target.home, &target.file).unwrap_or_default());
        let revision = store::hash(now.source().as_bytes());
        let mut shown: Vec<ParagraphProposal> = proposals::held(&target.home, &target.file)?
            .iter()
            .map(|held| held.shown(&now, &revision))
            .collect();
        shown.sort_by_key(|proposal| proposal.block);
        Ok(shown)
    }

    /// The author accepts a proposal: its text is written in place of its block, or after it, over the
    /// revision it was read at, through the store; every other byte of the document stays.
    ///
    /// # Errors
    /// If the proposal is gone, it no longer fits the document (`StaleComment`), the document is
    /// locked, or it cannot be written. Nothing is written then.
    pub fn accept_paragraph_proposal(
        &self,
        document: &ViewDocument,
        id: &str,
    ) -> Result<(), EngineError> {
        let target = self.view_target(document)?;
        let mut state = self.state();
        let _files = store::review::lock_at(&target.home)?;
        let held = proposals::find(&target.home, &target.file, id)?;
        let change = |document: &Document| applied(document, &held);
        match &target.work {
            Some((work_id, work)) => presence::rewrite_branch(
                &mut state,
                (work, &target.home),
                (work_id, &target.file),
                change,
            )?,
            None => rewrite_space_document(&mut state.store, &target, change)?,
        }
        let now = Document::parse(source_of(&target.home, &target.file)?);
        proposals::accepted(&mut state.store, &target.home, &held, &now)?;
        self.log_paragraph(&mut state.store, &target, &held, true);
        Ok(())
    }

    /// The author sets a proposal aside: nothing of the document changes. The same proposal for the
    /// same text is not offered again, unless this one no longer fitted the document: they could not
    /// accept it, so setting it aside says nothing about it.
    ///
    /// # Errors
    /// If the proposal is gone or nothing can be written.
    pub fn dismiss_paragraph_proposal(
        &self,
        document: &ViewDocument,
        id: &str,
    ) -> Result<(), EngineError> {
        let target = self.view_target(document)?;
        let mut state = self.state();
        let _files = store::review::lock_at(&target.home)?;
        let held = proposals::find(&target.home, &target.file, id)?;
        let now = Document::parse(source_of(&target.home, &target.file).unwrap_or_default());
        let fits = held.fits(&now, &store::hash(now.source().as_bytes()));
        proposals::dismiss(&mut state.store, &target.home, &held, fits)?;
        self.log_paragraph(&mut state.store, &target, &held, false);
        Ok(())
    }

    /// Notes the author's decision in the decision log of the folder that keeps the document. The
    /// document is already as she decided: a log that cannot be written does not undo that.
    fn log_paragraph(&self, store: &mut Store, target: &Target, held: &Held, accepted: bool) {
        let date = (self.now)();
        let action = if accepted {
            Action::AcceptParagraph {
                proposal_id: &held.id,
                block: held.block,
                before: &held.before,
                proposed: &held.text,
                proposed_by: CommentAuthor::Ai,
                decided_by: CommentAuthor::Author,
            }
        } else {
            Action::RejectParagraph {
                proposal_id: &held.id,
                block: held.block,
                before: &held.before,
                proposed: &held.text,
                proposed_by: CommentAuthor::Ai,
                decided_by: CommentAuthor::Author,
            }
        };
        let decision = Decision {
            date: &date,
            branch: &target.file,
            action,
        };
        store
            .append_decision(target.home.path(), &decision)
            .noted("decisions", "not-written");
    }
}

#[cfg(test)]
impl Engine {
    /// The server a run on `document` would be given, for the tests of what it reads and proposes.
    pub(crate) fn view_marks_server(
        &self,
        document: &ViewDocument,
    ) -> Result<(tools::Vivarium, Arc<proposals::MarksTally>), EngineError> {
        let target = self.view_target(document)?;
        let vivarium = self.tools_apart(target.home.clone())?;
        let ask = proposals::MarksAsk::Marks;
        let write = self.paragraph_writer(&target, &ask);
        proposals::marks_serving(vivarium, ask, reader(&target), write)
            .ok_or_else(|| EngineError::Invalid("the tools could not be made".to_owned()))
    }

    /// The server a run that proposes the example of the head at `block` would be given.
    pub(crate) fn head_example_server(
        &self,
        document: &ViewDocument,
        block: u32,
    ) -> Result<(tools::Vivarium, Arc<proposals::MarksTally>), EngineError> {
        let target = self.view_target(document)?;
        let vivarium = self.tools_apart(target.home.clone())?;
        let ask = proposals::MarksAsk::Example {
            block,
            name: String::new(),
            lead: "Ejemplo".to_owned(),
        };
        let write = self.paragraph_writer(&target, &ask);
        proposals::marks_serving(vivarium, ask, reader(&target), write)
            .ok_or_else(|| EngineError::Invalid("the tools could not be made".to_owned()))
    }
}
