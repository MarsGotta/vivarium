//! Vivarium's core: the rules that need no outside world.
//!
//! Everything here is plain functions over text and values. Nothing reads a file, runs a process or
//! asks the clock, so the rules can be tested in microseconds and the outer rings can change without
//! touching them.
//!
//! The one rule that matters most is byte stability: a document is split into blocks that keep the
//! bytes they had, and only a block the author changed is written again, and only where it changed.

mod block_move;
mod blocks;
mod branch;
mod bring_in;
mod canon;
mod change_summary;
mod chronology;
mod comments;
mod continuity;
mod craft;
mod dated;
mod dictionary;
mod diff;
mod discoveries;
mod doc_view;
mod document;
mod draft;
mod error;
mod find;
mod front_data;
mod frontmatter;
mod functions;
mod gist;
mod inline;
mod join;
mod kit;
mod knowledge;
mod labels;
mod legacy;
mod lines;
mod markdown_context;
mod media;
mod mentions;
mod norm;
mod notebook;
mod numbering;
mod numerals;
mod offsets;
mod okf_path;
mod outline;
mod outline_people;
mod outputs;
mod pace;
mod paragraph_change;
mod part_sound;
mod planned;
mod practice;
mod preferences;
mod presence;
mod private;
mod properties;
mod proposals;
mod publish;
mod publishing;
mod relation;
mod release;
mod retired;
mod retired_list;
mod rewrites;
mod rich;
mod rich_text;
mod rich_write;
mod root_facts;
mod root_header;
mod root_table;
mod saved_talk;
mod scene_ledger;
mod scene_time;
mod scene_title;
mod scenes;
mod search;
mod setups;
mod similar;
mod species;
mod story_time;
mod style;
mod template;
mod text_changes;
mod told_apart;
mod tree_state;
mod view_marks;
mod voice;
mod voice_traits;
mod walk;
mod when_day;

