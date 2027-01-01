//! Making a proposed change to the scenes of a part or to the notebook, with the same calls the
//! screens make.

use vivarium_core::Document;

use crate::base::error::EngineError;
use crate::engine::Engine;
use crate::notebook::decisions::DecisionMark;
use crate::notebook::notes::NoteDraft;
use crate::notebook::{self, NotebookEdit};
use crate::store::undo::Undoable;
use crate::store::{self, Directory, Store};
use crate::team::proposals::{NoteEdit, SceneEdit, block_saying};
use crate::text::payload::BlockEdit;
use crate::text::scenes::{SceneAction, SceneData, infos};
use crate::writing::api::scenes;
use crate::writing::open_part::Open;

fn stale() -> EngineError {
    EngineError::ExternalEditConflict
}

/// The action the screen would send for `edit` over the part as it is.
fn action(document: &Document, edit: &SceneEdit) -> Result<SceneAction, EngineError> {
    Ok(match edit {
        SceneEdit::Split { after } => {
            let at = block_saying(document, after).map_err(|_| stale())?;
            let block = document.blocks().get(at).ok_or_else(stale)?;
            SceneAction::SplitAfter {
                block: block.id.clone(),
            }
        }
        SceneEdit::Join { scene } => SceneAction::Join { scene: *scene },
        SceneEdit::Set {
            scene,
            when,
            place,
            sort,
        } => {
            let now = infos(document)
                .into_iter()
                .find(|info| info.index == *scene)
                .ok_or_else(stale)?;
            SceneAction::Set {
                scene: *scene,
                data: SceneData {
                    when: when.clone().or(now.when),
                    place: place.clone().or(now.place),
                    present: now.present,
                    kind: sort.clone().or(now.kind),
                },
            }
        }
        SceneEdit::Who { .. } => return Err(stale()),
    })
}

impl Engine {
    pub(crate) fn make_scene(
        &self,
        work_id: &str,
        part: &str,
        edit: &SceneEdit,
    ) -> Result<(), EngineError> {
        if let SceneEdit::Who { scene, root, there } = edit {
            return self.set_scene_presence(work_id, part, *scene, root, *there);
        }
        let work = self.work(work_id)?;
        let kit = self.work_kit(&work).into_owned();
        self.on_branch(work_id, part, |store: &mut Store, open: &mut Open, base| {
            let action = action(open.document(), edit)?;
            scenes::apply(store, open, &work, &kit, base, action).map(drop)
        })
    }

    /// The change to the notebook; what its screen would take back is returned.
    pub(crate) fn make_note(
        &self,
        work_id: &str,
        note: Option<&str>,
        edit: &NoteEdit,
    ) -> Result<Option<Undoable>, EngineError> {
        match edit {
            NoteEdit::New { title, text } => self.make_new_note(work_id, title, text),
            NoteEdit::Entry { sort, title, about } => {
                self.create_notebook_entry(work_id, sort, title, about.as_deref())?;
                Ok(None)
            }
            NoteEdit::Decide { text } => Ok(Some(self.write_down_decision(work_id, text)?.undo)),
            NoteEdit::Change { title, text } => {
                self.change_note(work_id, note.ok_or_else(stale)?, (title, text))
            }
            NoteEdit::Mark { mark } => self.mark_note(work_id, note, *mark),
        }
    }

    fn mark_note(
        &self,
        work_id: &str,
        note: Option<&str>,
        mark: DecisionMark,
    ) -> Result<Option<Undoable>, EngineError> {
        let id = note.ok_or_else(stale)?;
        let base = self.note_revision(work_id, id)?;
        let marked = self.mark_decision(work_id, id, &base, mark)?;
        Ok(Some(marked.undo))
    }

    fn make_new_note(
        &self,
        work_id: &str,
        title: &str,
        text: &str,
    ) -> Result<Option<Undoable>, EngineError> {
        let whole = BlockEdit::NewFixed {
            id: String::new(),
            text: text.to_owned(),
        };
        let blocks = (!text.trim().is_empty()).then_some(whole);
        self.create_note(work_id, title, blocks.into_iter().collect())?;
        Ok(None)
    }

    fn note_revision(&self, work_id: &str, id: &str) -> Result<String, EngineError> {
        let work = Directory::open(&self.work(work_id)?)?;
        let bytes = work.read(std::path::Path::new(id)).map_err(|_| stale())?;
        Ok(store::hash(&bytes))
    }

    /// A new text is saved as a note's page saves it; a title, and anything of an entry, as its row does.
    fn change_note(
        &self,
        work_id: &str,
        id: &str,
        (title, text): (&Option<String>, &Option<String>),
    ) -> Result<Option<Undoable>, EngineError> {
        let work = self.work(work_id)?;
        let keys = self.notebook_config(&work)?;
        if let Some(text) = text
            && notebook::is_note(&keys, id)
        {
            self.write_note(work_id, id, title.clone(), text)?;
            return Ok(None);
        }
        let edit = NotebookEdit {
            title: title.clone(),
            text: text.clone(),
            ..NotebookEdit::default()
        };
        let base = self.note_revision(work_id, id)?;
        let marked = self.edit_notebook_entry(work_id, id, &base, &edit)?;
        Ok(Some(marked.undo))
    }

    fn write_note(
        &self,
        work_id: &str,
        id: &str,
        title: Option<String>,
        text: &str,
    ) -> Result<(), EngineError> {
        let page = self.read_note(work_id, id)?;
        if page.parts.len() != 1 {
            let why = "a note of several parts is written on its page";
            return Err(EngineError::Invalid(why.to_owned()));
        }
        let whole = BlockEdit::NewFixed {
            id: String::new(),
            text: text.to_owned(),
        };
        let draft = NoteDraft {
            revision: page.entry.revision,
            title: title.unwrap_or(page.title),
            parts: vec![vec![whole]],
            source: page.source,
        };
        self.save_note(work_id, id, draft).map(drop)
    }
}
