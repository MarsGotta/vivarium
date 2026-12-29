//! «Preparar para la vista»: the AI proposes the marks a document's view recognises and the block
//! lacks, and the author accepts each one. What a run would read, the run itself (on demand only, and
//! stoppable), the proposals waiting for the author, and accepting one or setting it aside.
//!
//! The proposals are paragraphs for a document (`crate::paragraph_proposals`): accepting one writes
//! that block, and only that block, through the store, over the revision it was read at.

use crate::trouble_log::Heeded;
use std::path::{Path, PathBuf};
use std::sync::{Arc, mpsc};

use vivarium_core::{
    Document, MarksRefusal, ParagraphPlace, change_paragraph, has_view_marks, holds_paragraphs,
    is_example, marks_only,
};

use super::{Engine, lock};
use crate::ai::{self, view_marks};
use crate::comments::CommentAuthor;
use crate::error::EngineError;
use crate::paragraph_proposals::{
    self as proposals, Held, ParagraphChange, ParagraphProposal, ProposalKind, ViewDocument,
    ViewMarksOutcome, ViewMarksReading,
};
use crate::payload::{DocumentKind, ReviewStage};
use crate::settings::Task;
use crate::store::{self, Action, Decision, Directory, Store};

/// Where a document lives, and what a run on it reads and watches.
struct Target {
    /// The folder that keeps the proposals: the work, or the author space for the practice guide.
    home: Directory,
    /// The document's file, relative to `home`.
    file: String,
    /// The folder the run's audit watches: the work, or the practice guide's own folder.
    audit: Directory,
    /// The work and its folder, for a document of a work.
    work: Option<(String, PathBuf)>,
    /// What the document is, in English, for the prompt.
    name: &'static str,
}

impl Engine {
    /// The model that marks a document: the work's own choice for its documents, the space's for the guide.
    fn model_for_view(&self, target: &Target) -> Result<crate::Model, EngineError> {
        match &target.work {
            Some(_) => self.model_for_work(Task::Migration, &target.home),
            None => self.model_for(Task::Migration),
        }
    }

