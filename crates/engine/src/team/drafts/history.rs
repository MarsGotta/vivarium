use std::io;

use serde::{Deserialize, Serialize};
use ts_rs::TS;
use vivarium_core::{BlockKind, Document, TextOffsets};

use crate::base::assistants::Model;
use crate::base::error::EngineError;
use crate::store::branch_records::BranchRecord;
use crate::store::review::Sidecar;
use crate::store::{self, Action, Decision, Directory, DraftAuthorship, Store};
use crate::team::chat::ChatStage;
use crate::team::drafts::proposal::DraftNote;
use crate::team::drafts::{DraftCursor, DraftState, DraftVersion};
use crate::text::payload::Run;
use crate::text::rich;
use crate::writing::open_part::Open;

#[derive(Default, Deserialize, Serialize)]
pub(crate) struct History {
    pub(crate) active: Option<String>,
    pub(crate) entries: Vec<Entry>,
    pub(crate) pending: Option<Pending>,
}

#[derive(Clone, Deserialize, Serialize)]
pub(crate) struct Entry {
    pub(crate) id: String,
    pub(crate) created_at: String,
    pub(crate) direction: String,
    pub(crate) anchor: Anchor,
    pub(crate) note: DraftNote,
    pub(crate) original: Vec<Vec<Run>>,
    pub(crate) paragraphs: Vec<Vec<Run>>,
    pub(crate) discarded: bool,
    pub(crate) recorded: bool,
    #[serde(default)]
    pub(crate) model: Option<Model>,
}

/// Where a draft goes: the words of the paragraph the caret was in, which find it again when the text has changed since.
#[derive(Debug, Clone, Deserialize, Serialize, TS)]
#[ts(rename = "DraftAnchor")]
pub struct Anchor {
    revision: String,
    index: Option<usize>,
    paragraph: String,
    offset: u32,
}

#[derive(Deserialize, Serialize)]
pub(crate) struct Pending {
    pub(crate) id: String,
    pub(crate) version: String,
    pub(crate) before: String,
    pub(crate) after: String,
    pub(crate) date: String,
    pub(crate) paragraphs: Option<Vec<DraftAuthorship>>,
}

impl Anchor {
    pub(crate) fn context(&self) -> serde_json::Value {
        serde_json::json!({ "paragraph": self.paragraph, "offset": self.offset })
    }

    pub(crate) fn capture(open: &Open, cursor: Option<DraftCursor>) -> Result<Self, EngineError> {
        let doc = open.document();
        let mut anchor = Self {
            revision: open.hash().to_owned(),
            index: None,
            paragraph: String::new(),
            offset: 0,
        };
        if doc.blocks().is_empty() {
            return Ok(anchor);
        }
        let cursor = cursor.ok_or_else(unsafe_placement)?;
        let (index, block) = doc
            .blocks()
            .iter()
            .enumerate()
            .find(|(_, block)| block.id == cursor.block_id)
            .ok_or_else(unsafe_placement)?;
        anchor.paragraph = plain(doc, block);
        // A heading, list or table is never cut: the draft goes before it or after it.
        if block.kind != BlockKind::Rich {
            TextOffsets::new(&anchor.paragraph)
                .byte_at(cursor.offset as usize)
                .ok_or_else(unsafe_placement)?;
        }
        // A scene break has no words to be in: before it, or 1 for after it.
        if matches!(block.kind, BlockKind::Fixed { .. }) && cursor.offset > 1 {
            return Err(unsafe_placement());
        }
        anchor.index = Some(index);
        anchor.offset = cursor.offset;
        Ok(anchor)
    }

