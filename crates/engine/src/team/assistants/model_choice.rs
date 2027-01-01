//! The models of each task, from the files and back into them. The routing a launch uses is the app's
//! defaults with the space's `settings.json` and then the work's laid over them. What the author picks in
//! Settings goes into the space's file through the store; a file that does not validate is never rewritten.

use std::io;
use std::path::Path;

use serde_json::{Map, Value};

use crate::base::assistants::Model;
use crate::base::error::EngineError;
use crate::store::outcomes::FOLDER;
use crate::store::{self, Directory, Store};
use crate::team::assistants::effort::Effort;
use crate::team::assistants::models::{RawModels, Routing, TaskRoute, task_routes, word};
use crate::team::assistants::tasks::Task;
use crate::team::memory::{self, AgentLayer, Layers, Settings};

/// The settings one layer holds, or nothing when it has none or it is not used.
fn layer_settings(layers: &Layers, layer: AgentLayer) -> Option<Settings> {
    let text = layers.text(layer, "settings.json").ok()??;
    memory::read(&text).ok()
}

/// The route of every task now: the defaults, the space's layer and the work's. A file that is not used
/// leaves the layers below it speaking, as it does for the caps.
pub(crate) fn routing(layers: &Layers) -> Routing {
    [AgentLayer::Space, AgentLayer::Work]
        .into_iter()
        .filter_map(|layer| layer_settings(layers, layer))
        .fold(Routing::default(), |routing, layer| {
            routing.over(layer.models())
        })
}

/// The `models` block of the space's own file: nothing when it has none or it is not used.
pub(crate) fn space_models(layers: &Layers) -> RawModels {
    layer_settings(layers, AgentLayer::Space)
        .map(|settings| settings.models().clone())
        .unwrap_or_default()
}

/// The `models` block of the work's own file: nothing when it has none or it is not used.
pub(crate) fn work_models(layers: &Layers) -> RawModels {
    layer_settings(layers, AgentLayer::Work)
        .map(|settings| settings.models().clone())
        .unwrap_or_default()
}

/// What Settings shows: the space's own choices over the defaults, task by task, with who may run each.
pub(crate) fn space_routes(layers: &Layers, codex_connected: bool) -> Vec<TaskRoute> {
    task_routes(&space_models(layers), codex_connected)
}

fn invalid(why: &str) -> EngineError {
    EngineError::Invalid(why.to_owned())
}

/// The file's data as a JSON object, or an empty one when there is no file. A file that is not valid
/// settings stays as it is: the author mends it, and nothing here writes over it.
fn held_data(held: Option<&[u8]>) -> Result<Map<String, Value>, EngineError> {
    let Some(bytes) = held else {
        return Ok(Map::new());
    };
    let text =
        std::str::from_utf8(bytes).map_err(|_| invalid("the settings are not plain text"))?;
    if text.trim().is_empty() {
        return Ok(Map::new());
    }
    memory::read(text).map_err(|_| invalid("the settings file is not valid"))?;
    match serde_json::from_str(text) {
        Ok(Value::Object(data)) => Ok(data),
        _ => Err(invalid("the settings file is not valid")),
    }
}

/// The `models` block of the file's data, made when it has none.
fn models_of(data: &mut Map<String, Value>) -> Result<&mut Map<String, Value>, EngineError> {
    data.entry("version").or_insert(Value::from(1));
    data.entry("models")
        .or_insert_with(|| Value::Object(Map::new()))
        .as_object_mut()
        .ok_or_else(|| invalid("the models of the settings are not valid"))
}

/// The route of one task in the file's data with the model and the effort the author picked. A choice of
/// nothing takes the key away, so the default speaks; the fallback she wrote by hand stays.
fn set_route(
    data: &mut Map<String, Value>,
    task: Task,
    (model, effort): (Option<&str>, Option<Effort>),
) -> Result<(), EngineError> {
    let models = models_of(data)?;
    let mut route = match models.remove(task.file_key()) {
        Some(Value::Object(route)) => route,
        Some(Value::String(name)) => Map::from_iter([("model".to_owned(), Value::String(name))]),
        _ => Map::new(),
    };
    route.remove("model");
    route.remove("effort");
    if let Some(model) = model {
        route.insert("model".to_owned(), Value::from(model));
    }
    if let Some(effort) = effort {
        route.insert(
            "effort".to_owned(),
            serde_json::to_value(effort).map_err(io::Error::other)?,
        );
    }
    if !route.is_empty() {
        models.insert(task.file_key().to_owned(), Value::Object(route));
    }
    if models.is_empty() {
        data.remove("models");
    }
    Ok(())
}

