//! The roots of a work, their properties and their templates.

use super::{Reply, blocking};
use tauri::State;
use vivarium_engine::{
    AdditionOptions, AdditionOutcome, AdditionRequest, AdditionSource, AdditionTarget, Engine,
    HoldsPreview, LinkAt, MapEdgeDetail, NewRelation, NewRootRequest, PartAddition, PropertyChange,
    RemovedProperty, RootCatalogue, RootContext, RootEdits, RootFact, RootFieldEdit, RootFill,
    RootKnowledge, RootMediaEdit, RootPageData, RootProperties, RootProposals, RootView,
    TemplatePlace, TemplatePropertyEdit, TemplateSwitch, TemplateView, UsedProperty,
};

area! {
    addition_options,
    addition_target,
    add_to_root,
    create_addition_root,
    undo_addition,
    part_additions,
    root_facts,
    root_page,
    used_properties,
    describe_root,
    remove_root_property,
    undo_root_removal,
    list_roots,
    open_root,
    peek_root,
    set_root_fields,
    create_root,
    save_root,
    rename_root,
    create_root_group,
    reorder_roots,
    move_root_to_group,
    root_relations,
    create_relation,
    deprecate_root,
    delete_root,
    reactivate_root,
    set_root_type,
    set_root_context,
    edit_root_media,
    stop_fill,
    fill_root,
    root_proposals,
    root_knowledge,
    map_edge,
    add_link,
    change_link,
    repair_link,
    remove_link,
    hide_text_link,
    dismiss_suggestion,
    change_relation_end,
    change_relation_label,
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
    create_connection_root,
    add_template_property,
    change_template_property,
    undo_template_change,
}

#[tauri::command]
async fn addition_options(
    engine: State<'_, Engine>,
    work_id: String,
    source: AdditionSource,
) -> Reply<AdditionOptions> {
    blocking(&engine, move |engine| {
        engine.addition_options(&work_id, &source)
    })
    .await
}

#[tauri::command]
async fn addition_target(
    engine: State<'_, Engine>,
    work_id: String,
    root_id: String,
) -> Reply<AdditionTarget> {
    blocking(&engine, move |engine| {
        engine.addition_target(&work_id, &root_id)
    })
    .await
}

#[tauri::command]
async fn add_to_root(
    engine: State<'_, Engine>,
    work_id: String,
    request: AdditionRequest,
) -> Reply<AdditionOutcome> {
    blocking(&engine, move |engine| {
        engine.add_to_root(&work_id, &request)
    })
    .await
}

#[tauri::command]
async fn create_addition_root(
    engine: State<'_, Engine>,
    work_id: String,
    request: NewRootRequest,
) -> Reply<AdditionOutcome> {
    blocking(&engine, move |engine| {
        engine.create_addition_root(&work_id, &request)
    })
    .await
}

#[tauri::command]
async fn undo_addition(engine: State<'_, Engine>, work_id: String, id: String) -> Reply<()> {
    blocking(&engine, move |engine| engine.undo_addition(&work_id, &id)).await
}

#[tauri::command]
async fn part_additions(
    engine: State<'_, Engine>,
    work_id: String,
    document: String,
) -> Reply<Vec<PartAddition>> {
    blocking(&engine, move |engine| {
        engine.part_additions(&work_id, &document)
    })
    .await
}

#[tauri::command]
async fn root_facts(
    engine: State<'_, Engine>,
    work_id: String,
    root_id: String,
) -> Reply<Vec<RootFact>> {
    blocking(&engine, move |engine| engine.root_facts(&work_id, &root_id)).await
}

/// The line of a root and its sources.
#[tauri::command]
async fn root_page(
    engine: State<'_, Engine>,
    work_id: String,
    root_id: String,
) -> Reply<RootPageData> {
    blocking(&engine, move |engine| engine.root_page(&work_id, &root_id)).await
}

