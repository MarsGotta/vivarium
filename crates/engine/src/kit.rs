//! The kits Vivarium knows, as data. A kit is not code: the engine reads the words and the levels
//! from a file and the rest of the app asks it.

use std::{borrow::Cow, fs, path::Path, sync::OnceLock};

use serde::Deserialize;
use vivarium_core::{
    BibleHint, BringIn, Gender, GraphType, Kit, Level, Numerals, OpeningWord, RetiredWords,
    StoryVocabulary, split, yaml_text,
};

use crate::comments::CommentLabel;
use crate::error::EngineError;
use crate::payload::{ReviewLens, RootType};

const LONG_FORM_NARRATIVE: &str = include_str!("../kits/long-form-narrative.json");

pub(crate) fn matches_kit(front: &str, kit: &Kit) -> bool {
    yaml_text(front, "x-vivarium-kit").is_some_and(|id| id.trim() == kit.id)
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct PreparationConfig {
    pub(crate) plan_level: String,
    pub(crate) plan_label: String,
    pub(crate) practice_guide: String,
    /// The heading of the guide whose first paragraph says what the author practises now.
    pub(crate) practice_now: String,
    /// The author's log of what they practised, in the same folder of the author space.
    pub(crate) practice_log: String,
    /// The title of that log, for the close's entries and for a new log.
    pub(crate) practice_log_title: String,
    /// What a new guide holds when the author asks for one.
    pub(crate) practice_seed: String,
    pub(crate) relationship_members: String,
    pub(crate) relationship_label: String,
    pub(crate) knowledge: String,
    pub(crate) knowledge_columns: Vec<String>,
    pub(crate) unaware: String,
}

/// How the publish dialog words the facts a part establishes, as the kit writes them.
#[derive(Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct PublishFacts {
    /// A root known by someone since the part; `{who}` and `{what}` are the two roots' names.
    pub(crate) known_by: String,
    /// A root that names the part as its source; `{name}` is the root's name.
    pub(crate) sourced: String,
}

/// How the kit tells the story's own time and what it leaves open: the types of the events and of the
/// threads, the keys that hold the author's words and their arranged order, and the words of time.
#[derive(Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct StoryConfig {
    pub(crate) event_type: String,
    pub(crate) thread_type: String,
    /// The key of the author's words for when an event happens.
    pub(crate) when: String,
    /// The key of the order the author arranged for an event whose words do not place it.
    pub(crate) arranged: String,
    /// The key of a thread's state.
    pub(crate) thread_state: String,
    /// The keys of what a thread opens and of how it should close.
    pub(crate) thread_opened: String,
    pub(crate) thread_closes: String,
    pub(crate) states: ThreadStates,
    time: TimeWords,
}

/// The words that say a thread is closed or given up; any other state is open.
#[derive(Clone, Deserialize)]
pub(crate) struct ThreadStates {
    pub(crate) closed: Vec<String>,
    pub(crate) abandoned: Vec<String>,
}

#[derive(Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
struct TimeWords {
    years: Vec<String>,
    months: Vec<String>,
    weeks: Vec<String>,
    days: Vec<String>,
    seasons: Vec<Vec<String>>,
    day_parts: Vec<Vec<String>>,
    numbers: std::collections::BTreeMap<String, u32>,
    fillers: Vec<String>,
}

impl StoryConfig {
    pub(crate) fn vocabulary(&self) -> StoryVocabulary {
        let time = self.time.clone();
        StoryVocabulary {
            years: time.years,
            months: time.months,
            weeks: time.weeks,
            days: time.days,
            seasons: time.seasons,
            day_parts: time.day_parts,
            numbers: time.numbers.into_iter().collect(),
            fillers: time.fillers,
        }
    }
}

/// How the kit keeps what the author decided about the plot: the type of those roots and the keys of
/// their fields, so that nothing in the code names a field of fiction.
#[derive(Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct DecisionsConfig {
    pub(crate) decision_type: String,
    pub(crate) decided_on: String,
    pub(crate) decided_by: String,
    /// The key of what was decided and of what it replaces.
    pub(crate) decision: String,
    pub(crate) replaces: String,
    /// The key of the list of phrases that told the replaced version.
    pub(crate) retired_phrases: String,
    /// The key of the state, and the words that say the decision itself was retired.
    pub(crate) state: String,
    pub(crate) retired_states: Vec<String>,
}

pub(crate) fn decisions(kit: &Kit) -> Option<DecisionsConfig> {
    let file: KitFile = serde_json::from_str(LONG_FORM_NARRATIVE).ok()?;
    (file.id == kit.id).then_some(file.decisions).flatten()
}

