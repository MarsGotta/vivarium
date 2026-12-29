//! The one list of what the app can be asked, and for each thing whether an assistant can propose it.
//! It walks the commands the screens call: a new one with no line here fails the test.

use std::collections::{BTreeMap, BTreeSet};
use std::error::Error;
use std::fs;
use std::path::Path;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Line {
    /// A tool proposes it: the change, or the card of a tool that was there before.
    Proposed,
    /// Accepting the card will only open the app's own question; not built yet.
    Question,
    /// Left out on purpose: settings of the app, connections, the cloud, devices, files of the disk and
    /// what she decides about versions and about the assistants' own proposals.
    LeftOut,
    /// Belongs to a later step of the plan.
    ToCome,
}

/// Commands an assistant can ask for today, each with the change or tool that proposes it.
const PROPOSED: [(&str, &str); 48] = [
    ("create_template", "template.new"),
    (
        "copy_template",
        "template.new, from another; to another tree it is to come",
    ),
    ("rename_template", "template.rename"),
    ("arrange_template", "template.arrange"),
    ("add_template_property", "template.add_property"),
    ("change_template_property", "template.change_property"),
    ("change_template_holds", "template.holds"),
    ("remove_template_property", "template.remove_property"),
    ("reset_template", "template.reset"),
    ("add_level", "tree.add_level"),
    ("set_outline_name", "tree.set"),
    (
        "set_species",
        "tree.set, tree.level; another kind of tree is to come",
    ),
    ("scene_action", "scene.split, scene.join, scene.set"),
    ("set_scene_presence", "scene.who"),
    ("arrange_event", "root.order"),
    ("create_note", "note.new"),
    ("save_note", "note.change"),
    ("create_notebook_entry", "note.entry"),
    ("save_notebook_entry", "note.change"),
    ("edit_notebook_entry", "note.change"),
    ("mark_decision", "note.mark"),
    ("write_down_decision", "note.decide"),
    ("add_branch", "part.new"),
    ("move_branch", "part.move"),
    ("rename_branch", "part.rename"),
    ("set_branch_type", "part.type"),
    ("set_branch_planned", "part.date"),
    ("set_branch_point_of_view", "part.point_of_view"),
    ("change_deliveries", "part.date"),
    ("outline_change", "outline.*"),
    ("change_discovery", "find.*"),
    ("create_root", "root.new"),
    ("describe_root", "root.line"),
    ("rename_root", "root.rename"),
    (
        "save_root",
        "root.add_alias, root.remove_alias; its text, propose_document",
    ),
    ("set_root_type", "root.template"),
    ("change_root_template", "root.template"),
    ("move_root_to_group", "root.move"),
    ("deprecate_root", "root.retire"),
    ("reactivate_root", "root.bring_back"),
    ("change_root_property", "property.*"),
    ("remove_root_property", "property.remove"),
    ("set_root_fields", "property.put"),
    ("add_link", "property.connect"),
    ("change_link", "property.connect"),
    ("remove_link", "property.disconnect"),
    ("change_relation_label", "property.label"),
    (
        "save_space_document_edits",
        "propose_document, where it has a target",
    ),
];

/// To come: accepting a card would open the question the app has.
const QUESTION: &str = "delete_root archive_branch delete_branch mark_book_published set_branch_state publish_branch \
    save_book delete_notebook_entry delete_template remove_level";

/// What a later step proposes, or a piece of an earlier one that waits.
const TO_COME: &str = "create_root_group reorder_roots create_relation change_relation_end \
    repair_link hide_text_link dismiss_suggestion set_root_context edit_root_media \
    create_connection_root \
    add_to_root create_addition_root \
    \
    document_view_action guide_view_action \
    save_branch save_space_document create_space_document add_tree save_work_type remove_work_type \
    rename_tree set_tree_state archive_tree trash_tree restore_trashed_tree \
    move_blocks accept_presence dismiss_presence \
    take_back book_changes understand_date";

