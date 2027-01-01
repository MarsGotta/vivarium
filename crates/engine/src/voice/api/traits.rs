use std::path::Path;

use vivarium_core::{Passage, field, split};

use crate::base::error::EngineError;
use crate::base::reads;
use crate::engine::{Engine, State, lock_state};
use crate::kit::payload::TypeInfo;
use crate::library::space;
use crate::store::{self, Directory, Store, layout};
use crate::team::assistants;
use crate::team::closing::{self, Record};
use crate::tree;
use crate::voice;
use crate::voice::api::written::VoiceWork;
use crate::voice::edits::{Found, Session};
use crate::voice::memory::Memory;
use crate::voice::payload::{
    GapFrequency, GapSince, VoiceAction, VoiceChange, VoicePlace, VoiceQuote, VoiceSentence,
    VoiceSkillReceipt, VoiceToward, VoiceVersion, VoiceView,
};
use crate::voice::traits::{
    ExportedVoice, SENTENCES, VoicePart, chapter_counts, check_proposal, known_kind, missing,
    moved, part_link, place, saved_outside, skill_file, tell_replaced, work_id,
};

impl Engine {
    /// Reads the author's voice from the author space: one voice for each kind of writing the space
    /// has a work of or a voice file for, and always the first kit's.
    ///
    /// # Errors
    /// When the app was not launched on a space or the voice files cannot be read.
    pub fn voice(&self) -> Result<VoiceView, EngineError> {
        let root = self.state().root()?.to_path_buf();
        let works = self.voice_works(&root)?;
        let kits: Vec<&str> = works.iter().map(|work| work.kit.id.as_str()).collect();
        let state = self.state();
        let mut view = voice::view_of(&root, &voice::kinds_for(&root, &kits))?;
        drop(state);
        view.pending = works.iter().flat_map(VoiceWork::waiting).cloned().collect();
        for pending in &mut view.pending {
            tell_replaced(&root, pending);
        }
        locate_passages(&root, &works, &mut view)?;
        for gap in view.kinds.iter_mut().flat_map(|kind| kind.gaps.iter_mut()) {
            gap.frequency = gap
                .cut
                .as_deref()
                .and_then(|cut| gap_frequency(&works, &gap.work, cut));
        }
        Ok(view)
    }

    /// Writes the author's voice as a skill file where she chose, which must be outside the space:
    /// `SKILL.md` with the voice's name and use in its front matter, the voice as she keeps it and the
    /// log as its «Registro». Nothing in the space changes.
    ///
    /// # Errors
    /// When the app was not launched on a space, the space has no voice yet, the place is inside the
    /// space, or the file cannot be written.
    pub fn export_voice_skill(&self, target: &Path) -> Result<VoiceSkillReceipt, EngineError> {
        let state = self.state();
        let root = state.root()?.to_path_buf();
        let voices = voices_to_export(&root)?;
        let author = space::display_name(&root).unwrap_or_else(|| layout::folder_name(&root));
        let several = voices.len() > 1;
        if !saved_outside(&root, target) {
            return Err(EngineError::Invalid(
                "the skill is saved outside the space".to_owned(),
            ));
        }
        let mut paths = Vec::new();
        for (kind, current, log) in &voices {
            let (path, text) = skill_file(
                &author,
                target,
                several.then_some(*kind),
                current,
                log.as_deref(),
            );
            Store::write_output(&path, text.as_bytes())?;
            paths.push(path.display().to_string());
        }
        Ok(VoiceSkillReceipt {
            path: paths.first().cloned().unwrap_or_default(),
            paths,
        })
    }

    /// Turns "Polish my voice" on or off.
    ///
    /// # Errors
    /// When the space's settings cannot be read or written.
    pub fn set_voice_polish(&self, polish: bool) -> Result<bool, EngineError> {
        let mut state = self.state();
        let root = state.root()?.to_path_buf();
        voice::choose_polish(&root, &mut state.store, polish)?;
        Ok(polish)
    }

