//! The work's own documents: the idea, the tone, the outline and where the work stands.

use std::path::Path;

use super::{Gathered, Parsed, Reading, block_passages};
use crate::search::work_search::Unread;
use crate::search::work_search::types::{SearchArea, SearchPlace};

pub(super) fn read(reading: &Reading<'_>, gathered: &mut Gathered) {
    for document in &reading.documents {
        let file = Path::new(&document.id);
        let parsed = reading.memory.parsed(&reading.work, file, |source| {
            Some(Parsed::of(None, block_passages(source.to_owned(), false)))
        });
        match parsed {
            Ok(parsed) => gathered.add(
                SearchPlace::Tree {
                    document_id: document.id.clone(),
                    document: document.kind,
                    name: document.name.clone(),
                },
                parsed,
            ),
            Err(Unread::Unreadable) => {
                let label = document.name.clone().unwrap_or_else(|| document.id.clone());
                gathered.missed(SearchArea::Tree, &document.id, label);
            }
            Err(Unread::Absent) => {}
        }
    }
}
