//! Looking at a change to the scenes of a part or to the notebook. Nothing is written.

use std::path::Path;

use vivarium_core::{Document, split};

use crate::kit;
use crate::notebook::decisions::DecisionMark;
use crate::notebook::{self, NotebookEntry};
use crate::store::hash;
use crate::team::proposals::changes::look::{Looked, Looker, Refusal, refusal};
use crate::team::proposals::changes::{ChangeBlock, NoteEdit, SceneEdit};
use crate::text::scenes::{SceneInfo, infos};

fn refused(why: impl Into<String>) -> Refusal {
    refusal(ChangeBlock::Refused, why)
}

fn already() -> Refusal {
    refusal(ChangeBlock::AlreadySo, "it already is that way")
}

/// The one block of `document` that says `words`, by its place among them.
pub(crate) fn block_saying(document: &Document, words: &str) -> Result<usize, ChangeBlock> {
    let wanted = words.trim();
    let mut found = document
        .blocks()
        .iter()
        .enumerate()
        .filter(|(_, block)| !wanted.is_empty() && document.text_of(block).contains(wanted));
    let (at, _) = found.next().ok_or(ChangeBlock::Gone)?;
    found.next().map_or(Ok(at), |_| Err(ChangeBlock::Refused))
}

impl Looker<'_> {
    pub(super) fn scene(&self, part: &str, edit: &SceneEdit) -> Result<Looked, Refusal> {
        let mut looked = Looked::default();
        self.part(part, "part", &mut looked)?;
        let document = self.document(part)?;
        let scenes = infos(&document);
        looked.seen = match edit {
            SceneEdit::Split { after } => {
                block_saying(&document, after).map_err(|block| {
                    refusal(
                        block,
                        "give words that one paragraph of the part says, once",
                    )
                })?;
                scenes.len().to_string()
            }
            SceneEdit::Join { scene: 0 } => {
                return Err(refused("the first one has nothing before it"));
            }
            SceneEdit::Join { scene } => said(&scenes, *scene, &mut looked)?.0,
            _ => self.told_of(part, &scenes, edit, &mut looked)?,
        };
        Ok(looked)
    }

    fn document(&self, part: &str) -> Result<Document, Refusal> {
        let bytes = self
            .work
            .read(Path::new(part))
            .map_err(|_| refused(format!("{part} cannot be read")))?;
        let source = String::from_utf8(bytes).map_err(|_| refused("the part is not text"))?;
        Ok(Document::parse(source))
    }

    /// What is said about one scene, or about who is in it.
    fn told_of(
        &self,
        part: &str,
        scenes: &[SceneInfo],
        edit: &SceneEdit,
        looked: &mut Looked,
    ) -> Result<String, Refusal> {
        match edit {
            SceneEdit::Set {
                scene,
                when,
                place,
                sort,
            } => {
                let (seen, info) = said(scenes, *scene, looked)?;
                self.set_on((part, info), [when, place, sort], looked)?;
                Ok(seen)
            }
            SceneEdit::Who { scene, root, there } => {
                let (seen, _) = said(scenes, *scene, looked)?;
                looked.names.insert("who".to_owned(), self.name_of(root)?);
                Ok(format!("{seen}{there:?}"))
            }
            _ => Err(refused("that is not said of one")),
        }
    }

    /// What a scene says now where the change would say something else.
    fn set_on(
        &self,
        (part, info): (&str, &SceneInfo),
        asked: [&Option<String>; 3],
        looked: &mut Looked,
    ) -> Result<(), Refusal> {
        let now = [&info.when, &info.place, &info.kind];
        let changed: Vec<_> = asked
            .iter()
            .zip(now)
            .filter(|(asked, now)| asked.as_ref().is_some_and(|new| Some(new) != now.as_ref()))
            .collect();
        if changed.is_empty() {
            return Err(already());
        }
        let before: Vec<&str> = changed
            .iter()
            .filter_map(|(_, now)| now.as_deref())
            .collect();
        self.unspoken(part, before.iter().copied())?;
        looked.before = (!before.is_empty()).then(|| before.join(" · "));
        if let Some(sort) = asked[2] {
            let kinds = kit::scenes(self.kit).kinds;
            let label = kinds.into_iter().find(|kind| kind.id == *sort);
            let label = label.map_or_else(|| sort.clone(), |kind| kind.label);
            looked.names.insert("sort".to_owned(), label);
        }
        Ok(())
    }

    /// The entry `id`, when an assistant may be told of it. One she keeps from them, or one about
    /// somebody she keeps, is answered as one that is not there.
    pub(crate) fn entry_shown(&self, id: &str) -> Result<NotebookEntry, Refusal> {
        let gone = || refusal(ChangeBlock::Gone, format!("there is no note {id}"));
        let keys = kit::decisions(self.kit).ok_or_else(gone)?;
        notebook::read_team_entries(self.work, &keys)
            .into_iter()
            .find(|entry| entry.id == id)
            .ok_or_else(gone)
    }

    pub(super) fn note(&self, note: Option<&str>, edit: &NoteEdit) -> Result<Looked, Refusal> {
        let keys = kit::decisions(self.kit).ok_or_else(|| refused("the work has no notebook"))?;
        let mut looked = Looked::default();
        if let Some(sort) = sort_of(edit) {
            let kinds = keys.kinds();
            let kind = kinds
                .iter()
                .find(|kind| kind.id == sort)
                .ok_or_else(|| refused(format!("the notebook has no entries of sort {sort}")))?;
            let label = kind.label.clone().unwrap_or_else(|| kind.id.clone());
            looked.names.insert("sort".to_owned(), label);
        }
        if let NoteEdit::Entry {
            about: Some(about), ..
        } = edit
        {
            self.part(about, "about", &mut looked)?;
        }
        said_something(edit)?;
        let Some(id) = note else {
            return Ok(looked);
        };
        let entry = self.entry_shown(id)?;
        looked.names.insert("note".to_owned(), entry.title.clone());
        looked.seen = entry.revision.clone();
        looked.before = self.replaced_in(&entry, edit)?;
        Ok(looked)
    }

    fn replaced_in(
        &self,
        entry: &NotebookEntry,
        edit: &NoteEdit,
    ) -> Result<Option<String>, Refusal> {
        let NoteEdit::Change { title, text } = edit else {
            if matches!(edit, NoteEdit::Mark { mark } if *mark != DecisionMark::Settled)
                && entry.kind != notebook::DECISION
            {
                return Err(refused("only a decision is marked"));
            }
            return Ok(None);
        };
        let mut before = Vec::new();
        if title.is_some() {
            before.push(entry.title.clone());
        }
        if text.is_some() {
            let bytes = self
                .work
                .read(Path::new(&entry.id))
                .map_err(|_| refused("the note cannot be read"))?;
            let source = String::from_utf8_lossy(&bytes);
            before.push(split(&source).body.trim().to_owned());
        }
        Ok(Some(before.join("\n")).filter(|said| !said.is_empty()))
    }
}

