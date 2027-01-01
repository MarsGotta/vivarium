//! The kits Vivarium knows, as data. A kit is not code: the engine reads the words and the levels
//! from a file and the rest of the app asks it.

mod additions;
pub(crate) mod api;
mod bring_in;
pub(crate) mod choice;
pub(crate) mod files;
mod forms;
mod notebook;
mod outline;
mod page;
pub(crate) mod payload;
mod preparation;
mod publishing;
mod review;
pub(crate) mod species;
mod story;
pub(crate) mod templates;
mod types;
mod views;

pub(crate) use crate::store::layout::WORK_TYPES;
pub(crate) use additions::{AdditionsConfig, additions};
pub(crate) use forms::{collection_form, for_form, form_name, single_form, work_form};
pub(crate) use notebook::{DecisionsConfig, NotebookConfig, decisions};
pub(crate) use outline::{OutlineAxis, OutlineConfig, outline};
pub use page::SceneKind;
pub(crate) use page::{ScenesConfig, scenes, talks, work_insert_words};
pub(crate) use preparation::{PreparationConfig, plan_label, preparation, whole_name};
pub(crate) use publishing::{
    PublishFacts, Release, installments, publish_facts, release_in, release_of,
};
pub use review::CommentLabel;
pub(crate) use review::ReviewCriterion;
pub(crate) use story::{FunctionsConfig, StoryConfig, calendar, date_reader, functions, story};
pub(crate) use types::{
    TypeFile, WorkOutlineFile, WorkTypesFile, node_type, type_file, with_work_types,
};
pub(crate) use views::view_words;

use std::borrow::Cow;
use std::path::Path;
use std::sync::OnceLock;

use serde::Deserialize;
use vivarium_core::{BringIn, Kit, yaml_text};

use crate::base::error::EngineError;
use crate::kit::bring_in::BringInFile;
use crate::kit::choice::KitChoice;
use crate::kit::files::KitFiles;
use crate::kit::forms::{FormFile, forms_default_top};
use crate::kit::payload::{InsertWords, ReviewReading, RootType};
use crate::kit::views::ViewsFile;

/// The kits Vivarium ships, as data: the first is the one a work without a kit is read as.
const KIT_SOURCES: [&str; 4] = [
    include_str!("../kits/long-form-narrative.json"),
    include_str!("../kits/poetry.json"),
    include_str!("../kits/short-prose.json"),
    include_str!("../kits/free.json"),
];

/// The few things the code asks of a kit, as its file says them: a new kit that says one gets what comes with it.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub(crate) struct Traits {
    /// The author divides the work in levels of her own, which its `species.md` names.
    pub(crate) own_levels: bool,
    /// It tells a story: what the app says of it is said of people and of what happens, and its roots take the
    /// templates of a story.
    pub(crate) narrative: bool,
    /// A work started as another kit may be changed into this one.
    pub(crate) open_to_any: bool,
    /// Its works are short texts: what is read of them are stories, and it is offered for a folder that says nothing.
    pub(crate) short_texts: bool,
}

/// What the kit `id` says of itself; nothing for one Vivarium does not know.
pub(crate) fn traits(id: &str) -> Traits {
    file_by_id(id).map(|file| file.traits).unwrap_or_default()
}

/// The first kit of short texts, when there is one.
pub(crate) fn for_short_texts() -> Option<&'static KitData> {
    registry()
        .iter()
        .find(|data| traits(&data.kit.id).short_texts)
}

/// The kits any work may be changed into, those divided as the author says first.
pub(crate) fn open_to_any() -> Vec<&'static KitData> {
    let mut open: Vec<&KitData> = registry()
        .iter()
        .filter(|data| traits(&data.kit.id).open_to_any)
        .collect();
    open.sort_by_key(|data| !traits(&data.kit.id).own_levels);
    open
}

#[derive(Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
struct KitFile {
    #[serde(flatten)]
    traits: Traits,
    description: String,
    introduction: String,
    opening_question: String,
    default_form: String,
    forms: Vec<FormFile>,
    #[serde(default)]
    material: Option<MaterialWords>,
    /// Whether only the text of a work of this kit goes out, or all but lists of tasks, views and forms.
    #[serde(default)]
    text_only: bool,
    id: String,
    name: String,
    types: Vec<TypeFile>,
    root_types: Vec<RootType>,
    #[serde(default)]
    proposes_templates: Option<bool>,
    preparation: PreparationConfig,
    #[serde(default)]
    additions: AdditionsConfig,
    #[serde(default)]
    publish_facts: Option<PublishFacts>,
    #[serde(default)]
    story: Option<StoryConfig>,
    #[serde(default)]
    scenes: Option<ScenesConfig>,
    #[serde(default)]
    decisions: Option<DecisionsConfig>,
    #[serde(default)]
    notebook: Option<NotebookConfig>,
    #[serde(default)]
    functions: Option<FunctionsConfig>,
    /// What «Dónde estamos» calls the run of the work's plans, «La temporada»; a kit without one says the work's title.
    #[serde(default)]
    whole: Option<String>,
    /// What the menu that inserts a block says and does in a branch.
    #[serde(default)]
    insert: Option<InsertWords>,
    review_lenses: Vec<ReviewCriterion>,
    /// The lenses in the groups the author chooses from.
    #[serde(default)]
    readings: Vec<ReviewReading>,
    voice: VoiceKind,
    #[serde(default)]
    bring_in: BringInFile,
    #[serde(default)]
    views: ViewsFile,
    /// What the kit's outline is (P19, «La escaleta en cada especie»), with what each form changes in it.
    #[serde(default)]
    outline: Option<serde_json::Value>,
}