    /// Adds a passage of a branch to the ideal voice, with its work and the day, through the store.
    ///
    /// # Errors
    /// When the work or branch is not there, the passage is empty or the voice cannot be written.
    pub fn mark_voice(
        &self,
        work_id: &str,
        branch_id: &str,
        quote: &str,
    ) -> Result<(), EngineError> {
        let mut state = self.state();
        let work = state.work(work_id)?;
        let root = state.root()?.to_path_buf();
        let (title, place) = self.origin(&work, work_id, branch_id)?;
        let passage = Passage {
            text: quote.trim().to_owned(),
            work: title,
            place,
            date: self.today(),
            link: Some(part_link(work_id, branch_id)),
            ..Passage::default()
        };
        let kind = self.voice_kind_for(&work);
        let date = passage.date.clone();
        let state = &mut *state;
        let mut session = Session {
            store: &mut state.store,
            space: Directory::open(&root)?,
            kind,
            date: &date,
        };
        let step = session.around(None, |session| {
            voice::mark(session.store, &root, session.kind, &passage)
        })?;
        state.voice_steps.push(step);
        Ok(())
    }

    /// Replaces the traits of the current voice, or what is declared for the ideal one.
    ///
    /// # Errors
    /// When the voice cannot be written.
    pub fn edit_voice(
        &self,
        part: VoicePart,
        text: &str,
        kind: Option<&str>,
    ) -> Result<(), EngineError> {
        let mut state = self.state();
        let root = state.root()?.to_path_buf();
        let date = self.today();
        let kind = match kind {
            Some(id) => known_kind(id)?,
            None => &self.voice_kind,
        };
        match part {
            VoicePart::Current => {
                voice::phone::edit_current(&mut state.store, &root, kind, text, &date)
            }
            VoicePart::Ideal => voice::edit_declared(&mut state.store, &root, kind, text, &date),
        }
    }

    /// Makes one change to the voice of a kind of writing and reads the voice again.
    ///
    /// # Errors
    /// When the voice cannot be written, or what the action is about is no longer what it was.
    pub fn change_voice(&self, kind: &str, action: VoiceAction) -> Result<VoiceView, EngineError> {
        let kind = known_kind(kind)?;
        let found = self.found_for(&action)?;
        {
            let mut state = self.state();
            let root = state.root()?.to_path_buf();
            if layout::blocked(&root) {
                return Err(EngineError::Invalid(
                    "a work already uses the folder name of the voice".to_owned(),
                ));
            }
            let date = self.today();
            let state = &mut *state;
            let mut session = Session {
                store: &mut state.store,
                space: Directory::open(&root)?,
                kind,
                date: &date,
            };
            let step = session.act(action, found)?;
            state.voice_steps.push(step);
        }
        self.voice()
    }

    /// Undoes the last change made to the voice in this run of the app.
    ///
    /// # Errors
    /// When the files changed outside since, which are then left as they are.
    pub fn undo_voice(&self) -> Result<VoiceView, EngineError> {
        {
            let mut state = self.state();
            let root = state.root()?.to_path_buf();
            let state = &mut *state;
            state.voice_steps.undo(&mut state.store, &root)?;
        }
        self.voice()
    }

    /// Remembers that a proposal is not the author's, so that it is not made again.
    ///
    /// # Errors
    /// When the app was not launched on a space or the record cannot be written.
    pub fn decline_voice(&self, text: &str) -> Result<(), EngineError> {
        let mut state = self.state();
        let root = state.root()?.to_path_buf();
        let space = Directory::open(&root)?;
        let mut memory = Memory::read(&space)?;
        let text = text.trim().to_owned();
        if !text.is_empty() && !memory.declined.contains(&text) {
            memory.declined.push(text);
            memory.save(&mut state.store, &space)?;
        }
        Ok(())
    }

