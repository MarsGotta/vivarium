//! Vivarium's core: the rules that need no outside world.
//!
//! Everything here is plain functions over text and values. Nothing reads a file, runs a process or
//! asks the clock, so the rules can be tested in microseconds and the outer rings can change without
//! touching them.
//!
//! The one rule that matters most is byte stability: a document is split into blocks that keep the
//! bytes they had, and only a block the author changed is written again, and only where it changed.
//!
//! Markdown is read in two ways, and which one to use depends on what is done with the answer:
//!
//! - [`Document`], with `base::lines` and the modules of `text` (inline, rich, blocks), is Vivarium's own grammar.
//!   Whatever shows the author's text, changes it or writes it out again reads it this way, because it
//!   is the only reading that knows which bytes each block holds.
//! - `pulldown-cmark` (`markdown_context`, `continuity`, `gist`, `proposals`) is CommonMark read to
//!   find things: the words, the links, the headings' anchors, where a paragraph lies. Nothing is
//!   printed back from its events; a change made from what it found splices the author's own bytes.
//!   Its plain text is for checks, searches and the assistants, and is not the whole text: it leaves
//!   out every block of code, one made by indenting four spaces included, and joins a paragraph's lines.
//!
//! The core is a folder for each subject, declared here from the one every other may know to the one nobody else knows, and what
//! each lends outside follows in the same order. `tests/purity.rs` holds that no subject names one declared after it.

/// Lines, letters and days.
mod base;

/// The header of a file.
mod front;

/// What a kind of writing brings, as data.
mod kit;

/// The branches of a work.
mod tree;

/// A Markdown body as blocks that keep their bytes.
mod text;

/// Two versions of a file as one.
mod join;

/// What a root says.
mod roots;

/// What is said about the text and not in it.
mod notebook;

/// What is kept from outside the text.
mod canon;

/// What is found in the prose without a model.
mod language;

/// The author's voice and practice.
mod voice;

/// What leaves Vivarium.
mod publishing;

/// When things happen in what is told, and who learns them.
mod story;

/// The views of the outline, the guide and the tone.
mod documents;

/// A folder written elsewhere.
mod bring_in;

/// What changed between two versions of a file.
mod changes;

// base
pub use base::calendar::{Day as CalendarDay, clock_time, instant_of, instant_text};
pub use base::error::EditError;
pub use base::letters::{
    Folded, bare, bare_letters, composed, exact as normalize_name, keeping_enye, slug,
};
pub use base::lines::{Fences, Section, Span, cells};
pub use base::numerals::roman;
pub use base::offsets::TextOffsets;

// front
pub use front::front_data::{
    Data, Step as DataStep, key, push, read_front, remove, set, write_front,
};
pub use front::frontmatter::with_text as with_front_text;
pub use front::frontmatter::{
    Split, adopt_front, extra_front, field, leading_len, quote, split, yaml_text,
};

// kit
pub use kit::species::{Level as SpeciesLevel, Species, read_species};
pub use kit::{
    BibleHint, BringIn, Gender, GraphType, KindWords, Kit, LegacyMark, LinkLabel, NodeType,
    Numbering, NumberingMode, Numerals, RetiredWords, valid_type_id,
};

// tree
pub use tree::branch::{
    BranchInfo, PartCover, Status, cover_stand_in, new_branch_file, next_order, order_cmp,
    part_cover, point_of_view, read_branch, read_branch_header, recognize, with_archived,
    with_name, with_number, with_order, with_part_cover, with_part_cover_alt,
    with_part_cover_folder, with_planned_day, with_point_of_view, with_scheduled, with_state,
    with_story_start, with_title, with_type,
};
pub use tree::numbering::{NumberingInput, numbers};
pub use tree::planned::is_iso_date;
pub use tree::tree_state::{
    TreeArchived, TreeState, tree_archived, with_tree_archived, with_tree_state,
};

