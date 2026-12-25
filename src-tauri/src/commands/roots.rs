//! Roots, maps and mentions.

use super::{Reply, blocking};
use crate::shell;
use tauri::State;
use vivarium_engine::{
    ArchivedReceipt, Engine, LinkAt, MapEdgeDetail, MapPin, MapView, NewRelation, RootCatalogue,
    RootContext, RootEdits, RootFieldEdit, RootFill, RootKnowledge, RootMediaEdit, RootProposals,
    RootView, Timeline,
};

area! {
    list_roots,
    open_root,
    peek_root,
    set_root_fields,
    preview_root,
    create_root,
    save_root,
    rename_root,
    create_root_group,
    reorder_roots,
    move_root_to_group,
    work_map,
    map_pins,
    bring_archived_roots,
    decline_archived_roots,
    pin_map_node,
    clear_map_pins,
    work_timeline,
    arrange_event,
    branch_mentions,
    mention_preview,
    root_mentions,
    relation_scenes,
    root_relations,
    dismiss_mention,
    create_relation,
    deprecate_root,
    delete_root,
    reactivate_root,
    set_root_type,
    set_root_context,
    edit_root_media,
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
async fn preview_root(
    engine: State<'_, Engine>,
    work_id: String,
    type_id: String,
    name: String,
    group_id: Option<String>,
) -> Reply<String> {
    blocking(&engine, move |engine| {
        engine.preview_root(&work_id, &type_id, &name, group_id.as_deref())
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
    let date = shell::decision_date();
    blocking(&engine, move |engine| {
        engine.create_root(&work_id, &type_id, &name, &date, group_id.as_deref())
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
async fn work_map(
    engine: State<'_, Engine>,
    work_id: String,
    group: Option<String>,
    current: Option<String>,
) -> Reply<MapView> {
    blocking(&engine, move |engine| {
        engine.work_map(&work_id, group.as_deref(), current.as_deref())
    })
    .await
}

#[tauri::command]
async fn map_pins(engine: State<'_, Engine>, work_id: String) -> Reply<Vec<MapPin>> {
    blocking(&engine, move |engine| engine.map_pins(&work_id)).await
}

#[tauri::command]
async fn pin_map_node(
    engine: State<'_, Engine>,
    work_id: String,
    root_id: String,
    x: f64,
    y: f64,
) -> Reply<Vec<MapPin>> {
    blocking(&engine, move |engine| {
        engine.pin_map_node(&work_id, &root_id, x, y)
    })
    .await
}

#[tauri::command]
async fn clear_map_pins(engine: State<'_, Engine>, work_id: String) -> Reply<()> {
    blocking(&engine, move |engine| engine.clear_map_pins(&work_id)).await
}

/// Brings the archive's notes of a type the kit has into the roots, as the author saw them proposed.
#[tauri::command]
async fn bring_archived_roots(
    engine: State<'_, Engine>,
    work_id: String,
    fingerprint: String,
) -> Reply<ArchivedReceipt> {
    blocking(&engine, move |engine| {
        engine.bring_archived_roots(&work_id, &fingerprint)
    })
    .await
}

/// Hides that proposal until the archive changes.
#[tauri::command]
async fn decline_archived_roots(
    engine: State<'_, Engine>,
    work_id: String,
    fingerprint: String,
) -> Reply<()> {
    blocking(&engine, move |engine| {
        engine.decline_archived_roots(&work_id, &fingerprint)
    })
    .await
}

#[tauri::command]
async fn work_timeline(
    engine: State<'_, Engine>,
    work_id: String,
    group: Option<String>,
    current: Option<String>,
) -> Reply<Timeline> {
    blocking(&engine, move |engine| {
        engine.work_timeline(&work_id, group.as_deref(), current.as_deref())
    })
    .await
}

#[tauri::command]
async fn arrange_event(
    engine: State<'_, Engine>,
    work_id: String,
    event_id: String,
    base: String,
    before: Option<String>,
) -> Reply<Timeline> {
    blocking(&engine, move |engine| {
        engine.arrange_event(&work_id, &event_id, &base, before.as_deref())
    })
    .await
}

#[tauri::command]
pub(crate) async fn branch_mentions(
    engine: State<'_, Engine>,
    work_id: String,
    branch_id: String,
    paragraphs: Vec<vivarium_engine::MentionParagraph>,
) -> Reply<Vec<vivarium_engine::MentionMark>> {
    blocking(&engine, move |engine| {
        engine.branch_mentions(&work_id, &branch_id, paragraphs)
    })
    .await
}

#[tauri::command]
pub(crate) async fn mention_preview(
    engine: State<'_, Engine>,
    work_id: String,
    root_id: String,
) -> Reply<vivarium_engine::PreviewRoot> {
    blocking(&engine, move |engine| {
        engine.mention_preview(&work_id, &root_id)
    })
    .await
}

#[tauri::command]
pub(crate) async fn root_mentions(
    engine: State<'_, Engine>,
    work_id: String,
    root_id: String,
    draft: Option<vivarium_engine::MentionDraft>,
) -> Reply<vivarium_engine::RootMentions> {
    blocking(&engine, move |engine| {
        engine.root_mentions(&work_id, &root_id, draft)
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
pub(crate) async fn relation_scenes(
    engine: State<'_, Engine>,
    work_id: String,
    root_id: String,
) -> Reply<vivarium_engine::RelationScenes> {
    blocking(&engine, move |engine| {
        engine.relation_scenes(&work_id, &root_id)
    })
    .await
}

#[tauri::command]
pub(crate) async fn dismiss_mention(
    engine: State<'_, Engine>,
    work_id: String,
    branch_id: String,
    revision: String,
    mark: vivarium_engine::MentionMark,
) -> Reply<()> {
    blocking(&engine, move |engine| {
        engine.dismiss_mention(&work_id, &branch_id, &revision, mark)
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
    let date = shell::decision_date();
    blocking(&engine, move |engine| {
        engine.create_relation(&work_id, &first, &second, &label, &date)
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
