//! The kits Vivarium knows, as data. A kit is not code: the engine reads the words and the levels
//! from a file and the rest of the app asks it.

use std::{borrow::Cow, fs, path::Path, sync::OnceLock};

use serde::Deserialize;
use vivarium_core::{
    BibleHint, BringIn, DateWords, Gender, GoesOut, GraphType, Kit, LegacyMark, NodeType,
    Numbering, NumberingMode, Numerals, RetiredWords, StoryVocabulary, split, yaml_text,
};
use vivarium_core::{StoryClock, read_date};

use crate::comments::CommentLabel;
use crate::error::EngineError;
use crate::payload::{ReviewLens, ReviewReading, RootType};

/// The kits Vivarium ships, as data: the first is the one a work without a kit is read as.
const KIT_SOURCES: [&str; 4] = [
    include_str!("../kits/long-form-narrative.json"),
    include_str!("../kits/poetry.json"),
    include_str!("../kits/short-prose.json"),
    include_str!("../kits/free.json"),
];

pub(crate) fn matches_kit(front: &str, kit: &Kit) -> bool {
    yaml_text(front, "x-vivarium-kit").is_some_and(|id| id.trim() == kit.id)
}

/// How a kit prepares a part and keeps the author's practice. Only the practice is every kit's: what a
/// kit has no use for (a plan, relationships, who knows what) is left out of its file and reads empty.
#[derive(Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct PreparationConfig {
    #[serde(default)]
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
    #[serde(default)]
    pub(crate) relationship_members: String,
    #[serde(default)]
    pub(crate) relationship_label: String,
    #[serde(default)]
    pub(crate) knowledge: String,
    #[serde(default)]
    pub(crate) unaware: String,
}

/// How the publish dialog words the facts a part establishes, as the kit writes them.
#[derive(Clone, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct PublishFacts {
    /// A root known by someone since the part; `{who}` and `{what}` are the two roots' names.
    pub(crate) known_by: String,
    /// A root that names the part as its source; `{name}` is the root's name.
    pub(crate) sourced: String,
    /// Someone who suspects a root since the part; `{who}` and `{what}` as in `known_by`.
    #[serde(default)]
    pub(crate) suspects: String,
}

/// How the kit keeps what the author adds to a root from the text, and what «Quién sabe qué» is read from.
#[derive(Clone, Default, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub(crate) struct AdditionsConfig {
    /// The word after a footnote of something that comes from a part that is not published.
    pub(crate) draft_note: String,
    /// The words after a footnote of something the AI proposed and the author accepted.
    pub(crate) ai_note: String,
    /// The heading the quotations are kept under.
    pub(crate) quotes_heading: String,
    /// What the offer to note that someone learns a thing is called, for a type that keeps who knows it.
    pub(crate) learns_label: String,
    /// What the offer to note a scene of the two is called, for a type that relates two roots.
    pub(crate) together_label: String,
    /// The types whose roots can know things: the columns of who knows what.
    pub(crate) knower_types: Vec<String>,
    /// The fields that hold one value: keeping another asks which one stays.
    pub(crate) single_fields: Vec<String>,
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
    /// The words a date that need not be a day is written with (E162).
    #[serde(default)]
    dates: DatesFile,
}

#[derive(Clone, Default, Deserialize)]
#[serde(rename_all = "camelCase", default)]
struct DatesFile {
    about: Vec<String>,
    from: Vec<String>,
    to: Vec<String>,
    century: Vec<String>,
    before_era: Vec<String>,
    in_era: Vec<String>,
    fillers: Vec<String>,
    /// How a year before the era is written back, «a. C.».
    era_label: String,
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
    /// The words a date is read with; the months are the kit's.
    pub(crate) fn date_words(&self, months: &[String]) -> DateWords {
        let dates = self.dates.clone();
        DateWords {
            months: months.to_vec(),
            about: dates.about,
            from: dates.from,
            to: dates.to,
            century: dates.century,
            before_era: dates.before_era,
            in_era: dates.in_era,
            fillers: dates.fillers,
        }
    }

    pub(crate) fn era_label(&self) -> &str {
        &self.dates.era_label
    }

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
    /// How the notebook that holds the decisions keeps its entries.
    #[serde(skip)]
    pub(crate) notebook: NotebookConfig,
}

pub(crate) fn decisions(kit: &Kit) -> Option<DecisionsConfig> {
    let file = file_of(kit)?;
    let mut config = file.decisions.clone()?;
    config.notebook = file.notebook.clone().unwrap_or_default();
    Some(config)
}