pub(crate) fn story(kit: &Kit) -> Option<StoryConfig> {
    let file: KitFile = serde_json::from_str(LONG_FORM_NARRATIVE).ok()?;
    (file.id == kit.id).then_some(file.story).flatten()
}

/// How the kit writes scenes: the scene break it gives a part and the kinds of scene it names.
#[derive(Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ScenesConfig {
    /// The line that breaks a scene, as the kit's writing writes it.
    #[serde(rename = "break")]
    pub(crate) break_line: String,
    /// The kinds of scene the author can say a scene is.
    #[serde(default)]
    pub(crate) kinds: Vec<crate::scenes::SceneKind>,
    /// How scenes say where they sit in time.
    #[serde(default)]
    pub(crate) timeline: SceneTimeline,
    /// How the kit's writing marks dialogue.
    #[serde(default)]
    pub(crate) dialogue: SceneDialogue,
}

impl Default for ScenesConfig {
    fn default() -> Self {
        Self {
            break_line: "* * *".to_owned(),
            kinds: Vec::new(),
            timeline: SceneTimeline::default(),
            dialogue: SceneDialogue::default(),
        }
    }
}

/// What the kit says about the time of scenes: the level that covers a span of days, where the work
/// and the episode say it, and the phrases that announce a scene comes after or looks back.
#[derive(Clone, Default, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub(crate) struct SceneTimeline {
    /// The level whose files say where they start, and which the work gives a span of days.
    pub(crate) span_level: String,
    /// The key of the work's index that says how many days one such level covers.
    pub(crate) span_days_key: String,
    /// The key of the span level's file that says where it starts.
    pub(crate) starts_key: String,
    pub(crate) after_cues: Vec<String>,
    pub(crate) before_cues: Vec<String>,
    pub(crate) retrospective_kinds: Vec<String>,
    pub(crate) cue_chars: usize,
}

/// The dashes, speech verbs and addressee words of the kit's dialogue.
#[derive(Clone, Default, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub(crate) struct SceneDialogue {
    pub(crate) dashes: Vec<String>,
    pub(crate) speech_verbs: Vec<String>,
    pub(crate) addressee: Vec<String>,
}

/// The scene break and the scene kinds of a kit; a kit that says nothing uses `* * *` and no kinds.
pub(crate) fn scenes(kit: &Kit) -> ScenesConfig {
    serde_json::from_str::<KitFile>(LONG_FORM_NARRATIVE)
        .ok()
        .filter(|file| file.id == kit.id)
        .and_then(|file| file.scenes)
        .unwrap_or_default()
}

/// What the kit says about the function of the characters: which root types are characters and arcs,
/// the key where an arc says where it is announced, and how many parts of nothing are worth a warning.
#[derive(Clone, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub(crate) struct FunctionsConfig {
    /// The root types whose roots are characters.
    pub(crate) character_types: Vec<String>,
    /// The root type of an arc.
    pub(crate) arc_type: String,
    /// The key of an arc that says where it is announced.
    pub(crate) announced: String,
    /// How many consecutive parts a character appears in and moves nothing before it is worth saying.
    pub(crate) quiet_parts: usize,
    /// How many parts an announced arc may go without advancing before it is worth saying.
    pub(crate) stalled_parts: usize,
}

impl Default for FunctionsConfig {
    fn default() -> Self {
        Self {
            character_types: Vec::new(),
            arc_type: String::new(),
            announced: "x-vivarium-announced".to_owned(),
            quiet_parts: 3,
            stalled_parts: 3,
        }
    }
}

/// The kit's words about character function; a kit that says nothing has no characters to follow.
pub(crate) fn functions(kit: &Kit) -> FunctionsConfig {
    serde_json::from_str::<KitFile>(LONG_FORM_NARRATIVE)
        .ok()
        .filter(|file| file.id == kit.id)
        .and_then(|file| file.functions)
        .unwrap_or_default()
}

pub(crate) fn publish_facts(kit: &Kit) -> Option<PublishFacts> {
    let file: KitFile = serde_json::from_str(LONG_FORM_NARRATIVE).ok()?;
    (file.id == kit.id).then_some(file.publish_facts)
}