// text
pub use text::block_mark::BlockMark;
pub use text::document::{Block, BlockKind, Document, Edit, RichReplacement};
pub use text::draft::insert_draft;
pub use text::gist::{first_sentence, plain_words};
pub use text::inline::{Run, parse_runs};
pub use text::markdown_context::{
    LinkRepairs, link_spans, markdown_links, markdown_prose, says_more_than_its_links, unlink,
    with_inline_links,
};
pub use text::media::{
    MAX_MEDIA_BYTES, MediaKind, MediaLine, Refusal as MediaRefusal, assets_folder,
    check_attachment, check_header_image, check_import, is_showable, media_kind, media_line,
    mime_type, names_a_media_file, numbered_name, safe_name, shows_as_header, with_folder_renamed,
    with_media_paths_rewritten, with_media_stand_ins,
};
pub use text::paragraph_change::{
    BlockShape, ParagraphError, ParagraphPlace, change_paragraph, holds_paragraphs, shape_of,
};
pub use text::proposal::replace_body_quote;
pub use text::proposals::{
    proposal_section, quoted_body_range, splice_quoted_body, tells_its_passage, with_breaks_of,
};
pub use text::release::GoesOut;
pub use text::rewrites::{Rewrite, rewritten_passages};
pub use text::rich::{
    Align, CodeStyle, HeadStyle, Item, ItemStyle, List, ListKind, ListStyle, Node as RichNode,
    Quiet, QuoteStyle, RowSource, Table, TableStyle, Text as RichText,
};
pub use text::scene_marker::{Said, SceneMeta};
pub use text::scenes::mark_breaks;
pub use text::scenes::{Scene, SceneError};
pub use text::work_blocks::WorkBlock;

// join
pub use join::similar::{is_same_text, shares_a_paragraph};
pub use join::{
    Contested, JoinSide, Joined, Past, Placed, compare_texts, join_by_property, join_texts,
    later_base,
};

// roots
pub use roots::knowledge::{Knowledge, knowledge_at};
pub use roots::okf_path::okf_path;
pub use roots::properties::{
    CONNECTIONS, Connection, Converted, Dated, Holding, Holds, Labelled, Moment as PropertyMoment,
    OldField, OldShape, PROPERTIES, Planned, Property, PropertyValue, add_property, connect,
    convert_root, disconnect, edit_old, has_old_fields, holding, loose, mark_new, old_view,
    properties_of, put_label, put_value, read_connections, read_label, read_properties,
    remove_property, remove_value, rename_property, replace_value, same_property, set_options,
    unread_properties,
};
pub use roots::relation::relation_title;
pub use roots::root_facts::{Fact, NewFact, add_fact, facts, replace_fact, without_note_word};
pub use roots::root_header::{HeaderFault, RootHeader, RootMediaEntry};
pub use roots::root_table::{SheetPair, TakenSheet, leading_pairs, replace_pair, take_sheet};
pub use roots::template::{
    Template, TemplateProperty, arrange_template, read_template, template_file,
};
pub use roots::walk::{Step, shortest_path, within};

// notebook
pub use notebook::comments::{CommentProse, CommentSpan, Quote};
pub use notebook::saved_talk::{
    CLAUDE, CODEX, Outcome, Spoken, TalkPart, UNNAMED, YOU, opens_message, proposal_line,
    read_talk, with_message, write_talk,
};
pub use notebook::{with_list, with_text as with_entry_text};

// canon
pub use canon::material;
pub use canon::{
    Canon, CanonError, FOLDER as CANON_FOLDER, Format as CanonFormat, Imported as ImportedCanon,
    Line as CanonLine, Query as CanonQuery, Scene as CanonScene, import as import_canon,
    lines_of as canon_lines_of, notes as canon_notes, parse as parse_canon, search as search_canon,
    set_attribution as set_canon_attribution,
};

// language
pub use language::craft::{Craft, FlatRun, craft_rules};
pub use language::dictionary::{
    DictionaryEntry, dictionary_address, dictionary_entry, web_address,
};
pub use language::find::{Findable, Phrase, Sentence, words_alone};
pub use language::mentions::{
    Appearance, MentionNames, UnknownName, alias_in_name, same_name, unknown_names,
};
pub use language::norm::{Piece, Slip, SlipKind, check, fix_rich};
pub use language::part_sound::{
    ParagraphSound, PartSound, WordUse, level_stretches, longest_silence,
};
pub use language::retired::{RetiredHit, find_retired};
pub use language::retired_list::{
    RetiredEntry, classify_retired, read_retired_list, short_title, short_title_within, tidy_title,
    without_attribution,
};
pub use language::search::{SearchMatch, SearchWords, excerpt};
pub use language::style::{
    Caps, Dialect, DialectKind, DialectSlip, EVERYWHERE, Motif, PartText, StyleFinding, StyleKind,
    TraitHit, TraitSpec, caps_in, dialect_slips, new_caps_file, parse_caps, repeated_motifs,
    scope_text, style_findings, trait_hits, with_scope,
};

// voice
pub use voice::practice::{
    PracticeNext, add_practice_entry, new_practice_log, practice_next, practice_now,
};
pub use voice::preferences::{
    Learning, Preference, accept_proposal as accept_preference, add_preference, from_learnings,
    new_preferences_file, next_id, preferences, proposal_from, proposals_file, remove_preference,
    replace_preference, rules_for, same_scene,
};
pub use voice::voice_traits::{
    Example, Trait, TraitItem, closest_sentence, insert_chunk, insert_trait, kept_text, move_trait,
    remove_trait, render_trait, replace_trait, sentences_of, shown_words, trait_items, trait_line,
};
pub use voice::{
    Gap, LogEntry, Passage, add_gap, add_passage, append_log, declared, gaps, log_entries,
    new_file, new_index, new_log, occurrences, passages, remove_passage, set_passage_note,
    set_passage_text, with_declared,
};