/// The kind of writing a kit's works are, which names the files of the author's voice for it.
#[derive(Clone, Deserialize)]
pub(crate) struct VoiceKind {
    pub(crate) id: String,
    pub(crate) name: String,
}

#[derive(Clone)]
pub(crate) struct KitData {
    pub(crate) kit: Kit,
    pub(crate) root_types: Vec<RootType>,
    pub(crate) review_lenses: Vec<ReviewCriterion>,
    pub(crate) readings: Vec<ReviewReading>,
    pub(crate) voice: VoiceKind,
    /// The types it no longer offers.
    pub(crate) retired: Vec<String>,
    /// Whether its kinds of root are templates of a new work.
    pub(crate) proposes_templates: bool,
}

/// What a kit's works call the material they keep from before it was called «Material», and what one of its transcripts is.
#[derive(Clone, Deserialize)]
pub(crate) struct MaterialWords {
    pub(crate) name: String,
    pub(crate) one: String,
    pub(crate) many: String,
}

/// What the new-work screen offers for each kit: its words, its forms and its root types.
pub(crate) fn new_tree_choices() -> Result<Vec<KitChoice>, EngineError> {
    Ok(kit_files()?
        .iter()
        .map(|file| KitChoice {
            id: file.id.clone(),
            name: file.name.clone(),
            description: file.description.clone(),
            introduction: file.introduction.clone(),
            opening_question: file.opening_question.clone(),
            default_form: file.default_form.clone(),
            forms: file.forms.iter().map(|form| form.choice.clone()).collect(),
            root_types: file.root_types.clone(),
            own_levels: file.traits.own_levels,
            zeed: choice::zeed_names(&file.id),
            dash: if file.insert.as_ref().is_some_and(|words| words.dash) {
                "dialogue".to_owned()
            } else {
                "list".to_owned()
            },
        })
        .collect())
}

/// The kit that has the id the front matter of a work's `index.md` names, when Vivarium knows it.
pub(crate) fn by_front(front: &str) -> Option<&'static KitData> {
    let id = yaml_text(front, "x-vivarium-kit")?;
    kit_data(id.trim())
}

/// The kit of the work at `work`, when its `index.md` names one Vivarium knows: [`KitFiles::data`].
pub(crate) fn of_work(work: &Path) -> Option<&'static KitData> {
    KitFiles::new(work).data()
}

/// The kits of a work whose species is no longer the one it was started as: what the species is, with
/// the types of branch and of root the work already had. Libre proposes no templates.
fn changed() -> &'static [(String, KitData)] {
    static CHANGED: OnceLock<Vec<(String, KitData)>> = OnceLock::new();
    CHANGED.get_or_init(|| {
        let pairs = registry().iter().flat_map(|from| {
            let others = open_to_any().into_iter();
            let others = others.filter(move |to| to.kit.id != from.kit.id);
            others.map(move |to| (from, to))
        });
        pairs
            .map(|(from, to)| (from.kit.id.clone(), turned(from, to)))
            .collect()
    })
}

fn turned(from: &KitData, to: &KitData) -> KitData {
    let mut data = to.clone();
    let had = |id: &str| from.kit.types.iter().any(|kind| kind.id == id);
    data.kit.types.retain(|kind| !had(&kind.id));
    data.kit.types.extend(from.kit.types.iter().cloned());
    data.kit.top_types.clone_from(&from.kit.top_types);
    let known = |id: &str| to.root_types.iter().any(|kind| kind.id == id);
    let kept = from.root_types.iter().filter(|kind| !known(&kind.id));
    data.root_types.extend(kept.cloned());
    data.retired.clone_from(&from.retired);
    data.voice = from.voice.clone();
    data
}

/// The kit with identifier `id`.
pub(crate) fn kit_data(id: &str) -> Option<&'static KitData> {
    registry().iter().find(|data| data.kit.id == id)
}

/// The kit as one work uses it: [`KitFiles::shape`].
pub(crate) fn for_work<'a>(kit: &'a Kit, work: &Path) -> Cow<'a, Kit> {
    KitFiles::new(work).shape(kit)
}

/// A word the work's `species.md` says of itself, when it has one.
pub(crate) fn species_word(work: &Path, key: &str) -> Option<String> {
    KitFiles::new(work).species_word(key)
}

/// The words of the material a kit's earlier works keep.
pub(crate) fn material_words(kit: &Kit) -> Option<&'static MaterialWords> {
    file_of(kit)?.material.as_ref()
}

