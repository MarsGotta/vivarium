//! What the author chooses in Settings and the space keeps in `.vivarium/space.json`: how the text
//! looks, the columns, dictation. Which model does each task is the agent's settings' to keep (see
//! `agent::models`); the choices this file held before are read until they move there. Every write
//! goes through the store.

use crate::trouble_log::Heeded;
use std::path::Path;

use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};
use ts_rs::TS;

use crate::EngineError;
use crate::agent::{self, Layers};
use crate::agent::{ModelRoute, RawModels};
use crate::store::{self, Directory, Store};

/// The work an AI model is asked to do: the one list of tasks, for who runs a task (Claude or Codex)
/// and for the model and the effort it asks for.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub enum Task {
    Chat,
    Draft,
    Review,
    Consistency,
    Close,
    Migration,
    /// The fast check of who is present in a scene.
    Presence,
    /// The background passes: the audit and the preferences proposed.
    Light,
}

impl Task {
    /// Every task, in the order Settings draws them.
    pub(crate) const ALL: [Task; 8] = [
        Task::Chat,
        Task::Draft,
        Task::Review,
        Task::Consistency,
        Task::Close,
        Task::Migration,
        Task::Presence,
        Task::Light,
    ];

    /// The key of the task in the `models` block of the agent's `settings.json`. «Consistency» keeps
    /// the name `scene` it has always had there, so a file written before the two lists became one
    /// reads the same.
    pub(crate) fn file_key(self) -> &'static str {
        match self {
            Task::Consistency => "scene",
            other => other.key(),
        }
    }

    /// The place of the task in `ALL`.
    pub(crate) fn index(self) -> usize {
        Self::ALL
            .iter()
            .position(|task| *task == self)
            .unwrap_or_default()
    }

    /// The key the task had in `.vivarium/space.json`, where the choices were kept before.
    fn key(self) -> &'static str {
        match self {
            Task::Chat => "chat",
            Task::Draft => "draft",
            Task::Review => "review",
            Task::Consistency => "consistency",
            Task::Close => "close",
            Task::Migration => "migration",
            Task::Presence => "presence",
            Task::Light => "light",
        }
    }
}

/// An AI the author has connected.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub enum Model {
    Claude,
    Codex,
}

/// The model that does one task.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, TS)]
pub struct TaskModel {
    pub task: Task,
    pub model: Model,
    /// The models the author can choose for this task: the connected ones.
    pub offers: Vec<Model>,
    /// For the chat, the model of `model` that the settings name, if they name one: what a conversation
    /// with no model of its own answers with.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub name: Option<String>,
}

/// The model of each task, and the models the author can choose among.
#[derive(Clone, Debug, Serialize, TS)]
pub struct ModelSettings {
    pub tasks: Vec<TaskModel>,
    /// The models that are connected now.
    pub connected: Vec<Model>,
}

/// The model that does `task`: the one the author chose when it is connected, otherwise the default.
/// Everything goes to Claude by default, except the consistency check, which goes to Codex when
/// Codex is connected.
pub(crate) fn resolve(stored: Option<Model>, task: Task, codex_connected: bool) -> Model {
    match stored {
        Some(Model::Claude) => Model::Claude,
        Some(Model::Codex) if codex_connected => Model::Codex,
        _ if task == Task::Consistency && codex_connected => Model::Codex,
        _ => Model::Claude,
    }
}

/// The model a task had in `.vivarium/space.json`, where the choices were kept before.
fn stored(data: &Map<String, Value>, task: Task) -> Option<Model> {
    data.get("models")?
        .get(task.key())
        .and_then(|value| serde_json::from_value(value.clone()).ok())
}