pub(crate) fn preparation(kit: &Kit) -> Option<PreparationConfig> {
    let file: KitFile = serde_json::from_str(LONG_FORM_NARRATIVE).ok()?;
    (file.id == kit.id).then_some(file.preparation)
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct KitFile {
    description: String,
    introduction: String,
    opening_question: String,
    default_form: String,
    forms: Vec<FormFile>,
    id: String,
    name: String,
    levels: Vec<LevelFile>,
    publishable_level: Option<String>,
    root_types: Vec<RootType>,
    preparation: PreparationConfig,
    #[serde(default)]
    publish_facts: PublishFacts,
    story: Option<StoryConfig>,
    #[serde(default)]
    scenes: Option<ScenesConfig>,
    decisions: Option<DecisionsConfig>,
    #[serde(default)]
    functions: Option<FunctionsConfig>,
    review_lenses: Vec<ReviewCriterion>,
    voice: VoiceKind,
    #[serde(default)]
    bring_in: BringInFile,
}

/// How the kit recognizes the author's existing folder, as the kit file writes it.
#[derive(Default, Deserialize)]
#[serde(rename_all = "camelCase", default)]
struct BringInFile {
    opening_words: Vec<OpeningFile>,
    where_we_are: Vec<String>,
    status_columns: Vec<String>,
    chapter_columns: Vec<String>,
    published_words: Vec<String>,
    guide_words: Vec<String>,
    note_labels: Vec<String>,
    bible_hints: Vec<HintFile>,
    graph_types: Vec<GraphFile>,
    voice_words: Vec<String>,
    practice_guide_words: Vec<String>,
    learnings_words: Vec<String>,
    scene_kinds: Vec<String>,
    practice_now_sections: Vec<String>,
    root_folders: Vec<FolderFile>,
    retired: RetiredFile,
}

#[derive(Default, Deserialize)]
#[serde(rename_all = "camelCase", default)]
struct RetiredFile {
    files: Vec<String>,
    phrase_keys: Vec<String>,
    reason_keys: Vec<String>,
    since_keys: Vec<String>,
    now_keys: Vec<String>,
}

#[derive(Deserialize)]
struct OpeningFile {
    word: String,
    level: String,
    file: String,
}

#[derive(Deserialize)]
struct HintFile {
    words: Vec<String>,
    kind: String,
}

#[derive(Deserialize)]
struct GraphFile {
    words: Vec<String>,
    root: Option<String>,
}

#[derive(Deserialize)]
struct FolderFile {
    #[serde(rename = "type")]
    kind: String,
    folder: String,
}

impl From<RetiredFile> for RetiredWords {
    fn from(file: RetiredFile) -> Self {
        RetiredWords {
            files: file.files,
            phrase_keys: file.phrase_keys,
            reason_keys: file.reason_keys,
            since_keys: file.since_keys,
            now_keys: file.now_keys,
        }
    }
}

impl From<BringInFile> for BringIn {
    fn from(file: BringInFile) -> Self {
        BringIn {
            opening_words: file
                .opening_words
                .into_iter()
                .map(|opening| OpeningWord {
                    word: opening.word,
                    level: opening.level,
                    file: opening.file,
                })
                .collect(),
            where_we_are: file.where_we_are,
            status_columns: file.status_columns,
            chapter_columns: file.chapter_columns,
            published_words: file.published_words,
            guide_words: file.guide_words,
            note_labels: file.note_labels,
            bible_hints: file
                .bible_hints
                .into_iter()
                .map(|hint| BibleHint {
                    words: hint.words,
                    kind: hint.kind,
                })
                .collect(),
            graph_types: file
                .graph_types
                .into_iter()
                .map(|graph| GraphType {
                    words: graph.words,
                    root: graph.root,
                })
                .collect(),
            voice_words: file.voice_words,
            practice_guide_words: file.practice_guide_words,
            learnings_words: file.learnings_words,
            scene_kinds: file.scene_kinds,
            practice_now_sections: file.practice_now_sections,
            root_folders: file
                .root_folders
                .into_iter()
                .map(|folder| (folder.kind, folder.folder))
                .collect(),
            retired: file.retired.into(),
            ..BringIn::default()
        }
    }
}

/// The kind of writing a kit's works are, which names the files of the author's voice for it.
#[derive(Clone, Deserialize)]
pub(crate) struct VoiceKind {
    pub(crate) id: String,
    pub(crate) name: String,
}

pub(crate) struct KitData {
    pub(crate) kit: Kit,
    pub(crate) root_types: Vec<RootType>,
    pub(crate) review_lenses: Vec<ReviewCriterion>,
    pub(crate) voice: VoiceKind,
}

#[derive(Clone, Deserialize)]
pub(crate) struct ReviewCriterion {
    #[serde(flatten)]
    pub(crate) lens: ReviewLens,
    pub(crate) labels: Vec<CommentLabel>,
    pub(crate) criteria: String,
    /// The lens is offered only while the author has «Pulir mi voz» on.
    #[serde(default, rename = "needsPolish")]
    pub(crate) needs_polish: bool,
}

#[derive(Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
struct FormFile {
    #[serde(flatten)]
    choice: crate::WorkForm,
    first_level: String,
    publishes_branches: bool,
}

#[derive(Deserialize)]
struct LevelFile {
    id: String,
    label: String,
    noun: String,
    plural: String,
    gender: GenderFile,
    numerals: NumeralsFile,
    compact_label: Option<String>,
}

#[derive(Deserialize)]
#[serde(rename_all = "kebab-case")]
enum GenderFile {
    Masculine,
    Feminine,
}

#[derive(Deserialize)]
#[serde(rename_all = "kebab-case")]
enum NumeralsFile {
    Arabic,
    RomanParenthesized,
}

pub(crate) fn new_tree_choice() -> Result<crate::KitChoice, EngineError> {
    let file = kit_file()?;
    Ok(crate::KitChoice {
        id: file.id,
        name: file.name,
        description: file.description,
        introduction: file.introduction,
        opening_question: file.opening_question,
        default_form: file.default_form,
        forms: file.forms.into_iter().map(|form| form.choice).collect(),
    })
}

pub(crate) fn for_work<'a>(kit: &'a Kit, work: &Path) -> Cow<'a, Kit> {
    let source = fs::read_to_string(work.join("index.md")).ok();
    let form = source
        .as_deref()
        .and_then(|source| yaml_text(split(source).front, "x-vivarium-form"));
    form.map_or(Cow::Borrowed(kit), |form| for_form(kit, &form))
}

