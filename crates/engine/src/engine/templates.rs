//! What the author does with templates (P26). Before anything is changed or taken away, a version
//! keeps the files as they were.

use std::path::{Path, PathBuf};

use vivarium_core::{
    DataStep, Holds, PROPERTIES, Property, PropertyValue, RootHeader, Template, TemplateProperty,
    arrange_template, key, loose, read_template, remove, replace_value, same_property, set, split,
    template_file,
};

use super::{Engine, EngineEvent, lock};
use crate::engine::species::firm_at;
use crate::error::EngineError;
use crate::roots::{self, RootSource};
use crate::store::{self, Directory, Store};
use crate::templates::{
    self, BLANK, FOLDER, HoldsPreview, SpeciesLevel, SpeciesView, TemplatePlace,
    TemplatePropertyEdit, TemplateSwitch, TemplateView,
};
use crate::work_types;

/// The name of the version kept before templates or their roots change.
const BEFORE: &str = "Antes de cambiar las plantillas";

/// The new whole text of a file of the work, or its removal.
type Change = (PathBuf, Option<String>);

/// A file a change touched: what it held before and what the change left.
struct Touched {
    path: PathBuf,
    before: Option<String>,
    after: Option<String>,
}

/// The last change of this run of the app, which can be taken back.
pub(super) struct TemplatesUndo {
    work_id: String,
    files: Vec<Touched>,
}

/// A work as the template operations read it.
pub(super) struct Held {
    space: PathBuf,
    work: PathBuf,
    directory: Directory,
    proposed: Vec<Template>,
    /// The templates a work is given as the author's own, because it has roots of them.
    hers: Vec<Template>,
}

fn invalid(why: &str) -> EngineError {
    EngineError::Invalid(why.to_owned())
}

fn text_of(directory: &Directory, path: &Path) -> Result<String, EngineError> {
    String::from_utf8(directory.read(path)?).map_err(|_| invalid("the file is not text"))
}

/// A source with its front matter replaced.
fn with_front(source: &str, front: &str) -> String {
    let parts = split(source);
    format!("{}{front}{}", parts.bom, parts.body)
}

fn type_of(source: &str) -> Option<String> {
    RootHeader::read(split(source).front)?
        .text("type")
        .map(str::to_owned)
}

fn retyped(source: &str, type_id: &str) -> Result<String, EngineError> {
    let turned = roots::turned(source);
    let front = set(
        split(&turned).front,
        &[key("type")],
        &vivarium_core::Data::text(type_id),
    )
    .ok_or_else(|| invalid("the root's header cannot be edited"))?;
    Ok(with_front(&turned, &front))
}

fn properties(source: &str) -> Vec<Property> {
    vivarium_core::read_properties(split(&roots::turned(source)).front)
}

impl Held {
    pub(super) fn directory(&self) -> &Directory {
        &self.directory
    }

    /// The template files: the work's, or the ones it would be given.
    fn templates(&self) -> Vec<(PathBuf, String, Template)> {
        templates::files(&self.directory).unwrap_or_else(|| {
            let proposed = self.proposed.iter().chain(&self.hers).map(|template| {
                let name = format!("{}.md", roots::folder_slug(&template.id));
                let path = Path::new(FOLDER).join(name);
                (path, template_file(template), template.clone())
            });
            proposed.collect()
        })
    }

    /// The species' templates in the species' order, then the author's by name.
    fn ordered(&self) -> Vec<Template> {
        let mut all: Vec<_> = self
            .templates()
            .into_iter()
            .map(|(_, _, one)| one)
            .collect();
        all.sort_by_cached_key(|one| {
            let place = self.proposed.iter().position(|kit| kit.id == one.id);
            (
                place.unwrap_or(self.proposed.len()),
                one.title.to_lowercase(),
            )
        });
        all
    }

    fn one(&self, id: &str) -> Result<(PathBuf, String, Template), EngineError> {
        self.templates()
            .into_iter()
            .find(|(_, _, template)| template.id == id)
            .ok_or_else(|| EngineError::NotFound(id.to_owned()))
    }

    /// The files a work without the folder gets the first time a template changes.
    fn missing(&self) -> Vec<Change> {
        if templates::files(&self.directory).is_some() {
            return Vec::new();
        }
        let files = self.templates().into_iter();
        files
            .map(|(path, source, _)| (path, Some(source)))
            .collect()
    }

