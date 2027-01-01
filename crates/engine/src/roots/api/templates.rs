//! What the author does with templates (P26). Before anything is changed or taken away, a version
//! keeps the files as they were.

use std::path::{Path, PathBuf};

use vivarium_core::{
    DataStep, Holds, PROPERTIES, Template, TemplateProperty, arrange_template, key, remove,
    same_property, set, split, template_file,
};

use crate::base::error::EngineError;
use crate::base::locks::lock;
use crate::base::names;
use crate::engine::Engine;
use crate::kit::templates::{
    BLANK, FOLDER, HoldsPreview, TemplatePlace, TemplatePropertyEdit, TemplateSwitch, TemplateView,
};
use crate::roots;
use crate::roots::templates::{
    Held, TemplatesUndo, count, edited, held_at, holding, invalid, named, properties, retyped,
    rewrite, rewritten, template_property, text_of, views_of, with_front, words_of,
};
use crate::store::Change;
use crate::writing::event::WritingEvent;

impl Engine {
    pub(crate) fn held(&self, work_id: &str) -> Result<Held, EngineError> {
        let work = self.work(work_id)?;
        let space = self.state().root()?.to_path_buf();
        held_at(space, work)
    }

    /// Runs a change of template files: worked out with the files locked, kept in a version with the state let go, and written
    /// all of it or nothing, only over what it was worked out from.
    pub(crate) fn change_templates(
        &self,
        work_id: &str,
        changes: impl FnOnce(&Held) -> Result<Vec<Change>, EngineError>,
    ) -> Result<(), EngineError> {
        let held = self.held(work_id)?;
        let _one_at_a_time = lock(&self.recording);
        let (changes, writes) = {
            let _hold = self.hold(work_id)?;
            let changes = changes(&held)?;
            let writes = held.with_missing(&changes);
            (changes, writes)
        };
        held.keep(&writes, &(self.now)())?;
        {
            let mut hold = self.hold(work_id)?;
            let (state, directory) = hold.parts();
            let begins = !held.missing().is_empty();
            let written = state.write_files(directory, &writes);
            if written.is_err() && begins {
                held.forget_begun();
            }
            written?;
            state.templates_undo = Some(TemplatesUndo {
                work_id: work_id.to_owned(),
                files: changes,
            });
        }
        self.told_templates(&held.work, work_id);
        Ok(())
    }

    fn told_templates(&self, work: &Path, work_id: &str) {
        self.tell(WritingEvent::VersionsChanged);
        self.refresh_mentions(work, work_id);
    }

    /// Takes back the last change to templates or to a root's template. A file that has changed
    /// since is not touched, and then nothing is.
    ///
    /// # Errors
    /// When there is nothing to take back, or one of its files has changed since.
    pub fn undo_template_change(&self, work_id: &str) -> Result<(), EngineError> {
        let held = self.held(work_id)?;
        {
            let mut hold = self.hold(work_id)?;
            let (state, directory) = hold.parts();
            let undo = state
                .templates_undo
                .as_ref()
                .filter(|undo| undo.work_id == work_id)
                .ok_or_else(|| invalid("there is nothing to undo"))?;
            let back: Vec<Change> = undo.files.iter().map(Change::reversed).collect();
            state.write_files(directory, &back)?;
            // Forgotten only once written: a refused undo can be asked again.
            state.templates_undo = None;
        }
        self.told_templates(&held.work, work_id);
        Ok(())
    }

    /// The templates of a work and how many roots use each: the species' in the species' order,
    /// then the author's by name.
    ///
    /// # Errors
    /// When the work is not there.
    pub fn templates(&self, work_id: &str) -> Result<Vec<TemplateView>, EngineError> {
        Ok(views_of(&self.held(work_id)?))
    }

    /// Makes a template, from nothing or as a copy of `from`, and says its id.
    ///
    /// # Errors
    /// When the name is empty or taken.
    pub fn create_template(
        &self,
        work_id: &str,
        title: &str,
        from: Option<&str>,
    ) -> Result<String, EngineError> {
        self.create_template_in(work_id, title, None, from)
    }