/// The model of every task in the space: the one the agent's settings name for it, or the one chosen
/// before they kept it, or the default.
///
/// In `work`, a model its own settings name for a task, Claude's or Codex's, goes over the one the
/// space's settings name, and the space's holds for a task the work names none for.
pub(crate) fn models_in(
    root: &Path,
    work: Option<&Directory>,
    connected: &[Model],
) -> Result<Vec<TaskModel>, EngineError> {
    let codex_connected = connected.contains(&Model::Codex);
    let (_lock, file) = store::review::space_settings(root)?;
    let before = file.decode::<Map<String, Value>>()?.unwrap_or_default();
    let space = agent::space_models(&Layers::space_only(root)?);
    let own = match work {
        Some(work) => agent::work_models(&Layers::open(work)?),
        None => RawModels::default(),
    };
    let routing = agent::Routing::default().over(&space).over(&own);
    Ok(Task::ALL
        .into_iter()
        .map(|task| {
            let named = own.provider(task).or_else(|| space.provider(task));
            let model = resolve(
                named.or_else(|| stored(&before, task)),
                task,
                codex_connected,
            );
            TaskModel {
                task,
                model,
                offers: connected.to_vec(),
                name: (task == Task::Chat)
                    .then(|| named_of(routing.route(task), model))
                    .flatten(),
            }
        })
        .collect())
}

/// The model a route names when it is one of `model`'s own, not a word that only chooses the tool.
fn named_of(route: &ModelRoute, model: Model) -> Option<String> {
    let name = route.model.as_deref()?;
    (name != agent::word(model) && agent::model_provider(name) == model).then(|| name.to_owned())
}

/// Moves the models chosen before the agent's settings kept them out of `.vivarium/space.json`, once:
/// each goes to the space's agent settings where they name no model for its task, and the old key
/// goes away. While the agent's settings do not validate nothing moves, and the runs read the old
/// choices where they are.
pub(crate) fn adopt_old_models(root: &Path, store: &mut Store) -> Result<(), EngineError> {
    let (_lock, mut file) = store::review::space_settings(root)?;
    let Some(mut data) = file.decode::<Map<String, Value>>()? else {
        return Ok(());
    };
    if !data.contains_key("models") {
        return Ok(());
    }
    let before: Vec<(Task, Model)> = Task::ALL
        .into_iter()
        .filter_map(|task| stored(&data, task).map(|model| (task, model)))
        .collect();
    agent::adopt_models(store, &Layers::space_only(root)?, &before)?;
    data.remove("models");
    file.save(store, &data)?;
    Ok(())
}

/// The typeface of the text.
#[derive(Clone, Copy, Debug, Default, Deserialize, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub enum Font {
    #[default]
    Literata,
    Georgia,
    Sans,
}

/// How wide a line of text is.
#[derive(Clone, Copy, Debug, Default, Deserialize, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub enum Width {
    Narrow,
    #[default]
    Medium,
    Wide,
}

/// How the author's text looks in the editor.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq, Serialize, TS)]
#[serde(default)]
pub struct TextSettings {
    pub font: Font,
    pub width: Width,
    /// The size of a part's text in points, within `SIZES`. The rest of what is read and written grows with it.
    pub size: u8,
}

impl Default for TextSettings {
    fn default() -> Self {
        Self {
            font: Font::default(),
            width: Width::default(),
            size: 18,
        }
    }
}

/// The sizes the text can take, in points: 80 % to 200 % of the 18 it is drawn at.
const SIZES: std::ops::RangeInclusive<u8> = 14..=36;

impl TextSettings {
    fn valid(&self) -> bool {
        SIZES.contains(&self.size)
    }
}

/// Reads how the text looks, or changes it. A saved value that is not one of the choices reads as the
/// default.
pub(crate) fn text(
    root: &Path,
    store: &mut Store,
    next: Option<TextSettings>,
) -> Result<TextSettings, EngineError> {
    let (_lock, mut file) = store::review::space_settings(root)?;
    let mut data = file.decode::<Map<String, Value>>()?.unwrap_or_default();
    if let Some(next) = next {
        if !next.valid() {
            return Err(EngineError::Invalid("the text size is not a choice".into()));
        }
        let value = serde_json::to_value(next).map_err(std::io::Error::other)?;
        if data.get("text") != Some(&value) {
            data.insert("text".into(), value);
            file.save(store, &data)?;
        }
        return Ok(next);
    }
    Ok(data
        .remove("text")
        .and_then(|value| {
            serde_json::from_value::<TextSettings>(value).noted("settings", "text-unreadable")
        })
        .filter(TextSettings::valid)
        .unwrap_or_default())
}

