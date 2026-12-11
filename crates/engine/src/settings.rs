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
}

impl Task {
    /// Every task, in the order Settings draws them.
    pub(crate) const ALL: [Task; 6] = [
        Task::Chat,
        Task::Draft,
        Task::Review,
        Task::Consistency,
        Task::Close,
        Task::Migration,
    ];

    /// Whether a run of this task can be done by Codex. The review and the consistency check are
    /// the runs Vivarium starts Codex for; every other task is Claude's alone.
    #[must_use]
    pub const fn runs_on_codex(self) -> bool {
        matches!(self, Task::Review | Task::Consistency)
    }

    fn key(self) -> &'static str {
        match self {
            Task::Chat => "chat",
            Task::Draft => "draft",
            Task::Review => "review",
            Task::Consistency => "consistency",
            Task::Close => "close",
            Task::Migration => "migration",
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
        assert_eq!(alone.len(), 6);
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
                matches!(choice.task, Task::Review | Task::Consistency)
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
        choose_model(space.path(), &mut store, Task::Chat, Model::Codex)?;
        let chat = models(space.path(), &[Model::Claude, Model::Codex])?;
        assert_eq!(model_of(&chat, Task::Chat), Some(Model::Claude));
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
}
