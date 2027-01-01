//! The templates a work uses. A work with no `templates/` uses the ones its kit
//! proposes; once it has the folder, the folder says which there are.

use std::borrow::Cow;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

use serde::{Deserialize, Serialize};
use ts_rs::TS;
use vivarium_core::{Holds, Template, TemplateProperty, read_template};

use crate::base::error::EngineError;
use crate::base::names;
use crate::kit;
use crate::kit::payload::{MapStyle, RootField, RootType};
use crate::kit::species::SPECIES;
use crate::store::Directory;

pub(crate) const FOLDER: &str = "templates";
const NARRATIVE: &str = include_str!("../../kits/templates/long-form-narrative.json");
/// The templates of long narrative, in the order the species lists them. Its other kinds of root («Arco», «Motivo») are
/// not of the species: a tree that has roots of them keeps their templates as the author's own.
const CATALOGUE: [&str; 9] = [
    "Character",
    "Place",
    "Object",
    "Relationship",
    "Secret",
    "Event",
    "Thread",
    "Group",
    "Reference",
];
/// The type of a root made with no template.
pub(crate) const BLANK: &str = "Root";

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Shipped {
    name: String,
    holds: String,
    help: String,
    shown_at_creation: bool,
    #[serde(default)]
    accepts: Vec<String>,
    how_many: Option<String>,
}

fn narrative() -> &'static BTreeMap<String, Vec<Shipped>> {
    static DATA: OnceLock<BTreeMap<String, Vec<Shipped>>> = OnceLock::new();
    DATA.get_or_init(|| serde_json::from_str(NARRATIVE).unwrap_or_default())
}

fn shipped(one: &Shipped) -> TemplateProperty {
    TemplateProperty {
        name: one.name.clone(),
        holds: Holds::read(&one.holds),
        help: one.help.clone(),
        accepts: one.accepts.clone(),
        options: Vec::new(),
        how_many: one.how_many.clone(),
        shown_at_creation: one.shown_at_creation,
    }
}

fn from_field(field: &RootField) -> TemplateProperty {
    TemplateProperty {
        name: field
            .property
            .clone()
            .unwrap_or_else(|| field.label.clone()),
        holds: Holds::read(field.holds.as_deref().unwrap_or("text")),
        help: field.hint.clone(),
        accepts: Vec::new(),
        options: Vec::new(),
        how_many: None,
        shown_at_creation: true,
    }
}

/// What the kit's kinds of root propose as templates. `narrative` is whether the work is of the
/// long narrative, whose templates say more than its card's fields.
pub(crate) fn of_types(types: &[RootType], is_narrative: bool) -> Vec<Template> {
    let mut all = every_type(types, is_narrative);
    if is_narrative {
        all.retain(|one| CATALOGUE.contains(&one.id.as_str()));
        all.sort_by_key(|one| CATALOGUE.iter().position(|id| *id == one.id));
    }
    all
}

/// Whether a kind of root of long narrative is one its species does not propose.
pub(crate) fn set_aside(id: &str) -> bool {
    !CATALOGUE.contains(&id) && narrative().contains_key(id)
}

/// The templates of the kinds the species sets aside, for the trees that have roots of them.
pub(crate) fn of_set_aside(types: &[RootType], is_narrative: bool) -> Vec<Template> {
    let mut all = every_type(types, is_narrative);
    all.retain(|one| is_narrative && set_aside(&one.id));
    all
}

fn every_type(types: &[RootType], is_narrative: bool) -> Vec<Template> {
    let proposed = |kind: &RootType| {
        let own = is_narrative.then(|| narrative().get(&kind.id)).flatten();
        own.map_or_else(
            || {
                let fields = kind.fields.iter().filter(|field| field.label != "Fuente");
                fields.map(from_field).collect()
            },
            |list| list.iter().map(shipped).collect(),
        )
    };
    types
        .iter()
        .filter(|kind| !kind.notebook)
        .map(|kind| Template {
            id: kind.id.clone(),
            title: kind.label.clone(),
            group: heading(kind).to_owned(),
            icon: kind.icon.clone(),
            properties: proposed(kind),
        })
        .collect()
}