/// How the author likes the library ordered.
#[derive(Clone, Copy, Debug, Default, Deserialize, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub enum LibraryOrder {
    /// The tree opened last goes first.
    #[default]
    Recent,
    /// In groups, by what the author says each tree is at.
    State,
    /// By its name.
    Name,
}

/// Reads how the library is ordered, or changes it.
pub(crate) fn library_order(
    root: &Path,
    store: &mut Store,
    next: Option<LibraryOrder>,
) -> Result<LibraryOrder, EngineError> {
    let (_lock, mut file) = store::review::space_settings(root)?;
    let mut data = file.decode::<Map<String, Value>>()?.unwrap_or_default();
    let kept = data
        .get("libraryOrder")
        .and_then(|value| serde_json::from_value(value.clone()).ok())
        .unwrap_or_default();
    let Some(next) = next.filter(|next| *next != kept) else {
        return Ok(kept);
    };
    data.insert(
        "libraryOrder".into(),
        serde_json::to_value(next).map_err(std::io::Error::other)?,
    );
    file.save(store, &data)?;
    Ok(next)
}

/// The width of the workspace's two side columns, in points, as the author dragged them, and whether the list
/// of conversations stands beside the chat. A value the author never changed is what the design draws.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq, Serialize, TS)]
#[serde(default)]
pub struct LayoutSettings {
    /// The navigator, on the left.
    pub navigator: u16,
    /// The panel on the right: the chat, the comments and the versions.
    pub panel: u16,
    /// Whether the list of conversations stands beside the chat, in the whole window and in a panel wide enough, or she folded it.
    pub conversations: bool,
}

impl LayoutSettings {
    /// The widths the design draws, which the double click on a handle brings back.
    pub const DRAWN: Self = Self {
        navigator: 248,
        panel: 340,
        conversations: true,
    };
    /// The least the navigator may be dragged to. How far it widens is the text's to say, on the screen.
    pub const NAVIGATOR_LEAST: u16 = 200;
    /// The least the panel may be dragged to.
    pub const PANEL_LEAST: u16 = 280;

    fn valid(&self) -> bool {
        self.navigator >= Self::NAVIGATOR_LEAST && self.panel >= Self::PANEL_LEAST
    }
}

impl Default for LayoutSettings {
    fn default() -> Self {
        Self::DRAWN
    }
}

/// Reads the widths of the side columns, or changes them. A saved value outside the range the columns may
/// take reads as the drawn width.
pub(crate) fn layout(
    root: &Path,
    store: &mut Store,
    next: Option<LayoutSettings>,
) -> Result<LayoutSettings, EngineError> {
    let (_lock, mut file) = store::review::space_settings(root)?;
    let mut data = file.decode::<Map<String, Value>>()?.unwrap_or_default();
    if let Some(next) = next {
        if !next.valid() {
            return Err(EngineError::Invalid(
                "a column width is outside what the column may take".into(),
            ));
        }
        let kept = (next != LayoutSettings::DRAWN)
            .then(|| serde_json::to_value(next))
            .transpose()
            .map_err(std::io::Error::other)?;
        if data.get("layout") != kept.as_ref() {
            match kept {
                Some(value) => data.insert("layout".into(), value),
                None => data.remove("layout"),
            };
            file.save(store, &data)?;
        }
        return Ok(next);
    }
    Ok(data
        .remove("layout")
        .and_then(|value| {
            serde_json::from_value::<LayoutSettings>(value).noted("settings", "layout-unreadable")
        })
        .filter(LayoutSettings::valid)
        .unwrap_or_default())
}