/// The files of the kits Vivarium ships, read once.
fn kit_files() -> Result<&'static [KitFile], EngineError> {
    static FILES: OnceLock<Result<Vec<KitFile>, String>> = OnceLock::new();
    FILES
        .get_or_init(|| {
            KIT_SOURCES
                .iter()
                .map(|source| serde_json::from_str(source).map_err(|error| error.to_string()))
                .collect()
        })
        .as_ref()
        .map(Vec::as_slice)
        .map_err(|error| EngineError::Invalid(format!("the kit file: {error}")))
}

fn file_by_id(id: &str) -> Option<&'static KitFile> {
    kit_files().ok()?.iter().find(|file| file.id == id)
}

/// The file the kit was read from.
fn file_of(kit: &Kit) -> Option<&'static KitFile> {
    file_by_id(&kit.id)
}

/// Every kit Vivarium ships, with what each brings. The first is the one a work with no kit is read as.
pub(crate) fn registry() -> &'static [KitData] {
    static KITS: OnceLock<Vec<KitData>> = OnceLock::new();
    KITS.get_or_init(|| kit_files().unwrap_or_default().iter().map(data).collect())
}

/// The kinds of root of the kit a folder that is no work yet is read with.
pub(crate) fn default_root_types() -> &'static [RootType] {
    registry()
        .first()
        .map_or(&[], |data| data.root_types.as_slice())
}

/// The kit every work without a kit of its own is read as: «Narrativa larga», the long-form narrative kit.
pub(crate) fn default_kit() -> Result<KitData, EngineError> {
    kit_files()?;
    registry()
        .first()
        .cloned()
        .ok_or_else(|| EngineError::Invalid("the kit file: no kit".to_owned()))
}

fn data(file: &KitFile) -> KitData {
    let kit = Kit {
        id: file.id.clone(),
        name: file.name.clone(),
        types: file.types.iter().cloned().map(node_type).collect(),
        top_types: forms_default_top(&file.forms, &file.default_form),
        publishes: true,
        bring_in: BringIn {
            voice_kind: file.voice.id.clone(),
            voice_name: file.voice.name.clone(),
            practice_path: file.preparation.practice_guide.clone(),
            practice_now: file.preparation.practice_now.clone(),
            practice_seed: file.preparation.practice_seed.clone(),
            ..file.bring_in.clone().into()
        },
    };
    KitData {
        kit,
        root_types: file.root_types.clone(),
        review_lenses: file.review_lenses.clone(),
        readings: file.readings.clone(),
        voice: file.voice.clone(),
        retired: file
            .types
            .iter()
            .filter(|kind| kind.retired)
            .map(|kind| kind.id.clone())
            .collect(),
        proposes_templates: file.proposes_templates.unwrap_or(true),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_work_selects_its_kit_through_yaml_scalar_syntax() {
        for value in [
            "long-form-narrative",
            "'long-form-narrative'",
            "\"long-form-\\\n  narrative\"",
            ">-\n  long-form-narrative",
            "|\n  long-form-narrative",
            "!!str long-form-narrative",
        ] {
            let front = format!("---\nx-vivarium-kit: {value}\n---\n");
            let kit = by_front(&front).map(|data| data.kit.id.as_str());
            assert_eq!(kit, Some("long-form-narrative"), "{value}");
        }
    }

    #[test]
    fn each_shipped_kit_says_what_the_code_asks_of_it() {
        let said = |id| {
            let traits = traits(id);
            let of_the_work = (traits.own_levels, traits.narrative, traits.short_texts);
            (of_the_work, traits.open_to_any)
        };
        assert_eq!(said("free"), ((true, false, false), true));
        assert_eq!(said("long-form-narrative"), ((false, true, false), true));
        assert_eq!(said("poetry"), ((false, false, false), false));
        assert_eq!(said("short-prose"), ((false, false, true), false));
        let open: Vec<&str> = open_to_any().iter().map(|data| &*data.kit.id).collect();
        assert_eq!(open, ["free", "long-form-narrative"]);
    }

    #[test]
    fn the_narrative_kit_has_the_group_and_motif_root_types_and_poetry_has_no_group()
    -> Result<(), EngineError> {
        let narrative = default_kit()?;
        let find = |data: &KitData, id: &str| data.root_types.iter().any(|kind| kind.id == id);
        assert!(find(&narrative, "Group") && find(&narrative, "Motif"));
        let folders: Vec<_> = narrative
            .root_types
            .iter()
            .filter(|kind| matches!(kind.id.as_str(), "Group" | "Motif"))
            .map(|kind| (kind.label.as_str(), kind.folder.as_str()))
            .collect();
        assert_eq!(folders, [("Colectivo", "groups"), ("Motivo", "motifs")]);
        let poetry = kit_data("poetry").ok_or_else(|| EngineError::Invalid("poetry".to_owned()))?;
        assert!(find(poetry, "Motif") && !find(poetry, "Group"));
        Ok(())
    }
}
