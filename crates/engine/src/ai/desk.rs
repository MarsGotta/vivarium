//! What a run has really been handed. A long answer goes out in pages that reach the model whole, and a
//! read counts as made, for the author and for the tools that ask for it, only when its last page has
//! gone out: an answer the model never got to see is not something it has read.

use std::collections::{BTreeMap, BTreeSet, VecDeque};
use std::sync::Mutex;

use rmcp::model::{JsonObject, Tool};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use vivarium_core::split;

use super::faults::Seen;
use super::tools::{parse, read_tool, schema};
use crate::engine::lock;
use crate::store::hash;

/// The most characters one answer carries. Claude Code keeps an answer of over 50,000 characters out of
/// the model's sight, and Codex cuts one of over 10,000 tokens: a page of this size fits in both.
pub(super) const PAGE_CHARS: usize = 20_000;
/// How far back from the end of a page a better place to cut is looked for.
const CUT_BACK: usize = 2_000;
/// How many long answers are kept for their next pages.
const KEPT_ANSWERS: usize = 8;
pub(super) const READ_MORE: &str = "read_more";

/// One thing a run was handed: a file of the work as it was, or a read by its name.
#[derive(Clone, Debug, Deserialize, PartialEq, Eq, Serialize)]
pub(crate) struct Receipt {
    pub(crate) what: String,
    /// The hash of the file's text; empty for a read that is not one file.
    pub(crate) revision: String,
}

impl Receipt {
    /// The file `id`, whole, as `source` has it. A root counts with its fields; any other file by its
    /// text alone, so that a save that only changes its header leaves it read.
    pub(crate) fn file(id: &str, source: &str) -> Self {
        let text = if id.starts_with("roots/") {
            source
        } else {
            split(source).body
        };
        Self {
            what: id.to_owned(),
            revision: hash(text.as_bytes()),
        }
    }

    /// The read called `tool`.
    pub(crate) fn read(tool: &str) -> Self {
        Self {
            what: tool.to_owned(),
            revision: String::new(),
        }
    }
}

/// What one call hands over: noted while the tool works, and counted once all of it has gone out.
#[derive(Clone, Debug, Default)]
pub(super) struct Handed {
    /// What the author is told the team read.
    pub(super) labels: Vec<String>,
    pub(super) receipts: Vec<Receipt>,
    /// Whether it comes from the brought-in archive, which marks the reply that reads it.
    pub(super) archive: bool,
    /// Whether it is the branch under review, which a review has to have whole.
    pub(super) target: bool,
    /// Whether the engine failed to write what the call proposed.
    pub(super) broke: bool,
}

/// One page of a long answer, as `read_more` gives it.
pub(super) struct Page {
    pub(super) text: String,
    /// What the whole answer hands over, with the last page that was missing.
    pub(super) whole: Option<Handed>,
}

/// A long answer whose pages are still going out.
struct Answer {
    id: String,
    pages: Vec<String>,
    seen: BTreeSet<usize>,
    handed: Handed,
}

#[derive(Default)]
struct Held {
    count: usize,
    answers: VecDeque<Answer>,
    /// What the model has whole, each file with the revision it has.
    has: BTreeMap<String, String>,
}

/// What the model of one run, or of one live conversation, has in front of it.
#[derive(Default)]
pub(super) struct Desk {
    held: Mutex<Held>,
    /// The proposals the model has already been asked to look at again.
    pub(super) asked: Seen,
}

/// What `read_more` takes.
#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub(super) struct More {
    /// The answer to go on with, as its first page names it.
    answer: String,
    /// The page to read, from 2.
    page: usize,
}

pub(super) fn definition() -> Option<Tool> {
    Some(read_tool(
        READ_MORE,
        "Use this whenever an answer says it is not all of it: gives its next page, by the answer's name and the page number. Read on to the last page before you rely on it: what is on a page you did not read, you do not know.",
        schema::<More>()?,
    ))
}