    /// Starts the current voice of a kind from a Markdown document: its text is copied as it is,
    /// and its list items are read as traits. Only when that voice holds nothing yet.
    ///
    /// # Errors
    /// When the document cannot be read or the voice already says something.
    pub fn bring_voice(&self, kind: &str, document: &Path) -> Result<(), EngineError> {
        let kind = known_kind(kind)?;
        let text =
            reads::read_to_string(document).map_err(|error| EngineError::Io(error.to_string()))?;
        let date = self.today();
        let mut state = self.state();
        let root = state.root()?.to_path_buf();
        let state = &mut *state;
        let mut session = Session {
            store: &mut state.store,
            space: Directory::open(&root)?,
            kind,
            date: &date,
        };
        let step = session.around(None, |session| session.bring(&text))?;
        state.voice_steps.push(step);
        Ok(())
    }

    /// The versions of a trait, newest first.
    ///
    /// # Errors
    /// When the app was not launched on a space or the record cannot be read.
    pub fn voice_history(&self, kind: &str, name: &str) -> Result<Vec<VoiceVersion>, EngineError> {
        let root = self.state().root()?.to_path_buf();
        let space = Directory::open(&root)?;
        let memory = Memory::read(&space)?;
        let current = voice::read(
            &space,
            &voice::target(VoiceToward::Current, &known_kind(kind)?.id),
        )?
        .unwrap_or_default();
        let now = vivarium_core::trait_items(&current)
            .into_iter()
            .find(|found| found.item.name == name)
            .map(|found| current[found.span].to_owned());
        let mut marked = false;
        Ok(memory
            .history(kind, name)
            .into_iter()
            .map(|version| {
                let current = !marked && now.as_deref() == Some(version.lines.as_str());
                marked |= current;
                VoiceVersion {
                    id: version.id.clone(),
                    date: version.date.clone(),
                    kind: version.what.clone(),
                    name: version.name.clone(),
                    agent: version.agent.clone(),
                    current,
                }
            })
            .collect())
    }

    /// The sentences of the space's parts that hold what the author is looking for.
    ///
    /// # Errors
    /// When the app was not launched on a space.
    pub fn voice_sentences(&self, query: &str) -> Result<Vec<VoiceSentence>, EngineError> {
        let root = self.state().root()?.to_path_buf();
        let wanted = vivarium_core::bare(query.trim());
        let mut out = Vec::new();
        if wanted.is_empty() {
            return Ok(out);
        }
        for work in self.voice_works(&root)?.iter() {
            // The parts hold the prose; plans and records are not the author's passages.
            let parts = work.nodes.iter().enumerate().filter(|(_, node)| {
                work.kit
                    .node_type(&node.level.id)
                    .is_some_and(|level| level.publishable)
            });
            for (index, node) in parts {
                let Some(source) = work.text(index) else {
                    continue;
                };
                let found = vivarium_core::sentences_of(source)
                    .into_iter()
                    .filter(|sentence| vivarium_core::bare(sentence).contains(&wanted));
                for text in found {
                    out.push(VoiceSentence {
                        work_id: layout::folder_name(&work.folder),
                        branch_id: node.id.clone(),
                        label: tree::code_label(&work.nodes, index),
                        text,
                    });
                    if out.len() == SENTENCES {
                        return Ok(out);
                    }
                }
            }
        }
        Ok(out)
    }

    /// Where a passage the author adds was found, as the voice's file says it.
    fn found_for(&self, action: &VoiceAction) -> Result<Option<Found>, EngineError> {
        let VoiceAction::AddExample { example, .. } = action else {
            return Ok(None);
        };
        let (Some(work_id), Some(branch_id)) = (&example.work_id, &example.branch_id) else {
            return Ok(None);
        };
        let work = self.state().work(work_id)?;
        let (title, place) = self.origin(&work, work_id, branch_id)?;
        Ok(Some(Found {
            label: format!("{title} · {place}"),
            link: part_link(work_id, branch_id),
        }))
    }