/// The views whose first-time explanation («Cómo se usa …») the author has already seen, kept in the space
/// settings. `seen` adds a view's name and `again` takes it back, so that its explanation shows once more.
pub(crate) fn how_tos(
    root: &Path,
    store: &mut Store,
    seen: Option<&str>,
    again: Option<&str>,
) -> Result<Vec<String>, EngineError> {
    let (_lock, mut file) = store::review::space_settings(root)?;
    let mut data = file.decode::<Map<String, Value>>()?.unwrap_or_default();
    let mut views: Vec<String> = data
        .get(HOW_TOS)
        .and_then(|value| serde_json::from_value(value.clone()).ok())
        .unwrap_or_default();
    let before = views.clone();
    if let Some(seen) = seen.filter(|seen| !views.iter().any(|view| view == seen)) {
        if seen.is_empty() || !seen.chars().all(|c| c.is_ascii_alphanumeric() || c == '-') {
            return Err(EngineError::Invalid("that is not a view's name".into()));
        }
        views.push(seen.to_owned());
    }
    views.retain(|view| Some(view.as_str()) != again);
    if views != before {
        data.insert(HOW_TOS.into(), Value::from(views.clone()));
        file.save(store, &data)?;
    }
    Ok(views)
}

const HOW_TOS: &str = "seenHowTo";

/// What a work remembers of its «Vistas»: whether the line stands open, which views it has had and whether the one notice of a
/// view that appears was said.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub(crate) struct ViewsMemory {
    pub(crate) open: bool,
    pub(crate) told: bool,
    pub(crate) seen: Vec<crate::views::ViewKind>,
    /// Whether Descubrimientos was last looked at as «Recorrido».
    pub(crate) route: bool,
}

const VIEWS: &str = "views";

/// What the space keeps of the views of a work; nothing is written to read it.
pub(crate) fn views_memory(root: &Path, work_id: &str) -> Result<Option<ViewsMemory>, EngineError> {
    let data = store::review::space_file(&Directory::open(root)?, ".vivarium/space.json")?
        .decode::<Map<String, Value>>()?
        .unwrap_or_default();
    Ok(data
        .get(VIEWS)
        .and_then(|works| works.get(work_id))
        .and_then(|value| serde_json::from_value(value.clone()).ok()))
}

/// Keeps what a work remembers of its views, once the author did something that is worth remembering.
pub(crate) fn keep_views_memory(
    root: &Path,
    store: &mut Store,
    work_id: &str,
    memory: &ViewsMemory,
) -> Result<(), EngineError> {
    let (_lock, mut file) = store::review::space_settings(root)?;
    let mut data = file.decode::<Map<String, Value>>()?.unwrap_or_default();
    let mut works = data
        .get(VIEWS)
        .and_then(Value::as_object)
        .cloned()
        .unwrap_or_default();
    let kept = serde_json::to_value(memory).map_err(std::io::Error::other)?;
    works.insert(work_id.to_owned(), kept);
    data.insert(VIEWS.into(), Value::Object(works));
    file.save(store, &data)?;
    Ok(())
}

/// How many of the blocks the author inserted last the menu shows first.
const RECENT_BLOCKS: usize = 2;

/// Reads the blocks the author inserted last, the newest first, or puts one more in front of them.
pub(crate) fn recent_blocks(
    root: &Path,
    store: &mut Store,
    used: Option<String>,
) -> Result<Vec<String>, EngineError> {
    let (_lock, mut file) = store::review::space_settings(root)?;
    let mut data = file.decode::<Map<String, Value>>()?.unwrap_or_default();
    let mut recent = data
        .get("recentBlocks")
        .and_then(|value| serde_json::from_value::<Vec<String>>(value.clone()).ok())
        .unwrap_or_default();
    let Some(used) = used else {
        return Ok(recent);
    };
    if used.is_empty() || !used.chars().all(|c| c.is_ascii_alphanumeric()) {
        return Err(EngineError::Invalid("that is not a kind of block".into()));
    }
    if recent.first() == Some(&used) {
        return Ok(recent);
    }
    recent.retain(|kind| *kind != used);
    recent.insert(0, used);
    recent.truncate(RECENT_BLOCKS);
    data.insert(
        "recentBlocks".into(),
        serde_json::to_value(&recent).map_err(std::io::Error::other)?,
    );
    file.save(store, &data)?;
    Ok(recent)
}