/// How the kit keeps the work's notebook: the keys every entry shares and the kinds it adds to the two
/// every work has, decisions and revisions.
#[derive(Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct NotebookConfig {
    /// The key of the day an entry is about.
    pub(crate) date: String,
    /// The key of the branch an entry is about.
    pub(crate) about: String,
    /// The key of where an entry came from, when it was brought in from somewhere.
    #[serde(default = "default_origin")]
    pub(crate) origin: String,
    /// The key of who an entry about what somebody knows is about.
    #[serde(default = "default_who")]
    pub(crate) who: String,
    /// The key of until when what such an entry says holds.
    #[serde(default = "default_until")]
    pub(crate) until: String,
    /// The labels a brought-in entry says them with in its text, as «Quién» and «Hasta» (read when the keys are missing).
    #[serde(default)]
    pub(crate) told: ToldLabels,
    /// The kinds the kit adds.
    pub(crate) kinds: Vec<NotebookKindFile>,
}

/// A kind of notebook entry a kit adds.
#[derive(Clone, Deserialize)]
pub(crate) struct NotebookKindFile {
    pub(crate) id: String,
    /// The OKF type of its entries.
    #[serde(rename = "type")]
    pub(crate) type_id: String,
    /// The folder under `notebook/`.
    pub(crate) folder: String,
    /// The name of the section, in the author's language.
    pub(crate) label: String,
    /// What the section keeps, in a line.
    pub(crate) hint: String,
    /// Whether the section also shows the roots that declare who knows what, which stay where they are.
    #[serde(default)]
    pub(crate) ledger: bool,
    /// Whether the kind is kept in the roots' own view, not in the notebook: its old entries show there.
    #[serde(default, rename = "inRoots")]
    pub(crate) in_roots: bool,
}

fn default_origin() -> String {
    "x-vivarium-origin".to_owned()
}

fn default_who() -> String {
    "x-vivarium-who".to_owned()
}

fn default_until() -> String {
    "x-vivarium-until".to_owned()
}

/// The words a brought-in entry names who and until when with, in bold at the start of a line of its text.
#[derive(Clone, Deserialize)]
pub(crate) struct ToldLabels {
    pub(crate) who: String,
    pub(crate) until: String,
}

impl Default for ToldLabels {
    fn default() -> Self {
        Self {
            who: "Quién".to_owned(),
            until: "Hasta".to_owned(),
        }
    }
}

impl Default for NotebookConfig {
    fn default() -> Self {
        Self {
            date: "x-vivarium-date".to_owned(),
            about: "x-vivarium-about".to_owned(),
            origin: default_origin(),
            who: default_who(),
            until: default_until(),
            told: ToldLabels::default(),
            kinds: Vec::new(),
        }
    }
}

/// The kit's words about the story's own time, when it tells one.
/// The words the views of the work's documents read (P19), as the kit file writes them. A kit without them
/// recognises nothing, and every block of its documents is a note.
#[derive(Clone, Default, Deserialize)]
#[serde(rename_all = "camelCase", default)]
struct ViewsFile {
    decided: Vec<String>,
    proposed: Vec<String>,
    kept_for_end: Vec<String>,
    joiners: Vec<String>,
    by: Vec<String>,
    on: Vec<String>,
    of: String,
    zeed: ZeedViewFile,
    tone: ToneViewFile,
    guide: GuideViewFile,
    outline: OutlineViewFile,
}

/// The words the Escaleta's own paragraphs are read with.
#[derive(Clone, Default, Deserialize)]
#[serde(default)]
struct OutlineViewFile {
    turning: Vec<String>,
    threads: Vec<String>,
    marks: Vec<String>,
    weekdays: Vec<String>,
}

/// The Tono's words: its dials, its examples, its two lists and the checks a «nunca» rule may name.
#[derive(Clone, Default, Deserialize)]
#[serde(default)]
struct ToneViewFile {
    dials: Vec<DialFile>,
    example: Vec<String>,
    yes: Vec<String>,
    never: Vec<String>,
    quoted: Vec<String>,
    checks: ChecksFile,
}

#[derive(Clone, Default, Deserialize)]
#[serde(default)]
struct DialFile {
    name: String,
    low: String,
    high: String,
}

/// The words that name each deterministic check of Revisar, by the check.
#[derive(Clone, Default, Deserialize)]
#[serde(default, rename_all = "camelCase")]
struct ChecksFile {
    dash: Vec<String>,
    quotes: Vec<String>,
    opening: Vec<String>,
    dots: Vec<String>,
    space: Vec<String>,
    mean_sentence: Vec<String>,
    comparison: Vec<String>,
    chained: Vec<String>,
}

impl ChecksFile {
    fn rules(self) -> Vec<(vivarium_core::NeverRule, Vec<String>)> {
        use vivarium_core::NeverRule;
        vec![
            (NeverRule::Dash, self.dash),
            (NeverRule::Quotes, self.quotes),
            (NeverRule::Opening, self.opening),
            (NeverRule::Dots, self.dots),
            (NeverRule::Space, self.space),
            (NeverRule::MeanSentence, self.mean_sentence),
            (NeverRule::Comparison, self.comparison),
            (NeverRule::Chained, self.chained),
        ]
    }
}

