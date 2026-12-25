use std::path::Path;

use vivarium_core::{Passage, field, split};

use super::{Engine, lock};
use crate::ai;
use crate::error::EngineError;
use crate::payload::{
    TypeInfo, VoiceAction, VoiceChange, VoiceMoved, VoicePlace, VoiceQuote, VoiceSentence,
    VoiceSkillReceipt, VoiceToward, VoiceVersion, VoiceView,
};
use crate::store::Directory;
use crate::tree::{self, Node};
use crate::voice::edits::{Found, Session};
use crate::voice::memory::Memory;
use crate::{store, taken_back, voice};

/// The most sentences a search for a passage hands back.
const SENTENCES: usize = 20;

/// Which of the two voices the author edits by hand.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum VoicePart {
    /// How the author writes today.
    Current,
    /// What the author declares for the ideal voice.
    Ideal,
}

impl Engine {
    /// Reads the author's voice from the author space: one voice for each kind of writing the space
    /// has a work of or a voice file for, and always the first kit's.
    ///
    /// # Errors
    /// When the app was not launched on a space or the voice files cannot be read.
    pub fn voice(&self) -> Result<VoiceView, EngineError> {
        let mut state = lock(&self.state);
        let root = state.root()?.to_path_buf();
        let kinds = self.voice_kinds_of(&root);
        let mut view = voice::view_of(&root, &mut state.store, &kinds)?;
        drop(state);
        view.pending = self.pending_voice(&root);
        self.locate_passages(&root, &mut view)?;
        for gap in view.kinds.iter_mut().flat_map(|kind| kind.gaps.iter_mut()) {
            gap.frequency = gap
                .cut
                .as_deref()
                .and_then(|cut| self.gap_frequency(&root, &gap.work, cut));
        }
        Ok(view)
    }

    /// The voice proposals the closes of the space's works left undecided, newest part first. Each is
    /// decided with the close's own decision, so it takes the same write path.
    fn pending_voice(&self, root: &Path) -> Vec<crate::payload::VoicePending> {
        let mut pending = Vec::new();
        let Ok(entries) = std::fs::read_dir(root) else {
            return pending;
        };
        let mut works: Vec<_> = entries.flatten().map(|entry| entry.path()).collect();
        works.sort();
        for work in works
            .into_iter()
            .filter(|path| path.join("index.md").is_file())
        {
            let Ok(directory) = store::Directory::open(&work) else {
                continue;
            };
            let nodes = tree::scan_open(&directory, &self.work_kit(&work));
            for node in nodes.iter().rev() {
                let Ok(record) = crate::roots::proposals::Record::read(&directory, &node.id) else {
                    continue;
                };
                if !record.prepared() {
                    continue;
                }
                for proposal in record.proposals().unwrap_or_default().iter().rev() {
                    let Some(change) = &proposal.voice else {
                        continue;
                    };
                    if proposal.status == crate::payload::CloseStatus::Pending {
                        let waiting = Waiting {
                            work: &work,
                            nodes: &nodes,
                            node,
                            proposal,
                            change,
                        };
                        pending.push(waiting.view(root));
                    }
                }
            }
        }
        pending
    }

    /// How often `cut` is in the published parts of the latest chapter that has any, and in the chapter
    /// before it, in the work of the space titled `work`. Counted from the files, with no model.
    fn gap_frequency(
        &self,
        root: &Path,
        work: &str,
        cut: &str,
    ) -> Option<crate::payload::GapFrequency> {
        let folder = std::fs::read_dir(root)
            .ok()?
            .flatten()
            .map(|entry| entry.path())
            .find(|path| titled(path, work))?;
        let kit = self.work_kit(&folder);
        let nodes = tree::scan(&folder, &kit);
        let chapters = Self::chapter_counts(&kit, &folder, &nodes, cut)?;
        let (latest, count) = *chapters.last()?;
        let since = chapters
            .len()
            .checked_sub(2)
            .map(|before| crate::payload::GapSince {
                count: chapters[before].1,
                number: nodes[chapters[before].0].number,
            });
        Some(crate::payload::GapFrequency {
            count,
            level: crate::payload::TypeInfo::from(&nodes[latest].level),
            number: nodes[latest].number,
            since,
        })
    }

