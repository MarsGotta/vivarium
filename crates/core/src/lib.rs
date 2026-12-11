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
mod comments;
mod craft;
mod diff;
mod document;
mod draft;
mod error;
mod frontmatter;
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
mod planned;
mod practice;
mod proposals;
mod publish;
mod publishing;
mod relation;
mod root_header;
mod story_time;
mod voice;

pub use branch::{
    BranchInfo, Status, new_branch_file, next_order, order_cmp, read_branch, read_branch_header,
    with_archived, with_name, with_order,
};
pub use bring_in::{
    Heading, Node, Section, Span, StatusRow, front_field, parse_heading, section_named, sections,
    split_manuscript, status_table, text_of, type_of,
};
pub use comments::{CommentProse, CommentSpan, Quote};
pub use craft::{Craft, FLAT_BAND, FLAT_MIN_SENTENCES, FlatRun};
pub use document::{Block, BlockKind, Document, Edit};
pub use draft::insert_draft;
pub use error::EditError;
pub use frontmatter::{Split, field, split, yaml_text};
pub use inline::{Run, parse_runs};
pub use kit::{BibleHint, BringIn, Gender, GraphType, Kit, Level, Numerals, OpeningWord};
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
pub use planned::{PLANNED, is_iso_date, with_planned};
pub use practice::{add_practice_entry, new_practice_log, practice_now};
pub use proposals::{proposal_section, quoted_body_range, splice_quoted_body};
pub use publish::{is_published, mark_published};
pub use publishing::PublishingCopy;
pub use relation::relation_title;
pub use root_header::{HeaderFault, RootHeader, quote};
pub use story_time::{ORDER_SPACE, StoryClock, StoryTime, StoryVocabulary, order_between};
pub use voice::{
    Gap, LogEntry, PASSAGES_HEADING, Passage, add_gap, add_passage, add_trait, append_log,
    declared, gaps, log_entries, log_line, new_file, new_index, new_log, occurrences, passages,
    traits, with_declared, with_traits,
};

mod proposal;
pub use proposal::replace_body_quote;