/// The route of one task with a model named where it names none: a route that already names one keeps it,
/// and its effort and fallback stay.
fn name_model(data: &mut Map<String, Value>, task: Task, name: &str) -> Result<(), EngineError> {
    let models = models_of(data)?;
    match models.get_mut(task.file_key()) {
        None => {
            let route = Map::from_iter([("model".to_owned(), Value::from(name))]);
            models.insert(task.file_key().to_owned(), Value::Object(route));
        }
        Some(Value::Object(route)) => {
            route.entry("model").or_insert(Value::from(name));
        }
        Some(_) => {}
    }
    Ok(())
}

/// The text the file will hold with its data: checked as settings again before it goes anywhere.
fn written(data: &Map<String, Value>, held: Option<&[u8]>) -> Result<String, EngineError> {
    let held = held.and_then(|bytes| std::str::from_utf8(bytes).ok());
    let mut text = memory::pretty(data, held).map_err(io::Error::other)?;
    text.push('\n');
    memory::read(&text).map_err(|_| invalid("that model is not valid"))?;
    Ok(text)
}

/// Puts the text where the file is: a new file, or the same file with other bytes.
fn keep(
    store: &mut Store,
    (directory, relative): (&Directory, &Path),
    held: Option<Vec<u8>>,
    text: &str,
) -> Result<(), EngineError> {
    match held {
        None => store
            .create_inside(directory, relative, text.as_bytes(), true)
            .map_err(|error| match error.kind() {
                io::ErrorKind::AlreadyExists => EngineError::ExternalEditConflict,
                _ => error.into(),
            }),
        Some(bytes) if bytes == text.as_bytes() => Ok(()),
        Some(bytes) => {
            Ok(store.write_inside(directory, relative, text.as_bytes(), &store::hash(&bytes))?)
        }
    }
}

/// Changes the space's `settings.json` through the store: its data as it is now, changed by `change`.
fn change_space_file(
    store: &mut Store,
    layers: &Layers,
    change: impl FnOnce(&mut Map<String, Value>) -> Result<(), EngineError>,
) -> Result<(), EngineError> {
    let directory = layers
        .directory(AgentLayer::Space)
        .ok_or_else(|| invalid("no space is open"))?;
    let relative = Path::new(FOLDER).join("settings.json");
    let held = match directory.read(&relative) {
        Ok(bytes) => Some(bytes),
        Err(error) if error.kind() == io::ErrorKind::NotFound => None,
        Err(error) => return Err(error.into()),
    };
    let mut data = held_data(held.as_deref())?;
    change(&mut data)?;
    let text = written(&data, held.as_deref())?;
    keep(store, (directory, &relative), held, &text)
}

/// Keeps the author's choice of model and effort for a task in the space's `settings.json`.
pub(crate) fn choose(
    store: &mut Store,
    layers: &Layers,
    task: Task,
    choice: (Option<&str>, Option<Effort>),
) -> Result<(), EngineError> {
    change_space_file(store, layers, |data| set_route(data, task, choice))
}