    /// Where the species puts a template; the author's own come after.
    fn place(&self, id: &str) -> usize {
        let found = self.proposed.iter().position(|one| one.id == id);
        found.unwrap_or(self.proposed.len())
    }

    /// Whether another template than `but` is called `title`.
    fn named_so(&self, title: &str, but: Option<&str>) -> bool {
        let taken = self
            .templates()
            .into_iter()
            .any(|(_, _, one)| Some(one.id.as_str()) != but && loose(&one.title) == loose(title));
        taken || loose(title) == loose(BLANK)
    }

    /// An id and a file no template has, from the name: a renamed one keeps its first.
    fn free_id(&self, title: &str) -> (String, PathBuf) {
        let templates = self.templates();
        let mut number = 1;
        loop {
            let id = match number {
                1 => title.to_owned(),
                _ => format!("{title} {number}"),
            };
            let path = Path::new(FOLDER).join(format!("{}.md", roots::folder_slug(&id)));
            let taken = templates
                .iter()
                .any(|(other, _, one)| *other == path || loose(&one.id) == loose(&id))
                || self.place(&id) < self.proposed.len()
                || self.directory.read(&path).is_ok();
            if !taken {
                return (id, path);
            }
            number += 1;
        }
    }

    fn view(&self, template: Template, uses: u32) -> TemplateView {
        let own = self.proposed.iter().find(|one| one.id == template.id);
        TemplateView {
            shipped: own.is_some(),
            changed: own.is_some_and(|one| *one != template),
            properties: template
                .properties
                .iter()
                .map(templates::property_view)
                .collect(),
            id: template.id,
            title: template.title,
            group: template.group,
            icon: template.icon,
            uses,
        }
    }

    fn roots_of(&self, type_id: &str) -> Vec<RootSource> {
        let mut roots = roots::root_sources(&self.directory);
        roots.retain(|root| type_of(&root.source).as_deref() == Some(type_id));
        roots
    }

    /// Writes the changes after keeping a version of every file they touch, and says what each
    /// file held. The species' templates a work is given stay when a change is taken back.
    fn apply(
        &self,
        store: &mut Store,
        changes: Vec<Change>,
        date: &str,
    ) -> Result<Vec<Touched>, EngineError> {
        let missing = self.missing();
        let touched = changes
            .iter()
            .map(|(path, after)| Touched {
                path: path.clone(),
                before: self.held_text(&missing, path),
                after: after.clone(),
            })
            .collect();
        let mut all = missing;
        all.retain(|(path, _)| !changes.iter().any(|(changed, _)| changed == path));
        all.extend(changes);
        self.keep(&all, date)?;
        for (path, text) in all {
            self.write(store, &path, text)?;
        }
        Ok(touched)
    }

    /// What a file says now, counting the templates the work has not been given yet.
    fn held_text(&self, missing: &[Change], path: &Path) -> Option<String> {
        text_of(&self.directory, path).ok().or_else(|| {
            let given = missing.iter().find(|(other, _)| other == path);
            given.and_then(|(_, text)| text.clone())
        })
    }

    pub(super) fn keep(&self, changes: &[Change], date: &str) -> Result<(), EngineError> {
        self.keep_as(changes, date, BEFORE)
    }

    /// Keeps what the files of `changes` hold now as one version called `name`.
    pub(super) fn keep_as(
        &self,
        changes: &[Change],
        date: &str,
        name: &str,
    ) -> Result<(), EngineError> {
        let files: Vec<(PathBuf, Vec<u8>)> = changes
            .iter()
            .filter_map(|(path, _)| Some((path.clone(), self.directory.read(path).ok()?)))
            .collect();
        if files.is_empty() || !store::keeps(&self.space) {
            return Ok(());
        }
        self.keep_unconverted(changes, date)?;
        let subject = format!("{}{name}", store::NAMED_PREFIX);
        let named = (subject.as_str(), date);
        store::record_files(&self.space, &self.directory, &files, named, None)
            .map(|_| ())
            .ok_or_else(|| EngineError::SaveFailed("no version could be kept first".to_owned()))
    }

