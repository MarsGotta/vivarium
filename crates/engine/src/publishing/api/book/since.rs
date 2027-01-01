//! A work and what it has said since it was last published: marking it published, with a version of
//! each text, what is different now, and the notes Revisiones keeps of it when it is published again.

use std::path::Path;

use vivarium_core::{Status, changed_prose, split};

use crate::base::error::EngineError;
use crate::base::trouble_log::Heeded;
use crate::engine::Engine;
use crate::kit;
use crate::notebook::rewrites::{self, Redone};
use crate::publishing::book::{Reading, Record, Text, changed, record_of, write_record};
use crate::publishing::payload::BookChange;
use crate::store::version_names::{NAMED_PREFIX, publication};
use crate::store::{self, Directory};
use crate::tree;
use crate::writing::outside_files;

/// Whether a version is one that a publication of `day` kept.
fn published_on(subject: &str, day: &str) -> bool {
    let first = format!("{}{}", NAMED_PREFIX, publication(day, 1));
    subject
        .strip_prefix(&first)
        .is_some_and(|rest| rest.is_empty() || rest.starts_with(" ("))
}

impl Engine {
    /// Records that the author published the work today: what each text said, and a version of
    /// each with that date. What is published again with other words is noted in Revisiones.
    ///
    /// # Errors
    /// When the work cannot be read or the record cannot be written.
    pub fn mark_book_published(&self, work_id: &str) -> Result<(), EngineError> {
        let day = self.today();
        let reading = self.read_book(work_id)?;
        // A record that cannot be read is refused here, so nothing of today is written over it.
        let last = record_of(&reading.work)?;
        // Before the record and the versions of today take the place of the last ones.
        if let Some(last) = last {
            self.note_published_again(&reading, (&last, &day));
        }
        let record = Record {
            day: day.clone(),
            texts: reading
                .texts
                .iter()
                .map(|text| (reading.nodes[text.at].id.clone(), text.said()))
                .collect(),
        };
        let bytes = serde_json::to_vec_pretty(&record)
            .map_err(|error| EngineError::Io(error.to_string()))?;
        let directory = Directory::open(&reading.work)?;
        write_record(&mut self.state().store, &directory, &bytes)?;
        for text in &reading.texts {
            self.keep_published(
                (work_id, &reading.nodes[text.at].id),
                &day,
                text.held.clone(),
            );
        }
        Ok(())
    }

    /// The texts that say something else since the work was published, in its order, with what is
    /// different. None of passages when no version keeps what was published.
    ///
    /// # Errors
    /// When the work cannot be read.
    pub fn book_changes(&self, work_id: &str) -> Result<Vec<BookChange>, EngineError> {
        let reading = self.read_book(work_id)?;
        let Some(record) = shown_record(&reading.work) else {
            return Ok(Vec::new());
        };
        let root = self.state().root()?.to_path_buf();
        Ok(changed(&reading, &record)
            .into_iter()
            .map(|node| BookChange {
                id: node.id.clone(),
                name: node.label.clone(),
                passages: since(&root, &reading.work, &node.id, &record.day).map(|(was, now)| {
                    changed_prose(&was, &now)
                        .into_iter()
                        .map(|passage| outside_files::shown(passage, str::to_owned))
                        .collect()
                }),
            })
            .collect())
    }

    /// A version that cannot be kept, in a space that keeps none, stops nothing.
    fn keep_published(&self, (work_id, branch_id): (&str, &str), day: &str, held: Vec<u8>) {
        let Ok(work) = self.state().work(work_id) else {
            return;
        };
        let Ok(root) = self.state().root().map(Path::to_path_buf) else {
            return;
        };
        let Some(file) = tree::resolve(&work, branch_id) else {
            return;
        };
        let kept = store::list(&root, &file).unwrap_or_default();
        let number = 1 + kept
            .iter()
            .filter(|version| published_on(&version.subject, day))
            .count();
        // What the record holds the mark of, whatever was saved since.
        self.name_version(work_id, branch_id, &publication(day, number), Some(held))
            .noted("versions", "publication-not-recorded");
    }

    /// A work that comes out whole has no text marked as published for Vivarium to note as it is
    /// redone, so the notes are taken when it is published again. A courtesy beside the record.
    fn note_published_again(&self, reading: &Reading, (record, day): (&Record, &str)) {
        if reading.release.installments {
            return;
        }
        let redone: Vec<&Text> = reading
            .texts
            .iter()
            // A text marked as published itself was noted as it was redone.
            .filter(|text| text.status != Some(Status::Stable))
            .collect();
        for node in changed(reading, record) {
            if redone
                .iter()
                .any(|text| reading.nodes[text.at].id == node.id)
            {
                self.note_text(reading, &node.id, (&record.day, day));
            }
        }
    }

    fn note_text(&self, reading: &Reading, branch_id: &str, (then, day): (&str, &str)) {
        let Some(keys) = kit::decisions(self.kit_for(&reading.work)) else {
            return;
        };
        let Some(at) = reading.nodes.iter().position(|node| node.id == branch_id) else {
            return;
        };
        let Ok(root) = self.state().root().map(Path::to_path_buf) else {
            return;
        };
        let Some((from, to)) = since(&root, &reading.work, branch_id, then) else {
            return;
        };
        let Ok(folder) = Directory::open(&reading.work) else {
            return;
        };
        if split(&from).body == split(&to).body {
            return;
        }
        let name = tree::short_label(&reading.nodes, at);
        let redone = Redone {
            about: branch_id,
            name: &name,
            day,
            from: &from,
            to: &to,
        };
        rewrites::note(&mut self.state().store, &folder, &keys, &redone)
            .noted("book", "rewrite-not-noted");
    }
}

/// For what only shows: a record that cannot be read says nothing was published, and stays as it is.
pub(super) fn shown_record(work: &Path) -> Option<Record> {
    record_of(work).noted("book", "publication-unreadable")?
}

/// What a text said when the work was published on `day`, and what it says now.
fn since(root: &Path, work: &Path, branch_id: &str, day: &str) -> Option<(String, String)> {
    let file = tree::resolve(work, branch_id)?;
    let locations = Directory::open(work)
        .ok()
        .and_then(|work| tree::Locations::read(&work).noted("book", "moves-unread"))
        .unwrap_or_default();
    // One that moved since it was published has that version under a place it had before.
    let mut places =
        std::iter::once(file.clone()).chain(locations.past(branch_id).map(|past| work.join(past)));
    // The versions come newest first: the first of that day is the last publication.
    let (was_at, version) = places.find_map(|place| {
        let kept = store::list(root, &place)?;
        let found = kept
            .into_iter()
            .find(|version| published_on(&version.subject, day))?;
        Some((place, found))
    })?;
    let was = String::from_utf8(store::bytes_of(root, &version.id, &was_at)?).ok()?;
    let now = String::from_utf8(std::fs::read(&file).ok()?).ok()?;
    Some((was, now))
}