/// What the author chose for dictation, kept in the space settings.
#[derive(Clone, Debug, Deserialize, PartialEq, Eq, Serialize, TS)]
#[serde(default)]
pub struct DictationSettings {
    /// The language the author dictates in, as an ISO 639-1 code the model understands.
    pub language: String,
    /// The keys that start and stop a dictation, as `Alt+Space`: modifiers, then a `KeyboardEvent.code`.
    pub shortcut: String,
}

/// The shortcut dictation has until the author changes it.
pub(crate) const DEFAULT_SHORTCUT: &str = "Alt+Space";

impl Default for DictationSettings {
    fn default() -> Self {
        Self {
            language: crate::dictation::DEFAULT_LANGUAGE.to_owned(),
            shortcut: DEFAULT_SHORTCUT.to_owned(),
        }
    }
}

impl DictationSettings {
    fn valid(&self) -> bool {
        crate::dictation::LANGUAGES.contains(&self.language.as_str())
            && valid_shortcut(&self.shortcut)
    }
}

/// Whether `shortcut` is zero or more modifiers and one key, with a modifier that is not Shift alone,
/// so that it never types a character.
fn valid_shortcut(shortcut: &str) -> bool {
    let mut parts: Vec<&str> = shortcut.split('+').collect();
    let Some(key) = parts.pop() else { return false };
    let modifiers = ["Alt", "Ctrl", "Meta", "Shift"];
    let key_ok = !key.is_empty()
        && !modifiers.contains(&key)
        && key
            .chars()
            .all(|character| character.is_ascii_alphanumeric());
    let all_known = parts.iter().all(|part| modifiers.contains(part));
    let distinct = parts
        .iter()
        .enumerate()
        .all(|(at, part)| !parts[..at].contains(part));
    let strong = parts.iter().any(|part| *part != "Shift");
    key_ok && all_known && distinct && strong
}

/// Reads what the author chose for dictation, or changes it. A saved value that is not a choice
/// reads as the default.
pub(crate) fn dictation(
    root: &Path,
    store: &mut Store,
    next: Option<DictationSettings>,
) -> Result<DictationSettings, EngineError> {
    let (_lock, mut file) = store::review::space_settings(root)?;
    let mut data = file.decode::<Map<String, Value>>()?.unwrap_or_default();
    if let Some(next) = next {
        if !next.valid() {
            return Err(EngineError::Invalid(
                "the dictation language or shortcut is not a choice".into(),
            ));
        }
        let value = serde_json::to_value(&next).map_err(std::io::Error::other)?;
        if data.get("dictation") != Some(&value) {
            data.insert("dictation".into(), value);
            file.save(store, &data)?;
        }
        return Ok(next);
    }
    Ok(data
        .remove("dictation")
        .and_then(|value| {
            serde_json::from_value::<DictationSettings>(value)
                .noted("settings", "dictation-unreadable")
        })
        .filter(DictationSettings::valid)
        .unwrap_or_default())
}

#[cfg(test)]
mod tests {
    use super::*;

    type Tested = Result<(), Box<dyn std::error::Error>>;

    fn space() -> Result<tempfile::TempDir, std::io::Error> {
        let space = tempfile::tempdir()?;
        std::fs::write(space.path().join("vivarium.yml"), "")?;
        Ok(space)
    }