fn sort_of(edit: &NoteEdit) -> Option<&str> {
    match edit {
        NoteEdit::Entry { sort, .. } => Some(sort),
        _ => None,
    }
}

fn said_something(edit: &NoteEdit) -> Result<(), Refusal> {
    let empty = match edit {
        NoteEdit::New { title, text } => title.trim().is_empty() && text.trim().is_empty(),
        NoteEdit::Entry { title, .. } => title.trim().is_empty(),
        NoteEdit::Decide { text } => text.trim().is_empty(),
        NoteEdit::Change { title, text } => title.is_none() && text.is_none(),
        NoteEdit::Mark { .. } => false,
    };
    if empty {
        return Err(refused("it says nothing"));
    }
    Ok(())
}

/// The scene at `scene`, saying its number, with what the part and the scene say now.
fn said<'a>(
    scenes: &'a [SceneInfo],
    scene: u32,
    looked: &mut Looked,
) -> Result<(String, &'a SceneInfo), Refusal> {
    let info = scenes
        .iter()
        .find(|info| info.index == scene)
        .ok_or_else(|| refusal(ChangeBlock::Gone, format!("there is no scene {scene}")))?;
    looked
        .names
        .insert("number".to_owned(), (scene + 1).to_string());
    let seen = format!(
        "{}{:?}{:?}{:?}{:?}{:?}",
        scenes.len(),
        info.id,
        info.when,
        info.place,
        info.kind,
        info.present
    );
    Ok((hash(seen.as_bytes()), info))
}