    /// A change that converts roots keeps what that needs too.
    fn keep_unconverted(&self, changes: &[Change], date: &str) -> Result<(), EngineError> {
        let converted: Vec<&str> = changes
            .iter()
            .filter_map(|(path, after)| {
                let before = text_of(&self.directory, path).ok()?;
                roots::turns(&before, after.as_deref()?).then_some(path.to_str()?)
            })
            .collect();
        if converted.is_empty() {
            return Ok(());
        }
        let ids = (converted.as_slice(), date);
        super::convert::keep_unconverted(&self.space, &self.directory, &self.work, ids)
            .map(|_| ())
            .ok_or_else(|| EngineError::SaveFailed("no version could be kept first".to_owned()))
    }

    pub(super) fn write(
        &self,
        store: &mut Store,
        path: &Path,
        text: Option<String>,
    ) -> Result<(), EngineError> {
        let held = self.directory.read(path).ok();
        match (held, text) {
            (Some(held), Some(text)) => {
                let base = store::hash(&held);
                store.write_inside(&self.directory, path, text.as_bytes(), &base)?;
            }
            (None, Some(text)) => {
                store.create_inside(&self.directory, path, text.as_bytes(), true)?;
            }
            (Some(held), None) => {
                store.remove(&self.work.join(path), &store::hash(&held))?;
            }
            (None, None) => {}
        }
        Ok(())
    }
}

/// Every text value of the property `name`, item by item.
fn words_of(source: &str, name: &str) -> Vec<String> {
    let found = properties(source);
    let property = found.iter().find(|one| same_property(&one.name, name));
    let values = property
        .map(|one| one.values.as_slice())
        .unwrap_or_default();
    values.iter().flat_map(|one| one.value.words()).collect()
}

/// The root a written word names, among those the property takes.
fn named<'a>(roots: &'a [RootSource], accepts: &[String], word: &str) -> Option<&'a RootSource> {
    let wanted = loose(word);
    let mut found = roots.iter().filter(|root| {
        let takes =
            accepts.is_empty() || type_of(&root.source).is_some_and(|kind| accepts.contains(&kind));
        let aliases = RootHeader::read(split(&root.source).front)
            .map(|header| header.aliases())
            .unwrap_or_default();
        takes
            && std::iter::once(&root.name)
                .chain(&aliases)
                .any(|name| loose(name) == wanted)
    });
    let one = found.next()?;
    found.next().is_none().then_some(one)
}

/// The path that leads from the root `from` to the root `to`.
fn relative(from: &str, to: &str) -> String {
    let from: Vec<&str> = from.split('/').collect();
    let to: Vec<&str> = to.split('/').collect();
    let folders = from.len().saturating_sub(1);
    let shared = from
        .iter()
        .take(folders)
        .zip(&to)
        .take_while(|(a, b)| a == b)
        .count();
    let rest = to[shared..].join("/");
    match folders - shared {
        0 => format!("./{rest}"),
        up => format!("{}{rest}", "../".repeat(up)),
    }
}

/// A value with its words linked to the roots they name, or none when none of them does.
fn linked(
    value: &PropertyValue,
    root: &str,
    roots: &[RootSource],
    wanted: &TemplateProperty,
) -> Option<PropertyValue> {
    let mut any = false;
    let items: Vec<vivarium_core::Data> = value
        .value
        .words()
        .into_iter()
        .map(|word| match named(roots, &wanted.accepts, &word) {
            Some(other) => {
                any = true;
                vivarium_core::Data::Text(relative(root, &other.id))
            }
            None => vivarium_core::Data::Text(word),
        })
        .collect();
    let mut next = value.clone();
    next.value = match <[_; 1]>::try_from(items) {
        Ok([one]) => one,
        Err(many) => vivarium_core::Data::List(many),
    };
    any.then_some(next)
}

