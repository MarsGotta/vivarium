//! Which assistant does each task.

use std::path::Path;

use serde::{Deserialize, Serialize};
use serde_json::Value;
use ts_rs::TS;

use crate::base::assistants::Model;
use crate::base::error::EngineError;
use crate::store::{Directory, Store, read_setting, write_setting};
use crate::team::assistants::model_choice;
use crate::team::assistants::models::{self, ModelRoute, RawModels};
use crate::team::memory::Layers;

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

/// The key of the space's settings the models were kept under before the agent's settings.
const MODELS: &str = "models";

/// The model a task had in `.vivarium/space.json`, where the choices were kept before.
fn stored(models: Option<&Value>, task: Task) -> Option<Model> {
    models?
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
    let before: Option<Value> = read_setting(root, MODELS)?;
    let space = model_choice::space_models(&Layers::space_only(root)?);
    let own = match work {
        Some(work) => model_choice::work_models(&Layers::open(work)?),
        None => RawModels::default(),
    };
    let routing = models::Routing::default().over(&space).over(&own);
    Ok(Task::ALL
        .into_iter()
        .map(|task| {
            let named = own.provider(task).or_else(|| space.provider(task));
            let model = resolve(
                named.or_else(|| stored(before.as_ref(), task)),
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
pub(crate) fn named_of(route: &ModelRoute, model: Model) -> Option<String> {
    let name = route.model.as_deref()?;
    (name != models::word(model) && models::provider(name) == model).then(|| name.to_owned())
}

/// Moves the models chosen before the agent's settings kept them out of `.vivarium/space.json`, once:
/// each goes to the space's agent settings where they name no model for its task, and the old key
/// goes away. While the agent's settings do not validate nothing moves, and the runs read the old
/// choices where they are.
pub(crate) fn adopt_old_models(root: &Path, store: &mut Store) -> Result<(), EngineError> {
    let Some(models) = read_setting::<Value>(root, MODELS)? else {
        return Ok(());
    };
    let before: Vec<(Task, Model)> = Task::ALL
        .into_iter()
        .filter_map(|task| stored(Some(&models), task).map(|model| (task, model)))
        .collect();
    model_choice::adopt(store, &Layers::space_only(root)?, &before)?;
    write_setting(root, store, MODELS, None::<&Value>)?;
    Ok(())
}

/// The model that does `task` in the space at `root`: the `requested` one when the author asks for it, otherwise the one chosen
/// in Settings, otherwise the default; what the settings of `work` name for the task goes over what the space's do. Whether
/// Codex is there is checked by the run itself, which goes on with Claude when it is not.
pub(crate) fn model_in(
    root: &Path,
    work: Option<&Directory>,
    task: Task,
    requested: Option<Model>,
) -> Result<Model, EngineError> {
    if let Some(model) = requested {
        return Ok(model);
    }
    let chosen = models_in(root, work, &[Model::Claude, Model::Codex])?;
    Ok(chosen
        .iter()
        .find(|choice| choice.task == task)
        .map_or(Model::Claude, |choice| choice.model))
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
}
