use std::path::Path;

use vivarium_core::{Passage, field, split};

use super::{Engine, lock};
use crate::ai;
use crate::error::EngineError;
use crate::payload::{VoiceChange, VoiceToward, VoiceView};
use crate::tree::{self, Node};
use crate::{store, voice};

/// Which of the two voices the author edits by hand.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum VoicePart {
    /// How the author writes today.
    Current,
    /// What the author declares for the ideal voice.
    Ideal,
}

impl Engine {
    /// Reads the author's voice from the author space.
    ///
    /// # Errors
    /// When the app was not launched on a space or the voice files cannot be read.
    pub fn voice(&self) -> Result<VoiceView, EngineError> {
        let mut state = lock(&self.state);
        let root = state.root()?.to_path_buf();
        let mut view = voice::view(&root, &mut state.store, &self.voice_kind)?;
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
            let nodes = tree::scan_open(&directory, &self.kit);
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
        let nodes = tree::scan(&folder, &self.kit);
        let chapters = self.chapter_counts(&folder, &nodes, cut)?;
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
            level: crate::payload::LevelInfo::from(&nodes[latest].level),
            number: nodes[latest].number,
            since,
        })
    }

    /// For each chapter with published parts, in order: its node and how often `cut` is in those parts.
    fn chapter_counts(
        &self,
        folder: &Path,
        nodes: &[Node],
        cut: &str,
    ) -> Option<Vec<(usize, u32)>> {
        let publishable = self.kit.publishable_level.as_ref()?;
        let mut chapters: Vec<(usize, u32)> = Vec::new();
        for node in nodes.iter().filter(|node| {
            node.level.id == *publishable
                && node.saved_status == Some(vivarium_core::Status::Stable)
        }) {
            let source = std::fs::read_to_string(folder.join(&node.id)).ok()?;
            let count = u32::try_from(vivarium_core::occurrences(split(&source).body, cut)).ok()?;
            let parent = node.parent?;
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
        voice::mark(&mut state.store, &root, &self.voice_kind, &passage)
    }

    /// Replaces the traits of the current voice, or what is declared for the ideal one.
    ///
    /// # Errors
    /// When the voice cannot be written.
    pub fn edit_voice(&self, part: VoicePart, text: &str) -> Result<(), EngineError> {
        let mut state = lock(&self.state);
        let root = state.root()?.to_path_buf();
        let date = self.today();
        match part {
            VoicePart::Current => {
                voice::edit_current(&mut state.store, &root, &self.voice_kind, text, &date)
            }
            VoicePart::Ideal => {
                voice::edit_declared(&mut state.store, &root, &self.voice_kind, text, &date)
            }
        }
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
        let nodes = tree::scan(work, &self.kit);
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
        let kind = &self.voice_kind;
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

    pub(super) fn close_voice_reader(&self) -> ai::close::VoiceReader {
        let weak = std::sync::Arc::downgrade(&self.state);
        let kind = self.voice_kind.clone();
        let kit = self.kit.clone();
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
    for line in log.lines() {
        let entry: serde_json::Value = serde_json::from_str(line).unwrap_or_default();
        let kind = entry["kind"].as_str();
        let branch = entry["branch"].as_str().unwrap_or_default();
        let same_chapter = nodes
            .iter()
            .any(|other| other.id == branch && other.parent == Some(chapter));
        let said = entry["quote"].as_str().unwrap_or_default();
        let touches = touches(said, quote, cut);
        if matches!(kind, Some("acceptComment" | "rejectComment"))
            && same_chapter
            && touches
            && comment_is_voice(
                work,
                branch,
                entry["commentId"].as_str().unwrap_or_default(),
            )
        {
            decided += 1;
            accepted += u32::from(kind == Some("acceptComment"));
        }
    }
    (decided > 0).then(|| crate::payload::VoiceEvidence {
        accepted,
        decided,
        level: crate::payload::LevelInfo::from(&nodes[chapter].level),
        number: nodes[chapter].number,
    })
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
        .map(|node| node.level.compact_label_for(node.number))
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
