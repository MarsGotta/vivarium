//! What the story holds: the graph, the maps, the chronology, the discoveries, the metrics and the health.

use super::{Reply, blocking};
use crate::clock;
use tauri::State;
use vivarium_engine::{
    ArchivedReceipt, Discoveries, DiscoveryChange, DiscoveryReceipt, Engine, FirstMention, MapPin,
    MapView, PresenceChoice, PresencePreview, PresenceProposal, PresenceScope, ReviewStage,
    RootMoments, SceneSuggestions, StoryFunctions, StorySetups, StoryWarning, Timeline,
    Understanding, WhereWeAreView, WhoKnows, WorkViews,
};

area! {
    who_knows,
    discoveries,
    change_discovery,
    broken_links,
    set_metrics_aside,
    work_metrics,
    understand_date,
    root_moments,
    first_mentions,
    work_map,
    map_pins,
    pin_map_node,
    clear_map_pins,
    bring_archived_roots,
    decline_archived_roots,
    work_timeline,
    arrange_event,
    branch_mentions,
    mention_preview,
    root_mentions,
    relation_scenes,
    dismiss_mention,
    story_warnings,
    scene_suggestions,
    presence_preview,
    check_presence,
    stop_presence,
    presence_proposals,
    accept_presence,
    dismiss_presence,
    set_scene_presence,
    project_health,
    rebuild_index,
    resolve_alias,
    drop_alias,
    keep_alias,
    recover_file,
    story_functions,
    story_setups,
    work_views,
    remember_route,
    remember_views,
    where_we_are_view,
}

#[tauri::command]
async fn who_knows(
    engine: State<'_, Engine>,
    work_id: String,
    through: Option<String>,
    drafts: bool,
) -> Reply<WhoKnows> {
    blocking(&engine, move |engine| {
        engine.who_knows(&work_id, through.as_deref(), drafts)
    })
    .await
}

#[tauri::command]
async fn discoveries(engine: State<'_, Engine>, work_id: String) -> Reply<Discoveries> {
    blocking(&engine, move |engine| engine.discoveries(&work_id)).await
}

#[tauri::command]
async fn change_discovery(
    engine: State<'_, Engine>,
    work_id: String,
    root_id: String,
    change: DiscoveryChange,
) -> Reply<DiscoveryReceipt> {
    blocking(&engine, move |engine| {
        engine.change_discovery(&work_id, &root_id, &change)
    })
    .await
}

/// Every file of the space with a link to a file or a heading that is not there.
#[tauri::command]
async fn broken_links(engine: State<'_, Engine>) -> Reply<Vec<vivarium_engine::LinkFile>> {
    blocking(&engine, |engine| engine.broken_links()).await
}

#[tauri::command]
async fn set_metrics_aside(
    engine: State<'_, Engine>,
    work_id: String,
    change: vivarium_engine::AsideChange,
) -> Reply<()> {
    blocking(&engine, move |engine| {
        engine.set_metrics_aside(&work_id, change)
    })
    .await
}

#[tauri::command]
async fn work_metrics(
    engine: State<'_, Engine>,
    work_id: String,
    draft: Option<vivarium_engine::MetricsDraft>,
) -> Reply<vivarium_engine::WorkMetrics> {
    blocking(&engine, move |engine| engine.work_metrics(&work_id, draft)).await
}

#[tauri::command]
async fn understand_date(
    engine: State<'_, Engine>,
    work_id: String,
    key: String,
    text: String,
) -> Reply<Option<Understanding>> {
    blocking(&engine, move |engine| {
        engine.understand_date(&work_id, &key, &text)
    })
    .await
}

#[tauri::command]
async fn root_moments(engine: State<'_, Engine>, work_id: String) -> Reply<RootMoments> {
    blocking(&engine, move |engine| engine.root_moments(&work_id)).await
}