    /// For each chapter with published parts, in order: its node and how often `cut` is in those parts.
    fn chapter_counts(
        kit: &vivarium_core::Kit,
        folder: &Path,
        nodes: &[Node],
        cut: &str,
    ) -> Option<Vec<(usize, u32)>> {
        let owners = tree::group_owners(nodes);
        let mut chapters: Vec<(usize, u32)> = Vec::new();
        for (index, node) in nodes.iter().enumerate().filter(|(_, node)| {
            kit.is_publishable(&node.level.id)
                && node.saved_status == Some(vivarium_core::Status::Stable)
        }) {
            let source = std::fs::read_to_string(folder.join(&node.id)).ok()?;
            let count = u32::try_from(vivarium_core::occurrences(split(&source).body, cut)).ok()?;
            // A text that no group holds is its own group: nothing aborts for lacking a parent.
            let parent = owners[index].unwrap_or(index);
            match chapters
                .last_mut()
                .filter(|(chapter, _)| *chapter == parent)
            {
                Some((_, total)) => *total += count,
                None => chapters.push((parent, count)),
            }
        }
        Some(chapters)
    }

    /// Writes the author's voice as a skill file where she chose, which must be outside the space:
    /// `SKILL.md` with the voice's name and use in its front matter, the voice as she keeps it and the
    /// log as its «Registro». Nothing in the space changes.
    ///
    /// # Errors
    /// When the app was not launched on a space, the space has no voice yet, the place is inside the
    /// space, or the file cannot be written.
    pub fn export_voice_skill(&self, target: &Path) -> Result<VoiceSkillReceipt, EngineError> {
        let state = lock(&self.state);
        let root = state.root()?.to_path_buf();
        let voices = self.voices_to_export(&root)?;
        let author =
            crate::space::display_name(&root).unwrap_or_else(|| crate::space::folder_name(&root));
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
            state
                .store
                .write_output(&path, text.as_bytes())
                .map_err(super::refused)?;
            paths.push(path.display().to_string());
        }
        Ok(VoiceSkillReceipt {
            path: paths.first().cloned().unwrap_or_default(),
            paths,
        })
    }

    /// The kinds of writing that have a voice to export, each with what it says today and the log.
    fn voices_to_export(&self, root: &Path) -> Result<Vec<ExportedVoice<'_>>, EngineError> {
        let space = store::Directory::open(root)?;
        let mut voices = Vec::new();
        if !voice::blocked(root) {
            for kind in self.voice_kinds_of(root) {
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

    /// Turns "Polish my voice" on or off.
    ///
    /// # Errors
    /// When the space's settings cannot be read or written.
    pub fn set_voice_polish(&self, polish: bool) -> Result<bool, EngineError> {
        let mut state = lock(&self.state);
        let root = state.root()?.to_path_buf();
        voice::polish(&root, &mut state.store, Some(polish))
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
        let mut state = lock(&self.state);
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
        let mut state = lock(&self.state);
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
            let mut state = lock(&self.state);
            let root = state.root()?.to_path_buf();
            if voice::blocked(&root) {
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
            let mut state = lock(&self.state);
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
        let mut state = lock(&self.state);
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
        let text = std::fs::read_to_string(document)
            .map_err(|error| EngineError::Io(error.to_string()))?;
        let date = self.today();
        let mut state = lock(&self.state);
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
        let root = lock(&self.state).root()?.to_path_buf();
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
        let root = lock(&self.state).root()?.to_path_buf();
        let wanted = vivarium_core::folded(query.trim());
        let mut out = Vec::new();
        if wanted.is_empty() {
            return Ok(out);
        }
        for work in work_folders(&root) {
            let kit = self.work_kit(&work);
            let nodes = tree::scan(&work, &kit);
            let parts = nodes.iter().enumerate();
            // The parts hold the prose; plans and records are not the author's passages.
            for (index, node) in parts.filter(|(_, node)| {
                kit.node_type(&node.level.id)
                    .is_some_and(|level| level.publishable)
            }) {
                let Ok(source) = std::fs::read_to_string(work.join(&node.id)) else {
                    continue;
                };
                let found = vivarium_core::sentences_of(&source)
                    .into_iter()
                    .filter(|sentence| vivarium_core::folded(sentence).contains(&wanted));
                for text in found {
                    out.push(VoiceSentence {
                        work_id: crate::space::folder_name(&work),
                        branch_id: node.id.clone(),
                        label: place(&nodes, index),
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
        let work = lock(&self.state).work(work_id)?;
        let (title, place) = self.origin(&work, work_id, branch_id)?;
        Ok(Some(Found {
            label: format!("{title} · {place}"),
            link: part_link(work_id, branch_id),
        }))
    }

    /// Finds the part each passage was taken from, and whether it still says it.
    fn locate_passages(&self, root: &Path, view: &mut VoiceView) -> Result<(), EngineError> {
        let kept = Memory::read(&Directory::open(root)?)?.kept;
        let mut parts = Parts {
            engine: self,
            works: work_folders(root),
            read: Vec::new(),
            kept,
        };
        for kind in &mut view.kinds {
            for example in kind
                .items
                .iter_mut()
                .flat_map(|item| item.examples.iter_mut())
            {
                example.at = parts.find(example.link.as_deref(), None, &example.text);
            }
            for passage in &mut kind.passages {
                passage.at =
                    parts.find(passage.link.as_deref(), Some(&passage.work), &passage.text);
            }
        }
        Ok(())
    }

    /// The kinds of writing whose voice the space shows: the first kit's, and each other kit's when
    /// the space has a work of it or already keeps a voice for it.
    fn voice_kinds_of(&self, root: &Path) -> Vec<&crate::kit::VoiceKind> {
        let works: Vec<&str> = std::fs::read_dir(root)
            .into_iter()
            .flatten()
            .flatten()
            .filter_map(|entry| crate::kit::of_work(&entry.path()))
            .map(|data| data.kit.id.as_str())
            .collect();
        crate::kit::registry()
            .iter()
            .enumerate()
            .filter(|(at, data)| {
                *at == 0
                    || works.contains(&data.kit.id.as_str())
                    || voice::keeps_files(root, &data.voice)
            })
            .map(|(_, data)| &data.voice)
            .collect()
    }

    pub(super) fn today(&self) -> String {
        (self.now)().chars().take(10).collect()
    }

    /// The work's title and where the branch sits in it, as the kit's compact labels give it.
    fn origin(
        &self,
        work: &Path,
        work_id: &str,
        branch_id: &str,
    ) -> Result<(String, String), EngineError> {
        let source = std::fs::read_to_string(work.join("index.md")).unwrap_or_default();
        let title = field(split(&source).front, "title").unwrap_or_else(|| work_id.to_owned());
        let nodes = tree::scan(work, &self.work_kit(work));
        let node = nodes
            .iter()
            .position(|node| node.id == branch_id)
            .ok_or_else(|| EngineError::NotFound(branch_id.to_owned()))?;
        Ok((title, place(&nodes, node)))
    }

    pub(super) fn close_voice_writer(
        &self,
        work: &store::Directory,
        branch: String,
    ) -> ai::close::VoiceWriter {
        let weak = std::sync::Arc::downgrade(&self.state);
        let this = self.clone();
        let work_path = work.path().to_path_buf();
        Box::new(move |work, proposal| {
            let state = weak.upgrade().ok_or_else(missing)?;
            let mut state = lock(&state);
            let _files = store::review::lock_at(work)?;
            if !work.is_current() {
                return Err(missing());
            }
            this.propose_voice_change(&mut state, work, &work_path, &branch, proposal)
        })
    }

    fn propose_voice_change(
        &self,
        state: &mut super::State,
        work: &store::Directory,
        work_path: &Path,
        branch: &str,
        proposal: ai::close::VoiceProposal,
    ) -> Result<String, EngineError> {
        let root = state.root()?.to_path_buf();
        let toward = match proposal.toward {
            ai::close::Toward::Current => VoiceToward::Current,
            ai::close::Toward::Ideal => VoiceToward::Ideal,
        };
        let kind = self.voice_kind_for(work_path);
        let known = voice::view(&root, &mut state.store, kind)?;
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
            ..self.proposed_change(state, work_path, branch, &proposal)?
        };
        crate::roots::proposals::Record::read(work, branch)?.propose_voice(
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
        state: &super::State,
        work_path: &Path,
        branch: &str,
        proposal: &ai::close::VoiceProposal,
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
            agent: Some(self.close_agent_name(state, work_path)?),
        })
    }

    pub(super) fn close_voice_reader(&self, work: &Path) -> ai::close::VoiceReader {
        let weak = std::sync::Arc::downgrade(&self.state);
        let kind = self.voice_kind_for(work).clone();
        let kit = self.kit_for(work).clone();
        Box::new(move |work| {
            let state = weak.upgrade().ok_or_else(missing)?;
            let mut state = lock(&state);
            let root = state.root()?.to_path_buf();
            voice::describe(&root, &mut state.store, &kit, &kind, work)
        })
    }
}

/// How often the author accepted voice comments of the chapter of `node` that touch the same passage,
/// counted from the decision log and the comments' labels.
fn evidence(
    work: &Path,
    nodes: &[Node],
    node: &Node,
    (quote, cut): (&str, Option<&str>),
) -> Option<crate::payload::VoiceEvidence> {
    let chapter = node.parent?;
    let log = std::fs::read_to_string(work.join(".vivarium/decisions.jsonl")).ok()?;
    let (mut accepted, mut decided) = (0, 0);
    let taken =
        Directory::open(work).map_or_else(|_| Default::default(), |work| taken_back::undone(&work));
    for line in log.lines() {
        let entry: serde_json::Value = serde_json::from_str(line).unwrap_or_default();
        let Some(yes) = decided_as(&entry, &taken) else {
            continue;
        };
        let branch = entry["branch"].as_str().unwrap_or_default();
        let same_chapter = nodes
            .iter()
            .any(|other| other.id == branch && other.parent == Some(chapter));
        let said = entry["quote"].as_str().unwrap_or_default();
        let touches = touches(said, quote, cut);
        if same_chapter
            && touches
            && comment_is_voice(
                work,
                branch,
                entry["commentId"].as_str().unwrap_or_default(),
            )
        {
            decided += 1;
            accepted += u32::from(yes);
        }
    }
    (decided > 0).then(|| crate::payload::VoiceEvidence {
        accepted,
        decided,
        level: crate::payload::TypeInfo::from(&nodes[chapter].level),
        number: nodes[chapter].number,
    })
}

/// Whether the entry is a comment she accepted or one she rejected; nothing for any other, nor for an
/// acceptance she took back, which says nothing about her voice.
fn decided_as(
    entry: &serde_json::Value,
    taken: &std::collections::BTreeSet<String>,
) -> Option<bool> {
    match entry["kind"].as_str()? {
        "rejectComment" => Some(false),
        "acceptComment" => {
            let back = taken_back::id_of(entry).is_some_and(|id| taken.contains(id));
            (!back).then_some(true)
        }
        _ => None,
    }
}

/// Whether a decided comment's quote is about the same passage as the proposal: its cut when it has one,
/// otherwise the quote itself.
fn touches(said: &str, quote: &str, cut: Option<&str>) -> bool {
    !said.is_empty()
        && cut.map_or_else(
            || said.contains(quote) || quote.contains(said),
            |cut| said.contains(cut),
        )
}

/// Whether the comment of a branch has the voice label.
fn comment_is_voice(work: &Path, branch: &str, id: &str) -> bool {
    std::fs::read_to_string(work.join(".vivarium/leaves").join(format!("{branch}.json")))
        .ok()
        .and_then(|source| serde_json::from_str::<serde_json::Value>(&source).ok())
        .is_some_and(|leaves| {
            leaves["comments"].as_array().is_some_and(|comments| {
                comments
                    .iter()
                    .any(|comment| comment["id"] == id && comment["label"] == "voz")
            })
        })
}

/// Whether the folder is a work with this title.
fn titled(path: &Path, title: &str) -> bool {
    std::fs::read_to_string(path.join("index.md"))
        .ok()
        .is_some_and(|source| field(split(&source).front, "title").as_deref() == Some(title))
}

fn work_id(work: &Path) -> String {
    crate::space::folder_name(work)
}

fn place(nodes: &[Node], index: usize) -> String {
    let mut trail = vec![&nodes[index]];
    let mut at = nodes[index].parent;
    while let Some(parent) = at {
        trail.push(&nodes[parent]);
        at = nodes[parent].parent;
    }
    trail.reverse();
    trail
        .iter()
        .map(|node| node.compact_label())
        .collect::<Vec<_>>()
        .join(" · ")
}

fn missing() -> EngineError {
    EngineError::Invalid("the published branch or its close is no longer available".to_owned())
}

/// Why a proposal to the voice is refused before it is recorded, if it is.
fn check_proposal(
    known: &VoiceView,
    toward: VoiceToward,
    text: &str,
    replaces: Option<&str>,
) -> Result<(), EngineError> {
    let refuse = |why: &str| Err(EngineError::Invalid(why.to_owned()));
    if known.blocked {
        return refuse("a work already uses the folder name of the voice");
    }
    if toward == VoiceToward::Ideal && !known.polish {
        return refuse("polish is off, so nothing is proposed toward the ideal voice");
    }
    let names = || known.kinds.iter().flat_map(|kind| kind.items.iter());
    if replaces.is_some_and(|old| !names().any(|item| item.name == old)) {
        return refuse("there is no trait of that name to change");
    }
    let repeated = replaces.is_none() && names().any(|item| item.name == text.trim());
    if toward == VoiceToward::Current && repeated {
        return refuse("that trait is already in the current voice");
    }
    Ok(())
}

/// Where one voice's skill goes and what it says. One voice goes where she chose. Several go side by
/// side there, one file for each kind of writing that has a voice, named after the chosen file and the kind.
fn skill_file(
    author: &str,
    target: &Path,
    several: Option<&crate::kit::VoiceKind>,
    current: &str,
    log: Option<&str>,
) -> (std::path::PathBuf, String) {
    let Some(kind) = several else {
        return (
            target.to_path_buf(),
            voice::skill_text(author, None, current, log),
        );
    };
    let stem = target
        .file_stem()
        .map_or_else(String::new, |stem| stem.to_string_lossy().into_owned());
    let extension = target
        .extension()
        .map_or_else(|| "md".to_owned(), |ext| ext.to_string_lossy().into_owned());
    let text = voice::skill_text(author, Some((&kind.id, &kind.name)), current, log);
    (
        target.with_file_name(format!("{stem}-{}.{extension}", kind.id)),
        text,
    )
}

/// Whether `target` names a file in a folder that exists and is not inside the space.
fn saved_outside(root: &Path, target: &Path) -> bool {
    let parent = target
        .parent()
        .filter(|parent| !parent.as_os_str().is_empty())
        .and_then(|parent| std::fs::canonicalize(parent).ok());
    parent.is_some_and(|parent| !parent.starts_with(root)) && target.file_name().is_some()
}

/// A kind of writing, what its voice says today and the log.
type ExportedVoice<'a> = (&'a crate::kit::VoiceKind, String, Option<String>);

fn known_kind(id: &str) -> Result<&'static crate::kit::VoiceKind, EngineError> {
    crate::kit::registry()
        .iter()
        .map(|data| &data.voice)
        .find(|known| known.id == id)
        .ok_or_else(|| EngineError::NotFound(id.to_owned()))
}

/// The folders of the space that are works, in name order.
fn work_folders(root: &Path) -> Vec<std::path::PathBuf> {
    let Ok(entries) = std::fs::read_dir(root) else {
        return Vec::new();
    };
    let mut works: Vec<_> = entries
        .flatten()
        .filter(|entry| entry.file_type().is_ok_and(|kind| kind.is_dir()))
        .map(|entry| entry.path())
        .filter(|path| path.join("index.md").is_file())
        .collect();
    works.sort();
    works
}

/// The link a voice file keeps to a part of a work of the space.
fn part_link(work_id: &str, branch_id: &str) -> String {
    format!("../../{work_id}/{branch_id}")
}

/// The parts of the space, read once each while the passages of the voice are looked for.
struct Parts<'a> {
    engine: &'a Engine,
    works: Vec<std::path::PathBuf>,
    read: Vec<(std::path::PathBuf, vivarium_core::Kit, Vec<Node>)>,
    kept: Vec<String>,
}

impl Parts<'_> {
    fn tree(&mut self, work: &Path) -> usize {
        if let Some(at) = self.read.iter().position(|(seen, _, _)| seen == work) {
            return at;
        }
        let kit = self.engine.work_kit(work);
        let nodes = tree::scan(work, &kit);
        self.read
            .push((work.to_path_buf(), kit.into_owned(), nodes));
        self.read.len() - 1
    }

    /// The part a link of the voice names, when it is one of the tree of its work.
    fn linked(&mut self, link: &str) -> Option<(std::path::PathBuf, usize)> {
        let (folder, branch) = link.strip_prefix("../../")?.split_once('/')?;
        let work = self
            .works
            .iter()
            .find(|work| work.file_name().is_some_and(|name| name == folder))?
            .clone();
        let at = self.tree(&work);
        let index = self.read[at].2.iter().position(|node| node.id == branch)?;
        Some((work, index))
    }

    /// The first part of the work of that title that says `text`.
    fn saying(&mut self, title: &str, text: &str) -> Option<(std::path::PathBuf, usize)> {
        let work = self.works.iter().find(|work| titled(work, title))?.clone();
        let at = self.tree(&work);
        let said = vivarium_core::shown_words(text);
        let index = self.read[at].2.iter().position(|node| {
            std::fs::read_to_string(work.join(&node.id))
                .is_ok_and(|source| vivarium_core::shown_words(split(&source).body).contains(&said))
        })?;
        Some((work, index))
    }

    /// The part a passage is from: the one its link names, or, for a passage without one, the part of
    /// the work of that title that says it. A link is only followed to a part of the work's own tree.
    fn find(&mut self, link: Option<&str>, title: Option<&str>, text: &str) -> Option<VoicePlace> {
        let (work, index) = match link {
            Some(link) => self.linked(link)?,
            None => self.saying(title?, text)?,
        };
        let at = self.tree(&work);
        let (_, kit, nodes) = &self.read[at];
        let node = &nodes[index];
        let file = work.join(&node.id);
        let source = std::fs::read_to_string(&file).ok()?;
        Some(VoicePlace {
            work_id: crate::space::folder_name(&work),
            branch_id: node.id.clone(),
            label: place(nodes, index),
            published: kit.is_publishable(&node.level.id)
                && node.saved_status == Some(vivarium_core::Status::Stable),
            moved: moved(&file, &source, text).filter(|_| !self.kept.iter().any(|k| k == text)),
        })
    }
}

/// What happened to a passage a part no longer says.
fn moved(file: &Path, source: &str, text: &str) -> Option<VoiceMoved> {
    let sentences = vivarium_core::sentences_of(source);
    let said = vivarium_core::shown_words(text);
    let whole = vivarium_core::shown_words(&sentences.join(" "));
    if whole.contains(&said) || vivarium_core::shown_words(split(source).body).contains(&said) {
        return None;
    }
    let changed = std::fs::metadata(file)
        .and_then(|meta| meta.modified())
        .ok()?;
    Some(VoiceMoved {
        date: day_of(changed),
        sentence: vivarium_core::closest_sentence(&sentences, text),
    })
}

/// The day of an instant, as `YYYY-MM-DD`, in the calendar of UTC.
fn day_of(instant: std::time::SystemTime) -> String {
    let seconds = instant
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |since| since.as_secs());
    let days = i64::try_from(seconds / 86_400).unwrap_or(0) + 719_468;
    let era = days / 146_097;
    let day = days - era * 146_097;
    let year = (day - day / 1_460 + day / 36_524 - day / 146_096) / 365;
    let of_year = day - (365 * year + year / 4 - year / 100);
    let shifted = (5 * of_year + 2) / 153;
    let month = if shifted < 10 {
        shifted + 3
    } else {
        shifted - 9
    };
    format!(
        "{:04}-{month:02}-{:02}",
        year + era * 400 + i64::from(month <= 2),
        of_year - (153 * shifted + 2) / 5 + 1
    )
}