/// Puts into the space's `settings.json` who ran each task before it kept the models, where it names no
/// model for that task yet.
pub(crate) fn adopt(
    store: &mut Store,
    layers: &Layers,
    before: &[(Task, Model)],
) -> Result<(), EngineError> {
    if before.is_empty() {
        return Ok(());
    }
    change_space_file(store, layers, |data| {
        before
            .iter()
            .try_for_each(|(task, model)| name_model(data, *task, word(*model)))
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::team::assistants::models::ModelRoute;

    type Tested = Result<(), Box<dyn std::error::Error>>;

    fn space() -> Result<tempfile::TempDir, io::Error> {
        let dir = tempfile::tempdir()?;
        std::fs::create_dir_all(dir.path().join(FOLDER))?;
        Ok(dir)
    }

    fn file(dir: &Path, text: &str) -> io::Result<()> {
        std::fs::write(dir.join(FOLDER).join("settings.json"), text)
    }

    fn route_of(routing: &Routing, task: Task) -> ModelRoute {
        routing.route(task).clone()
    }

    #[test]
    fn the_work_lays_its_models_over_the_space_and_the_space_over_the_defaults() -> Tested {
        let space = space()?;
        let work = space.path().join("novel");
        std::fs::create_dir_all(work.join(FOLDER))?;
        file(
            space.path(),
            r#"{"version":1,"models":{"chat":"opus","close":"sonnet"}}"#,
        )?;
        file(
            &work,
            r#"{"version":1,"models":{"chat":{"effort":"high"}}}"#,
        )?;
        let layers = Layers::open(&store::Directory::open(&work)?)?;
        let routing = routing(&layers);
        let chat = route_of(&routing, Task::Chat);
        assert_eq!(chat.model.as_deref(), Some("opus"));
        assert_eq!(chat.effort, Some(Effort::High));
        assert_eq!(
            route_of(&routing, Task::Close).model.as_deref(),
            Some("sonnet")
        );
        assert_eq!(
            route_of(&routing, Task::Presence).model.as_deref(),
            Some("haiku")
        );
        Ok(())
    }

    #[test]
    fn a_file_that_does_not_validate_leaves_the_defaults_speaking() -> Tested {
        let space = space()?;
        file(
            space.path(),
            r#"{"version":1,"models":{"chat":"two words"}}"#,
        )?;
        let layers = Layers::space_only(space.path())?;
        assert_eq!(routing(&layers), Routing::default());
        Ok(())
    }

    #[test]
    fn a_choice_is_kept_in_the_spaces_file_and_taken_back_by_choosing_nothing() -> Tested {
        let space = space()?;
        let mut store = Store::default();
        let layers = Layers::space_only(space.path())?;
        choose(
            &mut store,
            &layers,
            Task::Close,
            (Some("opus"), Some(Effort::High)),
        )?;
        let saved = std::fs::read_to_string(space.path().join(FOLDER).join("settings.json"))?;
        assert!(saved.contains(r#""close""#) && saved.contains(r#""version": 1"#));
        let rows = space_routes(&layers, false);
        let close = rows.iter().find(|row| row.task == Task::Close);
        assert_eq!(
            close.map(|row| row.chosen.model.as_deref()),
            Some(Some("opus"))
        );
        choose(&mut store, &layers, Task::Close, (None, None))?;
        let saved = std::fs::read_to_string(space.path().join(FOLDER).join("settings.json"))?;
        assert!(!saved.contains("models"), "{saved}");
        Ok(())
    }

    #[test]
    fn a_choice_keeps_the_caps_and_the_fallback_the_author_wrote() -> Tested {
        let space = space()?;
        file(
            space.path(),
            r#"{"version":1,"caps":{"author":900},"models":{"light":{"model":"haiku","fallback":["opus"]}}}"#,
        )?;
        let mut store = Store::default();
        let layers = Layers::space_only(space.path())?;
        choose(&mut store, &layers, Task::Light, (Some("sonnet"), None))?;
        let saved = std::fs::read_to_string(space.path().join(FOLDER).join("settings.json"))?;
        assert!(
            saved.contains(r#""author": 900"#) && saved.contains(r#""opus""#),
            "{saved}"
        );
        assert!(saved.contains(r#""model": "sonnet""#), "{saved}");
        Ok(())
    }

    #[test]
    fn a_file_that_is_not_valid_or_is_newer_is_never_rewritten() -> Tested {
        for text in [
            "not json",
            r#"{"version":2}"#,
            r#"{"models":{"chat":"a b"}}"#,
        ] {
            let space = space()?;
            file(space.path(), text)?;
            let layers = Layers::space_only(space.path())?;
            let mut store = Store::default();
            assert!(choose(&mut store, &layers, Task::Chat, (Some("opus"), None)).is_err());
            let kept = std::fs::read_to_string(space.path().join(FOLDER).join("settings.json"))?;
            assert_eq!(kept, text);
        }
        let space = space()?;
        let layers = Layers::space_only(space.path())?;
        let mut store = Store::default();
        assert!(choose(&mut store, &layers, Task::Chat, (Some("--model"), None)).is_err());
        assert!(!space.path().join(FOLDER).join("settings.json").exists());
        Ok(())
    }
}