/// The properties the roots of a work use.
#[tauri::command]
async fn used_properties(engine: State<'_, Engine>, work_id: String) -> Reply<Vec<UsedProperty>> {
    blocking(&engine, move |engine| engine.used_properties(&work_id)).await
}

/// Writes the line of a root.
#[tauri::command]
async fn describe_root(
    engine: State<'_, Engine>,
    work_id: String,
    root_id: String,
    base: String,
    words: String,
) -> Reply<String> {
    blocking(&engine, move |engine| {
        engine.describe_root(&work_id, &root_id, &base, &words)
    })
    .await
}

/// Takes a property out of a root.
#[tauri::command]
async fn remove_root_property(
    engine: State<'_, Engine>,
    work_id: String,
    root_id: String,
    base: String,
    name: String,
) -> Reply<RemovedProperty> {
    blocking(&engine, move |engine| {
        engine.remove_root_property(&work_id, &root_id, &base, &name)
    })
    .await
}

/// Takes a removal back.
#[tauri::command]
async fn undo_root_removal(engine: State<'_, Engine>, work_id: String, undo: String) -> Reply<()> {
    blocking(&engine, move |engine| {
        engine.undo_root_removal(&work_id, &undo)
    })
    .await
}

#[tauri::command]
async fn list_roots(engine: State<'_, Engine>, work_id: String) -> Reply<RootCatalogue> {
    blocking(&engine, move |engine| engine.list_roots(&work_id)).await
}

#[tauri::command]
async fn open_root(engine: State<'_, Engine>, work_id: String, root_id: String) -> Reply<RootView> {
    blocking(&engine, move |engine| engine.open_root(&work_id, &root_id)).await
}

#[tauri::command]
async fn peek_root(engine: State<'_, Engine>, work_id: String, root_id: String) -> Reply<RootView> {
    blocking(&engine, move |engine| engine.peek_root(&work_id, &root_id)).await
}

#[tauri::command]
async fn set_root_fields(
    engine: State<'_, Engine>,
    work_id: String,
    root_id: String,
    base: String,
    fields: Vec<RootFieldEdit>,
) -> Reply<RootView> {
    blocking(&engine, move |engine| {
        engine.set_root_fields(&work_id, &root_id, &base, fields)
    })
    .await
}

#[tauri::command]
async fn create_root(
    engine: State<'_, Engine>,
    work_id: String,
    type_id: String,
    name: String,
    group_id: Option<String>,
) -> Reply<RootView> {
    blocking(&engine, move |engine| {
        engine.create_root(&work_id, &type_id, &name, group_id.as_deref())
    })
    .await
}

#[tauri::command]
async fn save_root(
    engine: State<'_, Engine>,
    work_id: String,
    root_id: String,
    base: String,
    changes: RootEdits,
) -> Reply<RootView> {
    blocking(&engine, move |engine| {
        engine.save_root(&work_id, &root_id, &base, changes)
    })
    .await
}

#[tauri::command]
async fn rename_root(
    engine: State<'_, Engine>,
    work_id: String,
    root_id: String,
    base: String,
    name: String,
) -> Reply<RootView> {
    blocking(&engine, move |engine| {
        engine.rename_root(&work_id, &root_id, &base, &name)
    })
    .await
}

#[tauri::command]
async fn create_root_group(
    engine: State<'_, Engine>,
    work_id: String,
    type_id: String,
    name: String,
) -> Reply<()> {
    blocking(&engine, move |engine| {
        engine.create_root_group(&work_id, &type_id, &name)
    })
    .await
}

#[tauri::command]
async fn reorder_roots(
    engine: State<'_, Engine>,
    work_id: String,
    order: Vec<(String, String)>,
) -> Reply<Vec<vivarium_engine::RootSummary>> {
    blocking(&engine, move |engine| {
        engine.reorder_roots(&work_id, &order)
    })
    .await
}

