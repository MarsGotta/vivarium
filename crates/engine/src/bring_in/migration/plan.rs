//! The inventory and the title of a folder, and the door to what is read for its plan: what each file is, the
//! rows of what it becomes and the groups of the proposal, each in its own module.

mod bible;
mod documents;
mod graph;
mod groups;
mod manuscript;
mod relations;
mod rows;
#[cfg(test)]
mod tests;

pub(crate) use bible::{
    BibleItem, Said, bible_items, character_name, fold, is_knowledge_section, kind_of, profiles,
    row_text,
};
pub(crate) use documents::documents;
pub(crate) use graph::{GraphNote, graph_notes};
pub(crate) use groups::{accepted, groups, required_groups};
pub(crate) use manuscript::{Branch, BranchMade, Manuscript, NotesFile, branches, manuscript};
pub(crate) use rows::plan;

use vivarium_core::{front_field, work_title};

use super::record::Record;
use super::scan::{Role, Scan};
use super::view::Inventory;

pub(crate) fn inventory(scan: &Scan) -> Inventory {
    let count = |roles: &[Role]| {
        let found = scan
            .files
            .iter()
            .filter(|found| roles.contains(&found.role))
            .count();
        u32::try_from(found).unwrap_or(u32::MAX)
    };
    Inventory {
        bible: count(&[
            Role::Character,
            Role::Relationships,
            Role::Secrets,
            Role::Graph,
        ]),
        manuscript: count(&[Role::Part, Role::Guide]),
        tone_and_skills: count(&[Role::Tone, Role::Skill]),
        unrecognized: scan
            .files
            .iter()
            .filter(|found| matches!(found.role, Role::Unrecognized | Role::Unreadable))
            .map(|found| found.rel.clone())
            .collect(),
    }
}

/// The title of the work: what the author chose, else the title the folder's own index gives, else the
/// folder's name.
pub(crate) fn title_of(scan: &Scan, record: &Record, folder: &str) -> String {
    record
        .title
        .as_deref()
        .map(str::trim)
        .filter(|title| !title.is_empty())
        .map(str::to_owned)
        .or_else(|| {
            scan.find("index.md")
                .and_then(|found| found.text.as_deref())
                .and_then(|text| front_field(text, "title"))
        })
        .unwrap_or_else(|| work_title(folder))
}
