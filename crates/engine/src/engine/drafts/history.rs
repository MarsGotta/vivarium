use std::{io, path::Path};

use serde::{Deserialize, Serialize};
use vivarium_core::{BlockKind, Document, TextOffsets};

use super::{DraftCursor, DraftState, DraftVersion};
use crate::{
    ai::{chat::ChatStage, draft::DraftNote},
    engine::Open,
    error::EngineError,
    payload::Run,
    store::{self, Action, Decision, Directory, DraftAuthorship, Store, review::Sidecar},
};

#[derive(Default, Deserialize, Serialize)]
pub(super) struct History {
    pub(super) active: Option<String>,
    pub(super) entries: Vec<Entry>,
    pub(super) pending: Option<Pending>,
}

#[derive(Clone, Deserialize, Serialize)]
pub(super) struct Entry {
    pub(super) id: String,
    pub(super) created_at: String,
    pub(super) direction: String,
    pub(super) anchor: Anchor,
    pub(super) note: DraftNote,
    pub(super) original: Vec<Vec<Run>>,
    pub(super) paragraphs: Vec<Vec<Run>>,
    pub(super) discarded: bool,
    pub(super) recorded: bool,
    #[serde(default)]
    pub(super) model: Option<crate::settings::Model>,
}

#[derive(Clone, Deserialize, Serialize)]
pub(super) struct Anchor {
    revision: String,
    index: Option<usize>,
    paragraph: String,
    offset: u32,
}

#[derive(Deserialize, Serialize)]
pub(super) struct Pending {
    pub(super) id: String,
    pub(super) version: String,
    pub(super) before: String,
    pub(super) after: String,
    pub(super) date: String,
    pub(super) paragraphs: Option<Vec<DraftAuthorship>>,
}

impl Anchor {
    pub(super) fn context(&self) -> serde_json::Value {
        serde_json::json!({ "paragraph": self.paragraph, "offset": self.offset })
    }

    pub(super) fn capture(open: &Open, cursor: Option<DraftCursor>) -> Result<Self, EngineError> {
        let doc = &open.document;
        let mut anchor = Self {
            revision: open.hash.clone(),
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

    pub(super) fn locate(&self, open: &Open) -> Result<Option<DraftCursor>, EngineError> {
        let Some(index) = self.index else {
            return Ok(None);
        };
        let document = &open.document;
        let mut candidates = document
            .blocks()
            .iter()
            .enumerate()
            .filter_map(|(at, block)| {
                if self.revision == open.hash && at != index {
                    return None;
                }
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

pub(super) fn unsafe_placement() -> EngineError {
    EngineError::ExternalEditConflict
}

impl History {
    pub(super) fn load(work: &Directory, branch: &str) -> io::Result<(Sidecar, Self)> {
        let path = Path::new(".vivarium/drafts").join(format!("{branch}.json"));
        let file = store::review::read_sidecar(work, path)?;
        let history = file.decode()?.unwrap_or_default();
        Ok((file, history))
    }

    pub(super) fn entry(&self, id: &str) -> Result<&Entry, EngineError> {
        self.entries
            .iter()
            .find(|entry| entry.id == id)
            .ok_or_else(|| EngineError::NotFound(id.to_owned()))
    }

    pub(super) fn entry_mut(&mut self, id: &str) -> Result<&mut Entry, EngineError> {
        self.entries
            .iter_mut()
            .find(|entry| entry.id == id)
            .ok_or_else(|| EngineError::NotFound(id.to_owned()))
    }

    pub(super) fn active_mut(&mut self, id: &str) -> Result<&mut Entry, EngineError> {
        self.entries
            .iter_mut()
            .find(|entry| self.active.as_deref() == Some(id) && entry.id == id)
            .ok_or_else(unsafe_placement)
    }

    pub(super) fn view(&self, open: Option<&Open>, stage: Option<ChatStage>) -> DraftState {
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

    pub(super) fn recover(
        &mut self,
        file: &mut Sidecar,
        store: &mut Store,
        work: &Directory,
        open: &Open,
    ) -> Result<(), EngineError> {
        let mut changed = self.record_creations(store, work, &open.branch_id)?;
        if let Some(pending) = &self.pending {
            pending.finish(store, work, open)?;
            if pending.after == open.hash {
                self.active = None;
            }
            self.pending = None;
            changed = true;
        }
        if changed {
            file.save(store, self).map_err(crate::engine::refused)?;
        }
        Ok(())
    }

    pub(super) fn record_creations(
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
        if self.after != open.hash {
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
                branch: &open.branch_id,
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

    pub(super) fn insertion(&self, open: &Open) -> Result<Document, EngineError> {
        let cursor = self.anchor.locate(open)?;
        let caret = cursor.as_ref().and_then(|cursor| {
            open.document
                .blocks()
                .iter()
                .find(|block| block.id == cursor.block_id)
                .map(|block| (block, cursor.offset))
        });
        let paragraphs = self
            .paragraphs
            .iter()
            .filter(|runs| !runs.is_empty())
            .map(|runs| runs.iter().cloned().map(crate::rich::core_run).collect())
            .collect::<Vec<_>>();
        vivarium_core::insert_draft(&open.document, caret, &paragraphs).ok_or_else(unsafe_placement)
    }

    /// Which inserted paragraphs the author rewrote: text is compared, not how runs are split.
    pub(super) fn authorship(&self) -> Vec<DraftAuthorship> {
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

pub(super) fn joined(runs: &[Run]) -> String {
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
