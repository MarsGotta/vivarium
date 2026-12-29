//! Templates, species and a root's properties (P6, P26, P28).

use tauri::State;
use vivarium_engine::{
    Engine, HoldsPreview, NewRelation, PropertyChange, RootProperties, SpeciesEdit, SpeciesLevel,
    SpeciesView, TemplatePlace, TemplatePropertyEdit, TemplateSwitch, TemplateView,
};

use super::{Reply, blocking};
use crate::shell;

area!(
    root_properties,
    change_root_property,
    templates,
    create_template,
    rename_template,
    arrange_template,
    remove_template_property,
    preview_template_holds,
    change_template_holds,
    delete_template,
    preview_root_template,
    change_root_template,
    reset_template,
    copy_template,
    species,
    set_species,
    add_level,
    remove_level,
    undo_level,
    create_connection_root,
    undo_template_change,
    add_template_property,
    change_template_property,
);

/// What a root says about itself, with its history.
#[tauri::command]
async fn root_properties(
    engine: State<'_, Engine>,
    work_id: String,
    root_id: String,
) -> Reply<RootProperties> {
    blocking(&engine, move |engine| {
        engine.root_properties(&work_id, &root_id)
    })
    .await
}

/// Makes one change to a root's properties or connections.
#[tauri::command]
async fn change_root_property(
    engine: State<'_, Engine>,
    work_id: String,
    root_id: String,
    base: String,
    change: PropertyChange,
) -> Reply<RootProperties> {
    blocking(&engine, move |engine| {
        engine.change_root_property(&work_id, &root_id, &base, &change)
    })
    .await
}

/// The templates of a work.
#[tauri::command]
async fn templates(engine: State<'_, Engine>, work_id: String) -> Reply<Vec<TemplateView>> {
    blocking(&engine, move |engine| engine.templates(&work_id)).await
}

/// Makes or duplicates a template.
#[tauri::command]
async fn create_template(
    engine: State<'_, Engine>,
    work_id: String,
    title: String,
    group: Option<String>,
    from: Option<String>,
) -> Reply<String> {
    blocking(&engine, move |engine| {
        engine.create_template_in(&work_id, &title, group.as_deref(), from.as_deref())
    })
    .await
}

/// Renames a template.
#[tauri::command]
async fn rename_template(
    engine: State<'_, Engine>,
    work_id: String,
    id: String,
    title: String,
    group: Option<String>,
) -> Reply<()> {
    blocking(&engine, move |engine| {
        engine.rename_template_in(&work_id, &id, &title, group.as_deref())
    })
    .await
}

/// Reorders a template's properties.
#[tauri::command]
async fn arrange_template(
    engine: State<'_, Engine>,
    work_id: String,
    id: String,
    places: Vec<TemplatePlace>,
) -> Reply<()> {
    blocking(&engine, move |engine| {
        engine.arrange_template(&work_id, &id, &places)
    })
    .await
}

/// Takes a property out of a template.
#[tauri::command]
async fn remove_template_property(
    engine: State<'_, Engine>,
    work_id: String,
    id: String,
    name: String,
) -> Reply<()> {
    blocking(&engine, move |engine| {
        engine.remove_template_property(&work_id, &id, &name)
    })
    .await
}

/// What changing what a property holds would link.
#[tauri::command]
async fn preview_template_holds(
    engine: State<'_, Engine>,
    work_id: String,
    id: String,
    name: String,
    holds: String,
) -> Reply<HoldsPreview> {
    blocking(&engine, move |engine| {
        engine.preview_template_holds(&work_id, &id, &name, &holds)
    })
    .await
}

/// Changes what a property holds.
#[tauri::command]
async fn change_template_holds(
    engine: State<'_, Engine>,
    work_id: String,
    id: String,
    name: String,
    holds: String,
) -> Reply<()> {
    blocking(&engine, move |engine| {
        engine.change_template_holds(&work_id, &id, &name, &holds)
    })
    .await
}

/// Deletes a template.
#[tauri::command]
async fn delete_template(engine: State<'_, Engine>, work_id: String, id: String) -> Reply<u32> {
    blocking(&engine, move |engine| engine.delete_template(&work_id, &id)).await
}