/// The practice guide's words.
#[derive(Clone, Default, Deserialize)]
#[serde(default)]
struct GuideViewFile {
    now: Vec<String>,
    since: Vec<String>,
    not: Vec<String>,
    so: Vec<String>,
    settled: Vec<String>,
    have: Vec<String>,
    before: Vec<String>,
    from: String,
    to: String,
}

#[derive(Clone, Default, Deserialize)]
#[serde(default)]
struct ZeedViewFile {
    title: Vec<String>,
    premise: Vec<String>,
    question: Vec<String>,
    answered: Vec<String>,
    wants: Vec<String>,
    fears: Vec<String>,
    swap: Vec<String>,
    audience: Vec<String>,
}

/// The words the views of a kit's documents read, with the kit's months.
pub(crate) fn view_words(kit: &Kit) -> vivarium_core::ViewWords {
    let views = file_of(kit)
        .map(|file| file.views.clone())
        .unwrap_or_default();
    let zeed = views.zeed;
    vivarium_core::ViewWords {
        decided: views.decided,
        proposed: views.proposed,
        kept_for_end: views.kept_for_end,
        joiners: views.joiners,
        by: views.by,
        on: views.on,
        of: views.of,
        months: kit.bring_in.retired.months.clone(),
        zeed: vivarium_core::ZeedWords {
            title: zeed.title,
            premise: zeed.premise,
            question: zeed.question,
            answered: zeed.answered,
            wants: zeed.wants,
            fears: zeed.fears,
            swap: zeed.swap,
            audience: zeed.audience,
        },
        outline: vivarium_core::OutlineWords {
            turning: views.outline.turning,
            threads: views.outline.threads,
            marks: views.outline.marks,
            weekdays: views.outline.weekdays,
        },
        tone: tone_words(views.tone),
        guide: guide_words(views.guide),
    }
}

fn tone_words(tone: ToneViewFile) -> vivarium_core::ToneWords {
    vivarium_core::ToneWords {
        dials: tone
            .dials
            .into_iter()
            .map(|dial| vivarium_core::DialWords {
                name: dial.name,
                low: dial.low,
                high: dial.high,
            })
            .collect(),
        example: tone.example,
        yes: tone.yes,
        never: tone.never,
        quoted: tone.quoted,
        checks: tone.checks.rules(),
    }
}

fn guide_words(guide: GuideViewFile) -> vivarium_core::GuideWords {
    vivarium_core::GuideWords {
        now: guide.now,
        since: guide.since,
        not: guide.not,
        so: guide.so,
        settled: guide.settled,
        have: guide.have,
        before: guide.before,
        from: guide.from,
        to: guide.to,
    }
}

/// What a kit's outline is, as the kit file writes it (P19, «La escaleta en cada especie»): its name, the types its
/// views stand on (the stations of the Recorrido, the groups under them, the eve and the unit), the axis the stations
/// follow, the root types its lines are, its three state words and the words its reading rules are headed with.
#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct OutlineConfig {
    pub(crate) name: String,
    #[serde(default)]
    pub(crate) help: String,
    pub(crate) stations: String,
    #[serde(default)]
    pub(crate) groups: Option<String>,
    #[serde(default)]
    pub(crate) eve: Option<String>,
    #[serde(default)]
    pub(crate) eve_hint: Option<String>,
    pub(crate) unit: String,
    pub(crate) axis: OutlineAxis,
    #[serde(default)]
    pub(crate) axis_hint: String,
    #[serde(default)]
    pub(crate) lines: String,
    #[serde(default)]
    pub(crate) line_types: Vec<String>,
    pub(crate) states: [String; 3],
    #[serde(default)]
    pub(crate) rules: Vec<String>,
}

/// What orders the stations of the Recorrido, left to right.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub(crate) enum OutlineAxis {
    /// The story's own days, when every station says them.
    StoryDate,
    /// The order the work is read in.
    ReadingOrder,
    /// The pages, which follow the reading order.
    Pages,
}

/// The kit's outline as the work's form shapes it: the form's own values over the kit's. None when the kit has no
/// outline or its file does not read as one.
pub(crate) fn outline(kit: &Kit, form: Option<&str>) -> Option<OutlineConfig> {
    let mut base = file_of(kit)?.outline.clone()?;
    let shaped = form
        .and_then(|form| base.get("forms")?.get(form).cloned())
        .and_then(|value| value.as_object().cloned());
    if let (Some(object), Some(shaped)) = (base.as_object_mut(), shaped) {
        object.remove("forms");
        for (key, value) in shaped {
            object.insert(key, value);
        }
    }
    let mut outline: OutlineConfig = serde_json::from_value(base).ok()?;
    // A work whose levels are not the ones the kit's outline is drawn with gets its own.
    if kit.id == crate::species_kit::FREE_KIT || !reachable(kit, &outline.stations) {
        divided(&mut outline, kit);
    }
    Some(outline)
}

