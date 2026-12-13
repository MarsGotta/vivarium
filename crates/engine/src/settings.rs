//! What the author chooses in Settings and the space keeps in `.vivarium/space.json`: which model does
//! each task, and how the text looks. Every write goes through the store.

use std::path::Path;

use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};
use ts_rs::TS;

use crate::EngineError;
use crate::store::{self, Store};

/// The work an AI model is asked to do.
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
}

impl Task {
    /// Every task, in the order Settings draws them.
    pub(crate) const ALL: [Task; 7] = [
        Task::Chat,
        Task::Draft,
        Task::Review,
        Task::Consistency,
        Task::Close,
        Task::Migration,
        Task::Presence,
    ];

    /// Whether a run of this task can be done by Codex: the chat, the draft, the review and the
    /// consistency check (owner decision of 2026-12-11) and the presence check; the close and the
    /// migration are Claude's.
    #[must_use]
    pub const fn runs_on_codex(self) -> bool {
        matches!(
            self,
            Task::Chat | Task::Draft | Task::Review | Task::Consistency | Task::Presence
        )
    }

    fn key(self) -> &'static str {
        match self {
            Task::Chat => "chat",
            Task::Draft => "draft",
            Task::Review => "review",
            Task::Consistency => "consistency",
            Task::Close => "close",
            Task::Migration => "migration",
            Task::Presence => "presence",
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
#[derive(Clone, Debug, Serialize, TS)]
pub struct TaskModel {
    pub task: Task,
    pub model: Model,
    /// The models the author can choose for this task: the connected ones that can do it.
    pub offers: Vec<Model>,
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
/// Codex is connected. A task Codex cannot do goes to Claude whatever was saved.
pub(crate) fn resolve(stored: Option<Model>, task: Task, codex_connected: bool) -> Model {
    if !task.runs_on_codex() {
        return Model::Claude;
    }
    match stored {
        Some(Model::Claude) => Model::Claude,
        Some(Model::Codex) if codex_connected => Model::Codex,
        _ if task == Task::Consistency && codex_connected => Model::Codex,
        _ => Model::Claude,
    }
}

fn stored(data: &Map<String, Value>, task: Task) -> Option<Model> {
    data.get("models")?
        .get(task.key())
        .and_then(|value| serde_json::from_value(value.clone()).ok())
}

/// The model of every task in the space.
pub(crate) fn models(root: &Path, connected: &[Model]) -> Result<Vec<TaskModel>, EngineError> {
    let codex_connected = connected.contains(&Model::Codex);
    let (_lock, file) = store::review::space_settings(root)?;
    let data = file.decode::<Map<String, Value>>()?.unwrap_or_default();
    Ok(Task::ALL
        .into_iter()
        .map(|task| TaskModel {
            task,
            model: resolve(stored(&data, task), task, codex_connected),
            offers: connected
                .iter()
                .copied()
                .filter(|model| *model == Model::Claude || task.runs_on_codex())
                .collect(),
        })
        .collect())
}

/// Keeps the model the author chose for a task.
pub(crate) fn choose_model(
    root: &Path,
    store: &mut Store,
    task: Task,
    model: Model,
) -> Result<(), EngineError> {
    let (_lock, mut file) = store::review::space_settings(root)?;
    let mut data = file.decode::<Map<String, Value>>()?.unwrap_or_default();
    let mut chosen = match data.remove("models") {
        Some(Value::Object(chosen)) => chosen,
        _ => Map::new(),
    };
    let value = serde_json::to_value(model).map_err(std::io::Error::other)?;
    if chosen.get(task.key()) != Some(&value) {
        chosen.insert(task.key().to_owned(), value);
        data.insert("models".into(), Value::Object(chosen));
        file.save(store, &data)?;
    }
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
    /// The size in points: 17, 18 or 20.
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

impl TextSettings {
    fn valid(&self) -> bool {
        matches!(self.size, 17 | 18 | 20)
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
        .and_then(|value| serde_json::from_value::<TextSettings>(value).ok())
        .filter(TextSettings::valid)
        .unwrap_or_default())
}

/// The width of the workspace's two side columns, in points, as the author dragged them. A value the
/// author never changed is the width the design draws.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq, Serialize, TS)]
#[serde(default)]
pub struct LayoutSettings {
    /// The navigator, on the left.
    pub navigator: u16,
    /// The panel on the right: the chat, the comments and the versions.
    pub panel: u16,
}

impl LayoutSettings {
    /// The widths the design draws, which the double click on a handle brings back.
    pub const DRAWN: Self = Self {
        navigator: 248,
        panel: 340,
    };
    /// What the navigator may be dragged to.
    pub const NAVIGATOR_RANGE: std::ops::RangeInclusive<u16> = 200..=420;
    /// What the panel may be dragged to.
    pub const PANEL_RANGE: std::ops::RangeInclusive<u16> = 280..=520;

    fn valid(&self) -> bool {
        Self::NAVIGATOR_RANGE.contains(&self.navigator) && Self::PANEL_RANGE.contains(&self.panel)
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
        .and_then(|value| serde_json::from_value::<LayoutSettings>(value).ok())
        .filter(LayoutSettings::valid)
        .unwrap_or_default())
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
        .and_then(|value| serde_json::from_value::<DictationSettings>(value).ok())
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

    fn model_of(tasks: &[TaskModel], task: Task) -> Option<Model> {
        tasks
            .iter()
            .find(|choice| choice.task == task)
            .map(|choice| choice.model)
    }

    #[test]
    fn everything_goes_to_claude_except_consistency_when_codex_is_connected() -> Tested {
        let space = space()?;
        let alone = models(space.path(), &[Model::Claude])?;
        assert_eq!(alone.len(), 7);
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
            let codex_offered = choice.offers.contains(&Model::Codex);
            assert_eq!(
                codex_offered,
                matches!(
                    choice.task,
                    Task::Chat | Task::Draft | Task::Review | Task::Consistency | Task::Presence
                )
            );
        }
        Ok(())
    }

    #[test]
    fn a_choice_is_kept_in_the_space_settings_and_a_missing_model_falls_back_to_claude() -> Tested {
        let space = space()?;
        let mut store = Store::default();
        choose_model(space.path(), &mut store, Task::Review, Model::Codex)?;
        let saved = std::fs::read_to_string(space.path().join(".vivarium/space.json"))?;
        assert_eq!(saved.trim(), r#"{"models":{"review":"codex"}}"#);
        let connected = models(space.path(), &[Model::Claude, Model::Codex])?;
        assert_eq!(model_of(&connected, Task::Review), Some(Model::Codex));
        // Owner decision of 2026-12-11: the chat and the draft can run with Codex too; the close cannot.
        choose_model(space.path(), &mut store, Task::Chat, Model::Codex)?;
        let chat = models(space.path(), &[Model::Claude, Model::Codex])?;
        assert_eq!(model_of(&chat, Task::Chat), Some(Model::Codex));
        assert!(!Task::Close.runs_on_codex() && !Task::Migration.runs_on_codex());
        let dropped = models(space.path(), &[Model::Claude])?;
        assert_eq!(model_of(&dropped, Task::Review), Some(Model::Claude));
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
        let refused = TextSettings { size: 19, ..next };
        assert!(text(space.path(), &mut store, Some(refused)).is_err());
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
        };
        assert_eq!(layout(space.path(), &mut store, Some(next))?, next);
        assert_eq!(layout(space.path(), &mut store, None)?, next);
        let saved = std::fs::read_to_string(space.path().join(".vivarium/space.json"))?;
        assert!(saved.contains(r#""layout":{"navigator":300,"panel":400}"#));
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
