//! Changes to the templates and settings of a tree.

use super::*;

fn voice(engine: &Engine, to: Option<&str>, help: Option<&str>) -> Result<(), EngineError> {
    let edit = TemplatePropertyEdit {
        name: to.map(str::to_owned),
        help: help.map(str::to_owned),
        ..TemplatePropertyEdit::default()
    };
    engine.change_template_property(WORK, WHO, "Voz", &edit)?;
    Ok(())
}

/// Each change to a template, what it is asked as and what the templates page calls for it.
fn template_changes() -> Vec<(Value, Setup)> {
    vec![
        (json!({ "action": "reset", "template": WHO }), |engine| {
            Ok(engine.reset_template(WORK, WHO)?)
        }),
        (
            json!({ "action": "arrange", "template": WHO, "places": [{ "name": "Voz", "shown": true }] }),
            |engine| {
                let places = [TemplatePlace {
                    name: "Voz".to_owned(),
                    shown_at_creation: true,
                }];
                Ok(engine.arrange_template(WORK, WHO, &places)?)
            },
        ),
        (
            json!({ "action": "new", "title": "Canción", "group": "Canciones" }),
            |engine| {
                engine.create_template_in(WORK, "Canción", Some("Canciones"), None)?;
                Ok(())
            },
        ),
        (
            json!({ "action": "rename", "template": WHO, "title": "Persona" }),
            |engine| Ok(engine.rename_template_in(WORK, WHO, "Persona", None)?),
        ),
        (
            json!({ "action": "change_property", "template": WHO, "name": "Voz", "to": "Timbre" }),
            |engine| Ok(voice(engine, Some("Timbre"), None)?),
        ),
        (
            json!({ "action": "change_property", "template": WHO, "name": "Voz", "help": "Cómo suena" }),
            |engine| Ok(voice(engine, None, Some("Cómo suena"))?),
        ),
        (
            json!({ "action": "holds", "template": WHO, "name": "Voz", "holds": "list" }),
            |engine| {
                engine.change_template_holds(WORK, WHO, "Voz", "list")?;
                Ok(())
            },
        ),
        (
            json!({ "action": "remove_property", "template": WHO, "name": "Voz" }),
            |engine| Ok(engine.remove_template_property(WORK, WHO, "Voz")?),
        ),
    ]
}

#[tokio::test]
async fn a_template_is_changed_as_its_page_changes_it() -> Test {
    for (asked, direct) in template_changes() {
        // A new one is a new file, which the app has no «Deshacer» for.
        let undone = asked["action"] != "new";
        planned("template", with_voice, asked, direct, undone).await?;
    }
    Ok(())
}

fn with_dials(engine: &Engine) -> Test {
    let edit = SpeciesEdit {
        released: Some("together".to_owned()),
        ..SpeciesEdit::default()
    };
    engine.set_species(WORK, &edit)?;
    Ok(())
}

fn settings() -> Vec<(Value, Setup)> {
    vec![
        (
            json!({ "action": "set", "outline_name": "Temario", "dash": "list" }),
            |engine| {
                let edit = SpeciesEdit {
                    outline_name: Some("Temario".to_owned()),
                    dash: Some("list".to_owned()),
                    ..SpeciesEdit::default()
                };
                engine.set_species(WORK, &edit)?;
                Ok(())
            },
        ),
        (
            json!({ "action": "level", "level": "part", "singular": "Entrega", "plural": "Entregas", "gender": "feminine" }),
            |engine| {
                let mut levels = engine.species(WORK)?.levels;
                for level in levels.iter_mut().filter(|level| level.id == "part") {
                    level.singular = "Entrega".to_owned();
                    level.plural = "Entregas".to_owned();
                    level.gender = "feminine".to_owned();
                }
                let edit = SpeciesEdit {
                    levels: Some(levels),
                    ..SpeciesEdit::default()
                };
                engine.set_species(WORK, &edit)?;
                Ok(())
            },
        ),
    ]
}

#[tokio::test]
async fn the_settings_of_the_tree_are_changed_as_their_window_changes_them() -> Test {
    for (asked, direct) in settings() {
        // The first setting of a work makes its file; later ones rewrite it and can be taken back.
        planned("tree", nothing, asked.clone(), direct, false).await?;
        planned("tree", with_dials, asked, direct, true).await?;
    }
    Ok(())
}

#[tokio::test]
async fn a_template_or_setting_that_is_not_there_or_already_so_is_not_proposed() -> Test {
    let room = room().await?;
    with_voice(&room.engine)?;
    for (area, asked, because) in [
        (
            "template",
            json!({ "action": "reset", "template": "nadie" }),
            "nadie",
        ),
        (
            "template",
            json!({ "action": "add_property", "template": WHO, "name": "Voz", "holds": "text" }),
            "already",
        ),
        (
            "template",
            json!({ "action": "remove_property", "template": WHO, "name": "Nada" }),
            "Nada",
        ),
        ("tree", json!({ "action": "set", "dash": "otro" }), "one of"),
        (
            "tree",
            json!({ "action": "level", "level": "tomo", "singular": "Tomo" }),
            "tomo",
        ),
    ] {
        refused(&room, area, json!([asked]), because).await?;
    }
    Ok(())
}
