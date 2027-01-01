//! The roots of a work and the work document that says where it stands.

mod actions;
pub(crate) mod additions;
pub(crate) mod api;
pub(crate) mod archived;
pub(crate) mod concepts;
pub(crate) mod convert;
pub(crate) mod event;
mod fill;
mod format;
pub(crate) mod knowers;
mod media;
pub(crate) mod page;
pub(crate) mod payload;
pub(crate) mod properties;
pub(crate) mod property_views;
mod team;
pub(crate) mod templates;
pub(crate) mod undo;

pub(crate) use actions::declarations;
pub use actions::{FilledField, NewRelation, RootFault, RootFill};
pub(crate) use concepts::{
    DISMISSED_LINKS, HIDDEN_LINKS, LINKS, LinkChange, OpenRoot, RootGraph, RootSource, TEXT_LINK,
    add_link, agent_read, agent_root, catalogue, change_link, change_relation_end,
    change_relation_label, create, create_group, create_relation, create_text, delete,
    dismiss_suggestion, edit_text, hide_text_link, index_files as group_files, kept_back,
    kept_from_team, link_path, linked_now, live_id, membership, mentioned_ids, move_to_group,
    points_to, preparation_roots, reference_path, relation_pairs, relative, removal, remove_link,
    reorder, repair_link, root_files, root_sources, root_texts, sheet_pair, stamp_verified,
    template, withheld,
};
pub(crate) use concepts::{OWN_FIELDS, proposed_root, root_slug};
pub(crate) use concepts::{Said, Searched, search_files};
pub(crate) use fill::{clean as clean_fill, passages, prompt as fill_prompt};
pub(crate) use format::Telling;
pub(crate) use format::{
    alike, born, kept_old_keys, new_format, old_fields_of, old_fields_said as old_said, turned,
    turns,
};
pub(crate) use format::{old_fields_of_file, rebase_new, seen, seen_file, through_old};
pub use media::{RootMedia, RootMediaEdit, RootMediaItem, RootMediaKind};
pub(crate) use media::{
    apply as apply_media, carry_paths, follow_move, for_the_model, text_carried, words_for_a_model,
    words_in_an_answer,
};
pub(crate) use page::Pages;
pub(crate) use team::{
    each_for_the_team, for_the_team, headers_speaking_of_kept, speaking_of_kept, speaks_of_kept,
};

use std::path::Path;

use vivarium_core::{Appearance, MentionNames, split};

use crate::base::reads;
use crate::roots::payload::{RootCatalogue, RootSummary, WhereWeAre};
use crate::store::{self, Stamp};

/// One list of the declared names, with the matcher built from that same list.
pub(crate) struct RootNames {
    entries: Vec<(String, String)>,
    matcher: MentionNames,
    former: FormerNames,
}

impl RootNames {
    pub(crate) fn new(catalogue: RootCatalogue) -> Self {
        Self::from_roots(catalogue.roots)
    }

    pub(crate) fn from_roots(roots: Vec<RootSummary>) -> Self {
        let former = FormerNames::new(&roots);
        let entries: Vec<_> = roots
            .into_iter()
            .filter(|root| !root.malformed && !root.deprecated)
            .flat_map(|root| {
                let uncounted = root.uncounted_aliases;
                std::iter::once(root.name)
                    .chain(
                        root.aliases
                            .into_iter()
                            .filter(move |alias| !uncounted.contains(alias)),
                    )
                    .map(move |name| (root.id.clone(), name))
            })
            .collect();
        let matcher = MentionNames::new(
            entries
                .iter()
                .map(|(id, name)| (id.as_str(), name.as_str())),
        );
        Self {
            entries,
            matcher,
            former,
        }
    }

    pub(crate) fn entries(&self) -> &[(String, String)] {
        &self.entries
    }

    /// The name of a root: the first one it answers to, which is its own.
    pub(crate) fn name_of(&self, root: &str) -> Option<&str> {
        self.entries
            .iter()
            .find(|(id, _)| id == root)
            .map(|(_, name)| name.as_str())
    }

    pub(crate) fn former(&self) -> &FormerNames {
        &self.former
    }

    pub(crate) fn appearances<'a>(&'a self, text: &'a str) -> Vec<Appearance<'a>> {
        if self.entries.is_empty() {
            Vec::new()
        } else {
            self.matcher.appearances(text)
        }
    }
}

/// Former titles drive continuity checks independently of current mentions and dismissals.
#[derive(Default)]
pub(crate) struct FormerNames {
    entries: Vec<(String, String)>,
    matcher: MentionNames,
}

impl FormerNames {
    pub(crate) fn new(roots: &[RootSummary]) -> Self {
        let entries: Vec<_> = roots
            .iter()
            .filter(|root| !root.malformed && !root.deprecated)
            .flat_map(|root| {
                root.former_names
                    .iter()
                    .filter(|name| !vivarium_core::same_name(name, &root.name))
                    .map(|name| (root.id.clone(), name.clone()))
            })
            .collect();
        let keys: Vec<_> = (0..entries.len()).map(|index| index.to_string()).collect();
        let matcher = MentionNames::new(
            keys.iter()
                .zip(&entries)
                .map(|(key, (_, name))| (key.as_str(), name.as_str())),
        );
        Self { entries, matcher }
    }

    pub(crate) fn entries(&self) -> &[(String, String)] {
        &self.entries
    }

    pub(crate) fn appearances<'a>(
        &'a self,
        text: &'a str,
    ) -> impl Iterator<Item = (Appearance<'a>, &'a str, &'a str)> {
        let hits = if self.entries.is_empty() {
            Vec::new()
        } else {
            self.matcher.appearances(text)
        };
        hits.into_iter().filter_map(|hit| {
            let (root, former) = self.entries.get(hit.root.parse::<usize>().ok()?)?;
            Some((hit, root.as_str(), former.as_str()))
        })
    }
}

/// The file at the root of a work that says where the work stands.
pub(crate) const WHERE_WE_ARE: &str = "where-we-are.md";

/// The prose of "Dónde estamos" as the file holds it, after its front matter.
pub(crate) fn where_we_are_prose(work: &store::Directory) -> Option<String> {
    let source = String::from_utf8(work.read(Path::new(WHERE_WE_ARE)).ok()?).ok()?;
    work.is_current().then(|| split(&source).body.to_owned())
}

/// What "Dónde estamos" says and how it came to say it, or none when the work has no such file or
/// it says nothing.
///
/// It was written by a cycle close only while the file is the one the last version that changed it
/// saved, and that version is a finished close. Otherwise it was edited, on the day of that version
/// when the file is as the version saved it, and on the day the file changed when it has changed since
/// (or no version holds it).
pub(crate) fn where_we_are(space: &Path, work: &Path) -> Option<WhereWeAre> {
    let file = work.join(WHERE_WE_ARE);
    let bytes = reads::read(&file).ok()?;
    let text = split(std::str::from_utf8(&bytes).ok()?)
        .body
        .trim()
        .to_owned();
    if text.is_empty() {
        return None;
    }
    let saved = file
        .strip_prefix(space)
        .ok()
        .and_then(|inside| store::last_saved(space, inside))
        .filter(|saved| saved.bytes == bytes);
    let (closed, at) = match saved {
        Some(saved) => (saved.is_close(), saved.committed),
        None => (false, Stamp::of(&file).ok()?.seconds()),
    };
    Some(WhereWeAre { text, closed, at })
}