/// A root whose property `name` now holds `wanted`; what names no root stays as it was written.
fn holding(root: &RootSource, roots: &[RootSource], wanted: &TemplateProperty) -> Option<String> {
    let source = roots::turned(&root.source);
    let found = properties(&source);
    let at = found
        .iter()
        .position(|one| same_property(&one.name, &wanted.name))?;
    let mut front = set(
        split(&source).front,
        &[key(PROPERTIES), DataStep::Index(at), key("holds")],
        &vivarium_core::Data::text(wanted.holds.word()),
    )?;
    if wanted.holds == Holds::Root {
        for (index, value) in found[at].values.iter().enumerate() {
            if let Some(next) = linked(value, &root.id, roots, wanted) {
                front = replace_value(&front, &found[at].name, index, &next)?;
            }
        }
    }
    Some(with_front(&source, &front))
}

/// A root whose property `old` is called `new`, with its values and its place as they were. None when it has no `old`,
/// or when another of its properties is already called `new`.
fn renamed(source: &str, old: &str, new: &str) -> Option<String> {
    let turned = roots::turned(source);
    let found = properties(&turned);
    let at = found.iter().position(|one| same_property(&one.name, old))?;
    let taken = found
        .iter()
        .enumerate()
        .any(|(other, one)| other != at && same_property(&one.name, new));
    if taken {
        return None;
    }
    let front = set(
        split(&turned).front,
        &[key(PROPERTIES), DataStep::Index(at), key("name")],
        &vivarium_core::Data::text(new),
    )?;
    Some(with_front(&turned, &front))
}

impl Held {
    /// The roots of the template that have the property, each with it under its new name.
    fn renaming(&self, id: &str, old: &str, new: &str) -> Vec<Change> {
        if old == new {
            return Vec::new();
        }
        self.roots_of(id)
            .into_iter()
            .filter_map(|root| {
                let next = renamed(&root.source, old, new)?;
                Some((PathBuf::from(root.id), Some(next)))
            })
            .collect()
    }
}

/// The roots a new name or a new kind of the property `name` of a template rewrites: those of the
/// template that have it, but for the ones where the new name is another property's.
pub(crate) fn rewritten_roots(
    work: &Directory,
    template: &str,
    name: &str,
    new: Option<&str>,
) -> Vec<String> {
    let mut roots = roots::root_sources(work);
    roots.retain(|root| {
        let source = roots::turned(&root.source);
        type_of(&root.source).as_deref() == Some(template)
            && properties(&source)
                .iter()
                .any(|one| same_property(&one.name, name))
            && new.is_none_or(|new| renamed(&root.source, name, new).is_some())
    });
    roots.into_iter().map(|root| root.id).collect()
}

fn template_property(source: &str, name: &str) -> Option<(usize, TemplateProperty)> {
    read_template(source)?
        .properties
        .into_iter()
        .enumerate()
        .find(|(_, one)| same_property(&one.name, name))
}

fn edited(mut property: TemplateProperty, edit: &TemplatePropertyEdit) -> TemplateProperty {
    if let Some(name) = &edit.name {
        name.trim().clone_into(&mut property.name);
    }
    if let Some(holds) = &edit.holds {
        property.holds = Holds::read(holds);
    }
    if let Some(help) = &edit.help {
        property.help.clone_from(help);
    }
    if let Some(accepts) = &edit.accepts {
        property.accepts.clone_from(accepts);
    }
    if let Some(options) = &edit.options {
        property.options.clone_from(options);
    }
    if edit.how_many.is_some() {
        property.how_many.clone_from(&edit.how_many);
    }
    property.shown_at_creation = edit.shown_at_creation.unwrap_or(property.shown_at_creation);
    property
}

/// Writes the keys of one property that changed; those Vivarium does not know stay.
fn rewritten(
    front: &str,
    at: usize,
    old: &TemplateProperty,
    new: &TemplateProperty,
) -> Option<String> {
    let (vivarium_core::Data::Map(before), vivarium_core::Data::Map(after)) =
        (old.data(), new.data())
    else {
        return None;
    };
    let path = |name: &str| [key(PROPERTIES), DataStep::Index(at), key(name)];
    let mut next = front.to_owned();
    for (name, value) in &after {
        if before.iter().all(|(n, v)| n != name || v != value) {
            next = set(&next, &path(name), value)?;
        }
    }
    for (name, _) in &before {
        if after.iter().all(|(other, _)| other != name) {
            next = remove(&next, &path(name))?;
        }
    }
    Some(next)
}

fn count(number: usize) -> u32 {
    u32::try_from(number).unwrap_or(u32::MAX)
}