    /// Makes a template whose group of the sidebar is `group`, or its name when none is said.
    ///
    /// # Errors
    /// When the name is empty or taken.
    pub fn create_template_in(
        &self,
        work_id: &str,
        title: &str,
        group: Option<&str>,
        from: Option<&str>,
    ) -> Result<String, EngineError> {
        let title = title.trim();
        if names::folder_slug(title).is_empty() {
            return Err(invalid("a template needs a name"));
        }
        let group = group.map(str::trim).filter(|group| !group.is_empty());
        let mut made = String::new();
        self.change_templates(work_id, |held| {
            if held.named_so(title, None) {
                return Err(invalid("there is a template with that name"));
            }
            let mut template = match from {
                Some(from) => held.one(from)?.2,
                None => Template {
                    id: String::new(),
                    title: String::new(),
                    group: String::new(),
                    icon: "file".to_owned(),
                    properties: Vec::new(),
                },
            };
            let (id, path) = held.free_id(title);
            made.clone_from(&id);
            template.id = id;
            title.clone_into(&mut template.title);
            group.unwrap_or(title).clone_into(&mut template.group);
            Ok(vec![rewrite(path, None, Some(template_file(&template)))])
        })?;
        Ok(made)
    }

    /// Changes a template's name; its id, and so its roots, stay.
    ///
    /// # Errors
    /// When the template is not there or the name is empty or taken.
    pub fn rename_template(&self, work_id: &str, id: &str, title: &str) -> Result<(), EngineError> {
        self.rename_template_in(work_id, id, title, None)
    }

    /// Changes a template's name and, when one is said, its group of the sidebar.
    ///
    /// # Errors
    /// When the template is not there or the name is empty or taken.
    pub fn rename_template_in(
        &self,
        work_id: &str,
        id: &str,
        title: &str,
        group: Option<&str>,
    ) -> Result<(), EngineError> {
        let title = title.trim();
        if title.is_empty() {
            return Err(invalid("a template needs a name"));
        }
        let group = group.map(str::trim).filter(|group| !group.is_empty());
        self.change_templates(work_id, |held| {
            let (path, source, _) = held.one(id)?;
            if held.named_so(title, Some(id)) {
                return Err(invalid("there is a template with that name"));
            }
            let mut front = split(&source).front.to_owned();
            let entries = [("title", Some(title)), ("x-vivarium-group", group)];
            for (name, value) in entries {
                if let Some(value) = value {
                    front = set(&front, &[key(name)], &vivarium_core::Data::text(value))
                        .ok_or_else(|| invalid("the template cannot be edited"))?;
                }
            }
            let next = with_front(&source, &front);
            Ok(vec![rewrite(path, Some(source), Some(next))])
        })
    }

    /// Puts a template's properties in another order or group.
    ///
    /// # Errors
    /// When the template is not there.
    pub fn arrange_template(
        &self,
        work_id: &str,
        id: &str,
        places: &[TemplatePlace],
    ) -> Result<(), EngineError> {
        self.change_templates(work_id, |held| {
            let (path, source, _) = held.one(id)?;
            let names: Vec<(&str, bool)> = places
                .iter()
                .map(|place| (place.name.as_str(), place.shown_at_creation))
                .collect();
            let next = arrange_template(&source, &names)
                .ok_or_else(|| invalid("the template cannot be edited"))?;
            Ok(vec![rewrite(path, Some(source), Some(next))])
        })
    }

    /// Adds a property to a template, from its page or from a root («en la plantilla», E136).
    /// The roots it has keep what they say and show nothing new.
    ///
    /// # Errors
    /// When the template is not there, or has a property of that name.
    pub fn add_template_property(
        &self,
        work_id: &str,
        id: &str,
        edit: &TemplatePropertyEdit,
    ) -> Result<(), EngineError> {
        let name = edit.name.as_deref().unwrap_or_default().trim().to_owned();
        if name.is_empty() {
            return Err(invalid("a property needs a name"));
        }
        self.change_templates(work_id, |held| {
            let (path, source, _) = held.one(id)?;
            if template_property(&source, &name).is_some() {
                return Err(invalid("there is a property with that name"));
            }
            let property = edited(TemplateProperty::named(&name), edit);
            let front =
                vivarium_core::push(split(&source).front, &[key(PROPERTIES)], &property.data())
                    .ok_or_else(|| invalid("the template cannot be edited"))?;
            let next = with_front(&source, &front);
            Ok(vec![rewrite(path, Some(source), Some(next))])
        })
    }

