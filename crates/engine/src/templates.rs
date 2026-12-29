//! The templates and species a work uses. A work with no `templates/` uses the ones its kit
//! proposes; once it has the folder, the folder says which there are.

use std::borrow::Cow;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

use serde::{Deserialize, Serialize};
use ts_rs::TS;
use vivarium_core::{
    Holds, Species, Template, TemplateProperty, read_species, read_template, shipped_species,
};

use crate::payload::{MapStyle, RootType};
use crate::store::Directory;

pub(crate) const FOLDER: &str = "templates";
pub(crate) const SPECIES: &str = "species.md";
const NARRATIVE: &str = include_str!("../kits/templates/long-form-narrative.json");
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

fn from_field(field: &crate::payload::RootField) -> TemplateProperty {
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

/// The template files of a work with their paths, or none when it has no folder.
pub(crate) fn files(directory: &Directory) -> Option<Vec<(PathBuf, String, Template)>> {
    let mut names = directory.entries(Path::new(FOLDER)).ok()?;
    names.sort();
    let read = names
        .into_iter()
        .filter(|(name, folder)| !folder && Path::new(name).extension().is_some_and(|e| e == "md"))
        .filter_map(|(name, _)| {
            let path = Path::new(FOLDER).join(name);
            let source = String::from_utf8(directory.read(&path).ok()?).ok()?;
            let template = read_template(&source)?;
            Some((path, source, template))
        });
    Some(read.collect())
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
        folder: crate::roots::folder_slug(&template.id),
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

/// The kinds of root a tree offers: every one but those its species sets aside, which show only where the tree has a
/// template, a root or a group of theirs.
pub(crate) fn offered(work: &Path, mut kinds: Vec<RootType>, used: &[&str]) -> Vec<RootType> {
    if crate::kit::of_work(work).is_none_or(|data| data.kit.id != "long-form-narrative") {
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

/// What the work's species decides: its `species.md`, or the one that ships for its kit.
pub(crate) fn species(directory: &Directory, kit: &str) -> (Species, bool) {
    let own = directory
        .read(Path::new(SPECIES))
        .ok()
        .and_then(|bytes| String::from_utf8(bytes).ok());
    match own {
        Some(source) => (read_species(&source), true),
        None => (shipped_species(kit), false),
    }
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

/// One level of the branches.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct SpeciesLevel {
    /// The id a branch keeps.
    pub id: String,
    /// Its name, one of them.
    pub singular: String,
    /// Its name, several.
    pub plural: String,
    /// `masculine` or `feminine`.
    pub gender: String,
    /// Whether its branches show a number.
    pub numbered: bool,
}

/// What the work's species decides.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct SpeciesView {
    /// `free`, `long-form-narrative`, or another.
    pub id: String,
    /// Its name.
    pub title: String,
    /// The names of the levels.
    pub levels: Vec<SpeciesLevel>,
    /// `3.2` or `none`.
    pub numbers: String,
    /// What the order of the branches is called.
    pub outline_name: String,
    /// What the source material is called.
    pub material_name: String,
    /// `together` or `installments`.
    pub released: String,
    /// `approve` or `publish`.
    pub firm_at: String,
    /// `all` or `text`.
    pub goes_out: String,
    /// `list` or `dialogue`.
    pub dash: String,
    /// The questions of the Zeed.
    pub zeed: Vec<String>,
    /// What the Tone is measured in.
    pub tone: Vec<String>,
    /// What the AI reads for.
    pub readings: Vec<String>,
    /// Whether the work has its own `species.md`.
    pub own: bool,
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

/// The settings of the tree the author changes; what is left out stays.
#[derive(Debug, Clone, Default, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct SpeciesEdit {
    /// Another species: it brings its own words.
    #[ts(optional)]
    pub species: Option<String>,
    /// The levels as they stay, from the outside in; one with no id is new.
    #[ts(optional)]
    pub levels: Option<Vec<SpeciesLevel>>,
    /// `3.2` or `none`.
    #[ts(optional)]
    pub numbers: Option<String>,
    /// What the order of the branches is called.
    #[ts(optional)]
    pub outline_name: Option<String>,
    /// What the source material is called.
    #[ts(optional)]
    pub material_name: Option<String>,
    /// `together` or `installments`.
    #[ts(optional)]
    pub released: Option<String>,
    /// `all` or `text`.
    #[ts(optional)]
    pub goes_out: Option<String>,
    /// `list` or `dialogue`.
    #[ts(optional)]
    pub dash: Option<String>,
}
