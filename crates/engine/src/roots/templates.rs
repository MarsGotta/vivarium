//! The templates of a work and its roots, and what changing one of them writes.

use std::path::{Path, PathBuf};

use vivarium_core::{
    DataStep, Holds, PROPERTIES, Property, PropertyValue, RootHeader, Template, TemplateProperty,
    key, loose, read_template, remove, replace_value, same_property, set, split, template_file,
};

use crate::base::error::EngineError;
use crate::base::names;
use crate::kit;
use crate::kit::templates::{self, BLANK, FOLDER, TemplatePropertyEdit, TemplateView};
use crate::roots::{self, RootSource, convert};
use crate::store::version_names::{BEFORE_TEMPLATES, NAMED_PREFIX};
use crate::store::{self, Change, Directory, Store};

/// The last change of this run of the app, which can be taken back.
pub(crate) struct TemplatesUndo {
    pub(crate) work_id: String,
    pub(crate) files: Vec<Change>,
}

/// A file of the work rewritten: the text it was read to hold and the one it takes; either may be none.
pub(crate) fn rewrite(path: PathBuf, before: Option<String>, after: Option<String>) -> Change {
    Change {
        path,
        before: before.map(String::into_bytes),
        after: after.map(String::into_bytes),
        permissions: None,
    }
}

/// A work as the template operations read it.
pub(crate) struct Held {
    space: PathBuf,
    pub(crate) work: PathBuf,
    pub(crate) directory: Directory,
    pub(crate) proposed: Vec<Template>,
    /// The templates a work is given as the author's own, because it has roots of them.
    hers: Vec<Template>,
}

pub(crate) fn invalid(why: &str) -> EngineError {
    EngineError::Invalid(why.to_owned())
}

pub(crate) fn text_of(directory: &Directory, path: &Path) -> Result<String, EngineError> {
    String::from_utf8(directory.read(path)?).map_err(|_| invalid("the file is not text"))
}

/// A source with its front matter replaced.
pub(crate) fn with_front(source: &str, front: &str) -> String {
    let parts = split(source);
    format!("{}{front}{}", parts.bom, parts.body)
}

pub(crate) fn type_of(source: &str) -> Option<String> {
    RootHeader::read(split(source).front)?
        .text("type")
        .map(str::to_owned)
}

pub(crate) fn retyped(source: &str, type_id: &str) -> Result<String, EngineError> {
    let turned = roots::turned(source);
    let front = set(
        split(&turned).front,
        &[key("type")],
        &vivarium_core::Data::text(type_id),
    )
    .ok_or_else(|| invalid("the root's header cannot be edited"))?;
    Ok(with_front(&turned, &front))
}

pub(crate) fn properties(source: &str) -> Vec<Property> {
    vivarium_core::read_properties(split(&roots::turned(source)).front)
}

impl Held {
    pub(crate) fn directory(&self) -> &Directory {
        &self.directory
    }