    fn models(root: &Path, connected: &[Model]) -> Result<Vec<TaskModel>, EngineError> {
        models_in(root, None, connected)
    }

    fn model_of(tasks: &[TaskModel], task: Task) -> Option<Model> {
        tasks
            .iter()
            .find(|choice| choice.task == task)
            .map(|choice| choice.model)
    }

    fn put(space: &Path, relative: &str, text: &str) -> std::io::Result<()> {
        let file = space.join(relative);
        if let Some(parent) = file.parent() {
            std::fs::create_dir_all(parent)?;
        }
        std::fs::write(file, text)
    }

    const AGENT: &str = ".vivarium/agent/settings.json";
    const SPACE: &str = ".vivarium/space.json";

    #[test]
    fn a_task_tells_the_model_it_names_when_it_is_the_tools_own() -> Tested {
        let space = space()?;
        put(
            space.path(),
            AGENT,
            r#"{"version":1,"models":{"chat":"claude-opus-5-5","close":"gpt-5"}}"#,
        )?;
        let tasks = models(space.path(), &[Model::Claude, Model::Codex])?;
        let name = |task| {
            tasks
                .iter()
                .find(|choice| choice.task == task)
                .and_then(|choice| choice.name.as_deref())
        };
        assert_eq!(name(Task::Chat), Some("claude-opus-5-5"));
        assert_eq!(name(Task::Close), None, "only the chat tells it");
        put(
            space.path(),
            AGENT,
            r#"{"version":1,"models":{"chat":"gpt-5"}}"#,
        )?;
        let away = models(space.path(), &[Model::Claude])?;
        assert!(away.iter().all(|choice| choice.name.is_none()));
        put(
            space.path(),
            AGENT,
            r#"{"version":1,"models":{"chat":"claude"}}"#,
        )?;
        let own = models(space.path(), &[Model::Claude])?;
        assert!(own.iter().all(|choice| choice.name.is_none()));
        Ok(())
    }

    #[test]
    fn everything_goes_to_claude_except_consistency_when_codex_is_connected() -> Tested {
        let space = space()?;
        let alone = models(space.path(), &[Model::Claude])?;
        assert_eq!(alone.len(), 8);
        assert!(alone.iter().all(|choice| choice.model == Model::Claude));
        assert!(alone.iter().all(|choice| choice.offers == [Model::Claude]));
        let both = models(space.path(), &[Model::Claude, Model::Codex])?;
        for choice in &both {
            let expected = if choice.task == Task::Consistency {
                Model::Codex
            } else {
                Model::Claude
            };
            assert_eq!(choice.model, expected);
            assert_eq!(choice.offers, [Model::Claude, Model::Codex]);
        }
        Ok(())
    }

    #[test]
    fn the_agent_settings_name_who_runs_each_task_and_a_missing_codex_falls_back_to_claude()
    -> Tested {
        let space = space()?;
        put(
            space.path(),
            AGENT,
            r#"{"version":1,"models":{"review":"codex","chat":{"model":"gpt-5","effort":"high"},"scene":"opus","close":"codex"}}"#,
        )?;
        let connected = models(space.path(), &[Model::Claude, Model::Codex])?;
        assert_eq!(model_of(&connected, Task::Review), Some(Model::Codex));
        assert_eq!(model_of(&connected, Task::Chat), Some(Model::Codex));
        assert_eq!(
            model_of(&connected, Task::Consistency),
            Some(Model::Claude),
            "a Claude model named for the consistency keeps it on Claude"
        );
        assert_eq!(model_of(&connected, Task::Close), Some(Model::Codex));
        let dropped = models(space.path(), &[Model::Claude])?;
        assert_eq!(model_of(&dropped, Task::Review), Some(Model::Claude));
        assert_eq!(model_of(&dropped, Task::Close), Some(Model::Claude));
        Ok(())
    }