/// What another template would give a root.
#[tauri::command]
async fn preview_root_template(
    engine: State<'_, Engine>,
    work_id: String,
    root_id: String,
    id: String,
) -> Reply<TemplateSwitch> {
    blocking(&engine, move |engine| {
        engine.preview_root_template(&work_id, &root_id, &id)
    })
    .await
}

/// Gives a root another template.
#[tauri::command]
async fn change_root_template(
    engine: State<'_, Engine>,
    work_id: String,
    root_id: String,
    id: String,
) -> Reply<()> {
    blocking(&engine, move |engine| {
        engine.change_root_template(&work_id, &root_id, &id)
    })
    .await
}

/// Puts a template back as the species has it.
#[tauri::command]
async fn reset_template(engine: State<'_, Engine>, work_id: String, id: String) -> Reply<()> {
    blocking(&engine, move |engine| engine.reset_template(&work_id, &id)).await
}

/// Copies a template to another work.
#[tauri::command]
async fn copy_template(
    engine: State<'_, Engine>,
    work_id: String,
    id: String,
    to_work_id: String,
) -> Reply<()> {
    blocking(&engine, move |engine| {
        engine.copy_template(&work_id, &id, &to_work_id)
    })
    .await
}

/// What the work's species decides.
#[tauri::command]
async fn species(engine: State<'_, Engine>, work_id: String) -> Reply<SpeciesView> {
    blocking(&engine, move |engine| engine.species(&work_id)).await
}

/// Makes a connection into a relationship of its own.
#[tauri::command]
async fn create_connection_root(
    engine: State<'_, Engine>,
    work_id: String,
    root_id: String,
    base: String,
    with: String,
) -> Reply<NewRelation> {
    let date = shell::decision_date();
    blocking(&engine, move |engine| {
        engine.create_connection_root(&work_id, &root_id, &base, &with, &date)
    })
    .await
}

/// Adds a property to a template.
#[tauri::command]
async fn add_template_property(
    engine: State<'_, Engine>,
    work_id: String,
    id: String,
    edit: TemplatePropertyEdit,
) -> Reply<()> {
    blocking(&engine, move |engine| {
        engine.add_template_property(&work_id, &id, &edit)
    })
    .await
}

/// Changes a property of a template.
#[tauri::command]
async fn change_template_property(
    engine: State<'_, Engine>,
    work_id: String,
    id: String,
    name: String,
    edit: TemplatePropertyEdit,
) -> Reply<u32> {
    blocking(&engine, move |engine| {
        engine.change_template_property(&work_id, &id, &name, &edit)
    })
    .await
}

/// Takes back the last change to templates or to a root's template.
#[tauri::command]
async fn undo_template_change(engine: State<'_, Engine>, work_id: String) -> Reply<()> {
    blocking(&engine, move |engine| engine.undo_template_change(&work_id)).await
}

/// Changes settings of the tree.
#[tauri::command]
async fn set_species(
    engine: State<'_, Engine>,
    work_id: String,
    edit: SpeciesEdit,
) -> Reply<SpeciesView> {
    blocking(&engine, move |engine| engine.set_species(&work_id, &edit)).await
}

/// Names a level above the others.
#[tauri::command]
async fn add_level(
    engine: State<'_, Engine>,
    work_id: String,
    level: SpeciesLevel,
) -> Reply<SpeciesView> {
    blocking(&engine, move |engine| engine.add_level(&work_id, &level)).await
}

/// Takes back the last level put on top or taken away.
#[tauri::command]
async fn undo_level(engine: State<'_, Engine>, work_id: String) -> Reply<SpeciesView> {
    blocking(&engine, move |engine| engine.undo_level(&work_id)).await
}

/// Takes a level away.
#[tauri::command]
async fn remove_level(
    engine: State<'_, Engine>,
    work_id: String,
    level_id: String,
    note_title: String,
) -> Reply<SpeciesView> {
    blocking(&engine, move |engine| {
        engine.remove_level(&work_id, &level_id, &note_title)
    })
    .await
}