    /// The template files: the work's, or the ones it would be given.
    fn templates(&self) -> Vec<(PathBuf, String, Template)> {
        templates::files(&self.directory).unwrap_or_else(|| {
            let proposed = self.proposed.iter().chain(&self.hers).map(|template| {
                let name = format!("{}.md", names::folder_slug(&template.id));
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

    pub(crate) fn one(&self, id: &str) -> Result<(PathBuf, String, Template), EngineError> {
        self.templates()
            .into_iter()
            .find(|(_, _, template)| template.id == id)
            .ok_or_else(|| EngineError::NotFound(id.to_owned()))
    }

    /// The files a work without the folder gets the first time a template changes.
    pub(crate) fn missing(&self) -> Vec<Change> {
        if templates::files(&self.directory).is_some() {
            return Vec::new();
        }
        let files = self.templates().into_iter();
        files
            .map(|(path, source, _)| rewrite(path, None, Some(source)))
            .collect()
    }

    /// Takes away the folder that a change which could not be written began: an empty one says the work has no templates.
    pub(crate) fn forget_begun(&self) {
        let _ = store::remove_empty_dir(&self.work.join(FOLDER));
    }

    /// Where the species puts a template; the author's own come after.
    fn place(&self, id: &str) -> usize {
        let found = self.proposed.iter().position(|one| one.id == id);
        found.unwrap_or(self.proposed.len())
    }

    /// Whether another template than `but` is called `title`.
    pub(crate) fn named_so(&self, title: &str, but: Option<&str>) -> bool {
        let taken = self
            .templates()
            .into_iter()
            .any(|(_, _, one)| Some(one.id.as_str()) != but && loose(&one.title) == loose(title));
        taken || loose(title) == loose(BLANK)
    }

    /// An id and a file no template has, from the name: a renamed one keeps its first.
    pub(crate) fn free_id(&self, title: &str) -> (String, PathBuf) {
        let templates = self.templates();
        let mut number = 1;
        loop {
            let id = match number {
                1 => title.to_owned(),
                _ => format!("{title} {number}"),
            };
            let path = Path::new(FOLDER).join(format!("{}.md", names::folder_slug(&id)));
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

    pub(crate) fn roots_of(&self, type_id: &str) -> Vec<RootSource> {
        let mut roots = roots::root_sources(&self.directory);
        roots.retain(|root| type_of(&root.source).as_deref() == Some(type_id));
        roots
    }

    /// What `changes` write, with the species' templates for a work that has none yet: those stay when a change is taken back.
    pub(crate) fn with_missing(&self, changes: &[Change]) -> Vec<Change> {
        let missing = self.missing();
        let changed = |path: &Path| changes.iter().any(|one| one.path == path);
        let mut all: Vec<Change> = missing
            .iter()
            .filter(|given| !changed(&given.path))
            .cloned()
            .collect();
        all.extend(changes.iter().cloned().map(|mut change| {
            // A template not given yet was read from the species: there is no file to write over.
            if missing.iter().any(|given| given.path == change.path) {
                change.before = None;
            }
            change
        }));
        all.retain(|one| one.before.is_some() || one.after.is_some());
        all
    }

    pub(crate) fn keep(&self, changes: &[Change], date: &str) -> Result<(), EngineError> {
        self.keep_as(changes, date, BEFORE_TEMPLATES)
    }

    /// Keeps what the files of `changes` held before them as one version called `name`.
    pub(crate) fn keep_as(
        &self,
        changes: &[Change],
        date: &str,
        name: &str,
    ) -> Result<(), EngineError> {
        let files: Vec<(PathBuf, Vec<u8>)> = changes
            .iter()
            .filter_map(|change| Some((change.path.clone(), change.before.clone()?)))
            .collect();
        if files.is_empty() || !store::keeps(&self.space) {
            return Ok(());
        }
        self.keep_unconverted(changes, date)?;
        let subject = format!("{}{name}", NAMED_PREFIX);
        let named = (subject.as_str(), date);
        store::record_files(&self.space, &self.directory, &files, named, None)
            .map(|_| ())
            .ok_or_else(|| EngineError::SaveFailed("no version could be kept first".to_owned()))
    }

    /// A change that converts roots keeps what that needs too.
    fn keep_unconverted(&self, changes: &[Change], date: &str) -> Result<(), EngineError> {
        let text = |bytes: &Option<Vec<u8>>| String::from_utf8(bytes.clone()?).ok();
        let converted: Vec<&str> = changes
            .iter()
            .filter_map(|change| {
                let before = text(&change.before)?;
                roots::turns(&before, &text(&change.after)?).then_some(change.path.to_str()?)
            })
            .collect();
        if converted.is_empty() {
            return Ok(());
        }
        let ids = (converted.as_slice(), date);
        convert::keep_unconverted(&self.space, &self.directory, &self.work, ids)
            .map(|_| ())
            .ok_or_else(|| EngineError::SaveFailed("no version could be kept first".to_owned()))
    }
}

/// Every text value of the property `name`, item by item.
pub(crate) fn words_of(source: &str, name: &str) -> Vec<String> {
    let found = properties(source);
    let property = found.iter().find(|one| same_property(&one.name, name));
    let values = property
        .map(|one| one.values.as_slice())
        .unwrap_or_default();
    values.iter().flat_map(|one| one.value.words()).collect()
}

/// The root a written word names, among those the property takes.
pub(crate) fn named<'a>(
    roots: &'a [RootSource],
    accepts: &[String],
    word: &str,
) -> Option<&'a RootSource> {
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
pub(crate) fn relative(from: &str, to: &str) -> String {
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
pub(crate) fn linked(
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
pub(crate) fn holding(
    root: &RootSource,
    roots: &[RootSource],
    wanted: &TemplateProperty,
) -> Option<String> {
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
pub(crate) fn renamed(source: &str, old: &str, new: &str) -> Option<String> {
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
    pub(crate) fn renaming(&self, id: &str, old: &str, new: &str) -> Vec<Change> {
        if old == new {
            return Vec::new();
        }
        self.roots_of(id)
            .into_iter()
            .filter_map(|root| {
                let next = renamed(&root.source, old, new)?;
                let path = PathBuf::from(root.id);
                Some(rewrite(path, Some(root.source), Some(next)))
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

pub(crate) fn template_property(source: &str, name: &str) -> Option<(usize, TemplateProperty)> {
    read_template(source)?
        .properties
        .into_iter()
        .enumerate()
        .find(|(_, one)| same_property(&one.name, name))
}

pub(crate) fn edited(
    mut property: TemplateProperty,
    edit: &TemplatePropertyEdit,
) -> TemplateProperty {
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
pub(crate) fn rewritten(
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

pub(crate) fn count(number: usize) -> u32 {
    u32::try_from(number).unwrap_or(u32::MAX)
}

pub(crate) fn held_at(space: PathBuf, work: PathBuf) -> Result<Held, EngineError> {
    let directory = Directory::open(&work)?;
    let kit = kit::of_work(&work);
    let narrative = kit.is_some_and(|data| kit::traits(&data.kit.id).narrative);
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

/// The templates of the work at `work`, in the space at `space`.
pub(crate) fn templates_of(
    space: PathBuf,
    work: PathBuf,
) -> Result<Vec<TemplateView>, EngineError> {
    Ok(views_of(&held_at(space, work)?))
}

pub(crate) fn views_of(held: &Held) -> Vec<TemplateView> {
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

/// Copies the species' templates to a work that has none, when one of its roots is turned
/// (P26). Nothing of hers is replaced, so a failure only leaves them to be copied later.
pub(crate) fn give_templates(store: &mut Store, space: &Path, work: &Path) {
    let Ok(held) = held_at(space.to_path_buf(), work.to_path_buf()) else {
        return;
    };
    if store.reorder(&held.directory, &held.missing()).is_err() {
        held.forget_begun();
    }
}