/// The paths of the template files of a work, or none when it has no folder.
fn paths(directory: &Directory) -> Option<Vec<PathBuf>> {
    let mut names = directory.entries(Path::new(FOLDER)).ok()?;
    names.sort();
    let files = names
        .into_iter()
        .filter(|(name, folder)| !folder && Path::new(name).extension().is_some_and(|e| e == "md"))
        .map(|(name, _)| Path::new(FOLDER).join(name));
    Some(files.collect())
}

/// The template files of a work with their paths, or none when it has no folder.
pub(crate) fn files(directory: &Directory) -> Option<Vec<(PathBuf, String, Template)>> {
    let read = paths(directory)?.into_iter().filter_map(|path| {
        let source = String::from_utf8(directory.read(&path).ok()?).ok()?;
        let template = read_template(&source)?;
        Some((path, source, template))
    });
    Some(read.collect())
}

/// The files of a work that decide its kinds of root: its templates and its species.
pub(crate) fn kind_files(directory: &Directory) -> Vec<PathBuf> {
    let mut files = paths(directory).unwrap_or_default();
    files.push(SPECIES.into());
    files
}

/// What an empty page says when its kind was renamed.
const UNNAMED_HINT: &str = "Escribe lo que importa…";

/// The heading the sidebar gives a kind of the kit: the one it shares, or its plural.
fn heading(kind: &RootType) -> &str {
    kind.navigator_group.as_deref().unwrap_or(&kind.plural)
}

fn as_type(template: &Template, known: Option<&RootType>) -> RootType {
    let mut kind = known.cloned().unwrap_or_else(|| RootType {
        tracks_return: false,
        scene_role: None,
        notebook: false,
        id: template.id.clone(),
        label: String::new(),
        plural: String::new(),
        icon: String::new(),
        avatar: None,
        navigator_group: None,
        folder: names::folder_slug(&template.id),
        fields: Vec::new(),
        prose_hint: String::new(),
        unlisted: false,
        map_style: MapStyle::Plain,
        map_hidden: false,
        metrics_rank: None,
        relation_member: true,
        relation: false,
        link_labels: Vec::new(),
    });
    // The kit's words for the empty page name its kind with an article; a name of hers takes none, so none is guessed.
    if kind.label != template.title && !kind.prose_hint.is_empty() {
        UNNAMED_HINT.clone_into(&mut kind.prose_hint);
    }
    kind.label.clone_from(&template.title);
    if !template.group.is_empty() && template.group != heading(&kind) {
        kind.plural.clone_from(&template.group);
        kind.navigator_group = None;
    }
    if !template.icon.is_empty() {
        kind.icon.clone_from(&template.icon);
    }
    kind
}

/// The blank root, «En blanco»: a root with no template of its own.
pub(crate) fn blank_type() -> RootType {
    let blank = Template {
        id: BLANK.to_owned(),
        title: "En blanco".to_owned(),
        group: "En blanco".to_owned(),
        icon: "file".to_owned(),
        properties: Vec::new(),
    };
    as_type(&blank, None)
}

/// A kit that proposes no templates offers only the blank root and hers: what it declares, such as
/// its relationships, is kept for the roots of it.
pub(crate) fn offer_blank(types: &mut Vec<RootType>, kit: &[RootType]) {
    for kind in types.iter_mut() {
        kind.unlisted = kit.iter().any(|own| own.id == kind.id);
    }
    if !types.iter().any(|kind| kind.id == BLANK) {
        types.insert(0, blank_type());
    }
}

/// The kinds of root of a work: its kit's, named as its templates name them, and one more for each
/// template the kit does not know. A kind whose template was deleted stays for the roots it has.
pub(crate) fn root_types(work: &Path, kit: &'static [RootType]) -> Cow<'static, [RootType]> {
    let Some(own) = Directory::open(work).ok().and_then(|dir| files(&dir)) else {
        return Cow::Borrowed(kit);
    };
    let mut types = kit.to_vec();
    for (_, _, template) in &own {
        match types.iter().position(|kind| kind.id == template.id) {
            Some(at) => types[at] = as_type(template, types.get(at)),
            None => types.push(as_type(template, None)),
        }
    }
    Cow::Owned(types)
}

/// [`root_types`] with the kit the work names: only the ones of its templates for a work that names no kit Vivarium knows.
pub(crate) fn root_types_of(work: &Path) -> Cow<'static, [RootType]> {
    let kit = kit::of_work(work).map_or(&[][..], |data| data.root_types.as_slice());
    root_types(work, kit)
}

