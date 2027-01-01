//! What the author changes in their voice, one action at a time: the trait's own lines are written
//! through the store, the log gets its line, the version is remembered and the step can be undone.

use std::path::{Path, PathBuf};

use vivarium_core::{
    Example, LogEntry, Trait, TraitItem, append_log, declared, insert_chunk, insert_trait,
    kept_text, move_trait, new_file, new_log, passages, remove_passage, remove_trait,
    replace_trait, set_passage_note, set_passage_text, split, trait_items, with_declared,
};

use super::memory::{FILE as MEMORY, Memory, Noted, stamp};
use super::{ensure_index, file, log_path, put, put_from, read, record};
use crate::base::error::EngineError;
use crate::base::trouble_log::Heeded;
use crate::kit::VoiceKind;
use crate::store::{Directory, Store};
use crate::text::blocks::compose_markdown;
use crate::text::payload::BlockEdit;
use crate::voice::payload::{TraitAt, VoiceAction};

/// The most steps ⌘Z goes back.
const STEPS: usize = 60;

/// One step that can be undone: each file it wrote, with what it said before and after.
pub(crate) struct Undo {
    /// What was being typed, so that one stretch of typing is one step.
    typing: Option<String>,
    files: Vec<(PathBuf, String, String)>,
}

/// The steps of this run of the app, newest last.
#[derive(Default)]
pub(crate) struct Steps(Vec<Undo>);

impl Steps {
    pub(crate) fn push(&mut self, step: Option<Undo>) {
        let Some(step) = step else {
            return;
        };
        if let Some(last) = self.0.last_mut()
            && step.typing.is_some()
            && last.typing == step.typing
        {
            for (path, before, after) in step.files {
                match last.files.iter_mut().find(|(seen, _, _)| *seen == path) {
                    Some(seen) => seen.2 = after,
                    None => last.files.push((path, before, after)),
                }
            }
            return;
        }
        self.0.push(step);
        if self.0.len() > STEPS {
            self.0.remove(0);
        }
    }

    /// Puts back what the newest step changed, if nothing changed those files since. Whether there
    /// was one.
    pub(crate) fn undo(&mut self, store: &mut Store, root: &Path) -> Result<bool, EngineError> {
        let Some(step) = self.0.last() else {
            return Ok(false);
        };
        let space = Directory::open(root)?;
        if !step.untouched(&space)? {
            self.0.clear();
            return Err(EngineError::Invalid(
                "the voice changed outside since that step".to_owned(),
            ));
        }
        step.put_back(store, &space)?;
        // Forgotten only once written: a refused undo can be asked again.
        self.0.pop();
        Ok(true)
    }
}

impl Undo {
    /// Whether every file still says what the step left in it.
    fn untouched(&self, space: &Directory) -> Result<bool, EngineError> {
        for (path, _, after) in &self.files {
            if read(space, path)?.as_deref() != Some(after.as_str()) {
                return Ok(false);
            }
        }
        Ok(true)
    }

    /// Writes what each file said before the step, in all of them or in none.
    fn put_back(&self, store: &mut Store, space: &Directory) -> Result<(), EngineError> {
        for (at, (path, before, after)) in self.files.iter().enumerate() {
            if let Err(error) = put_from(store, space, path, before, after) {
                for (path, before, after) in &self.files[..at] {
                    put_from(store, space, path, after, before).noted("voice", "undo-half-made");
                }
                return Err(error);
            }
        }
        Ok(())
    }
}

/// Where a passage was found: what «Así suena» says about it.
pub(crate) struct Found {
    pub(crate) label: String,
    pub(crate) link: String,
}

pub(crate) struct Session<'a> {
    pub(crate) store: &'a mut Store,
    pub(crate) space: Directory,
    pub(crate) kind: &'a VoiceKind,
    pub(crate) date: &'a str,
}

fn gone() -> EngineError {
    EngineError::Invalid("the voice changed: read it again".to_owned())
}