    /// Changes a property of a template: its name, help, options, what it takes, how many, or
    /// the group it is in. A new name reaches the roots of the template that have it, and says how many.
    ///
    /// # Errors
    /// When the template or the property is not there, or the new name is taken.
    pub fn change_template_property(
        &self,
        work_id: &str,
        id: &str,
        name: &str,
        edit: &TemplatePropertyEdit,
    ) -> Result<u32, EngineError> {
        let mut roots = 0;
        self.change_templates(work_id, |held| {
            let (path, source, _) = held.one(id)?;
            let (at, current) = template_property(&source, name)
                .ok_or_else(|| EngineError::NotFound(name.to_owned()))?;
            let next = edited(current.clone(), edit);
            let taken =
                template_property(&source, &next.name).is_some_and(|(other, _)| other != at);
            if next.name.trim().is_empty() || taken {
                return Err(invalid("there is a property with that name"));
            }
            let front = rewritten(split(&source).front, at, &current, &next)
                .ok_or_else(|| invalid("the template cannot be edited"))?;
            let mut changes = held.renaming(id, &current.name, &next.name);
            roots = count(changes.len());
            let next = with_front(&source, &front);
            changes.push(rewrite(path, Some(source), Some(next)));
            Ok(changes)
        })?;
        Ok(roots)
    }

    /// Takes a property out of a template; the roots keep theirs.
    ///
    /// # Errors
    /// When the template or the property is not there.
    pub fn remove_template_property(
        &self,
        work_id: &str,
        id: &str,
        name: &str,
    ) -> Result<(), EngineError> {
        self.change_templates(work_id, |held| {
            let (path, source, _) = held.one(id)?;
            let (at, _) = template_property(&source, name)
                .ok_or_else(|| EngineError::NotFound(name.to_owned()))?;
            let front = remove(
                split(&source).front,
                &[key(PROPERTIES), DataStep::Index(at)],
            )
            .ok_or_else(|| invalid("the template cannot be edited"))?;
            let next = with_front(&source, &front);
            Ok(vec![rewrite(path, Some(source), Some(next))])
        })
    }

    /// How many values would link by themselves if the property held `holds`.
    ///
    /// # Errors
    /// When the template or the property is not there.
    pub fn preview_template_holds(
        &self,
        work_id: &str,
        id: &str,
        name: &str,
        holds: &str,
    ) -> Result<HoldsPreview, EngineError> {
        let held = self.held(work_id)?;
        let (_, source, _) = held.one(id)?;
        let (_, wanted) = template_property(&source, name)
            .ok_or_else(|| EngineError::NotFound(name.to_owned()))?;
        let all = roots::root_sources(&held.directory);
        let mut preview = HoldsPreview::default();
        for root in held.roots_of(id) {
            let words = words_of(&root.source, name);
            preview.roots += u32::from(words.iter().any(|word| !word.trim().is_empty()));
            for word in words {
                let links = Holds::read(holds) == Holds::Root
                    && named(&all, &wanted.accepts, &word).is_some();
                *if links {
                    &mut preview.linked
                } else {
                    &mut preview.kept
                } += 1;
            }
        }
        Ok(preview)
    }

    /// Changes what a property holds, in the template and in its roots.
    ///
    /// # Errors
    /// When the template or the property is not there.
    pub fn change_template_holds(
        &self,
        work_id: &str,
        id: &str,
        name: &str,
        holds: &str,
    ) -> Result<(), EngineError> {
        self.change_templates(work_id, |held| {
            let (path, source, _) = held.one(id)?;
            let (at, mut wanted) = template_property(&source, name)
                .ok_or_else(|| EngineError::NotFound(name.to_owned()))?;
            wanted.holds = Holds::read(holds);
            let front = set(
                split(&source).front,
                &[key(PROPERTIES), DataStep::Index(at), key("holds")],
                &vivarium_core::Data::text(wanted.holds.word()),
            )
            .ok_or_else(|| invalid("the template cannot be edited"))?;
            let all = roots::root_sources(&held.directory);
            let next = with_front(&source, &front);
            let mut changes = vec![rewrite(path, Some(source), Some(next))];
            for root in held.roots_of(id) {
                if let Some(next) = holding(&root, &all, &wanted) {
                    let path = PathBuf::from(root.id);
                    changes.push(rewrite(path, Some(root.source), Some(next)));
                }
            }
            Ok(changes)
        })
    }