impl Desk {
    /// Forgets everything: the process that had it is gone.
    pub(super) fn clear(&self) {
        let mut held = lock(&self.held);
        held.answers.clear();
        held.has.clear();
        self.asked.clear();
    }

    /// Another reply starts. The pages still to go out belong to the one before: the author may have
    /// changed since then what goes to the team, so what is wanted is read again.
    pub(super) fn turn(&self) {
        lock(&self.held).answers.clear();
    }

    pub(super) fn deliver(&self, receipts: impl IntoIterator<Item = Receipt>) {
        let mut held = lock(&self.held);
        for receipt in receipts {
            held.has.insert(receipt.what, receipt.revision);
        }
    }

    pub(super) fn has(&self, receipt: &Receipt) -> bool {
        lock(&self.held).has.get(&receipt.what) == Some(&receipt.revision)
    }

    /// Whether the model was handed `what`, in this revision or in another.
    pub(super) fn had(&self, what: &str) -> bool {
        lock(&self.held).has.contains_key(what)
    }

    /// Keeps a long answer for its next pages and gives the first one.
    pub(super) fn hold(&self, text: &str, handed: Handed) -> String {
        let pages = pages(text);
        let mut held = lock(&self.held);
        held.count += 1;
        let answer = Answer {
            id: format!("a{}", held.count),
            pages,
            seen: BTreeSet::from([0]),
            handed,
        };
        let first = answer.show(0);
        held.answers.push_back(answer);
        while held.answers.len() > KEPT_ANSWERS {
            held.answers.pop_front();
        }
        first
    }

    /// The page asked for.
    pub(super) fn more(&self, arguments: JsonObject) -> Result<Page, String> {
        let asked = parse::<More>(arguments)
            .map_err(|_| "read_more takes the name of an answer and a page".to_owned())?;
        let mut held = lock(&self.held);
        let answer = held
            .answers
            .iter_mut()
            .find(|answer| answer.id == asked.answer)
            .ok_or_else(|| {
                format!(
                    "the answer {} is not kept any more: call its tool again",
                    asked.answer
                )
            })?;
        let index = asked
            .page
            .checked_sub(1)
            .filter(|index| *index < answer.pages.len())
            .ok_or_else(|| {
                format!(
                    "the answer {} has pages 1 to {}",
                    answer.id,
                    answer.pages.len()
                )
            })?;
        let before = answer.seen.len();
        answer.seen.insert(index);
        let whole = before < answer.pages.len() && answer.seen.len() == answer.pages.len();
        Ok(Page {
            text: answer.show(index),
            whole: whole.then(|| answer.handed.clone()),
        })
    }
}

impl Answer {
    /// A page with what is missing said before and after it, so that it is not taken for the whole.
    fn show(&self, index: usize) -> String {
        let (id, total) = (&self.id, self.pages.len());
        let page = index + 1;
        let text = &self.pages[index];
        if page == total {
            return format!("[Answer {id}, page {page} of {total}, the last one.]\n\n{text}");
        }
        let next = page + 1;
        format!(
            "[Answer {id}, page {page} of {total}. This is not all of it.]\n\n{text}\n\n[Page {page} of {total} ends here. Go on with read_more, answer \"{id}\", page {next}.]"
        )
    }
}

/// Whether an answer goes out in pages.
pub(super) fn is_long(text: &str) -> bool {
    text.chars().nth(PAGE_CHARS).is_some()
}

/// `text` in pages of at most [`PAGE_CHARS`] characters that, joined, are the text again.
fn pages(text: &str) -> Vec<String> {
    let mut rest = text;
    let mut pages = Vec::new();
    while let Some((limit, _)) = rest.char_indices().nth(PAGE_CHARS) {
        let end = cut(&rest[..limit]);
        pages.push(rest[..end].to_owned());
        rest = &rest[end..];
    }
    if !rest.is_empty() || pages.is_empty() {
        pages.push(rest.to_owned());
    }
    pages
}