// publishing
pub use publishing::PublishingCopy;
pub use publishing::outputs::{
    Book, BookPart, OutputBlock, PictureData, PictureKind, Pictures, html_book, html_output,
    html_output_with, pdf_book, pdf_output, pdf_output_with, take_sources,
};
pub use publishing::pace::{
    Buffer, Rhythm, buffer, came_out, forecast, rhythm, typical_length, week, week_start,
};
pub use publishing::publish::{is_published, mark_published};

// story
pub use story::chronology::{ChronologyBreak, Landing, StorySpan, chronology_break};
pub use story::continuity::{
    Destination, TextLink, destination, heading_anchors, names_a_heading, text_links,
};
pub use story::dated::{DateWords, Dating, Grain, When, read_date};
pub use story::discoveries::{
    Ahead, Claim, Discovered, Due, Finding, Know, Look, READER, Secret, SinceAt, Stage, Telling,
    add_pending, believes, forget, happened, place, remove_pending, stage, stands,
};
pub use story::functions::{
    Move, PartFacts, QuietRun, StalledArc, quiet_runs, read_moves, stalled_arcs, with_moves,
};
pub use story::presence::{Evidence, Together, Why, scenes_together};
pub use story::scene_ledger::{
    AliasRule, DialogueRules, FactRule, Ledger, LedgerIssue, Line, Since, Spot, dialogue,
};
pub use story::scene_time::{
    EpisodeSpan, Moment, Scale, TimeIssue, TimeRules, TimedScene, check_time, moments,
    opening_sentence, says,
};
pub use story::scene_title::scene_title;
pub use story::setups::{SetupFinding, SetupGap, SetupSpot, Standing, setup_findings};
pub use story::story_time::{StoryClock, StoryTime, StoryVocabulary, order_between};
pub use story::told_apart::{Told, ToldTogether, told_together};
pub use story::when_day::{day_in, day_number, story_days, when_line};

// documents
pub use documents::doc_view::{
    BranchLine, KeptLine, OutlinePremise, OutlineRule, OutlineRules, OutlineText, OutlineWords,
    TurningLine, ZeedSwap, decided_titles, lead_narrator, outline_sections, outline_text,
    plan_item,
};
pub use documents::doc_view::{
    DIAL_SCALE, Day, DecisionState, DialWords, GuideChecklist, GuideExample, GuideItem, GuideParts,
    GuideQuote, GuideWords, Mark, NeverRule, PracticeMark, PracticeTrace, Saying, SettledItem,
    Shape, ToDo, ToneDial, ToneHead, ToneList, ToneParts, ToneQuote, ToneWords, ViewBlock,
    ViewEditError, ViewWords, ZeedDecision, ZeedParts, ZeedPerson, ZeedQuestion, ZeedWords,
    decide as decide_paragraph, decided_marker, dials_end, discard as discard_paragraph,
    guide_parts, is_example, log_entries as practice_log_entries, never_rule, notes_of,
    practice_trace, set_dial, settle as settle_practice, table_entries, toggle_task, tone_parts,
    view_blocks, zeed_parts,
};
pub use documents::doc_view::{
    OutlineSummary, ThreadEntry, ThreadMark, day_words, insert_block, move_block,
    remove_bare_heading, remove_block, renumber_references, replace_when, reword_block,
    set_line_body, set_line_narrator, swap_sections, write_thread,
};
pub use documents::outline::{OutlineLink, OutlineNode, outline_links, plan_excerpt, word_count};
pub use documents::outline_people::{PersonLink, person_links};
pub use documents::view_marks::{MarksRefusal, STATUS_MARKERS, has_view_marks, marks_only};

// bring_in
pub use bring_in::labels::{Labels, Marker, Row, read_labels, rows_of, section_marker};
pub use bring_in::legacy::{
    BranchSpec, LegacyPart, RootSpec, after_heading, branch_file, document_file, heading,
    index_file, numbered, read_part, relative, root_file, work_title,
};
pub use bring_in::{
    Heading, Node, PartState, StatusRow, front_field, section_named, sections, split_manuscript,
    status_table, type_of,
};

// changes
pub use changes::change_summary::{ChangeSummary, change_summary, joined_paragraphs};
pub use changes::text_changes::{
    ChangedPassage, ChangedPiece, PieceKind, changed_passages, changed_prose, corrected_words,
};