    /// The work's title and where the branch sits in it, as the kit's compact labels give it.
    fn origin(
        &self,
        work: &Path,
        work_id: &str,
        branch_id: &str,
    ) -> Result<(String, String), EngineError> {
        let source = reads::read_to_string(work.join("index.md")).unwrap_or_default();
        let title = field(split(&source).front, "title").unwrap_or_else(|| work_id.to_owned());
        let nodes = tree::scan(work, &self.work_kit(work));
        let node = nodes
            .iter()
            .position(|node| node.id == branch_id)
            .ok_or_else(|| EngineError::NotFound(branch_id.to_owned()))?;
        Ok((title, place(&nodes, node)))
    }

    pub(crate) fn close_voice_writer(
        &self,
        work: &store::Directory,
        branch: String,
        ran: assistants::Ran,
    ) -> closing::VoiceWriter {
        let weak = std::sync::Arc::downgrade(&self.state);
        let this = self.clone();
        let work_path = work.path().to_path_buf();
        Box::new(move |work, proposal| {
            let state = weak.upgrade().ok_or_else(missing)?;
            let mut state = lock_state(&state);
            let _files = store::review::lock_at(work)?;
            if !work.is_current() {
                return Err(missing());
            }
            this.propose_voice_change(&mut state, work, &work_path, (&branch, &ran), proposal)
        })
    }

    fn propose_voice_change(
        &self,
        state: &mut State,
        work: &store::Directory,
        work_path: &Path,
        (branch, ran): (&str, &assistants::Ran),
        proposal: closing::VoiceProposal,
    ) -> Result<String, EngineError> {
        let root = state.root()?.to_path_buf();
        let toward = match proposal.toward {
            closing::Toward::Current => VoiceToward::Current,
            closing::Toward::Ideal => VoiceToward::Ideal,
        };
        let kind = self.voice_kind_for(work_path);
        let known = voice::view(&root, kind)?;
        check_proposal(&known, toward, &proposal.text, proposal.replaces.as_deref())?;
        let declined = Memory::read(&Directory::open(&root)?)?.declined;
        if declined.iter().any(|seen| seen == proposal.text.trim()) {
            return Err(EngineError::Invalid(
                "the author said that one is not them".to_owned(),
            ));
        }
        let change = VoiceChange {
            toward,
            kind: kind.id.clone(),
            kind_name: kind.name.clone(),
            ..self.proposed_change(work_path, (branch, ran), &proposal)?
        };
        Record::read(work, branch)?.propose_voice(
            &mut state.store,
            work,
            branch,
            &proposal.text,
            &proposal.quote,
            change,
        )
    }

    /// What a proposal says beside its words: where it comes from and who makes it.
    fn proposed_change(
        &self,
        work_path: &Path,
        (branch, ran): (&str, &assistants::Ran),
        proposal: &closing::VoiceProposal,
    ) -> Result<VoiceChange, EngineError> {
        let (title, place) = self.origin(work_path, &work_id(work_path), branch)?;
        let also = proposal.also.iter().map(|more| VoiceQuote {
            quote: more.quote.clone(),
            cut: more.cut.clone(),
        });
        Ok(VoiceChange {
            toward: VoiceToward::Current,
            kind: String::new(),
            kind_name: String::new(),
            cut: proposal.cut.clone(),
            work: title,
            place,
            how: proposal.how.clone().filter(|how| !how.trim().is_empty()),
            replaces: proposal.replaces.clone(),
            also: also.collect(),
            agent: Some(ran.signature().to_owned()),
        })
    }

    pub(crate) fn close_voice_reader(&self, work: &Path) -> closing::VoiceReader {
        let weak = std::sync::Arc::downgrade(&self.state);
        let kind = self.voice_kind_for(work).clone();
        let kit = self.kit_for(work).clone();
        Box::new(move |work| {
            let state = weak.upgrade().ok_or_else(missing)?;
            let state = lock_state(&state);
            voice::describe(state.root()?, &kit, &kind, work)
        })
    }
}