impl Engine {
    pub(super) fn held(&self, work_id: &str) -> Result<Held, EngineError> {
        let work = self.work(work_id)?;
        let space = lock(&self.state).root()?.to_path_buf();
        Self::held_at(space, work)
    }

    fn held_at(space: PathBuf, work: PathBuf) -> Result<Held, EngineError> {
        let directory = Directory::open(&work)?;
        let kit = crate::kit::of_work(&work);
        let narrative = kit.is_some_and(|data| data.kit.id == "long-form-narrative");
        let types = kit.map_or(&[][..], |data| data.root_types.as_slice());
        let proposing = kit.is_none_or(|data| data.proposes_templates);
        let types = if proposing { types } else { &[] };
        let mut hers = templates::of_set_aside(types, narrative);
        if !hers.is_empty() {
            let roots = roots::root_sources(&directory);
            hers.retain(|one| {
                let used = |root: &RootSource| type_of(&root.source).as_ref() == Some(&one.id);
                roots.iter().any(used)
            });
        }
        Ok(Held {
            space,
            proposed: templates::of_types(types, narrative),
            hers,
            work,
            directory,
        })
    }

    /// Copies the species' templates to a work that has none, when one of its roots is turned
    /// (P26). Nothing of hers is replaced, so a failure only leaves them to be copied later.
    pub(super) fn give_templates(&self, store: &mut Store, space: &Path, work: &Path) {
        let Ok(held) = Self::held_at(space.to_path_buf(), work.to_path_buf()) else {
            return;
        };
        for (path, text) in held.missing() {
            if held.write(store, &path, text).is_err() {
                return;
            }
        }
    }

    /// Runs a change of template files under the locks every write takes.
    fn change_templates(
        &self,
        work_id: &str,
        changes: impl FnOnce(&Held) -> Result<Vec<Change>, EngineError>,
    ) -> Result<(), EngineError> {
        let held = self.held(work_id)?;
        let mut state = lock(&self.state);
        let _files = store::review::lock_at(&held.directory)?;
        let changes = changes(&held)?;
        let files = held.apply(&mut state.store, changes, &(self.now)())?;
        state.templates_undo = Some(TemplatesUndo {
            work_id: work_id.to_owned(),
            files,
        });
        drop(_files);
        drop(state);
        self.told_templates(&held.work, work_id);
        Ok(())
    }

    fn told_templates(&self, work: &Path, work_id: &str) {
        let _ = self.events.send(EngineEvent::VersionsChanged);
        self.refresh_mentions(work, work_id);
    }

    /// Takes back the last change to templates or to a root's template. A file that has changed
    /// since is not touched, and then nothing is.
    ///
    /// # Errors
    /// When there is nothing to take back, or one of its files has changed since.
    pub fn undo_template_change(&self, work_id: &str) -> Result<(), EngineError> {
        let held = self.held(work_id)?;
        let mut state = lock(&self.state);
        let _files = store::review::lock_at(&held.directory)?;
        let undo = state
            .templates_undo
            .take()
            .filter(|undo| undo.work_id == work_id)
            .ok_or_else(|| invalid("there is nothing to undo"))?;
        let as_left = undo
            .files
            .iter()
            .all(|one| text_of(&held.directory, &one.path).ok() == one.after);
        if !as_left {
            return Err(invalid("a file has changed since"));
        }
        for one in undo.files {
            held.write(&mut state.store, &one.path, one.before)?;
        }
        drop(_files);
        drop(state);
        self.told_templates(&held.work, work_id);
        Ok(())
    }

    /// The templates of a work and how many roots use each: the species' in the species' order,
    /// then the author's by name.
    ///
    /// # Errors
    /// When the work is not there.
    pub fn templates(&self, work_id: &str) -> Result<Vec<TemplateView>, EngineError> {
        Ok(Self::views_of(&self.held(work_id)?))
    }

    /// The templates of the work at `work`, in the space at `space`.
    pub(crate) fn templates_of(
        space: PathBuf,
        work: PathBuf,
    ) -> Result<Vec<TemplateView>, EngineError> {
        Ok(Self::views_of(&Self::held_at(space, work)?))
    }