const LEFT_OUT: &str = "claude_auth cancel_claude_auth claude_setup cancel_codex_login start_readings hold_window_zoom \
    run_cycle_close decide_cycle_close finish_cycle_close discuss_comment cancel_review start_chat \
    stop_chat close_chat change_conversation save_conversation_as_note delete_conversation \
    restore_conversation decide_chat undo_proposal draft_direction draft_action \
    second_reading_setting start_second_reading skip_second_reading save_agent_document \
    delete_agent_memory choose_agent_model decide_tray \
    confirm_canon_line dismiss_canon_proposal attribute_canon restore_canon_version \
    connect_cloud find_cloud_copy bring_cloud_space stop_bringing catch_up_cloud disconnect_cloud \
    answer_cloud_question undo_cloud_answer recover_tree move_space_out_of_icloud github_sign_in \
    start_github_sign_in cancel_github_sign_in open_github_page create_github_copy \
    run_propagation decide_propagation \
    hub_open_pairing hub_close_pairing hub_confirm_pairing hub_remove_device \
    pick_author_folder choose_space create_space_here forget_missing_work locate_missing_work \
    bring_folder start_versions decline_versions save_tree_draft discard_tree_draft discuss_tree \
    create_tree run_migration_proposal decide_migration_group correct_migration_item \
    decide_migration_file decide_migration_conflict set_migration_kind set_migration_published \
    set_migration_title apply_migration undo_migration set_space_name set_work_kit set_work_title \
    set_work_included decide_duplicate bring_in_space \
    fix_norm spelling_settings listen_settings speech_control set_metrics_aside ignore_spelling \
    edit_text add_preference edit_preference remove_preference decide_preference edit_style_caps \
    import_media import_attachment import_part_cover set_part_cover describe_part_cover \
    restore_part_cover add_material add_material_pictures add_material_link keep_material_again \
    underline_material remove_material restore_material \
    choose_outputs_folder write_outputs cancel_book \
    bring_archived_roots decline_archived_roots pin_map_node clear_map_pins dismiss_mention fill_root \
    stop_fill run_view_marks run_head_example stop_view_marks accept_paragraph_proposal \
    dismiss_paragraph_proposal check_presence stop_presence \
    unlock_branch close_work still_typing comment_action restore_branch restore_deleted \
    confirm_close restore_version save_named_version keep_unsaved_text take_back_outside outside_seen \
    set_menu_state remember_views remember_route set_skill_mode \
    set_skill_hidden change_space set_voice_polish mark_voice change_voice undo_voice decline_voice \
    bring_voice dictation_download dictation_pause dictation_remove dictation_start dictation_stop \
    export_voice_skill rebuild_index resolve_alias drop_alias keep_alias recover_file \
    undo_addition undo_block_move outline_undo undo_level undo_template_change undo_root_removal \
    remember_search forget_searches keep_both_notes";

/// The names every area of the app's commands lists.
fn commands() -> Result<BTreeSet<String>, Box<dyn Error>> {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../src-tauri/src/commands");
    let mut names = BTreeSet::new();
    for entry in fs::read_dir(folder)? {
        let source = fs::read_to_string(entry?.path())?;
        let Some((_, list)) = source.split_once("\narea!") else {
            continue;
        };
        let list = list.trim_start().trim_start_matches(['{', '(']);
        let end = [list.find("\n}"), list.find("\n)")]
            .into_iter()
            .flatten()
            .min();
        let list = &list[..end.unwrap_or(list.len())];
        names.extend(
            list.lines()
                .filter(|line| !line.trim_start().starts_with('#'))
                .flat_map(|line| line.split(','))
                .map(|name| name.trim().to_owned())
                .filter(|name| !name.is_empty() && !name.starts_with("debug_")),
        );
    }
    Ok(names)
}

