//! The models of each task, from the files and back into them. The routing a launch uses is the app's
//! defaults with the space's `settings.json` and then the work's laid over them. What the author picks in
//! Settings goes into the space's file through the store; a file that does not validate is never rewritten.

use std::io;
use std::path::Path;

use serde_json::{Map, Value};

use super::layers::{FOLDER, Layers};
use super::memory::AgentLayer;
use super::models::{Duty, DutyRoute, Effort, Routing, duty_routes};
use super::settings::{self, Settings};
use crate::error::EngineError;
use crate::store::{self, Directory, Store};

/// The settings one layer holds, or nothing when it has none or it is not used.
fn layer_settings(layers: &Layers, layer: AgentLayer) -> Option<Settings> {
    let text = layers.text(layer, "settings.json").ok()??;
    settings::read(&text).ok()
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

/// What Settings shows: the space's own choices over the defaults, task by task.
pub(crate) fn space_routes(layers: &Layers) -> Vec<DutyRoute> {
    let space = layer_settings(layers, AgentLayer::Space)
        .map(|settings| settings.models().clone())
        .unwrap_or_default();
    duty_routes(&space)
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
    settings::read(text).map_err(|_| invalid("the settings file is not valid"))?;
    match serde_json::from_str(text) {
        Ok(Value::Object(data)) => Ok(data),
        _ => Err(invalid("the settings file is not valid")),
    }
}

/// The route of one duty in the file's data with the model and the effort the author picked. A choice of
/// nothing takes the key away, so the default speaks; the fallback she wrote by hand stays.
fn set_route(
    data: &mut Map<String, Value>,
    duty: Duty,
    (model, effort): (Option<&str>, Option<Effort>),
) -> Result<(), EngineError> {
    data.entry("version").or_insert(Value::from(1));
    let models = data
        .entry("models")
        .or_insert_with(|| Value::Object(Map::new()))
        .as_object_mut()
        .ok_or_else(|| invalid("the models of the settings are not valid"))?;
    let mut route = match models.remove(duty.key()) {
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
        models.insert(duty.key().to_owned(), Value::Object(route));
    }
    if models.is_empty() {
        data.remove("models");
    }
    Ok(())
}

/// The text the settings file will hold once the author's choice for a duty is in it. It is checked as
/// settings again before it goes anywhere.
fn rendered(
    held: Option<&[u8]>,
    duty: Duty,
    choice: (Option<&str>, Option<Effort>),
) -> Result<String, EngineError> {
    let mut data = held_data(held)?;
    set_route(&mut data, duty, choice)?;
    let mut text = serde_json::to_string_pretty(&data).map_err(io::Error::other)?;
    text.push('\n');
    settings::read(&text).map_err(|_| invalid("that model is not valid"))?;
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

/// Keeps the author's choice of model and effort for a duty in the space's `settings.json`.
pub(crate) fn choose(
    store: &mut Store,
    layers: &Layers,
    duty: Duty,
    choice: (Option<&str>, Option<Effort>),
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
    let text = rendered(held.as_deref(), duty, choice)?;
    keep(store, (directory, &relative), held, &text)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::agent::models::ModelRoute;

    type Tested = Result<(), Box<dyn std::error::Error>>;

    fn space() -> Result<tempfile::TempDir, io::Error> {
        let dir = tempfile::tempdir()?;
        std::fs::create_dir_all(dir.path().join(FOLDER))?;
        Ok(dir)
    }

    fn file(dir: &Path, text: &str) -> io::Result<()> {
        std::fs::write(dir.join(FOLDER).join("settings.json"), text)
    }

    fn route_of(routing: &Routing, duty: Duty) -> ModelRoute {
        routing.route(duty).clone()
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
        let chat = route_of(&routing, Duty::Chat);
        assert_eq!(chat.model.as_deref(), Some("opus"));
        assert_eq!(chat.effort, Some(Effort::High));
        assert_eq!(
            route_of(&routing, Duty::Close).model.as_deref(),
            Some("sonnet")
        );
        assert_eq!(
            route_of(&routing, Duty::Presence).model.as_deref(),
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
            Duty::Close,
            (Some("opus"), Some(Effort::High)),
        )?;
        let saved = std::fs::read_to_string(space.path().join(FOLDER).join("settings.json"))?;
        assert!(saved.contains(r#""close""#) && saved.contains(r#""version": 1"#));
        let rows = space_routes(&layers);
        let close = rows.iter().find(|row| row.duty == Duty::Close);
        assert_eq!(
            close.map(|row| row.chosen.model.as_deref()),
            Some(Some("opus"))
        );
        choose(&mut store, &layers, Duty::Close, (None, None))?;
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
        choose(&mut store, &layers, Duty::Light, (Some("sonnet"), None))?;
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
            assert!(choose(&mut store, &layers, Duty::Chat, (Some("opus"), None)).is_err());
            let kept = std::fs::read_to_string(space.path().join(FOLDER).join("settings.json"))?;
            assert_eq!(kept, text);
        }
        let space = space()?;
        let layers = Layers::space_only(space.path())?;
        let mut store = Store::default();
        assert!(choose(&mut store, &layers, Duty::Chat, (Some("--model"), None)).is_err());
        assert!(!space.path().join(FOLDER).join("settings.json").exists());
        Ok(())
    }
}