pub use branch::{
    BranchInfo, POINT_OF_VIEW, PartCover, Status, cover_stand_in, new_branch_file, next_order,
    order_cmp, part_cover, point_of_view, read_branch, read_branch_header, recognize,
    with_archived, with_name, with_number, with_order, with_part_cover, with_part_cover_alt,
    with_part_cover_folder, with_planned_day, with_point_of_view, with_scheduled, with_state,
    with_story_start, with_title, with_type,
};
pub use bring_in::{
    Heading, Node, PartState, Section, Span, StatusRow, front_field, parse_heading, section_named,
    sections, split_manuscript, status_table, text_of, type_of,
};
pub use canon::material;
pub use canon::{
    Canon, CanonError, FOLDER as CANON_FOLDER, Format as CanonFormat, Imported as ImportedCanon,
    Line as CanonLine, Query as CanonQuery, Scene as CanonScene, fold_name, import as import_canon,
    lines_of as canon_lines_of, notes as canon_notes, parse as parse_canon, search as search_canon,
    set_attribution as set_canon_attribution,
};
pub use change_summary::{ChangeSummary, change_summary, joined_paragraphs};
pub use chronology::{ChronologyBreak, Landing, StorySpan, chronology_break};
pub use comments::{CommentProse, CommentSpan, Quote};
pub use continuity::{
    Destination, TextLink, destination, heading_anchors, names_a_heading, text_links,
};
pub use craft::{Craft, FLAT_BAND, FLAT_MIN_SENTENCES, FlatRun, craft_rules};
pub use dated::{DateWords, Dating, Grain, When, read_date};
pub use dictionary::{DictionaryEntry, dictionary_address, dictionary_entry, web_address};
pub use discoveries::{
    Ahead, Claim, Discovered, Due, Finding, Know, Look, READER, Secret, SinceAt, Stage, Telling,
    add_pending, believes, forget, happened, move_to, place, remove_pending, stage, stands,
};
pub use doc_view::{
    BranchLine, KeptLine, OutlinePremise, OutlineRule, OutlineRules, OutlineText, OutlineWords,
    TurningLine, ZeedSwap, decided_titles, lead_narrator, outline_sections, outline_text,
    plan_item,
};
pub use doc_view::{
    DIAL_SCALE, Day, DecisionState, DialWords, GuideChecklist, GuideItem, GuideParts, GuideQuote,
    GuideWords, Mark, NeverRule, PracticeTrace, Saying, SettledItem, Shape, ToDo, ToneDial,
    ToneHead, ToneList, ToneParts, ToneQuote, ToneWords, ViewBlock, ViewEditError, ViewWords,
    ZeedDecision, ZeedParts, ZeedPerson, ZeedQuestion, ZeedWords, decide as decide_paragraph,
    decided_marker, dial_value, dials_end, discard as discard_paragraph, guide_parts, is_example,
    log_entries as practice_log_entries, never_rule, notes_of, practice_trace, set_dial,
    settle as settle_practice, table_entries, toggle_task, tone_parts, view_blocks, zeed_parts,
};
pub use doc_view::{
    OutlineSummary, ThreadEntry, ThreadMark, day_words, insert_block, move_block, remove_block,
    renumber_references, replace_when, set_line_body, set_line_narrator, set_paragraph,
    swap_sections, write_thread,
};
pub use document::{Block, BlockKind, Document, Edit, RichReplacement};
pub use draft::insert_draft;
pub use error::EditError;
pub use find::{Findable, Phrase, Sentence, words_alone};
pub use front_data::{Data, Step as DataStep, at, key, push, read_front, remove, set, write_front};
pub use frontmatter::{
    Split, adopt_front, extra_front, field, fold_front, leading_len, split, yaml_text,
};
pub use functions::{
    MOVES, Move, PartFacts, QuietRun, StalledArc, quiet_runs, read_moves, stalled_arcs, with_moves,
};
pub use gist::{first_sentence, plain_words};
pub use inline::{Run, parse_runs};
pub use join::{
    Contested, JoinSide, Joined, Past, Placed, compare_texts, join_by_property, join_texts,
    later_base,
};
pub use kit::{
    BibleHint, BringIn, Gender, GraphType, KindWords, Kit, LegacyMark, LinkLabel, NodeType,
    Numbering, NumberingMode, Numerals, RetiredWords, valid_type_id,
};
pub use knowledge::{Knowledge, knowledge_at};
pub use labels::{
    Labels, Marker, Row, marker_after, read_labels, rows_of, section_marker, split_pair,
};
pub use legacy::{
    BranchSpec, LegacyPart, RootSpec, after_heading, branch_file, document_file, heading,
    index_file, numbered, read_part, relative, root_file, slug, work_title,
};
pub use markdown_context::{
    LinkRepairs, link_spans, markdown_links, markdown_prose, says_more_than_its_links, unlink,
    with_inline_links,
};
pub use media::{
    MAX_MEDIA_BYTES, MediaKind, MediaLine, Refusal as MediaRefusal, assets_folder,
    check_attachment, check_header_image, check_import, is_header_image, is_showable, media_kind,
    media_line, media_stand_in, mime_type, names_a_media_file, numbered_name, parse_gallery,
    parse_media_line, safe_name, shows_as_header, with_folder_renamed, with_media_paths_rewritten,
    with_media_stand_ins,
};
pub use mentions::{
    Appearance, MentionNames, UnknownName, alias_in_name, composed, fold as normalize_name,
    same_name, unknown_names,
};
pub use norm::{Piece, Slip, SlipKind, check, fix_rich};
pub use notebook::{with_list, with_text as with_entry_text};
pub use numbering::{NumberingInput, numbers};
pub use offsets::TextOffsets;
pub use okf_path::okf_path;
pub use outline::{OutlineLink, OutlineNode, outline_links, plan_excerpt, word_count};
pub use outline_people::{PersonLink, person_links};
pub use outputs::{
    Book, BookPart, OutputBlock, PictureData, PictureKind, Pictures, html_book, html_output,
    html_output_with, pdf_book, pdf_output, pdf_output_with, take_sources,
};
pub use pace::{
    Buffer, Day as CalendarDay, Rhythm, WEEK_DAYS, buffer, came_out, clock_time, forecast,
    instant_of, instant_text, rhythm, typical_length, week, week_start,
};
pub use paragraph_change::{
    BlockShape, ParagraphError, ParagraphPlace, change_paragraph, holds_paragraphs, shape_of,
};
pub use part_sound::{
    LEVEL_BAND, LEVEL_MIN_PARAGRAPHS, ParagraphSound, PartSound, WordUse, level_stretches,
    longest_silence,
};
pub use planned::{PLANNED, is_iso_date, with_planned, with_text as with_front_text};
pub use practice::{
    PracticeNext, add_practice_entry, new_practice_log, practice_next, practice_now,
};
pub use preferences::{
    Learning, Preference, accept_proposal as accept_preference, add_preference, from_learnings,
    new_preferences_file, next_id, preferences, proposal_from, proposals_file, remove_preference,
    replace_preference, rules_for, same_scene,
};
pub use presence::{Evidence, Together, Why, scenes_together};
pub use properties::{
    CONNECTIONS, Connection, Converted, Dated, Holding, Holds, LABEL, Labelled,
    Moment as PropertyMoment, OldField, OldShape, PROPERTIES, Planned, Property, PropertyValue,
    add_property, connect, convert_root, disconnect, edit_old, has_old_fields, holding, holding_at,
    latest, loose, mark_new, old_view, properties_of, put_label, put_value, read_connections,
    read_label, read_properties, remove_property, remove_value, rename_property, replace_value,
    root_properties, same_property, set_options, unread_properties,
};
pub use proposals::{proposal_section, quoted_body_range, splice_quoted_body, tells_its_passage};
pub use publish::{is_published, mark_published};
pub use publishing::PublishingCopy;
pub use relation::relation_title;
pub use release::{BlockMark, GoesOut};
pub use retired::{RetiredHit, find_retired};
pub use retired_list::{
    RetiredEntry, classify_retired, day_in, read_retired_list, short_title, short_title_within,
    tidy_title, without_attribution,
};
pub use rewrites::{Rewrite, rewritten_passages};
pub use rich::{
    Align, CodeStyle, HeadStyle, Item, ItemStyle, List, ListKind, ListStyle, Node as RichNode,
    Quiet, QuoteStyle, RowSource, Table, TableStyle, Text as RichText,
};
pub use root_facts::{Fact, NewFact, add_fact, facts, replace_fact, without_note_word};
pub use root_header::{HeaderFault, RootHeader, RootMediaEntry, quote};
pub use root_table::{SheetPair, TakenSheet, leading_pairs, take_sheet};
pub use saved_talk::{
    CLAUDE, CODEX, Outcome, Spoken, TalkPart, UNNAMED, YOU, opens_message, proposal_line,
    read_talk, shielded, with_message, write_talk,
};
pub use scene_ledger::{
    AliasRule, DialogueRules, FactRule, Ledger, LedgerIssue, Line, Since, Spot, dialogue,
};
pub use scene_time::{
    EpisodeSpan, Moment, Scale, TimeIssue, TimeRules, TimedScene, check_time, moments,
    opening_sentence, read_moment, says,
};
pub use scene_title::scene_title;
pub use scenes::mark_breaks;
pub use scenes::{Said, Scene, SceneError, SceneMeta, marker_comment};
pub use search::{SearchMatch, SearchWords, excerpt};
pub use setups::{SetupFinding, SetupGap, SetupSpot, Standing, setup_findings};
pub use similar::{is_same_text, shares_a_paragraph};
pub use species::{Level as SpeciesLevel, Species, read_species, shipped_species};
pub use story_time::{ORDER_SPACE, StoryClock, StoryTime, StoryVocabulary, order_between};
pub use style::{
    Caps, Dialect, DialectKind, DialectSlip, EVERYWHERE, Motif, PartText, StyleFinding, StyleKind,
    TraitHit, TraitSpec, caps_in, dialect_slips, new_caps_file, parse_caps, repeated_motifs,
    scope_text, style_findings, trait_hits, with_scope,
};
pub use template::{Template, TemplateProperty, arrange_template, read_template, template_file};
pub use text_changes::{
    ChangedPassage, ChangedPiece, PieceKind, changed_passages, changed_prose, corrected_words,
};
pub use told_apart::{Told, ToldTogether, told_together};
pub use tree_state::{TreeArchived, TreeState, tree_archived, with_tree_archived, with_tree_state};
pub use view_marks::{
    MarksRefusal, STATUS_MARKERS, has_view_marks, marks_only, without_view_marks,
};
pub use voice::{
    Gap, LogEntry, PASSAGES_HEADING, Passage, add_gap, add_passage, append_log, declared, gaps,
    log_entries, log_line, new_file, new_index, new_log, occurrences, passages, remove_passage,
    set_passage_note, set_passage_text, with_declared,
};
pub use voice_traits::{
    Example, Trait, TraitItem, closest_sentence, folded, insert_chunk, insert_trait, kept_text,
    move_trait, read_link, remove_trait, render_trait, replace_trait, sentences_of, shown_words,
    trait_items, trait_line, write_link,
};
pub use walk::{Step, shortest_path, within};
pub use when_day::{day_number, days_in, story_days, when_line};
pub use work_blocks::WorkBlock;

mod proposal;
mod work_blocks;
pub use proposal::replace_body_quote;