    fn views_of(held: &Held) -> Vec<TemplateView> {
        let roots = roots::root_sources(&held.directory);
        let views = held.ordered().into_iter().map(|template| {
            let uses = roots
                .iter()
                .filter(|root| type_of(&root.source).as_ref() == Some(&template.id))
                .count();
            held.view(template, count(uses))
        });
        views.collect()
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
        if roots::folder_slug(title).is_empty() {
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
            Ok(vec![(path, Some(template_file(&template)))])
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
            Ok(vec![(path, Some(with_front(&source, &front)))])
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
            Ok(vec![(path, Some(next))])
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
            Ok(vec![(path, Some(with_front(&source, &front)))])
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
            changes.push((path, Some(with_front(&source, &front))));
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
            Ok(vec![(path, Some(with_front(&source, &front)))])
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
            let mut changes = vec![(path, Some(with_front(&source, &front)))];
            for root in held.roots_of(id) {
                if let Some(next) = holding(&root, &all, &wanted) {
                    changes.push((PathBuf::from(&root.id), Some(next)));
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
            let mut changes = vec![(held.one(id)?.0, None)];
            for root in held.roots_of(id) {
                let next = retyped(&root.source, BLANK)?;
                changes.push((PathBuf::from(&root.id), Some(next)));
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
            let next = retyped(&text_of(&held.directory, &path)?, id)?;
            Ok(vec![(path, Some(next))])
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
            let path = held.one(id).map_or_else(
                |_| Path::new(FOLDER).join(format!("{}.md", roots::folder_slug(id))),
                |found| found.0,
            );
            Ok(vec![(path, Some(template_file(own)))])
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
            Ok(vec![(path, Some(source))])
        })
    }

    /// What the work's species decides.
    ///
    /// # Errors
    /// When the work is not there.
    pub fn species(&self, work_id: &str) -> Result<SpeciesView, EngineError> {
        let work = self.work(work_id)?;
        let directory = Directory::open(&work)?;
        let kit = self.work_kit(&work);
        Ok(Self::species_of(&work, &directory, &kit))
    }

    /// The same, from the work's own folder and the kit it is read with.
    pub(crate) fn species_of(
        work: &Path,
        directory: &Directory,
        kit: &vivarium_core::Kit,
    ) -> SpeciesView {
        let (species, own) = templates::species(directory, &kit.id);
        let mut levels: Vec<SpeciesLevel> = species
            .levels
            .into_iter()
            .map(|level| SpeciesLevel {
                id: level.id,
                singular: level.singular,
                plural: level.plural,
                gender: level.gender,
                numbered: level.numbered,
            })
            .collect();
        if !own {
            let nodes = crate::tree::scan_open(directory, kit);
            let used = |id: &str| nodes.iter().any(|node| node.level.id == id);
            let types = crate::species_kit::offered(kit, work, used);
            levels = types.iter().map(kit_level).collect();
        }
        let released = match (own, kit.publishes) {
            (true, _) => species.released,
            (false, true) => "installments".to_owned(),
            (false, false) => "together".to_owned(),
        };
        SpeciesView {
            id: species.id,
            title: if own { species.title } else { kit.name.clone() },
            levels,
            numbers: species.numbers,
            outline_name: match own {
                true => species.outline_name,
                false => work_types::outline_name(work)
                    .or_else(|| {
                        let form = crate::kit::work_form(work);
                        crate::kit::outline(kit, form.as_deref()).map(|outline| outline.name)
                    })
                    .unwrap_or(species.outline_name),
            },
            material_name: species.material_name,
            firm_at: firm_at(&released).to_owned(),
            released,
            goes_out: species.goes_out,
            dash: species.dash,
            zeed: species.zeed,
            tone: species.tone,
            readings: species.readings,
            own,
        }
    }
}

fn kit_level(kind: &vivarium_core::NodeType) -> SpeciesLevel {
    let gender = match kind.gender {
        vivarium_core::Gender::Masculine => "masculine",
        vivarium_core::Gender::Feminine => "feminine",
    };
    SpeciesLevel {
        id: kind.id.clone(),
        singular: kind.label.clone(),
        plural: kind.plural.clone(),
        gender: gender.to_owned(),
        numbered: kind.numbering.mode != vivarium_core::NumberingMode::None,
    }
}