/// A voice proposal of a close, still to decide, as Tu voz shows it.
struct Waiting<'a> {
    work: &'a Path,
    nodes: &'a [Node],
    node: &'a Node,
    proposal: &'a crate::payload::CloseProposal,
    change: &'a VoiceChange,
}

impl Waiting<'_> {
    fn view(&self, root: &Path) -> crate::payload::VoicePending {
        let (proposal, change) = (self.proposal, self.change);
        let closed = self
            .node
            .parent
            .map_or(self.node, |parent| &self.nodes[parent]);
        let mut quotes = vec![VoiceQuote {
            quote: proposal.quote.clone(),
            cut: change.cut.clone(),
        }];
        quotes.extend(change.also.iter().cloned());
        let (replaced_how, wanted) = self.replaced(root);
        let at = self.nodes.iter().position(|node| node.id == self.node.id);
        crate::payload::VoicePending {
            work_id: crate::space::folder_name(self.work),
            branch_id: self.node.id.clone(),
            id: proposal.id.clone(),
            toward: change.toward,
            text: proposal.replacement.clone(),
            quote: proposal.quote.clone(),
            cut: change.cut.clone(),
            evidence: evidence(
                self.work,
                self.nodes,
                self.node,
                (&proposal.quote, change.cut.as_deref()),
            ),
            how: change.how.clone(),
            replaces: change.replaces.clone(),
            replaced_how,
            quotes,
            agent: change.agent.clone(),
            level: TypeInfo::from(&closed.level),
            number: closed.number,
            place: at.map_or_else(String::new, |at| place(self.nodes, at)),
            kind: change.kind.clone(),
            toward_declared: wanted,
        }
    }

    /// What the trait the proposal changes says now, and whether changing it goes toward what she
    /// declares: she wants to change it and there is an ideal voice.
    fn replaced(&self, root: &Path) -> (String, bool) {
        let read = |role: &str| {
            std::fs::read_to_string(
                root.join(voice::FOLDER)
                    .join(role)
                    .join(format!("{}.md", self.change.kind)),
            )
            .unwrap_or_default()
        };
        let Some(name) = &self.change.replaces else {
            return (String::new(), false);
        };
        let found = vivarium_core::trait_items(&read("current"))
            .into_iter()
            .find(|found| found.item.name == *name);
        let declared = !vivarium_core::declared(&read("ideal")).is_empty();
        found.map_or_else(
            || (String::new(), false),
            |found| (found.item.how, found.item.change && declared),
        )
    }
}

impl Engine {
    /// Who the close of this work runs on, by the name the author knows it by.
    fn close_agent_name(&self, state: &super::State, work: &Path) -> Result<String, EngineError> {
        let work = Directory::open(work)?;
        let model = self.model_in_work(state.root()?, Some(&work), crate::Task::Close, None)?;
        Ok(match model {
            crate::settings::Model::Claude => "Claude",
            crate::settings::Model::Codex => "Codex",
        }
        .to_owned())
    }
}
