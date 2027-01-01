//! A saved comment as whoever only asks about it reads it: the assistants, publishing and the book. A file of an earlier
//! version may hold no more than the status of each comment, so every field may be missing.

use std::path::Path;

use serde::Deserialize;
use serde::de::IgnoredAny;
use serde_json::Value;

use crate::store::{Directory, review};

#[derive(Default, Deserialize)]
#[serde(default, rename_all = "camelCase")]
struct Noted {
    id: String,
    author: Option<String>,
    label: Option<String>,
    root: Option<String>,
    quote: Option<String>,
    proposal: Option<IgnoredAny>,
    status: Option<String>,
    second_reading: bool,
    thread: Option<Vec<IgnoredAny>>,
}

impl Noted {
    fn of(comment: &Value) -> Self {
        Self::deserialize(comment).unwrap_or_default()
    }

    fn open(&self) -> bool {
        self.status.as_deref() == Some("open")
    }

    /// Whether it is a note the author keeps for herself on a passage: hers, of taste and never answered. The assistants
    /// read it, and it waits for no answer.
    fn private(&self) -> bool {
        self.author.as_deref() == Some("author")
            && self.label.as_deref() == Some("gusto")
            && self.proposal.is_none()
            && self.thread.as_ref().is_none_or(Vec::is_empty)
    }
}

/// Every comment the part's file holds; none when it has no file or it cannot be read.
fn noted(work: &Directory, branch: &Path) -> Vec<Noted> {
    #[derive(Default, Deserialize)]
    struct Held {
        #[serde(default)]
        comments: Vec<Value>,
    }
    let held = review::leaves(work, branch)
        .ok()
        .and_then(|file| file.decode::<Held>().ok())
        .flatten()
        .unwrap_or_default();
    held.comments.iter().map(Noted::of).collect()
}

pub(crate) fn is_private_note(comment: &Value) -> bool {
    Noted::of(comment).private()
}

/// A comment the branch already has on a quote, open or decided.
pub(crate) struct Said {
    pub(crate) id: String,
    /// The root it says the quote contradicts, when it names one.
    pub(crate) root: Option<String>,
    pub(crate) open: bool,
    /// The second reading left it.
    pub(crate) second_reading: bool,
}

/// What the branch already says of a quote: reading the same text again does not say the same thing twice. A note the author
/// keeps for herself says nothing to a reader, so it holds nobody back.
pub(crate) fn said_of(work: &Directory, branch: &Path, quote: &str) -> Vec<Said> {
    noted(work, branch)
        .into_iter()
        .filter(|comment| comment.quote.as_deref() == Some(quote) && !comment.private())
        .map(|comment| Said {
            open: comment.open(),
            id: comment.id,
            root: comment.root,
            second_reading: comment.second_reading,
        })
        .collect()
}

/// How many comments of the part wait for her, as publishing says.
pub(crate) fn open_comments(work: &Path, branch: &Path) -> u32 {
    let count = Directory::open(work).map_or(0, |work| {
        noted(&work, branch)
            .iter()
            .filter(|comment| comment.open())
            .count()
    });
    u32::try_from(count).unwrap_or(u32::MAX)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::base::error::EngineError;
    use crate::store::Store;

    #[test]
    fn publishing_counts_existing_open_leaves_with_status_only() -> Result<(), EngineError> {
        let work = tempfile::tempdir()?;
        let path = work.path().join("branches/part-2.md");
        review::leaves(&Directory::open(work.path())?, &path)?.save(
            &mut Store::default(),
            &serde_json::json!({
                "comments": [{ "status": "open" }, { "status": "open" }, { "status": "resolved" }]
            }),
        )?;
        assert_eq!(open_comments(work.path(), &path), 2);
        Ok(())
    }

    #[test]
    fn what_a_part_already_says_of_a_quote_leaves_out_the_note_she_keeps_for_herself()
    -> Result<(), EngineError> {
        let folder = tempfile::tempdir()?;
        let work = Directory::open(folder.path())?;
        let path = folder.path().join("branches/part-2.md");
        review::leaves(&work, &path)?.save(
            &mut Store::default(),
            &serde_json::json!({ "version": 1, "comments": [
                { "id": "note", "author": "author", "label": "gusto", "quote": "Nora", "status": "open",
                  "proposal": null, "thread": [] },
                { "id": "asked", "author": "author", "label": "gusto", "quote": "Nora", "status": "open",
                  "thread": [{ "author": "author", "text": "¿Y Theo?", "at": "" }] },
                { "id": "found", "author": "ai", "label": "continuidad", "quote": "Nora", "status": "rejected",
                  "root": "cast/nora.md", "secondReading": true },
                { "id": "other", "author": "ai", "quote": "Iris", "status": "open" }
            ]}),
        )?;
        let said: Vec<_> = said_of(&work, &path, "Nora")
            .into_iter()
            .map(|one| (one.id, one.root, one.open, one.second_reading))
            .collect();
        let root = Some("cast/nora.md".to_owned());
        assert_eq!(
            said,
            [
                ("asked".to_owned(), None, true, false),
                ("found".to_owned(), root, false, true)
            ]
        );
        assert_eq!(open_comments(folder.path(), &path), 3);
        Ok(())
    }

    #[test]
    fn a_branch_without_leaves_has_no_open_comments() -> Result<(), EngineError> {
        let work = tempfile::tempdir()?;
        let branch = work.path().join("branches/part-2.md");
        assert_eq!(open_comments(work.path(), &branch), 0);
        Ok(())
    }
}
