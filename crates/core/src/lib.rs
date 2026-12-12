//! Vivarium's core: the rules that need no outside world.
//!
//! Everything here is plain functions over text and values. Nothing reads a file, runs a process or
//! asks the clock, so the rules can be tested in microseconds and the outer rings can change without
//! touching them.
//!
//! The one rule that matters most is byte stability: a document is split into blocks that keep the
//! bytes they had, and only a block the author changed is written again, and only where it changed.

mod blocks;
mod branch;
mod bring_in;
mod canon;
mod comments;
mod craft;
mod diff;
mod document;
mod draft;
mod error;
mod frontmatter;
mod functions;
mod inline;
mod kit;
mod knowledge;
mod legacy;
mod lines;
mod markdown_context;
mod mentions;
mod norm;
mod numerals;
mod offsets;
mod outputs;
mod planned;
mod practice;
mod preferences;
mod proposals;
mod publish;
mod publishing;
mod relation;
mod retired;
mod retired_list;
mod root_header;
mod scene_ledger;
mod scene_time;
mod scenes;
mod setups;
mod story_time;
mod style;
mod voice;

pub use branch::{
    BranchInfo, Status, new_branch_file, next_order, order_cmp, read_branch, read_branch_header,
    with_archived, with_name, with_order, with_planned_day, with_scheduled, with_state,
};
pub use bring_in::{
    Heading, Node, Section, Span, StatusRow, front_field, parse_heading, section_named, sections,
    split_manuscript, status_table, text_of, type_of,
};
pub use canon::{
    Canon, CanonError, FOLDER as CANON_FOLDER, Format as CanonFormat, Imported as ImportedCanon,
    Line as CanonLine, Query as CanonQuery, Scene as CanonScene, fold_name, import as import_canon,
    lines_of as canon_lines_of, parse as parse_canon, search as search_canon,
    set_attribution as set_canon_attribution,
};
pub use comments::{CommentProse, CommentSpan, Quote};
pub use craft::{Craft, FLAT_BAND, FLAT_MIN_SENTENCES, FlatRun};
pub use document::{Block, BlockKind, Document, Edit};
pub use draft::insert_draft;
pub use error::EditError;
pub use frontmatter::{Split, field, split, yaml_text};
pub use functions::{
    MOVES, Move, PartFacts, QuietRun, StalledArc, quiet_runs, read_moves, stalled_arcs, with_moves,
};
pub use inline::{Run, parse_runs};
pub use kit::{
    BibleHint, BringIn, Gender, GraphType, Kit, Level, Numerals, OpeningWord, RetiredWords,
};
pub use knowledge::{Knowledge, knowledge_at};
pub use legacy::{
    BranchSpec, LegacyPart, RootSpec, after_heading, branch_file, document_file, heading,
    index_file, numbered, read_part, relative, root_file, slug, work_title,
};
pub use markdown_context::{markdown_links, markdown_prose};
pub use mentions::{
    Appearance, MentionNames, UnknownName, fold as normalize_name, same_name, unknown_names,
};
pub use norm::{Piece, Slip, SlipKind, check};
pub use offsets::TextOffsets;
pub use outputs::{OutputBlock, html_output, pdf_output};
pub use planned::{PLANNED, is_iso_date, with_planned};
pub use practice::{add_practice_entry, new_practice_log, practice_now};
pub use preferences::{
    Learning, Preference, accept_proposal as accept_preference, add_preference, from_learnings,
    new_preferences_file, next_id, preferences, proposal_from, proposals_file, remove_preference,
    replace_preference, rules_for, same_scene,
};
pub use proposals::{proposal_section, quoted_body_range, splice_quoted_body};
pub use publish::{is_published, mark_published};
pub use publishing::PublishingCopy;
pub use relation::relation_title;
pub use retired::{RetiredHit, find_retired};
pub use retired_list::{RetiredEntry, read_retired_list};
pub use root_header::{HeaderFault, RootHeader, quote};
pub use scene_ledger::{
    AliasRule, DialogueRules, FactRule, Ledger, LedgerIssue, Line, Since, Spot, dialogue,
};
pub use scene_time::{
    EpisodeSpan, Moment, Scale, TimeIssue, TimeRules, TimedScene, check_time, moments,
    opening_sentence, read_moment, says,
};
pub use scenes::mark_breaks;
pub use scenes::{Scene, SceneError, SceneMeta, marker_comment};
pub use setups::{SetupFinding, SetupGap, SetupSpot, Standing, setup_findings};
pub use story_time::{ORDER_SPACE, StoryClock, StoryTime, StoryVocabulary, order_between};
pub use style::{
    Caps, Dialect, DialectKind, DialectSlip, EVERYWHERE, Motif, PartText, StyleFinding, StyleKind,
    TraitHit, TraitSpec, caps_in, dialect_slips, new_caps_file, parse_caps, repeated_motifs,
    scope_text, style_findings, trait_hits, with_scope,
};
pub use voice::{
    Gap, LogEntry, PASSAGES_HEADING, Passage, add_gap, add_passage, add_trait, append_log,
    declared, gaps, log_entries, log_line, new_file, new_index, new_log, occurrences, passages,
    traits, with_declared, with_traits,
};

mod proposal;
pub use proposal::replace_body_quote;