/// The kind of root `type_id` names in a work.
pub(crate) fn root_type(work: &Path, type_id: &str) -> Result<RootType, EngineError> {
    root_types_of(work)
        .iter()
        .find(|kind| kind.id == type_id)
        .cloned()
        // Every work has the blank root, whatever its kit gives it.
        .or_else(|| (type_id == BLANK).then(blank_type))
        .ok_or_else(|| EngineError::Invalid("unknown root type".to_owned()))
}

/// The kinds of root a tree offers: every one but those its species sets aside, which show only where the tree has a
/// template, a root or a group of theirs.
pub(crate) fn offered(work: &Path, mut kinds: Vec<RootType>, used: &[&str]) -> Vec<RootType> {
    if !kit::of_work(work).is_some_and(|data| kit::traits(&data.kit.id).narrative) {
        return kinds;
    }
    let own = Directory::open(work).ok().and_then(|dir| files(&dir));
    let own = own.unwrap_or_default();
    kinds.retain(|kind| {
        !set_aside(&kind.id)
            || used.contains(&kind.id.as_str())
            || own.iter().any(|(_, _, template)| template.id == kind.id)
    });
    kinds
}

/// One property a template proposes, as the screens read it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct TemplatePropertyView {
    /// Its name.
    pub name: String,
    /// `text`, `list`, `option`, `root`, `moment`, `who-knows`, `text-per-root` or another.
    pub holds: String,
    /// The grey words under it while it is empty.
    pub help: String,
    /// The templates of the roots it takes; none means any.
    pub accepts: Vec<String>,
    /// The options to choose from, when it holds one of them.
    pub options: Vec<String>,
    /// `one`, `two` or `many`, when it says.
    pub how_many: Option<String>,
    /// Whether a new root shows it.
    pub shown_at_creation: bool,
}

/// A template of a work.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct TemplateView {
    /// What the `type` of its roots says.
    pub id: String,
    /// Its name.
    pub title: String,
    /// The group of the sidebar.
    pub group: String,
    /// The name of its icon.
    pub icon: String,
    /// What it proposes, in order.
    pub properties: Vec<TemplatePropertyView>,
    /// How many roots use it.
    pub uses: u32,
    /// Whether the species proposes it; otherwise it is the author's own.
    pub shipped: bool,
    /// Whether one the species proposes is no longer as it came.
    pub changed: bool,
}

/// Where a property stands after being dragged.
#[derive(Debug, Clone, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct TemplatePlace {
    /// Its name.
    pub name: String,
    /// The group it is in: seen when a root is made, or offered later.
    pub shown_at_creation: bool,
}

/// What changing what a property holds would do to the values the roots have.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct HoldsPreview {
    /// Values that become a link to a root by themselves.
    pub linked: u32,
    /// Values that stay as they are written.
    pub kept: u32,
    /// Roots of the template that have the property written.
    pub roots: u32,
}

/// What a root would gain and keep with another template.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct TemplateSwitch {
    /// The properties the template proposes that the root does not have.
    pub gains: Vec<String>,
    /// The properties the root has, all of which stay.
    pub keeps: Vec<String>,
}

pub(crate) fn property_view(property: &TemplateProperty) -> TemplatePropertyView {
    TemplatePropertyView {
        name: property.name.clone(),
        holds: property.holds.word().to_owned(),
        help: property.help.clone(),
        accepts: property.accepts.clone(),
        options: property.options.clone(),
        how_many: property.how_many.clone(),
        shown_at_creation: property.shown_at_creation,
    }
}

/// What the author says of a property of a template; what is left out stays as it was.
#[derive(Debug, Clone, Default, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct TemplatePropertyEdit {
    /// A new name.
    #[ts(optional)]
    pub name: Option<String>,
    /// What it holds, for a new one; an existing one changes it with its preview.
    #[ts(optional)]
    pub holds: Option<String>,
    /// The grey words under it.
    #[ts(optional)]
    pub help: Option<String>,
    /// The templates of the roots it takes.
    #[ts(optional)]
    pub accepts: Option<Vec<String>>,
    /// The options to choose from.
    #[ts(optional)]
    pub options: Option<Vec<String>>,
    /// `one`, `two` or `many`.
    #[ts(optional)]
    pub how_many: Option<String>,
    /// Whether a new root shows it.
    #[ts(optional)]
    pub shown_at_creation: Option<bool>,
}