    pub(crate) fn locate(&self, open: &Open) -> Result<Option<DraftCursor>, EngineError> {
        let Some(index) = self.index else {
            return Ok(None);
        };
        let document = open.document();
        // The number tells equal paragraphs apart, and only while the block there still says what was kept: another
        // version of Vivarium may count the blocks of the same file otherwise.
        let unchanged = self.revision == open.hash();
        let kept = document
            .blocks()
            .get(index)
            .filter(|block| unchanged && plain(document, block) == self.paragraph);
        if let Some(block) = kept {
            return Ok(Some(DraftCursor {
                block_id: block.id.clone(),
                offset: self.offset,
            }));
        }
        // This version nearly always joins blocks that an earlier one kept apart, so in the same file the paragraph is at
        // its number or before it: what says the same further down is another one. The few texts it cuts in more blocks
        // are given up rather than taken somewhere else.
        let reach = if unchanged {
            index.saturating_add(1)
        } else {
            document.blocks().len()
        };
        let mut candidates = document.blocks().iter().take(reach).filter_map(|block| {
            unique_offset(&plain(document, block), &self.paragraph).map(|offset| DraftCursor {
                block_id: block.id.clone(),
                offset: offset + self.offset,
            })
        });
        let cursor = candidates
            .next()
            .filter(|_| candidates.next().is_none())
            .ok_or_else(unsafe_placement)?;
        Ok(Some(cursor))
    }
}

fn unique_offset(text: &str, paragraph: &str) -> Option<u32> {
    if text == paragraph {
        return Some(0);
    }
    if paragraph.is_empty() {
        return None;
    }
    let at = text.find(paragraph)?;
    if text.rfind(paragraph)? != at {
        return None;
    }
    u32::try_from(text[..at].encode_utf16().count()).ok()
}

fn plain(doc: &Document, block: &vivarium_core::Block) -> String {
    if block.kind == BlockKind::Paragraph {
        doc.runs_of(block).into_iter().map(|run| run.text).collect()
    } else {
        doc.text_of(block).to_owned()
    }
}

pub(crate) fn unsafe_placement() -> EngineError {
    EngineError::ExternalEditConflict
}

impl History {
    pub(crate) fn load(work: &Directory, branch: &str) -> io::Result<(Sidecar, Self)> {
        let at = work.path().join(branch);
        let file = store::review::sidecar(work, &at, BranchRecord::Drafts)?;
        let history = file.decode()?.unwrap_or_default();
        Ok((file, history))
    }

    pub(crate) fn entry(&self, id: &str) -> Result<&Entry, EngineError> {
        self.entries
            .iter()
            .find(|entry| entry.id == id)
            .ok_or_else(|| EngineError::NotFound(id.to_owned()))
    }

    pub(crate) fn entry_mut(&mut self, id: &str) -> Result<&mut Entry, EngineError> {
        self.entries
            .iter_mut()
            .find(|entry| entry.id == id)
            .ok_or_else(|| EngineError::NotFound(id.to_owned()))
    }

    pub(crate) fn active_mut(&mut self, id: &str) -> Result<&mut Entry, EngineError> {
        self.entries
            .iter_mut()
            .find(|entry| self.active.as_deref() == Some(id) && entry.id == id)
            .ok_or_else(unsafe_placement)
    }

    pub(crate) fn view(&self, open: Option<&Open>, stage: Option<ChatStage>) -> DraftState {
        let active = self.active.as_deref().and_then(|id| self.entry(id).ok());
        let cursor = active.and_then(|entry| open.map(|open| entry.anchor.locate(open)));
        DraftState {
            versions: self.entries.iter().map(Entry::view).collect(),
            active: self.active.clone(),
            stale: cursor.as_ref().is_some_and(Result::is_err),
            cursor: cursor.and_then(Result::ok).flatten(),
            stage,
        }
    }

    pub(crate) fn recover(
        &mut self,
        file: &mut Sidecar,
        store: &mut Store,
        work: &Directory,
        open: &Open,
    ) -> Result<(), EngineError> {
        let mut changed = self.record_creations(store, work, open.branch_id())?;
        if let Some(pending) = &self.pending {
            pending.finish(store, work, open)?;
            if pending.after == open.hash() {
                self.active = None;
            }
            self.pending = None;
            changed = true;
        }
        if changed {
            file.save(store, self)?;
        }
        Ok(())
    }

    pub(crate) fn record_creations(
        &mut self,
        store: &mut Store,
        work: &Directory,
        branch: &str,
    ) -> io::Result<bool> {
        let mut changed = false;
        for entry in self.entries.iter_mut().filter(|entry| !entry.recorded) {
            store.append_review_decision(
                work.path(),
                &Decision {
                    date: &entry.created_at,
                    branch,
                    action: Action::Draft {
                        decision_id: &entry.id,
                        draft_id: &entry.id,
                    },
                },
                &entry.id,
            )?;
            entry.recorded = true;
            changed = true;
        }
        Ok(changed)
    }
}