/// Whether a branch of this type can be reached from the ones the work starts with.
fn reachable(kit: &Kit, wanted: &str) -> bool {
    let mut seen: Vec<&String> = kit.top_types.iter().collect();
    let mut at = 0;
    while let Some(id) = seen.get(at).copied() {
        let children = kit.node_type(id).map_or(&[][..], |kind| &kind.children);
        for child in children {
            if !seen.contains(&child) {
                seen.push(child);
            }
        }
        at += 1;
    }
    seen.iter().any(|id| *id == wanted)
}

/// A free work's outline has its own levels: the outer one are its stations, the inner its units.
fn divided(outline: &mut OutlineConfig, kit: &Kit) {
    let Some(first) = kit.top_types.first() else {
        return;
    };
    outline.stations.clone_from(first);
    let mut unit = first;
    let mut seen = vec![first];
    while let Some(child) = kit.node_type(unit).and_then(|kind| kind.children.first()) {
        if seen.contains(&child) {
            break;
        }
        seen.push(child);
        unit = child;
    }
    outline.unit.clone_from(unit);
}

/// The form the work's `index.md` names, when it names one.
pub(crate) fn work_form(work: &Path) -> Option<String> {
    let source = fs::read_to_string(work.join("index.md")).ok()?;
    yaml_text(split(&source).front, "x-vivarium-form").map(|form| form.trim().to_owned())
}

pub(crate) fn story(kit: &Kit) -> Option<StoryConfig> {
    file_of(kit)?.story.clone()
}

/// The calendar a kit reads moments with, and its months: its own, or the default kit's when it
/// has none.
pub(crate) fn calendar(kit: &Kit) -> Option<(StoryConfig, Vec<String>)> {
    let own = story(kit).map(|config| (config, kit.bring_in.retired.months.clone()));
    own.or_else(|| {
        let base = &default_kit().ok()?.kit;
        Some((story(base)?, base.bring_in.retired.months.clone()))
    })
}

/// Whether the words say a moment Vivarium understands, as «Se entiende» reads it. A kit with no
/// calendar of its own reads them as the default one does.
pub(crate) fn date_reader(kit: &Kit) -> impl Fn(&str) -> bool {
    let reader = calendar(kit).map(|(config, months)| {
        let clock = StoryClock::new(&config.vocabulary());
        (clock, config.date_words(&months))
    });
    move |text| {
        reader.as_ref().is_some_and(|(clock, words)| {
            clock.parse(text).is_some() || read_date(text, words).is_some()
        })
    }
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
    file_of(kit)
        .and_then(|file| file.scenes.clone())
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
    file_of(kit)
        .and_then(|file| file.functions.clone())
        .unwrap_or_default()
}

/// How the kit words the facts a part establishes, when it keeps any.
pub(crate) fn additions(kit: &Kit) -> AdditionsConfig {
    file_of(kit)
        .map(|file| file.additions.clone())
        .unwrap_or_default()
}

pub(crate) fn publish_facts(kit: &Kit) -> Option<PublishFacts> {
    file_of(kit)?.publish_facts.clone()
}

/// «Plan del episodio»: what the plan a node of this type holds is called.
pub(crate) fn plan_label(kind: &NodeType) -> String {
    let article = match kind.gender {
        Gender::Masculine => "del",
        Gender::Feminine => "de la",
    };
    format!("Plan {article} {}", kind.noun)
}

/// What «Dónde estamos» calls the run of the work's plans, when the kit names it: «La temporada».
pub(crate) fn whole_name(kit: &Kit) -> Option<String> {
    file_of(kit)?.whole.clone()
}

/// What the menu that inserts a block says in a branch, when the kit says it.
pub(crate) fn insert_words(kit: &Kit) -> Option<crate::payload::InsertWords> {
    file_of(kit)?.insert.clone()
}

/// The same, with what the work itself says a hyphen does.
pub(crate) fn work_insert_words(kit: &Kit, work: &Path) -> Option<crate::payload::InsertWords> {
    let mut words = insert_words(kit)?;
    if let Some(dash) = species_word(work, "x-vivarium-dash") {
        words.dash = dash == "dialogue";
    }
    Some(words)
}

/// Whether the work writes dialogue, a hyphen being its dash: what is told about dialogue is told only then.
pub(crate) fn talks(kit: &Kit, work: &Path) -> bool {
    work_insert_words(kit, work).is_none_or(|words| words.dash)
}

pub(crate) fn preparation(kit: &Kit) -> Option<PreparationConfig> {
    Some(file_of(kit)?.preparation.clone())
}