    /// Deletes a template. Its roots become blank and keep everything. Says how many they were.
    ///
    /// # Errors
    /// When the template is not there.
    pub fn delete_template(&self, work_id: &str, id: &str) -> Result<u32, EngineError> {
        let mut blanked = 0;
        self.change_templates(work_id, |held| {
            let (path, source, _) = held.one(id)?;
            let mut changes = vec![rewrite(path, Some(source), None)];
            for root in held.roots_of(id) {
                let next = retyped(&root.source, BLANK)?;
                let path = PathBuf::from(root.id);
                changes.push(rewrite(path, Some(root.source), Some(next)));
            }
            blanked = count(changes.len() - 1);
            Ok(changes)
        })?;
        Ok(blanked)
    }

    /// What a root would gain and keep with another template.
    ///
    /// # Errors
    /// When the root or the template is not there.
    pub fn preview_root_template(
        &self,
        work_id: &str,
        root_id: &str,
        id: &str,
    ) -> Result<TemplateSwitch, EngineError> {
        let held = self.held(work_id)?;
        let (_, _, template) = held.one(id)?;
        let source = text_of(&held.directory, Path::new(root_id))?;
        let keeps: Vec<String> = properties(&source)
            .into_iter()
            .map(|one| one.name)
            .collect();
        // What it gains is what a new root of the template shows; the rest waits to be added.
        let gains = template
            .properties
            .into_iter()
            .filter(|one| one.shown_at_creation)
            .map(|one| one.name)
            .filter(|name| !keeps.iter().any(|kept| same_property(kept, name)))
            .collect();
        Ok(TemplateSwitch { gains, keeps })
    }

    /// Gives a root another template; it loses nothing.
    ///
    /// # Errors
    /// When the root or the template is not there.
    pub fn change_root_template(
        &self,
        work_id: &str,
        root_id: &str,
        id: &str,
    ) -> Result<(), EngineError> {
        self.change_templates(work_id, |held| {
            if id != BLANK {
                held.one(id)?;
            }
            let path = PathBuf::from(root_id);
            let source = text_of(&held.directory, &path)?;
            let next = retyped(&source, id)?;
            Ok(vec![rewrite(path, Some(source), Some(next))])
        })
    }

    /// Puts a template back as the species has it.
    ///
    /// # Errors
    /// When the species has no such template.
    pub fn reset_template(&self, work_id: &str, id: &str) -> Result<(), EngineError> {
        self.change_templates(work_id, |held| {
            let own = held
                .proposed
                .iter()
                .find(|template| template.id == id)
                .ok_or_else(|| EngineError::NotFound(id.to_owned()))?;
            let (path, source) = held.one(id).map_or_else(
                |_| {
                    let path = Path::new(FOLDER).join(format!("{}.md", names::folder_slug(id)));
                    let source = text_of(&held.directory, &path).ok();
                    (path, source)
                },
                |(path, source, _)| (path, Some(source)),
            );
            Ok(vec![rewrite(path, source, Some(template_file(own)))])
        })
    }

    /// Copies a template to another work.
    ///
    /// # Errors
    /// When the template is not there or the other work has one with its id.
    pub fn copy_template(
        &self,
        work_id: &str,
        id: &str,
        to_work_id: &str,
    ) -> Result<(), EngineError> {
        let (path, source, _) = self.held(work_id)?.one(id)?;
        self.change_templates(to_work_id, |held| {
            if held.one(id).is_ok() || held.directory.read(&path).is_ok() {
                return Err(invalid("there is a template with that name"));
            }
            Ok(vec![rewrite(path, None, Some(source))])
        })
    }
}