fn table() -> BTreeMap<&'static str, Line> {
    let words = |list: &'static str, line| list.split_whitespace().map(move |name| (name, line));
    PROPOSED
        .iter()
        .map(|(name, _)| (*name, Line::Proposed))
        .chain(words(QUESTION, Line::Question))
        .chain(words(TO_COME, Line::ToCome))
        .chain(words(LEFT_OUT, Line::LeftOut))
        .collect()
}

/// The others that write nothing the author keeps.
const READS: &str = "add_options addition_options addition_target agent_context agent_document agent_memory agent_models \
    appearance approved_changes attachment_size book_summary branch_comments branch_mentions \
    branch_point_of_view branch_preparation branch_retired branch_versions broken_links \
    canon_document canon_documents canon_search canon_version_text canon_versions claude_status \
    clock_now cloud_change cloud_changes cloud_deleted_trees cloud_device_name cloud_status \
    cloud_would_lose codex_connection codex_setup conversations crutch_words cycle_close \
    decision_report default_author_folder deleted_files deliveries dictation_model \
    dictation_settings discoveries document_view draft_state folder_offers github_copies \
    guide_view how_tos hub_view keeps_versions knowledge_view last_reading layout_settings \
    library_order live_health map_edge map_pins material_page material_usage mention_preview \
    menu_state migration migration_conflict_texts migration_offers model_catalogue models \
    new_tree_options note_trouble notebook outline_move_check outline_naming outline_people \
    outline_references outline_structure outputs_folder outside_passages paragraph_proposals \
    part_additions paste_offer plot_decisions practice_guide preferences presence_preview \
    presence_proposals project_health propagation publish_info reading_choice recent_blocks \
    recent_searches relation_scenes resume retired_everywhere reveal_in_finder root_canon \
    root_facts root_knowledge root_mentions root_page root_properties root_proposals \
    root_relations scene_suggestions scene_version_text second_reading_run second_reading_state \
    serve_work set_focus_chrome skills space_folder space_plan space_status speech_voices \
    spelling_suggestions species story_functions story_setups story_warnings style_caps \
    style_report templates text_settings tray tree_on_disk understand_moment unknown_names \
    used_properties version_text view_marks_reading voice voice_history voice_sentences \
    where_we_are_view who_knows work_calendar work_map work_metrics work_scenes work_timeline \
    work_types work_views";

/// Commands that write nothing, by how they are named or listed.
fn reads(name: &str) -> bool {
    const PREFIXES: [&str; 11] = [
        "list_", "open_", "peek_", "read_", "search_", "preview_", "find_", "check_", "copy_",
        "look_", "show_",
    ];
    let by_name = PREFIXES.iter().any(|prefix| name.starts_with(prefix));
    by_name || READS.split_whitespace().any(|one| one == name)
}

#[test]
fn every_command_of_the_app_says_whether_it_can_be_proposed() -> Result<(), Box<dyn Error>> {
    let (commands, table) = (commands()?, table());
    let missing: Vec<&String> = commands
        .iter()
        .filter(|name| !table.contains_key(name.as_str()) && !reads(name))
        .collect();
    assert!(missing.is_empty(), "say how each is proposed: {missing:?}");
    Ok(())
}

#[test]
fn every_line_of_the_table_names_a_command_and_only_once() -> Result<(), Box<dyn Error>> {
    let commands = commands()?;
    let lines: Vec<&str> = PROPOSED
        .iter()
        .map(|(name, _)| *name)
        .chain(
            [QUESTION, TO_COME, LEFT_OUT]
                .into_iter()
                .flat_map(str::split_whitespace),
        )
        .collect();
    let gone: Vec<&&str> = lines
        .iter()
        .filter(|name| !commands.contains(**name))
        .collect();
    assert!(gone.is_empty(), "no such command: {gone:?}");
    assert_eq!(lines.len(), table().len(), "a command has two lines");
    Ok(())
}