#[tauri::command]
async fn move_root_to_group(
    engine: State<'_, Engine>,
    work_id: String,
    type_id: String,
    root_id: String,
    group_id: String,
    base: String,
) -> Reply<RootView> {
    blocking(&engine, move |engine| {
        engine.move_root_to_group(&work_id, &type_id, &root_id, &group_id, &base)
    })
    .await
}

#[tauri::command]
pub(crate) async fn root_relations(
    engine: State<'_, Engine>,
    work_id: String,
    root_id: String,
) -> Reply<Vec<vivarium_engine::RootRelation>> {
    blocking(&engine, move |engine| {
        engine.root_relations(&work_id, &root_id)
    })
    .await
}

#[tauri::command]
async fn create_relation(
    engine: State<'_, Engine>,
    work_id: String,
    first: String,
    second: String,
    label: String,
) -> Reply<NewRelation> {
    blocking(&engine, move |engine| {
        engine.create_relation(&work_id, &first, &second, &label)
    })
    .await
}

#[tauri::command]
async fn deprecate_root(
    engine: State<'_, Engine>,
    work_id: String,
    root_id: String,
    base: String,
    replacement: Option<String>,
) -> Reply<RootView> {
    blocking(&engine, move |engine| {
        engine.deprecate_root(&work_id, &root_id, &base, replacement.as_deref())
    })
    .await
}

/// Deletes a root: its file goes, and the version history keeps a copy.
#[tauri::command]
async fn delete_root(
    engine: State<'_, Engine>,
    work_id: String,
    root_id: String,
    base: String,
) -> Reply<()> {
    blocking(&engine, move |engine| {
        engine.delete_root(&work_id, &root_id, &base)
    })
    .await
}

#[tauri::command]
async fn reactivate_root(
    engine: State<'_, Engine>,
    work_id: String,
    root_id: String,
    base: String,
) -> Reply<RootView> {
    blocking(&engine, move |engine| {
        engine.reactivate_root(&work_id, &root_id, &base)
    })
    .await
}

#[tauri::command]
async fn set_root_type(
    engine: State<'_, Engine>,
    work_id: String,
    root_id: String,
    base: String,
    type_id: String,
) -> Reply<RootView> {
    blocking(&engine, move |engine| {
        engine.set_root_type(&work_id, &root_id, &base, &type_id)
    })
    .await
}

#[tauri::command]
async fn set_root_context(
    engine: State<'_, Engine>,
    work_id: String,
    root_id: String,
    base: String,
    context: RootContext,
) -> Reply<RootView> {
    blocking(&engine, move |engine| {
        engine.set_root_context(&work_id, &root_id, &base, context)
    })
    .await
}

#[tauri::command]
async fn edit_root_media(
    engine: State<'_, Engine>,
    work_id: String,
    root_id: String,
    base: String,
    edit: RootMediaEdit,
) -> Reply<RootView> {
    blocking(&engine, move |engine| {
        engine.edit_root_media(&work_id, &root_id, &base, &edit)
    })
    .await
}

#[tauri::command]
fn stop_fill(engine: State<'_, Engine>) {
    engine.stop_fill();
}

#[tauri::command]
async fn fill_root(
    engine: State<'_, Engine>,
    work_id: String,
    type_id: String,
    name: String,
) -> Reply<RootFill> {
    engine
        .fill_root(&work_id, &type_id, &name)
        .await
        .map_err(|error| error.to_api())
}

#[tauri::command]
async fn root_proposals(
    engine: State<'_, Engine>,
    work_id: String,
    root_id: String,
) -> Reply<RootProposals> {
    blocking(&engine, move |engine| {
        engine.root_proposals(&work_id, &root_id)
    })
    .await
}

#[tauri::command]
async fn root_knowledge(
    engine: State<'_, Engine>,
    work_id: String,
    root_id: String,
) -> Reply<Vec<RootKnowledge>> {
    blocking(&engine, move |engine| {
        engine.root_knowledge(&work_id, &root_id)
    })
    .await
}