    /// Where `document` is. Only the work's four documents and the space's practice guide are.
    fn view_target(&self, document: &ViewDocument) -> Result<Target, EngineError> {
        match document {
            ViewDocument::Work { work_id, id } => {
                let kind = crate::tree::document_kind(id)
                    .ok_or_else(|| EngineError::NotFound(id.clone()))?;
                let work = lock(&self.state).work(work_id)?;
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
                let space = lock(&self.state).root()?.to_path_buf();
                let file = crate::kit::preparation(&self.kit)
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
    /// the author in `paragraph_proposals`; what changes more than the marks is refused and counted.
    ///
    /// # Errors
    /// If the document is not there, another editorial run is active or a worker cannot start.
    pub fn run_view_marks(&self, document: &ViewDocument) -> Result<ViewMarksOutcome, EngineError> {
        self.run_paragraphs(document, view_marks::Ask::Marks)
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
        self.run_paragraphs(document, view_marks::Ask::Example { block, name, lead })
    }

    fn run_paragraphs(
        &self,
        document: &ViewDocument,
        ask: view_marks::Ask,
    ) -> Result<ViewMarksOutcome, EngineError> {
        let (receive, tally) = {
            let mut server = lock(&self.server);
            self.start_view_marks(&mut server, document, ask)?
        };
        let stage = receive.recv().map_err(std::io::Error::other)?;
        Ok(ViewMarksOutcome {
            stage,
            proposed: tally.proposed(),
            refused: tally.refused(),
        })
    }

    /// Stops the run that is proposing marks, if any. What it already proposed stays.
    pub fn stop_view_marks(&self) {
        drop(lock(&self.server).view_marks.take());
    }

    fn start_view_marks(
        &self,
        server: &mut super::WorkServer,
        document: &ViewDocument,
        ask: view_marks::Ask,
    ) -> Result<(mpsc::Receiver<ReviewStage>, Arc<view_marks::Tally>), EngineError> {
        // What she starts comes first: a preference run in progress steps aside and waits for it.
        server.yield_lessons();
        if self.claude.stopping() || server.agent_active() {
            return Err(EngineError::Invalid(
                "an editorial run is already active".to_owned(),
            ));
        }
        let target = self.view_target(document)?;
        source_of(&target.home, &target.file)?;
        let model = self.model_for_view(&target)?;
        let agent = match &target.work {
            Some(_) => self.agent_for(model, &target.home),
            None => self.agent_in_space(model, target.home.path()),
        }
        .noting(self.task_note(&target.home, "view marks", target.name));
        let audit = lock(&self.state)
            .store
            .review_integrity(target.audit.clone());
        let tally = Arc::new(view_marks::Tally::default());
        let (send, receive) = mpsc::channel();
        let run = view_marks::Run {
            name: target.name.to_owned(),
            write: self.paragraph_writer(&target, &ask),
            ask,
            read: reader(&target),
            tally: tally.clone(),
            audit,
            result: send,
        };
        server.view_marks = Some(view_marks::start(
            self.view_marks_tools(&target)?,
            agent,
            run,
        )?);
        Ok((receive, tally))
    }

    /// Vivarium's tools for a run that proposes no comments.
    fn view_marks_tools(&self, target: &Target) -> Result<ai::Vivarium, EngineError> {
        let refuse: ai::CommentWriter = Arc::new(|_, _, _, _| {
            Err(EngineError::Invalid(
                "a run that proposes marks proposes no comments".to_owned(),
            ))
        });
        ai::Vivarium::new(
            target.file.clone(),
            target.home.clone(),
            self.kit.clone(),
            self.events.clone(),
            self.now.clone(),
            refuse,
        )
        .ok_or_else(|| EngineError::Invalid("the tools could not be made".to_owned()))
    }

    /// The view's words for the document's kit.
    fn target_words(&self, target: &Target) -> vivarium_core::ViewWords {
        match &target.work {
            Some((_, work)) => crate::kit::view_words(&self.work_kit(work)),
            None => crate::kit::view_words(&self.kit),
        }
    }

    /// Judges and keeps what the model proposes, over the revision the document has now: for marks, only a block that
    /// gains or moves the view's marks and changes nothing else; for an example, exactly one paragraph the Tono reads as
    /// an example, right after the head the run is about.
    fn paragraph_writer(&self, target: &Target, ask: &view_marks::Ask) -> view_marks::Writer {
        let weak = Arc::downgrade(&self.state);
        let home = target.home.clone();
        let file = target.file.clone();
        let ask = ask.clone();
        let words = self.target_words(target);
        Box::new(move |asked| {
            let source = source_of(&home, &file)?;
            let judgement = match &ask {
                view_marks::Ask::Marks => judged(&source, &asked).map(|(before, text)| {
                    (ProposalKind::Marks, ParagraphChange::Replace, before, text)
                }),
                view_marks::Ask::Example { block, .. } => {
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
                Err(why) => return Ok(view_marks::Outcome::Refused(why)),
            };
            let held = Held {
                id: crate::random::uuid()?,
                file: file.clone(),
                block: asked.block,
                revision: asked.revision,
                kind,
                change,
                before,
                text,
            };
            if proposals::set_aside(&home, &held) {
                return Ok(view_marks::Outcome::SetAside);
            }
            let state = weak
                .upgrade()
                .ok_or_else(|| EngineError::Invalid("the engine is closing".to_owned()))?;
            let mut state = lock(&state);
            let _files = store::review::lock_at(&home)?;
            proposals::keep(&mut state.store, &home, held)?;
            Ok(view_marks::Outcome::Queued)
        })
    }

    /// What the AI proposed for `document` and the author has not decided, in the order of the blocks.
    /// A proposal read at a revision the file no longer has says it is out of date.
    ///
    /// # Errors
    /// If the document is not there.
    pub fn paragraph_proposals(
        &self,
        document: &ViewDocument,
    ) -> Result<Vec<ParagraphProposal>, EngineError> {
        let target = self.view_target(document)?;
        let revision = source_of(&target.home, &target.file)
            .map(|source| store::hash(source.as_bytes()))
            .unwrap_or_default();
        let mut shown: Vec<ParagraphProposal> = proposals::held(&target.home, &target.file)
            .iter()
            .map(|held| held.shown(&revision))
            .collect();
        shown.sort_by_key(|proposal| proposal.block);
        Ok(shown)
    }

    /// The author accepts a proposal: its text is written in place of its block, or after it, over the
    /// revision it was read at, through the store; every other byte of the document stays.
    ///
    /// # Errors
    /// If the proposal is gone, the document moved since it was read (`StaleComment`), the document
    /// is locked, or it cannot be written. Nothing is written then.
    pub fn accept_paragraph_proposal(
        &self,
        document: &ViewDocument,
        id: &str,
    ) -> Result<(), EngineError> {
        let target = self.view_target(document)?;
        let mut state = lock(&self.state);
        let _files = store::review::lock_at(&target.home)?;
        let held = proposals::find(&target.home, &target.file, id)?;
        let change = |document: &Document| applied(document, &held);
        match &target.work {
            Some((work_id, work)) => super::presence::rewrite_branch(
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

    /// The author sets a proposal aside: nothing of the document changes, and the same proposal for
    /// the same text is not offered again.
    ///
    /// # Errors
    /// If the proposal is gone or nothing can be written.
    pub fn dismiss_paragraph_proposal(
        &self,
        document: &ViewDocument,
        id: &str,
    ) -> Result<(), EngineError> {
        let target = self.view_target(document)?;
        let mut state = lock(&self.state);
        let _files = store::review::lock_at(&target.home)?;
        let held = proposals::find(&target.home, &target.file, id)?;
        proposals::dismiss(&mut state.store, &target.home, &held)?;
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
    pub(super) fn view_marks_server(
        &self,
        document: &ViewDocument,
    ) -> Result<(ai::Vivarium, Arc<view_marks::Tally>), EngineError> {
        let target = self.view_target(document)?;
        let vivarium = self.view_marks_tools(&target)?;
        let ask = view_marks::Ask::Marks;
        let write = self.paragraph_writer(&target, &ask);
        view_marks::serving(vivarium, ask, reader(&target), write)
            .ok_or_else(|| EngineError::Invalid("the tools could not be made".to_owned()))
    }

    /// The server a run that proposes the example of the head at `block` would be given.
    pub(super) fn head_example_server(
        &self,
        document: &ViewDocument,
        block: u32,
    ) -> Result<(ai::Vivarium, Arc<view_marks::Tally>), EngineError> {
        let target = self.view_target(document)?;
        let vivarium = self.view_marks_tools(&target)?;
        let ask = view_marks::Ask::Example {
            block,
            name: String::new(),
            lead: "Ejemplo".to_owned(),
        };
        let write = self.paragraph_writer(&target, &ask);
        view_marks::serving(vivarium, ask, reader(&target), write)
            .ok_or_else(|| EngineError::Invalid("the tools could not be made".to_owned()))
    }
}

/// What the run is told the document is.
fn name_of(kind: DocumentKind) -> &'static str {
    match kind {
        DocumentKind::Zeed => {
            "seed document (zeed.md: what the work grows from and what is decided)"
        }
        DocumentKind::Tone => "tone document (tone.md: how the work sounds, head by head)",
        DocumentKind::Outline => "outline (outline.md: the plan of the work, stop by stop)",
        DocumentKind::WhereWeAre => "state document (where-we-are.md: where the work stands)",
    }
}

/// The document's saved text.
fn source_of(home: &Directory, file: &str) -> Result<String, EngineError> {
    let bytes = home
        .read(Path::new(file))
        .map_err(|_| EngineError::NotFound(file.to_owned()))?;
    String::from_utf8(bytes)
        .map_err(|_| EngineError::Invalid("the document is not UTF-8 text".to_owned()))
}

fn reader(target: &Target) -> view_marks::Reader {
    let home = target.home.clone();
    let file = target.file.clone();
    Box::new(move || source_of(&home, &file))
}

/// The block's text as the AI read it and its text with the marks, when the proposal adds or moves the
/// view's marks and nothing else; otherwise why not, in words the model can act on.
fn judged(source: &str, asked: &view_marks::ProposeMarks) -> Result<(String, String), String> {
    if asked.revision != store::hash(source.as_bytes()) {
        return Err(
            "the document changed since you read it: read it again with read_paragraphs".to_owned(),
        );
    }
    let document = Document::parse(source.to_owned());
    let at = usize::try_from(asked.block).unwrap_or(usize::MAX);
    let block = document
        .blocks()
        .get(at)
        .ok_or_else(|| format!("the document has no block {at}"))?;
    if !holds_paragraphs(&document, block) {
        return Err(format!(
            "block {at} is not a paragraph or a list: propose marks only for those"
        ));
    }
    let before = document.text_of(block).to_owned();
    let text = in_the_blocks_lines(&before, &asked.text);
    marks_only(&before, &text).map_err(refusal)?;
    change_paragraph(&document, at, ParagraphPlace::Replace, &text)
        .map_err(|error| error.to_string())?;
    Ok((before, text))
}

/// The head's paragraph's text as the AI read it and the example, when the example is exactly one paragraph the Tono
/// reads as an example and it is proposed after the head the run is about; otherwise why not, in words the model can
/// act on.
fn judged_example(
    source: &str,
    asked: &view_marks::ProposeMarks,
    head: u32,
    words: &vivarium_core::ViewWords,
) -> Result<(String, String), String> {
    if asked.revision != store::hash(source.as_bytes()) {
        return Err(
            "the document changed since you read it: read it again with read_paragraphs".to_owned(),
        );
    }
    if asked.block != head {
        return Err(format!(
            "propose the example of block {head}, the head this run is about, and no other"
        ));
    }
    let text = asked.text.trim().to_owned();
    if !is_example(&text, words) {
        let lead = words
            .tone
            .example
            .first()
            .map(|word| capitalized(word))
            .unwrap_or_default();
        return Err(format!(
            "an example is exactly one paragraph that opens with **{lead}.** in bold: no blank line, heading, list or quote block"
        ));
    }
    let document = Document::parse(source.to_owned());
    let at = usize::try_from(head).unwrap_or(usize::MAX);
    change_paragraph(&document, at, ParagraphPlace::After, &text)
        .map_err(|error| error.to_string())?;
    let before = document
        .blocks()
        .get(at)
        .map(|block| document.text_of(block).to_owned())
        .unwrap_or_default();
    Ok((before, text))
}

/// The name in bold the paragraph at `block` opens with: the head an example is asked for.
fn head_name(source: &str, block: u32, words: &vivarium_core::ViewWords) -> Option<String> {
    let document = Document::parse(source.to_owned());
    let names = vivarium_core::MentionNames::default();
    let blocks = vivarium_core::view_blocks(&document, words, &names);
    let read = blocks.get(usize::try_from(block).ok()?)?;
    (read.shape == vivarium_core::Shape::Paragraph)
        .then(|| read.lead.clone())
        .flatten()
}

fn capitalized(word: &str) -> String {
    let mut chars = word.chars();
    chars
        .next()
        .map(|first| first.to_uppercase().chain(chars).collect())
        .unwrap_or_default()
}

fn refusal(why: MarksRefusal) -> String {
    match why {
        MarksRefusal::Unchanged => {
            "that is the block as it is: propose only a block that gains a mark".to_owned()
        }
        MarksRefusal::TextChanged => "the proposal changes more than the marks: keep every word, sign, space and line break of the block exactly as it is, and only add a bold name at its start or a status marker".to_owned(),
        MarksRefusal::MarkRemoved => {
            "the proposal takes away a mark the block had: marks may be added or moved, never removed"
                .to_owned()
        }
    }
}

/// The proposed text with the line endings the block has, and without the line break a block never
/// ends with.
fn in_the_blocks_lines(before: &str, text: &str) -> String {
    let text = text.trim_end_matches(['\n', '\r']);
    if before.contains("\r\n") && !text.contains("\r\n") {
        text.replace('\n', "\r\n")
    } else {
        text.to_owned()
    }
}

/// The document with an accepted proposal in it, when the document is still at the proposal's revision.
fn applied(document: &Document, held: &Held) -> Result<String, EngineError> {
    if store::hash(document.source().as_bytes()) != held.revision {
        return Err(EngineError::StaleComment);
    }
    let at = usize::try_from(held.block).unwrap_or(usize::MAX);
    change_paragraph(document, at, held.change.place(), &held.text)
        .map_err(|error| EngineError::Invalid(error.to_string()))
}

/// Changes the space's practice guide with the text `change` gives, over the bytes it holds now.
fn rewrite_space_document(
    store: &mut Store,
    target: &Target,
    change: impl FnOnce(&Document) -> Result<String, EngineError>,
) -> Result<(), EngineError> {
    let source = source_of(&target.home, &target.file)?;
    let base = store::hash(source.as_bytes());
    let text = change(&Document::parse(source))?;
    store.write_in(
        &target.home,
        Path::new(&target.file),
        text.as_bytes(),
        &base,
    )?;
    Ok(())
}
