use std::path::Path;

use vivarium_core::{Passage, field, split};

use super::{Engine, lock};
use crate::ai;
use crate::error::EngineError;
use crate::payload::{VoiceChange, VoiceSkillReceipt, VoiceToward, VoiceView};
use crate::store::Directory;
use crate::tree::{self, Node};
use crate::{store, taken_back, voice};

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
                        pending.push(crate::payload::VoicePending {
                            work_id: crate::space::folder_name(&work),
                            branch_id: node.id.clone(),
                            id: proposal.id.clone(),
                            toward: change.toward,
                            text: proposal.replacement.clone(),
                            quote: proposal.quote.clone(),
                            cut: change.cut.clone(),
                            evidence: evidence(
                                &work,
                                &nodes,
                                node,
                                (&proposal.quote, change.cut.as_deref()),
                            ),
                        });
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
        };
        voice::mark(
            &mut state.store,
            &root,
            self.voice_kind_for(&work),
            &passage,
        )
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
            Some(id) => crate::kit::registry()
                .iter()
                .map(|data| &data.voice)
                .find(|known| known.id == id)
                .ok_or_else(|| EngineError::NotFound(id.to_owned()))?,
            None => &self.voice_kind,
        };
        match part {
            VoicePart::Current => voice::edit_current(&mut state.store, &root, kind, text, &date),
            VoicePart::Ideal => voice::edit_declared(&mut state.store, &root, kind, text, &date),
        }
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
        check_proposal(&known, toward, &proposal.text)?;
        let (title, place) = self.origin(work_path, &work_id(work_path), branch)?;
        let change = VoiceChange {
            toward,
            kind: kind.id.clone(),
            kind_name: kind.name.clone(),
            cut: proposal.cut,
            work: title,
            place,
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
fn check_proposal(known: &VoiceView, toward: VoiceToward, text: &str) -> Result<(), EngineError> {
    let refuse = |why: &str| Err(EngineError::Invalid(why.to_owned()));
    if known.blocked {
        return refuse("a work already uses the folder name of the voice");
    }
    if toward == VoiceToward::Ideal && !known.polish {
        return refuse("polish is off, so nothing is proposed toward the ideal voice");
    }
    let repeated = known
        .kinds
        .iter()
        .any(|seen| seen.traits.iter().any(|item| *item == text.trim()));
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
