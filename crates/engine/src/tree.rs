//! A work's branches on disk: which files are branches, how they nest, how they are ordered and
//! numbered, and how a new one is added. The kit decides the levels; nothing here names one.

mod add;
pub(crate) mod api;
pub(crate) mod deleted;
pub(crate) mod draft;
mod edit;
mod files;
mod folder;
mod hierarchy;
mod locations;
mod names;
mod node;
pub(crate) mod nodes;
pub(crate) mod opened;
pub(crate) mod payload;
mod place;
mod reorder;
mod resume;
mod scan;
pub(crate) mod types;

#[cfg(test)]
pub(crate) use add::add_branch_of;
pub(crate) use add::{add_branch, add_options};
pub(crate) use edit::{archive, branch_name, delete, removal, rename, restore, set_type};
pub(crate) use files::{documents, opens_apart_from_the_tree, resolve, work_title};
pub(crate) use folder::clear_left;
pub(crate) use hierarchy::{
    NOTES, group_owners, grouping_type, groups_of, outline_known, plan_around, plan_of,
};
pub(crate) use locations::decision_journal;
pub(crate) use locations::{Locations, taken_to};
pub(crate) use names::{code_label, label_if_back, place_label, short_label, trail};
pub(crate) use node::{Archived, HEADLESS_FILE, Node, Written};
pub(crate) use reorder::{Planned, follow_references, landing, movable, move_branch};
pub(crate) use resume::last_changed;
pub(crate) use scan::{
    is_verse, scan, scan_archived, scan_open, scan_package, scan_readable, scan_with_source,
};

use add::kept_of;
use scan::scan_keeping;