/// What one line of the map is made of, and how many scenes its two ends share.
#[tauri::command]
async fn map_edge(
    engine: State<'_, Engine>,
    work_id: String,
    first: String,
    second: String,
) -> Reply<MapEdgeDetail> {
    blocking(&engine, move |engine| {
        engine.map_edge(&work_id, &first, &second)
    })
    .await
}

/// Draws a labelled link from one root to another, kept in the root it starts from.
#[tauri::command]
async fn add_link(
    engine: State<'_, Engine>,
    work_id: String,
    from: String,
    to: String,
    label: String,
) -> Reply<()> {
    blocking(&engine, move |engine| {
        engine.add_link(&work_id, &from, &to, &label)
    })
    .await
}

/// Changes the end or the words of a labelled link.
#[tauri::command]
async fn change_link(
    engine: State<'_, Engine>,
    work_id: String,
    owner: String,
    to: String,
    label: String,
    new_to: Option<String>,
    new_label: Option<String>,
) -> Reply<()> {
    blocking(&engine, move |engine| {
        let link = LinkAt {
            owner: &owner,
            to: &to,
            label: &label,
        };
        engine.change_link(&work_id, &link, new_to.as_deref(), new_label.as_deref())
    })
    .await
}

/// Points the links of a root that lead to a missing file at another root: only says what it would write, or writes it.
#[tauri::command]
async fn repair_link(
    engine: State<'_, Engine>,
    work_id: String,
    owner: String,
    broken: String,
    new_root: String,
    apply: bool,
) -> Reply<Vec<vivarium_engine::LinkRepairText>> {
    blocking(&engine, move |engine| {
        engine.repair_link(&work_id, &owner, &broken, &new_root, apply)
    })
    .await
}

/// Takes a labelled link out of the root that starts it.
#[tauri::command]
async fn remove_link(
    engine: State<'_, Engine>,
    work_id: String,
    owner: String,
    to: String,
    label: String,
) -> Reply<()> {
    blocking(&engine, move |engine| {
        let link = LinkAt {
            owner: &owner,
            to: &to,
            label: &label,
        };
        engine.remove_link(&work_id, &link)
    })
    .await
}

/// Stops the map from drawing a link in the text of a root.
#[tauri::command]
async fn hide_text_link(
    engine: State<'_, Engine>,
    work_id: String,
    owner: String,
    to: String,
) -> Reply<()> {
    blocking(&engine, move |engine| {
        engine.hide_text_link(&work_id, &owner, &to)
    })
    .await
}

/// Turns down the line the scenes suggest from a root to a character.
#[tauri::command]
async fn dismiss_suggestion(
    engine: State<'_, Engine>,
    work_id: String,
    owner: String,
    to: String,
) -> Reply<()> {
    blocking(&engine, move |engine| {
        engine.dismiss_suggestion(&work_id, &owner, &to)
    })
    .await
}

/// Puts another character in place of one end of a relationship.
#[tauri::command]
async fn change_relation_end(
    engine: State<'_, Engine>,
    work_id: String,
    relation: String,
    old: String,
    new: String,
) -> Reply<()> {
    blocking(&engine, move |engine| {
        engine.change_relation_end(&work_id, &relation, &old, &new)
    })
    .await
}

/// Changes the words on a relationship.
#[tauri::command]
async fn change_relation_label(
    engine: State<'_, Engine>,
    work_id: String,
    relation: String,
    label: String,
) -> Reply<()> {
    blocking(&engine, move |engine| {
        engine.change_relation_label(&work_id, &relation, &label)
    })
    .await
}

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

/// Makes a connection into a relationship of its own.
#[tauri::command]
async fn create_connection_root(
    engine: State<'_, Engine>,
    work_id: String,
    root_id: String,
    base: String,
    with: String,
) -> Reply<NewRelation> {
    blocking(&engine, move |engine| {
        engine.create_connection_root(&work_id, &root_id, &base, &with)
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