#[derive(Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
struct KitFile {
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
    insert: Option<crate::payload::InsertWords>,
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

/// How the kit recognizes the author's existing folder, as the kit file writes it.
#[derive(Clone, Default, Deserialize)]
#[serde(rename_all = "camelCase", default)]
struct BringInFile {
    where_we_are: Vec<String>,
    status_columns: Vec<String>,
    chapter_columns: Vec<String>,
    published_words: Vec<String>,
    approved_words: Vec<String>,
    scheduled_words: Vec<String>,
    part_columns: Vec<String>,
    date_columns: Vec<String>,
    point_of_view_columns: Vec<String>,
    document_sections: Vec<String>,
    proposal_words: Vec<String>,
    proposal_state: String,
    knowledge_sections: Vec<String>,
    known_columns: Vec<String>,
    unknown_columns: Vec<String>,
    decided_sections: Vec<String>,
    guide_words: Vec<String>,
    note_labels: Vec<String>,
    bible_hints: Vec<HintFile>,
    graph_types: Vec<GraphFile>,
    voice_words: Vec<String>,
    practice_guide_words: Vec<String>,
    learnings_words: Vec<String>,
    scene_kinds: Vec<String>,
    practice_now_sections: Vec<String>,
    practice_next_columns: Vec<String>,
    practice_noted: String,
    root_folders: Vec<FolderFile>,
    retired: RetiredFile,
    link_labels: Vec<LinkLabelFile>,
}

#[derive(Clone, Default, Deserialize)]
#[serde(rename_all = "camelCase", default)]
struct RetiredFile {
    files: Vec<String>,
    phrase_keys: Vec<String>,
    reason_keys: Vec<String>,
    since_keys: Vec<String>,
    who_keys: Vec<String>,
    until_keys: Vec<String>,
    now_keys: Vec<String>,
    kind_keys: Vec<String>,
    kind_labels: Vec<KindFile>,
    kind_hints: Vec<KindFile>,
    default_kind: String,
    months: Vec<String>,
}

#[derive(Clone, Deserialize)]
struct LinkLabelFile {
    keys: Vec<String>,
    label: String,
}

impl From<HintFile> for BibleHint {
    fn from(hint: HintFile) -> Self {
        Self {
            words: hint.words,
            kind: hint.kind,
        }
    }
}

impl From<GraphFile> for GraphType {
    fn from(graph: GraphFile) -> Self {
        Self {
            words: graph.words,
            root: graph.root,
        }
    }
}

impl From<LinkLabelFile> for vivarium_core::LinkLabel {
    fn from(link: LinkLabelFile) -> Self {
        Self {
            keys: link.keys,
            label: link.label,
        }
    }
}

#[derive(Clone, Deserialize)]
struct KindFile {
    kind: String,
    words: Vec<String>,
}

#[derive(Clone, Deserialize)]
struct HintFile {
    words: Vec<String>,
    kind: String,
}

#[derive(Clone, Deserialize)]
struct GraphFile {
    words: Vec<String>,
    root: Option<String>,
}

#[derive(Clone, Deserialize)]
struct FolderFile {
    #[serde(rename = "type")]
    kind: String,
    folder: String,
}

fn kind_words(file: KindFile) -> vivarium_core::KindWords {
    vivarium_core::KindWords {
        kind: file.kind,
        words: file.words,
    }
}

impl From<RetiredFile> for RetiredWords {
    fn from(file: RetiredFile) -> Self {
        RetiredWords {
            files: file.files,
            phrase_keys: file.phrase_keys,
            reason_keys: file.reason_keys,
            since_keys: file.since_keys,
            who_keys: file.who_keys,
            until_keys: file.until_keys,
            now_keys: file.now_keys,
            kind_keys: file.kind_keys,
            kind_labels: file.kind_labels.into_iter().map(kind_words).collect(),
            kind_hints: file.kind_hints.into_iter().map(kind_words).collect(),
            default_kind: file.default_kind,
            months: file.months,
        }
    }
}

impl From<BringInFile> for BringIn {
    fn from(file: BringInFile) -> Self {
        BringIn {
            where_we_are: file.where_we_are,
            status_columns: file.status_columns,
            chapter_columns: file.chapter_columns,
            published_words: file.published_words,
            approved_words: file.approved_words,
            scheduled_words: file.scheduled_words,
            part_columns: file.part_columns,
            date_columns: file.date_columns,
            point_of_view_columns: file.point_of_view_columns,
            document_sections: file.document_sections,
            proposal_words: file.proposal_words,
            proposal_state: file.proposal_state,
            knowledge_sections: file.knowledge_sections,
            known_columns: file.known_columns,
            unknown_columns: file.unknown_columns,
            decided_sections: file.decided_sections,
            guide_words: file.guide_words,
            note_labels: file.note_labels,
            bible_hints: file.bible_hints.into_iter().map(Into::into).collect(),
            graph_types: file.graph_types.into_iter().map(Into::into).collect(),
            voice_words: file.voice_words,
            practice_guide_words: file.practice_guide_words,
            learnings_words: file.learnings_words,
            scene_kinds: file.scene_kinds,
            practice_now_sections: file.practice_now_sections,
            practice_next_columns: file.practice_next_columns,
            practice_noted: file.practice_noted,
            root_folders: file
                .root_folders
                .into_iter()
                .map(|folder| (folder.kind, folder.folder))
                .collect(),
            retired: file.retired.into(),
            link_labels: file.link_labels.into_iter().map(Into::into).collect(),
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
    top_types: Vec<String>,
    publishes: bool,
    /// Whether the work comes out in installments, one publication after another: only then has it a calendar.
    #[serde(default)]
    installments: bool,
}

/// What a kit's works call the material they keep from before it was called «Material», and what one of its transcripts is.
#[derive(Clone, Deserialize)]
pub(crate) struct MaterialWords {
    pub(crate) name: String,
    pub(crate) one: String,
    pub(crate) many: String,
}

/// A type as the kit file, or a work's own file of types, writes it.
#[derive(Clone, Deserialize, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct TypeFile {
    pub(crate) id: String,
    pub(crate) label: String,
    pub(crate) noun: String,
    pub(crate) plural: String,
    pub(crate) gender: GenderFile,
    #[serde(default)]
    pub(crate) compact_label: Option<String>,
    #[serde(default)]
    pub(crate) numbering: NumberingFile,
    #[serde(default)]
    pub(crate) publishable: bool,
    #[serde(default)]
    pub(crate) holds_plan: bool,
    #[serde(default)]
    pub(crate) spans_days: bool,
    #[serde(default)]
    pub(crate) groups: bool,
    #[serde(default)]
    pub(crate) has_scenes: bool,
    #[serde(default)]
    pub(crate) verse: bool,
    #[serde(default)]
    pub(crate) children: Vec<String>,
    #[serde(default)]
    pub(crate) bring_in_words: Vec<String>,
    #[serde(default)]
    pub(crate) legacy: Option<LegacyFile>,
    /// A type the kit no longer offers: only a work that has it keeps it.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub(crate) retired: bool,
}

#[derive(Clone, Deserialize, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct LegacyFile {
    pub(crate) from: String,
    #[serde(default)]
    pub(crate) file_prefix: Option<String>,
    #[serde(default)]
    pub(crate) labelled_order: Option<u32>,
}

#[derive(Clone, Copy, Deserialize, serde::Serialize)]
#[serde(rename_all = "kebab-case")]
pub(crate) enum GenderFile {
    Masculine,
    Feminine,
}

#[derive(Clone, Copy, Default, Deserialize, serde::Serialize)]
#[serde(rename_all = "kebab-case")]
pub(crate) enum NumeralsFile {
    #[default]
    Arabic,
    RomanParenthesized,
}

#[derive(Clone, Copy, Default, Deserialize, serde::Serialize)]
#[serde(rename_all = "kebab-case")]
pub(crate) enum ModeFile {
    #[default]
    None,
    Siblings,
    Work,
}

#[derive(Clone, Copy, Default, Deserialize, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct NumberingFile {
    #[serde(default)]
    pub(crate) mode: ModeFile,
    #[serde(default)]
    pub(crate) numerals: NumeralsFile,
}