/// Finds the part each passage was taken from, and whether it still says it.
fn locate_passages(
    root: &Path,
    works: &[VoiceWork],
    view: &mut VoiceView,
) -> Result<(), EngineError> {
    let kept = Memory::read(&Directory::open(root)?)?.kept;
    let place = |link: Option<&str>, title: Option<&str>, text: &str| {
        let (work, index) = match link {
            Some(link) => linked(works, link)?,
            None => saying(works, title?, text)?,
        };
        place_of(work, index, text, &kept)
    };
    for kind in &mut view.kinds {
        for example in kind
            .items
            .iter_mut()
            .flat_map(|item| item.examples.iter_mut())
        {
            example.at = place(example.link.as_deref(), None, &example.text);
        }
        for passage in &mut kind.passages {
            passage.at = place(passage.link.as_deref(), Some(&passage.work), &passage.text);
        }
    }
    Ok(())
}

fn titled<'a>(works: &'a [VoiceWork], title: &str) -> Option<&'a VoiceWork> {
    works
        .iter()
        .find(|work| work.title.as_deref() == Some(title))
}

/// The part a link of the voice names, when it is one of the tree of its work.
fn linked<'a>(works: &'a [VoiceWork], link: &str) -> Option<(&'a VoiceWork, usize)> {
    let (folder, branch) = link.strip_prefix("../../")?.split_once('/')?;
    let work = works
        .iter()
        .find(|work| work.folder.file_name().is_some_and(|name| name == folder))?;
    let index = work.nodes.iter().position(|node| node.id == branch)?;
    Some((work, index))
}

/// The first part of the work of that title that says `text`.
fn saying<'a>(works: &'a [VoiceWork], title: &str, text: &str) -> Option<(&'a VoiceWork, usize)> {
    let work = titled(works, title)?;
    let said = vivarium_core::shown_words(text);
    let index = (0..work.nodes.len()).find(|index| {
        work.text(*index)
            .is_some_and(|source| vivarium_core::shown_words(split(source).body).contains(&said))
    })?;
    Some((work, index))
}

/// Where a passage stands: the one its link names, or, for a passage without one, the part of the
/// work of its title that says it. A link is only followed to a part of the work's own tree.
fn place_of(work: &VoiceWork, index: usize, text: &str, kept: &[String]) -> Option<VoicePlace> {
    let (kit, node) = (&work.kit, &work.nodes[index]);
    let file = work.folder.join(&node.id);
    let source = work.text(index)?;
    let gender = kit
        .is_publishable(&node.level.id)
        .then(|| TypeInfo::from(&node.level).gender);
    Some(VoicePlace {
        work_id: layout::folder_name(&work.folder),
        branch_id: node.id.clone(),
        label: tree::code_label(&work.nodes, index),
        published: gender.filter(|_| node.published()),
        approved: gender.filter(|_| node.firm && !node.published()),
        moved: moved(&file, source, text).filter(|_| !kept.iter().any(|k| k == text)),
    })
}

/// How often `cut` is in the published parts of the latest chapter that has any, and in the chapter
/// before it, in the work of the space titled `title`. Counted from the files, with no model.
fn gap_frequency(works: &[VoiceWork], title: &str, cut: &str) -> Option<GapFrequency> {
    let work = titled(works, title)?;
    let nodes = &work.nodes;
    let chapters = chapter_counts(&work.kit, nodes, cut, |index| work.text(index))?;
    let (latest, count) = *chapters.last()?;
    let since = chapters.len().checked_sub(2).map(|before| GapSince {
        count: chapters[before].1,
        number: nodes[chapters[before].0].number,
    });
    Some(GapFrequency {
        count,
        level: TypeInfo::from(&nodes[latest].level),
        number: nodes[latest].number,
        since,
    })
}

/// The kinds of writing that have a voice to export, each with what it says today and the log.
fn voices_to_export(root: &Path) -> Result<Vec<ExportedVoice<'static>>, EngineError> {
    let space = store::Directory::open(root)?;
    let mut voices = Vec::new();
    if !layout::blocked(root) {
        for kind in voice::kinds_of(root) {
            if let Some((current, log)) = voice::skill_sources(&space, &kind.id)? {
                voices.push((kind, current, log));
            }
        }
    }
    if voices.is_empty() {
        return Err(EngineError::NotFound("the voice".to_owned()));
    }
    Ok(voices)
}