    /// A space whose `space.json` kept models before the agent's settings did, beside a model the agent's
    /// settings already name.
    fn space_with_old_models() -> Result<tempfile::TempDir, Box<dyn std::error::Error>> {
        let space = space()?;
        put(
            space.path(),
            SPACE,
            r#"{"models":{"chat":"codex","review":"codex","presence":"claude"},"text":{"font":"georgia","width":"medium","size":18}}"#,
        )?;
        put(
            space.path(),
            AGENT,
            r#"{"version":1,"caps":{"author":900},"models":{"review":"sonnet","presence":{"effort":"medium"}}}"#,
        )?;
        Ok(space)
    }

    #[test]
    fn the_choices_kept_before_are_read_where_they_are_until_they_move() -> Tested {
        let space = space_with_old_models()?;
        let read = models(space.path(), &[Model::Claude, Model::Codex])?;
        assert_eq!(model_of(&read, Task::Chat), Some(Model::Codex));
        assert_eq!(
            model_of(&read, Task::Review),
            Some(Model::Claude),
            "the agent's settings speak first"
        );
        Ok(())
    }

    fn json(space: &Path, relative: &str) -> Result<Value, Box<dyn std::error::Error>> {
        Ok(serde_json::from_slice(&std::fs::read(
            space.join(relative),
        )?)?)
    }

    #[test]
    fn the_choices_kept_before_move_once_where_the_agent_settings_name_none() -> Tested {
        let space = space_with_old_models()?;
        let mut store = Store::default();
        adopt_old_models(space.path(), &mut store)?;
        let kept = json(space.path(), AGENT)?;
        assert_eq!(kept["models"]["chat"]["model"], "codex");
        assert_eq!(kept["models"]["review"], "sonnet", "a named model is kept");
        assert_eq!(kept["models"]["presence"]["model"], "claude");
        assert_eq!(kept["models"]["presence"]["effort"], "medium");
        assert_eq!(kept["caps"]["author"], 900);
        let left = json(space.path(), SPACE)?;
        assert!(left.get("models").is_none(), "{left}");
        assert_eq!(left["text"]["font"], "georgia");
        let before = std::fs::read(space.path().join(AGENT))?;
        adopt_old_models(space.path(), &mut store)?;
        assert_eq!(std::fs::read(space.path().join(AGENT))?, before, "once");
        Ok(())
    }

    #[test]
    fn the_runs_keep_the_same_models_after_the_move() -> Tested {
        let space = space_with_old_models()?;
        let both = [Model::Claude, Model::Codex];
        let read = models(space.path(), &both)?;
        adopt_old_models(space.path(), &mut Store::default())?;
        assert_eq!(models(space.path(), &both)?, read);
        Ok(())
    }