/// Where a page ends: after an item of a list, a line, a sentence or a word when one is near its end.
fn cut(page: &str) -> usize {
    let from = page
        .char_indices()
        .rev()
        .nth(CUT_BACK)
        .map_or(0, |(at, _)| at);
    ["},", "\n\n", "\\n", "\n", ". ", " "]
        .into_iter()
        .find_map(|mark| page[from..].rfind(mark).map(|at| from + at + mark.len()))
        .unwrap_or(page.len())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn arguments(answer: &str, page: usize) -> JsonObject {
        serde_json::json!({ "answer": answer, "page": page })
            .as_object()
            .cloned()
            .unwrap_or_default()
    }

    fn long() -> String {
        (0..4_000)
            .map(|n| format!("{{\"id\":\"ramas/{n}.md\",\"name\":\"Año {n}\"}},"))
            .collect()
    }

    #[test]
    fn the_pages_of_an_answer_fit_and_joined_are_the_answer() {
        let text = long();
        let pages = pages(&text);
        assert!(pages.len() > 3);
        assert!(pages.iter().all(|page| page.chars().count() <= PAGE_CHARS));
        assert!(pages[0].ends_with("},"), "a page ends after a whole item");
        assert_eq!(pages.concat(), text);
    }

    #[test]
    fn a_text_with_nowhere_to_cut_is_still_cut_whole() {
        let text = "ñ".repeat(PAGE_CHARS * 2 + 5);
        let pages = pages(&text);
        assert_eq!(pages.len(), 3);
        assert_eq!(pages.concat(), text);
    }

    #[test]
    fn a_long_answer_counts_as_read_only_with_its_last_page() -> Result<(), String> {
        let desk = Desk::default();
        let receipt = Receipt::file("roots/a.md", "Nora.");
        let first = desk.hold(
            &long(),
            Handed {
                labels: vec!["Raíces".to_owned()],
                receipts: vec![receipt.clone()],
                ..Handed::default()
            },
        );
        assert!(first.contains("answer \"a1\", page 2"));
        let total = pages(&long()).len();
        for page in 2..total {
            let page = desk.more(arguments("a1", page))?;
            assert!(page.whole.is_none(), "it is not all of it yet");
        }
        let last = desk.more(arguments("a1", total))?;
        assert!(last.text.contains("the last one"));
        let whole = last.whole.ok_or("the last page hands all of it over")?;
        assert_eq!(whole.receipts, [receipt]);
        let again = desk.more(arguments("a1", total))?;
        assert!(again.whole.is_none(), "it is handed over once");
        Ok(())
    }

    #[test]
    fn the_pages_of_an_answer_go_with_the_reply_that_asked_for_it() -> Result<(), String> {
        let desk = Desk::default();
        let receipt = Receipt::read("list_roots");
        desk.deliver([receipt.clone()]);
        let _ = desk.hold(&long(), Handed::default());
        desk.more(arguments("a1", 2))?;
        desk.turn();
        let gone = desk.more(arguments("a1", 2)).err().ok_or("still there")?;
        assert!(gone.contains("call its tool again"), "{gone}");
        assert!(desk.has(&receipt), "what it has whole stays");
        Ok(())
    }

    #[test]
    fn a_page_that_is_not_there_says_which_are() {
        let desk = Desk::default();
        let _ = desk.hold(&long(), Handed::default());
        assert!(
            desk.more(arguments("a1", 99))
                .is_err_and(|why| why.contains("has pages 1 to"))
        );
        assert!(
            desk.more(arguments("a7", 2))
                .is_err_and(|why| why.contains("call its tool again"))
        );
        assert!(desk.more(JsonObject::new()).is_err());
    }

    #[test]
    fn the_desk_knows_a_file_in_the_revision_it_was_handed() {
        let desk = Desk::default();
        desk.deliver([Receipt::file("branches/a.md", "Uno.")]);
        assert!(desk.has(&Receipt::file("branches/a.md", "Uno.")));
        assert!(!desk.has(&Receipt::file("branches/a.md", "Dos.")));
        assert!(desk.had("branches/a.md"));
        desk.clear();
        assert!(!desk.had("branches/a.md"));
    }
}