impl Pending {
    fn finish(&self, store: &mut Store, work: &Directory, open: &Open) -> Result<(), EngineError> {
        if self.after != open.hash() {
            // Not written yet (refused, or interrupted), or the author's text moved on since:
            // either way the accept did not happen, and the draft stays an unaccepted version.
            return Ok(());
        }
        let action = match &self.paragraphs {
            Some(paragraphs) => Action::AcceptDraft {
                decision_id: &self.id,
                draft_id: &self.version,
                paragraphs,
            },
            None => Action::DiscardDraft {
                decision_id: &self.id,
                draft_id: &self.version,
            },
        };
        store.append_review_decision(
            work.path(),
            &Decision {
                date: &self.date,
                branch: open.branch_id(),
                action,
            },
            &self.id,
        )?;
        Ok(())
    }
}

impl Entry {
    fn view(&self) -> DraftVersion {
        DraftVersion {
            id: self.id.clone(),
            created_at: self.created_at.clone(),
            note: self.note.clone(),
            paragraphs: self.paragraphs.clone(),
            discarded: self.discarded,
            model: self.model,
        }
    }

    pub(crate) fn insertion(&self, open: &Open) -> Result<Document, EngineError> {
        let cursor = self.anchor.locate(open)?;
        let caret = cursor.as_ref().and_then(|cursor| {
            open.document()
                .blocks()
                .iter()
                .find(|block| block.id == cursor.block_id)
                .map(|block| (block, cursor.offset))
        });
        let paragraphs = self
            .paragraphs
            .iter()
            .filter(|runs| !runs.is_empty())
            .map(|runs| runs.iter().cloned().map(rich::core_run).collect())
            .collect::<Vec<_>>();
        vivarium_core::insert_draft(open.document(), caret, &paragraphs)
            .ok_or_else(unsafe_placement)
    }

    /// Which inserted paragraphs the author rewrote: text is compared, not how runs are split.
    pub(crate) fn authorship(&self) -> Vec<DraftAuthorship> {
        let mut original = self
            .original
            .iter()
            .map(|runs| joined(runs))
            .collect::<Vec<_>>();
        self.paragraphs
            .iter()
            .filter(|runs| !runs.is_empty())
            .map(|runs| {
                let text = joined(runs);
                let exact = original.iter().position(|paragraph| *paragraph == text);
                if let Some(at) = exact {
                    original.remove(at);
                }
                DraftAuthorship {
                    text,
                    rewritten: exact.is_none(),
                }
            })
            .collect()
    }
}

pub(crate) fn joined(runs: &[Run]) -> String {
    runs.iter().map(|run| run.text.as_str()).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn run(text: &str, bold: bool) -> Run {
        Run {
            text: text.to_owned(),
            bold,
            italic: false,
            ..Default::default()
        }
    }

    fn entry(original: Vec<Vec<Run>>, paragraphs: Vec<Vec<Run>>) -> Entry {
        Entry {
            id: "v1".to_owned(),
            created_at: String::new(),
            direction: String::new(),
            anchor: Anchor {
                revision: String::new(),
                index: None,
                paragraph: String::new(),
                offset: 0,
            },
            note: DraftNote {
                advances: String::new(),
                invented: String::new(),
                decided: String::new(),
            },
            original,
            paragraphs,
            discarded: false,
            recorded: true,
            model: None,
        }
    }

    #[test]
    fn authorship_ignores_how_untouched_text_is_split_into_runs() {
        let entry = entry(
            vec![
                vec![run("Hola ", false), run("mundo", true)],
                vec![run("Adiós", false)],
            ],
            vec![
                vec![
                    run("Ho", false),
                    run("la ", false),
                    run("mun", true),
                    run("do", true),
                ],
                vec![run("Adiós.", false)],
            ],
        );
        let rewritten = entry
            .authorship()
            .iter()
            .map(|p| p.rewritten)
            .collect::<Vec<_>>();
        assert_eq!(rewritten, [false, true]);
    }

    #[test]
    fn authorship_never_logs_an_empty_paragraph() {
        let entry = entry(
            vec![vec![run("Hola", false)]],
            vec![vec![], vec![run("Hola", false)]],
        );
        let logged = entry.authorship();
        assert_eq!(logged.len(), 1);
        assert!(!logged[0].rewritten);
    }
}