    #[test]
    fn agent_settings_that_do_not_validate_leave_the_old_choices_where_they_are() -> Tested {
        let space = space()?;
        put(space.path(), SPACE, r#"{"models":{"chat":"codex"}}"#)?;
        put(
            space.path(),
            AGENT,
            r#"{"version":1,"models":{"chat":"two words"}}"#,
        )?;
        let mut store = Store::default();
        assert!(adopt_old_models(space.path(), &mut store).is_err());
        assert_eq!(
            std::fs::read_to_string(space.path().join(SPACE))?,
            r#"{"models":{"chat":"codex"}}"#
        );
        let read = models(space.path(), &[Model::Claude, Model::Codex])?;
        assert_eq!(model_of(&read, Task::Chat), Some(Model::Codex));
        Ok(())
    }

    #[test]
    fn the_text_defaults_to_literata_medium_and_18_and_keeps_the_author_choice() -> Tested {
        let space = space()?;
        let mut store = Store::default();
        assert_eq!(
            text(space.path(), &mut store, None)?,
            TextSettings::default()
        );
        let next = TextSettings {
            font: Font::Georgia,
            width: Width::Wide,
            size: 20,
        };
        assert_eq!(text(space.path(), &mut store, Some(next))?, next);
        assert_eq!(text(space.path(), &mut store, None)?, next);
        for size in [14, 23, 36] {
            let zoomed = TextSettings { size, ..next };
            assert_eq!(text(space.path(), &mut store, Some(zoomed))?, zoomed);
            assert_eq!(text(space.path(), &mut store, None)?, zoomed);
        }
        for size in [0, 13, 37] {
            let refused = TextSettings { size, ..next };
            assert!(text(space.path(), &mut store, Some(refused)).is_err());
        }
        Ok(())
    }

    #[test]
    fn the_columns_default_to_the_drawn_widths_and_keep_what_the_author_dragged() -> Tested {
        let space = space()?;
        let mut store = Store::default();
        assert_eq!(
            layout(space.path(), &mut store, None)?,
            LayoutSettings::DRAWN
        );
        let next = LayoutSettings {
            navigator: 300,
            panel: 400,
            conversations: false,
        };
        assert_eq!(layout(space.path(), &mut store, Some(next))?, next);
        assert_eq!(layout(space.path(), &mut store, None)?, next);
        let saved = std::fs::read_to_string(space.path().join(".vivarium/space.json"))?;
        assert!(saved.contains(r#""layout":{"conversations":false,"navigator":300,"panel":400}"#));
        let outside = LayoutSettings {
            navigator: 100,
            ..next
        };
        assert!(layout(space.path(), &mut store, Some(outside)).is_err());
        layout(space.path(), &mut store, Some(LayoutSettings::DRAWN))?;
        let saved = std::fs::read_to_string(space.path().join(".vivarium/space.json"))?;
        assert!(
            !saved.contains("layout"),
            "the drawn widths leave nothing behind"
        );
        Ok(())
    }

    #[test]
    fn the_blocks_inserted_last_come_first_and_only_two_are_kept() -> Tested {
        let space = space()?;
        let mut store = Store::default();
        assert!(recent_blocks(space.path(), &mut store, None)?.is_empty());
        for used in ["notice", "bars", "table", "bars"] {
            recent_blocks(space.path(), &mut store, Some(used.into()))?;
        }
        assert_eq!(
            recent_blocks(space.path(), &mut store, None)?,
            ["bars", "table"]
        );
        assert!(recent_blocks(space.path(), &mut store, Some("../x".into())).is_err());
        Ok(())
    }

    #[test]
    fn dictation_defaults_to_spanish_and_option_space_and_keeps_the_author_choice() -> Tested {
        let space = space()?;
        let mut store = Store::default();
        assert_eq!(
            dictation(space.path(), &mut store, None)?,
            DictationSettings::default()
        );
        let next = DictationSettings {
            language: "en".into(),
            shortcut: "Alt+KeyD".into(),
        };
        assert_eq!(
            dictation(space.path(), &mut store, Some(next.clone()))?,
            next
        );
        assert_eq!(dictation(space.path(), &mut store, None)?, next);
        let saved = std::fs::read_to_string(space.path().join(".vivarium/space.json"))?;
        assert!(
            saved.contains(r#""dictation":{"language":"en","shortcut":"Alt+KeyD"}"#),
            "{saved}"
        );
        Ok(())
    }

    #[test]
    fn a_dictation_language_the_model_lacks_or_a_shortcut_that_types_is_refused() -> Tested {
        let space = space()?;
        let mut store = Store::default();
        for (language, shortcut) in [
            ("ja", "Alt+Space"),
            ("es", "Space"),
            ("es", "Shift+KeyD"),
            ("es", "Alt+"),
            ("es", "Alt+Alt"),
            ("es", "Alt+Alt+Space"),
            ("es", "Bogus+Space"),
        ] {
            let next = DictationSettings {
                language: language.into(),
                shortcut: shortcut.into(),
            };
            assert!(
                dictation(space.path(), &mut store, Some(next)).is_err(),
                "{language} {shortcut}"
            );
        }
        assert!(!space.path().join(".vivarium/space.json").exists());
        Ok(())
    }
}