fn forms() -> &'static [FormFile] {
    static FORMS: OnceLock<Vec<FormFile>> = OnceLock::new();
    FORMS.get_or_init(|| kit_file().map(|file| file.forms).unwrap_or_default())
}

pub(crate) fn form_name(id: &str) -> Option<String> {
    forms()
        .iter()
        .find(|form| form.choice.id == id)
        .map(|form| form.choice.label.clone())
}

pub(crate) fn for_form<'a>(kit: &'a Kit, form: &str) -> Cow<'a, Kit> {
    let choices = forms();
    let Some(choice) = choices.iter().find(|choice| choice.choice.id == form) else {
        return Cow::Borrowed(kit);
    };
    let Some(first) = kit
        .levels
        .iter()
        .position(|level| level.id == choice.first_level)
    else {
        return Cow::Borrowed(kit);
    };
    if first == 0 && choice.publishes_branches {
        return Cow::Borrowed(kit);
    }
    let mut shaped = kit.clone();
    shaped.levels.drain(..first);
    if !choice.publishes_branches {
        shaped.publishable_level = None;
    }
    Cow::Owned(shaped)
}

fn kit_file() -> Result<KitFile, EngineError> {
    serde_json::from_str(LONG_FORM_NARRATIVE)
        .map_err(|error| EngineError::Invalid(format!("the kit file: {error}")))
}

/// The kit every work uses in this version: «Narrativa larga», the long-form narrative kit.
pub(crate) fn default_kit() -> Result<KitData, EngineError> {
    let file = kit_file()?;
    let kit = Kit {
        id: file.id,
        name: file.name,
        levels: file.levels.into_iter().map(level).collect(),
        publishable_level: file.publishable_level,
        bring_in: BringIn {
            voice_kind: file.voice.id.clone(),
            voice_name: file.voice.name.clone(),
            practice_path: file.preparation.practice_guide.clone(),
            practice_now: file.preparation.practice_now.clone(),
            practice_seed: file.preparation.practice_seed.clone(),
            ..file.bring_in.into()
        },
    };
    Ok(KitData {
        kit,
        root_types: file.root_types,
        review_lenses: file.review_lenses,
        voice: file.voice,
    })
}

fn level(file: LevelFile) -> Level {
    Level {
        id: file.id,
        label: file.label,
        noun: file.noun,
        plural: file.plural,
        gender: match file.gender {
            GenderFile::Masculine => Gender::Masculine,
            GenderFile::Feminine => Gender::Feminine,
        },
        compact_label: file.compact_label,
        numerals: match file.numerals {
            NumeralsFile::Arabic => Numerals::Arabic,
            NumeralsFile::RomanParenthesized => Numerals::RomanParenthesized,
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_work_selects_its_kit_through_yaml_scalar_syntax() -> Result<(), EngineError> {
        let KitData { kit, .. } = default_kit()?;
        for value in [
            "long-form-narrative",
            "'long-form-narrative'",
            "\"long-form-\\\n  narrative\"",
            ">-\n  long-form-narrative",
            "|\n  long-form-narrative",
            "!!str long-form-narrative",
        ] {
            let front = format!("---\nx-vivarium-kit: {value}\n---\n");
            assert!(matches_kit(&front, &kit), "{value}");
        }
        Ok(())
    }
}