/// What the new-work screen offers for each kit: its words, its forms and its root types.
pub(crate) fn new_tree_choices() -> Result<Vec<crate::KitChoice>, EngineError> {
    Ok(kit_files()?
        .iter()
        .map(|file| crate::KitChoice {
            id: file.id.clone(),
            name: file.name.clone(),
            description: file.description.clone(),
            introduction: file.introduction.clone(),
            opening_question: file.opening_question.clone(),
            default_form: file.default_form.clone(),
            forms: file.forms.iter().map(|form| form.choice.clone()).collect(),
            root_types: file.root_types.clone(),
            zeed: crate::engine::zeed_names(&file.id),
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

/// The kit of the work at `work`, when its `index.md` names one Vivarium knows.
///
/// The one place where a work gets its kit: a work with a `species.md` that names another species
/// is read with that species' criteria, readings, templates and pages, and keeps its own branches.
pub(crate) fn of_work(work: &Path) -> Option<&'static KitData> {
    let source = fs::read_to_string(work.join("index.md")).ok()?;
    let named = by_front(split(&source).front)?;
    let species = crate::species_kit::own_species(work).map(|species| species.id);
    let turned = species.and_then(|species| {
        changed()
            .iter()
            .find(|(from, data)| *from == named.kit.id && data.kit.id == species)
    });
    Some(turned.map_or(named, |(_, data)| data))
}

/// The kits of a work whose species is no longer the one it was started as: what the species is, with
/// the types of branch and of root the work already had. Libre proposes no templates.
fn changed() -> &'static [(String, KitData)] {
    static CHANGED: OnceLock<Vec<(String, KitData)>> = OnceLock::new();
    CHANGED.get_or_init(|| {
        let species = [crate::species_kit::FREE_KIT, NARRATIVE_KIT];
        let pairs = registry().iter().flat_map(|from| {
            let others = species.iter().filter(move |id| **id != from.kit.id);
            others.filter_map(move |id| Some((from, kit_data(id)?)))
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

const NARRATIVE_KIT: &str = "long-form-narrative";

/// The kit with identifier `id`.
pub(crate) fn kit_data(id: &str) -> Option<&'static KitData> {
    registry().iter().find(|data| data.kit.id == id)
}

/// The kit as one work uses it: its form's preset, and the types the work added or changed.
pub(crate) fn for_work<'a>(kit: &'a Kit, work: &Path) -> Cow<'a, Kit> {
    let source = fs::read_to_string(work.join("index.md")).ok();
    let form = source
        .as_deref()
        .and_then(|source| yaml_text(split(source).front, "x-vivarium-form"));
    let shaped = form.map_or(Cow::Borrowed(kit), |form| for_form(kit, &form));
    let typed = match fs::read(work.join(WORK_TYPES)) {
        Ok(bytes) => Cow::Owned(with_work_types(&shaped, &bytes)),
        Err(_) => shaped,
    };
    if work.join(crate::templates::SPECIES).exists() {
        return Cow::Owned(crate::species_kit::shaped(typed.into_owned(), work));
    }
    typed
}

/// Where a work keeps the types it added to the kit's or changed in them: plain JSON under `.vivarium/`.
pub(crate) const WORK_TYPES: &str = ".vivarium/types.json";

/// A work's own file of types, with the name the author gives the work's outline (P19: «Se puede renombrar en Ajustes
/// de la obra»).
#[derive(Default, Deserialize, serde::Serialize)]
pub(crate) struct WorkTypesFile {
    #[serde(default)]
    pub(crate) types: Vec<TypeFile>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) outline: Option<WorkOutlineFile>,
}

/// What the author changed of the work's outline: its name.
#[derive(Clone, Default, Deserialize, serde::Serialize)]
pub(crate) struct WorkOutlineFile {
    pub(crate) name: String,
}

/// The kit with the work's types merged over its own by id: one with the id of a kit type replaces it,
/// the others are added after the kit's. A file that cannot be read changes nothing.
pub(crate) fn with_work_types(kit: &Kit, bytes: &[u8]) -> Kit {
    let Ok(file) = serde_json::from_slice::<WorkTypesFile>(bytes) else {
        return kit.clone();
    };
    let mut merged = kit.clone();
    for custom in file.types {
        if !vivarium_core::valid_type_id(&custom.id) {
            continue;
        }
        let mut kind = node_type(custom);
        if !merged.publishes {
            kind.publishable = false;
        }
        match merged.types.iter().position(|known| known.id == kind.id) {
            Some(at) => merged.types[at] = kind,
            None => merged.types.push(kind),
        }
    }
    merged
}

/// A kit type written back as a file entry.
pub(crate) fn type_file(kind: &NodeType) -> TypeFile {
    TypeFile {
        id: kind.id.clone(),
        label: kind.label.clone(),
        noun: kind.noun.clone(),
        plural: kind.plural.clone(),
        gender: match kind.gender {
            Gender::Masculine => GenderFile::Masculine,
            Gender::Feminine => GenderFile::Feminine,
        },
        compact_label: kind.compact_label.clone(),
        numbering: NumberingFile {
            mode: match kind.numbering.mode {
                NumberingMode::None => ModeFile::None,
                NumberingMode::Siblings => ModeFile::Siblings,
                NumberingMode::Work => ModeFile::Work,
            },
            numerals: match kind.numbering.numerals {
                Numerals::Arabic => NumeralsFile::Arabic,
                Numerals::RomanParenthesized => NumeralsFile::RomanParenthesized,
            },
        },
        publishable: kind.publishable,
        holds_plan: kind.holds_plan,
        spans_days: kind.spans_days,
        groups: kind.groups,
        has_scenes: kind.has_scenes,
        verse: kind.verse,
        children: kind.children.clone(),
        bring_in_words: kind.bring_in_words.clone(),
        legacy: kind.legacy.as_ref().map(|legacy| LegacyFile {
            from: legacy.from.clone(),
            file_prefix: legacy.file_prefix.clone(),
            labelled_order: legacy.labelled_order,
        }),
        retired: false,
    }
}

/// The form a work of the kit `kit` made of a folder of texts starts with: the kit's default.
pub(crate) fn collection_form(kit: &str) -> Option<String> {
    file_by_id(kit).map(|file| file.default_form.clone())
}

/// The form of the kit `kit` that holds one text and nothing else: the one with a single top type.
pub(crate) fn single_form(kit: &str) -> Option<String> {
    file_by_id(kit)?
        .forms
        .iter()
        .find(|form| form.top_types.len() == 1)
        .map(|form| form.choice.id.clone())
}

/// The name of the form `form` of the kit `kit`, as the author sees it.
pub(crate) fn form_name(kit: &str, form: &str) -> Option<String> {
    file_by_id(kit)?
        .forms
        .iter()
        .find(|choice| choice.choice.id == form)
        .map(|choice| choice.choice.label.clone())
}

/// Whether the work comes out in installments: what its `species.md` says, or else the form it was made with.
pub(crate) fn installments(kit: &Kit, work: &Path) -> bool {
    if let Some(said) = species_word(work, "x-vivarium-released") {
        return said == "installments";
    }
    let Some(file) = file_of(kit) else {
        return false;
    };
    let form = work_form(work).unwrap_or_else(|| file.default_form.clone());
    file.forms
        .iter()
        .any(|choice| choice.choice.id == form && choice.installments)
}

/// A word the work's `species.md` says of itself, when it has one.
pub(crate) fn species_word(work: &Path, key: &str) -> Option<String> {
    let source = fs::read_to_string(work.join("species.md")).ok()?;
    let word = yaml_text(split(&source).front, key)?.trim().to_owned();
    (!word.is_empty()).then_some(word)
}

/// The words of the material a kit's earlier works keep.
pub(crate) fn material_words(kit: &Kit) -> Option<&'static MaterialWords> {
    file_of(kit)?.material.as_ref()
}

/// The kit as a form shapes it: the types it suggests at the top, and whether the work publishes
/// node by node. The form never removes a type: every node of the work keeps the type it says.
pub(crate) fn for_form<'a>(kit: &'a Kit, form: &str) -> Cow<'a, Kit> {
    let Some(choice) =
        file_of(kit).and_then(|file| file.forms.iter().find(|choice| choice.choice.id == form))
    else {
        return Cow::Borrowed(kit);
    };
    let mut shaped = kit.clone();
    shaped.top_types.clone_from(&choice.top_types);
    shaped.publishes = choice.publishes;
    if !choice.publishes {
        for kind in &mut shaped.types {
            kind.publishable = false;
        }
    }
    Cow::Owned(shaped)
}