/// The empty files stand for those the space has not got yet, so that a step can be undone.
fn blank(path: &Path, kind: &VoiceKind) -> String {
    match path.to_str() {
        Some(MEMORY) => "{}".to_owned(),
        _ if path == log_path() => new_log(),
        _ if path == file("ideal", &kind.id) => new_file("ideal", &kind.name),
        _ => new_file("current", &kind.name),
    }
}

impl Session<'_> {
    fn paths(&self) -> [PathBuf; 4] {
        [
            file("current", &self.kind.id),
            file("ideal", &self.kind.id),
            log_path(),
            PathBuf::from(MEMORY),
        ]
    }

    /// Makes one change and says how to undo it.
    pub(crate) fn act(
        &mut self,
        action: VoiceAction,
        found: Option<Found>,
    ) -> Result<Option<Undo>, EngineError> {
        let typing = typing_of(&action, &self.kind.id);
        self.around(typing, |session| session.apply(action, found))
    }

    /// Runs `change` and says how to undo what it wrote.
    pub(crate) fn around(
        &mut self,
        typing: Option<String>,
        change: impl FnOnce(&mut Self) -> Result<(), EngineError>,
    ) -> Result<Option<Undo>, EngineError> {
        ensure_index(self.store, &self.space)?;
        let before: Vec<Option<String>> = self
            .paths()
            .iter()
            .map(|path| read(&self.space, path))
            .collect::<Result<_, _>>()?;
        change(self)?;
        let mut files = Vec::new();
        for (path, before) in self.paths().into_iter().zip(before) {
            let after = read(&self.space, &path)?;
            if let Some(after) = after.filter(|after| before.as_ref() != Some(after)) {
                let before = before.unwrap_or_else(|| blank(&path, self.kind));
                files.push((path, before, after));
            }
        }
        Ok((!files.is_empty()).then_some(Undo { typing, files }))
    }

    /// Writes a document the author brought under the title of an empty current voice.
    pub(crate) fn bring(&mut self, document: &str) -> Result<(), EngineError> {
        let source = self.current()?;
        if !trait_items(&source).is_empty() || !kept_text(&source).is_empty() {
            return Err(EngineError::Invalid("that voice is not empty".to_owned()));
        }
        let body = split(document).body.trim_start();
        let body = match body.strip_prefix("# ") {
            Some(titled) => titled.split_once('\n').map_or("", |(_, rest)| rest),
            None => body,
        };
        let body = body.trim_start_matches(['\r', '\n']);
        if body.is_empty() {
            return Err(EngineError::Invalid("the document is empty".to_owned()));
        }
        let next = format!("{}\n{body}", new_file("current", &self.kind.name));
        self.write_new_current(&next)?;
        for found in trait_items(&next) {
            self.log("added", &found.item.name);
        }
        Ok(())
    }

    fn apply(&mut self, action: VoiceAction, found: Option<Found>) -> Result<(), EngineError> {
        match action {
            VoiceAction::AddTrait {
                name,
                how,
                when_not,
            } => self.add_trait(&name, how, when_not),
            VoiceAction::NameTrait { at, name } => self.name_trait(&at, &name),
            VoiceAction::WriteTrait {
                at,
                when_not,
                was,
                edits,
            } => self.write_trait(&at, when_not, &was, edits),
            VoiceAction::MarkTrait { at, change } => self.change_trait(&at, |item| {
                item.change = change;
                item.keep_said &= !change;
            }),
            VoiceAction::MoveTrait { at, to } => self.move_trait(&at, to),
            VoiceAction::DuplicateTrait { at } => self.duplicate(&at),
            VoiceAction::RemoveTrait { at } => self.remove(&at),
            VoiceAction::Restore { id } => self.restore(&id),
            other => self.apply_passage(other, found),
        }
    }

    fn apply_passage(
        &mut self,
        action: VoiceAction,
        found: Option<Found>,
    ) -> Result<(), EngineError> {
        match action {
            VoiceAction::AddExample { .. }
            | VoiceAction::RemoveExample { .. }
            | VoiceAction::ReplaceExample { .. } => self.apply_example(action, found),
            VoiceAction::Declare { was, edits } => self.declare(&was, edits),
            VoiceAction::SetNote { index, text, note } => {
                self.passage(index, &text, |source, at| {
                    set_passage_note(source, at, &note)
                })
            }
            VoiceAction::RemovePassage { index, text } => {
                self.passage(index, &text, remove_passage)?;
                self.log("removed", &text);
                Ok(())
            }
            VoiceAction::ReplacePassage { index, text, with } => {
                self.passage(index, &text, |source, at| {
                    set_passage_text(source, at, &with)
                })
            }
            VoiceAction::KeepPassage { text } => self.keep(text),
            _ => Err(gone()),
        }
    }

    fn apply_example(
        &mut self,
        action: VoiceAction,
        found: Option<Found>,
    ) -> Result<(), EngineError> {
        match action {
            VoiceAction::AddExample { at, example } => self.change_trait(&at, |item| {
                let (label, link) = found.map(|f| (f.label, Some(f.link))).unwrap_or_default();
                item.examples.push(Example {
                    text: example.text.trim().to_owned(),
                    label,
                    link,
                });
            }),
            VoiceAction::RemoveExample { at, example } => self.change_trait(&at, |item| {
                if (example as usize) < item.examples.len() {
                    item.examples.remove(example as usize);
                }
            }),
            VoiceAction::ReplaceExample { at, example, text } => self.change_trait(&at, |item| {
                if let Some(seen) = item.examples.get_mut(example as usize) {
                    text.trim().clone_into(&mut seen.text);
                }
            }),
            _ => Err(gone()),
        }
    }

    fn current(&self) -> Result<String, EngineError> {
        let path = file("current", &self.kind.id);
        Ok(read(&self.space, &path)?.unwrap_or_else(|| new_file("current", &self.kind.name)))
    }

    fn write_current(&mut self, next: &str, source: &str) -> Result<(), EngineError> {
        if next == source {
            return Ok(());
        }
        put_from(
            self.store,
            &self.space,
            &file("current", &self.kind.id),
            next,
            source,
        )
    }

    /// The trait an action is about, when its lines still say what the author was shown.
    fn at(&self, at: &TraitAt) -> Result<(String, TraitItem), EngineError> {
        let source = self.current()?;
        let item = trait_items(&source)
            .into_iter()
            .nth(at.index as usize)
            .filter(|item| stamp(&source, item) == at.stamp)
            .ok_or_else(gone)?;
        Ok((source, item))
    }

    /// The line of the log goes in after her words: one that cannot be written does not say that they were not.
    fn log(&mut self, kind: &str, text: &str) {
        record(self.store, &self.space, self.date, kind, text).noted("voice", "log-not-written");
    }

    /// Remembers what a trait says now as the outcome of `what`, and tells the log when it is new. It comes after the trait is
    /// written, so it does not fail the change.
    fn note(&mut self, what: &str, item: &TraitItem, source: &str, was: Option<&str>) {
        self.noted_version(what, item, source, was)
            .noted("voice", "version-not-kept");
    }

    fn noted_version(
        &mut self,
        what: &str,
        item: &TraitItem,
        source: &str,
        was: Option<&str>,
    ) -> Result<(), EngineError> {
        let mut memory = Memory::read(&self.space)?;
        let noted = Noted {
            date: self.date,
            kind: &self.kind.id,
            what,
            name: &item.item.name,
            was,
            lines: &source[item.span.clone()],
            agent: None,
        };
        let new = memory.note(&noted)?;
        memory.save(self.store, &self.space)?;
        if new {
            self.log(what, &item.item.name);
        }
        Ok(())
    }

    fn remember(&mut self, source: &str, item: &TraitItem) -> Result<(), EngineError> {
        let mut memory = Memory::read(&self.space)?;
        memory.remember(
            self.date,
            &self.kind.id,
            &item.item.name,
            &source[item.span.clone()],
        )?;
        memory.save(self.store, &self.space)
    }

    fn change_trait(
        &mut self,
        at: &TraitAt,
        change: impl FnOnce(&mut Trait),
    ) -> Result<(), EngineError> {
        let (source, old) = self.at(at)?;
        let mut item = old.item.clone();
        change(&mut item);
        if item == old.item {
            return Ok(());
        }
        let next = replace_trait(&source, at.index as usize, &item).ok_or_else(gone)?;
        self.remember(&source, &old)?;
        self.write_current(&next, &source)?;
        let now = trait_items(&next)
            .into_iter()
            .nth(at.index as usize)
            .ok_or_else(gone)?;
        let was = (old.item.name != now.item.name).then_some(old.item.name.as_str());
        self.note("changed", &now, &next, was);
        Ok(())
    }

    fn name_trait(&mut self, at: &TraitAt, name: &str) -> Result<(), EngineError> {
        let name = name.split_whitespace().collect::<Vec<_>>().join(" ");
        if name.is_empty() {
            return Ok(());
        }
        self.change_trait(at, |item| item.name = name)
    }

    fn write_trait(
        &mut self,
        at: &TraitAt,
        when_not: bool,
        was: &str,
        edits: Vec<BlockEdit>,
    ) -> Result<(), EngineError> {
        let (_, old) = self.at(at)?;
        let before = if when_not {
            old.item.when_not
        } else {
            old.item.how
        };
        if before != was {
            return Err(gone());
        }
        let text = composed(before, edits)?;
        self.change_trait(at, |item| {
            *(if when_not {
                &mut item.when_not
            } else {
                &mut item.how
            }) = text;
        })
    }

    fn add_trait(
        &mut self,
        name: &str,
        how: Vec<BlockEdit>,
        when_not: Vec<BlockEdit>,
    ) -> Result<(), EngineError> {
        let item = Trait {
            name: name.split_whitespace().collect::<Vec<_>>().join(" "),
            how: composed(String::new(), how)?,
            when_not: composed(String::new(), when_not)?,
            ..Trait::default()
        };
        if item.name.is_empty() {
            return Err(EngineError::Invalid("a trait needs a name".to_owned()));
        }
        let source = self.current()?;
        let count = trait_items(&source).len();
        let next = insert_trait(&source, count, &item);
        self.write_new_current(&next)?;
        let added = trait_items(&next).into_iter().nth(count).ok_or_else(gone)?;
        self.note("added", &added, &next, None);
        Ok(())
    }

    fn write_new_current(&mut self, next: &str) -> Result<(), EngineError> {
        put(
            self.store,
            &self.space,
            &file("current", &self.kind.id),
            next,
        )
    }

    fn move_trait(&mut self, at: &TraitAt, to: u32) -> Result<(), EngineError> {
        let (source, _) = self.at(at)?;
        let next = move_trait(&source, at.index as usize, to as usize).ok_or_else(gone)?;
        self.write_current(&next, &source)
    }

    fn duplicate(&mut self, at: &TraitAt) -> Result<(), EngineError> {
        let (source, old) = self.at(at)?;
        let place = at.index as usize + 1;
        let next = insert_chunk(&source, place, &source[old.span]);
        self.write_current(&next, &source)?;
        let copy = trait_items(&next).into_iter().nth(place).ok_or_else(gone)?;
        self.note("added", &copy, &next, None);
        Ok(())
    }

    fn remove(&mut self, at: &TraitAt) -> Result<(), EngineError> {
        let (source, old) = self.at(at)?;
        let next = remove_trait(&source, at.index as usize).ok_or_else(gone)?;
        self.write_current(&next, &source)?;
        self.note("removed", &old, &source, None);
        Ok(())
    }

    /// Writes a version over the trait it is of, or back into the list when the trait is gone. It is
    /// one more change: nothing of the history is taken away.
    fn restore(&mut self, id: &str) -> Result<(), EngineError> {
        let memory = Memory::read(&self.space)?;
        let version = memory
            .versions
            .iter()
            .find(|seen| seen.id == id && seen.kind == self.kind.id)
            .ok_or_else(gone)?;
        let name = memory.name_now(version);
        let lines = version.lines.clone();
        let source = self.current()?;
        let items = trait_items(&source);
        let found = items.iter().position(|item| item.item.name == name);
        let next = match found {
            Some(index) => {
                let mut next = source.clone();
                next.replace_range(items[index].span.clone(), &lines);
                next
            }
            None => insert_chunk(&source, items.len(), &lines),
        };
        if next == source {
            return Ok(());
        }
        self.write_new_current(&next)?;
        let index = found.unwrap_or(items.len());
        let now = trait_items(&next).into_iter().nth(index).ok_or_else(gone)?;
        let was = (now.item.name != name).then_some(name.as_str());
        self.note("restored", &now, &next, was);
        Ok(())
    }

    fn declare(&mut self, was: &str, edits: Vec<BlockEdit>) -> Result<(), EngineError> {
        let path = file("ideal", &self.kind.id);
        let source =
            read(&self.space, &path)?.unwrap_or_else(|| new_file("ideal", &self.kind.name));
        let old = declared(&source);
        if old != was {
            return Err(gone());
        }
        let text = composed(old.clone(), edits)?;
        if text == old {
            return Ok(());
        }
        put_from(
            self.store,
            &self.space,
            &path,
            &with_declared(&source, &text),
            &source,
        )?;
        self.log_declared(&text, &old)
            .noted("voice", "log-not-written");
        Ok(())
    }

    /// One line a day for what the author declares, saying what it says last.
    fn log_declared(&mut self, text: &str, old: &str) -> Result<(), EngineError> {
        let (kind, text) = if text.is_empty() {
            ("removed", old)
        } else {
            ("declared", text)
        };
        let path = log_path();
        let source = read(&self.space, &path)?.unwrap_or_else(new_log);
        let opening = format!("- {} · {kind} · ", self.date);
        let mut lines: Vec<&str> = source.split_inclusive('\n').collect();
        if lines.last().is_some_and(|last| last.starts_with(&opening)) {
            lines.pop();
        }
        let entry = LogEntry {
            date: self.date.to_owned(),
            kind: kind.to_owned(),
            text: text.to_owned(),
        };
        let next = append_log(&lines.concat(), &entry);
        put_from(self.store, &self.space, &path, &next, &source)
    }

    fn passage(
        &mut self,
        index: u32,
        text: &str,
        change: impl FnOnce(&str, usize) -> Option<String>,
    ) -> Result<(), EngineError> {
        let path = file("ideal", &self.kind.id);
        let source = read(&self.space, &path)?.ok_or_else(gone)?;
        let index = index as usize;
        if passages(&source)
            .get(index)
            .is_none_or(|seen| seen.text != text)
        {
            return Err(gone());
        }
        let next = change(&source, index).ok_or_else(gone)?;
        put_from(self.store, &self.space, &path, &next, &source)
    }

    fn keep(&mut self, text: String) -> Result<(), EngineError> {
        let mut memory = Memory::read(&self.space)?;
        if !memory.kept.contains(&text) {
            memory.kept.push(text);
            memory.save(self.store, &self.space)?;
        }
        Ok(())
    }
}

/// A field of the voice after the editor's edits, composed as a save composes a part.
fn composed(before: String, edits: Vec<BlockEdit>) -> Result<String, EngineError> {
    Ok(compose_markdown(before, false, edits)?
        .trim()
        .replace("\r\n", "\n"))
}

/// The field an action types in, so that a stretch of typing is one step to undo.
fn typing_of(action: &VoiceAction, kind: &str) -> Option<String> {
    match action {
        VoiceAction::WriteTrait { at, when_not, .. } => {
            Some(format!("{kind}/{}/{when_not}", at.index))
        }
        VoiceAction::Declare { .. } => Some(format!("{kind}/declared")),
        VoiceAction::SetNote { index, .. } => Some(format!("{kind}/note/{index}")),
        _ => None,
    }
}