#[tauri::command]
async fn first_mentions(engine: State<'_, Engine>, work_id: String) -> Reply<Vec<FirstMention>> {
    blocking(&engine, move |engine| engine.first_mentions(&work_id)).await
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

/// What the scenes of the work do not agree about in the story's time and in who knows what, for one
/// part: each with its quote, its place and what to do. Nothing is written.
#[tauri::command]
async fn story_warnings(
    engine: State<'_, Engine>,
    work_id: String,
    branch_id: String,
) -> Reply<Vec<StoryWarning>> {
    blocking(&engine, move |engine| {
        engine.story_warnings(&work_id, &branch_id)
    })
    .await
}

/// The places and the characters a scene's prose names, for its popover.
#[tauri::command]
async fn scene_suggestions(
    engine: State<'_, Engine>,
    work_id: String,
    branch_id: String,
    scene: u32,
) -> Reply<SceneSuggestions> {
    blocking(&engine, move |engine| {
        engine.scene_suggestions(&work_id, &branch_id, scene)
    })
    .await
}

/// What a check of who is present would read, said before it starts. Nothing is asked of the AI.
#[tauri::command]
async fn presence_preview(
    engine: State<'_, Engine>,
    work_id: String,
    scope: PresenceScope,
) -> Reply<PresencePreview> {
    blocking(&engine, move |engine| {
        engine.presence_preview(&work_id, &scope)
    })
    .await
}

/// Asks the fast model who is present in the scenes of a relationship or a part, and waits for it.
#[tauri::command]
async fn check_presence(
    engine: State<'_, Engine>,
    work_id: String,
    scope: PresenceScope,
) -> Reply<ReviewStage> {
    blocking(&engine, move |engine| {
        engine.check_presence(&work_id, &scope)
    })
    .await
}

/// Stops the check that is running.
#[tauri::command]
async fn stop_presence(engine: State<'_, Engine>) -> Reply<()> {
    blocking(&engine, move |engine| {
        engine.stop_presence();
        Ok(())
    })
    .await
}

/// What the AI proposed of who is present and the author has not decided.
#[tauri::command]
async fn presence_proposals(
    engine: State<'_, Engine>,
    work_id: String,
    scope: Option<PresenceScope>,
) -> Reply<Vec<PresenceProposal>> {
    blocking(&engine, move |engine| {
        engine.presence_proposals(&work_id, scope.as_ref())
    })
    .await
}

/// The author accepts a proposal: the character is present in the scene from now on.
#[tauri::command]
async fn accept_presence(
    engine: State<'_, Engine>,
    work_id: String,
    choice: PresenceChoice,
) -> Reply<()> {
    blocking(&engine, move |engine| {
        engine.accept_presence(&work_id, &choice)
    })
    .await
}

/// The author sets a proposal aside; it is not offered again for the same text.
#[tauri::command]
async fn dismiss_presence(
    engine: State<'_, Engine>,
    work_id: String,
    choice: PresenceChoice,
) -> Reply<()> {
    blocking(&engine, move |engine| {
        engine.dismiss_presence(&work_id, &choice)
    })
    .await
}

/// The author says whether a character is in a scene, over what the names show (or, with no answer,
/// lets the names decide again).
#[tauri::command]
async fn set_scene_presence(
    engine: State<'_, Engine>,
    work_id: String,
    branch_id: String,
    scene: u32,
    root: String,
    said: Option<bool>,
) -> Reply<()> {
    blocking(&engine, move |engine| {
        engine.set_scene_presence(&work_id, &branch_id, scene, &root, said)
    })
    .await
}

#[tauri::command]
async fn project_health(
    engine: State<'_, Engine>,
    work_id: String,
) -> Reply<Vec<vivarium_engine::HealthFinding>> {
    blocking(&engine, move |engine| engine.project_health(&work_id)).await
}

/// Forgets what the index kept of the branches that changed, so it makes it again from the files.
#[tauri::command]
async fn rebuild_index(engine: State<'_, Engine>, work_id: String) -> Reply<()> {
    blocking(&engine, move |engine| engine.rebuild_index(&work_id)).await
}

/// Keeps a repeated alias in one root and takes it out of the others.
#[tauri::command]
async fn resolve_alias(
    engine: State<'_, Engine>,
    work_id: String,
    alias: String,
    keep: String,
) -> Reply<()> {
    blocking(&engine, move |engine| {
        engine.resolve_alias(&work_id, &alias, &keep)
    })
    .await
}

/// Takes an alias that is part of other roots' names out of the roots that declare it.
#[tauri::command]
async fn drop_alias(engine: State<'_, Engine>, work_id: String, alias: String) -> Reply<()> {
    blocking(&engine, move |engine| engine.drop_alias(&work_id, &alias)).await
}

/// Keeps an alias that is part of other roots' names where it is, and Salud says nothing more of it.
#[tauri::command]
async fn keep_alias(engine: State<'_, Engine>, work_id: String, alias: String) -> Reply<()> {
    blocking(&engine, move |engine| engine.keep_alias(&work_id, &alias)).await
}

/// Brings a missing document of the work back from the versions.
#[tauri::command]
async fn recover_file(engine: State<'_, Engine>, work_id: String, path: String) -> Reply<()> {
    blocking(&engine, move |engine| engine.recover_file(&work_id, &path)).await
}

/// What each character moves, part by part, with the warnings that come from it.
#[tauri::command]
async fn story_functions(engine: State<'_, Engine>, work_id: String) -> Reply<StoryFunctions> {
    blocking(&engine, move |engine| engine.story_functions(&work_id)).await
}

/// The setups the story planted and has not paid, and the payoffs nothing planted.
#[tauri::command]
async fn story_setups(engine: State<'_, Engine>, work_id: String) -> Reply<StorySetups> {
    blocking(&engine, move |engine| engine.story_setups(&work_id)).await
}

/// The views of «Vistas» that have something to show in the work.
#[tauri::command]
async fn work_views(engine: State<'_, Engine>, work_id: String) -> Reply<WorkViews> {
    blocking(&engine, move |engine| engine.work_views(&work_id)).await
}

/// Keeps the way Descubrimientos was last looked at.
#[tauri::command]
async fn remember_route(engine: State<'_, Engine>, work_id: String, route: bool) -> Reply<()> {
    blocking(&engine, move |engine| {
        engine.remember_route(&work_id, route)
    })
    .await
}

/// Keeps whether «Vistas» stands open, and that the view that appeared was told.
#[tauri::command]
async fn remember_views(
    engine: State<'_, Engine>,
    work_id: String,
    open: Option<bool>,
    told: bool,
) -> Reply<()> {
    blocking(&engine, move |engine| {
        engine.remember_views(&work_id, open, told)
    })
    .await
}

/// «Dónde estamos» as its view draws it, on the author's own clock.
#[tauri::command]
async fn where_we_are_view(engine: State<'_, Engine>, work_id: String) -> Reply<WhereWeAreView> {
    blocking(&engine, move |engine| {
        engine.where_we_are_view(&work_id, clock::now(), &clock::offset_at)
    })
    .await
}