/// How a work is released: what its species says, which today is its kit and its form.
#[derive(Debug, Clone, Copy, Default)]
pub(crate) struct Release {
    /// It comes out in installments, each published on its own; else together, each text approved.
    pub(crate) installments: bool,
    /// What goes out, block by block.
    pub(crate) goes_out: GoesOut,
}

/// What decides how the work at `work`, of the kit `kit`, is released.
pub(crate) fn release_of(kit: &Kit, work: &Path) -> Release {
    let Some(file) = file_of(kit) else {
        return Release::default();
    };
    let form = work_form(work).unwrap_or_else(|| file.default_form.clone());
    let installments = file
        .forms
        .iter()
        .any(|known| known.choice.id == form && known.installments);
    let goes_out = if file.text_only {
        GoesOut::Text
    } else {
        GoesOut::All
    };
    // What the work itself says of it, when it says it.
    let released = species_word(work, "x-vivarium-released");
    let chosen = species_word(work, "x-vivarium-goes-out");
    Release {
        installments: released.map_or(installments, |word| word == "installments"),
        goes_out: chosen.map_or(goes_out, |word| match word.as_str() {
            "text" => GoesOut::Text,
            _ => GoesOut::All,
        }),
    }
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

fn forms_default_top(forms: &[FormFile], default: &str) -> Vec<String> {
    forms
        .iter()
        .find(|form| form.choice.id == default)
        .map(|form| form.top_types.clone())
        .unwrap_or_default()
}

pub(crate) fn node_type(file: TypeFile) -> NodeType {
    NodeType {
        id: file.id,
        label: file.label,
        noun: file.noun,
        plural: file.plural,
        gender: match file.gender {
            GenderFile::Masculine => Gender::Masculine,
            GenderFile::Feminine => Gender::Feminine,
        },
        compact_label: file.compact_label,
        numbering: Numbering {
            mode: match file.numbering.mode {
                ModeFile::None => NumberingMode::None,
                ModeFile::Siblings => NumberingMode::Siblings,
                ModeFile::Work => NumberingMode::Work,
            },
            numerals: match file.numbering.numerals {
                NumeralsFile::Arabic => Numerals::Arabic,
                NumeralsFile::RomanParenthesized => Numerals::RomanParenthesized,
            },
        },
        publishable: file.publishable,
        holds_plan: file.holds_plan,
        spans_days: file.spans_days,
        groups: file.groups,
        has_scenes: file.has_scenes,
        verse: file.verse,
        children: file.children,
        bring_in_words: file.bring_in_words,
        legacy: file.legacy.map(|legacy| LegacyMark {
            from: legacy.from,
            file_prefix: legacy.file_prefix,
            labelled_order: legacy.labelled_order,
        }),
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
