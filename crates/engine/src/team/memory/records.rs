//! What the engine writes down by itself, and only ever by adding to it: the outcome of every proposal
//! the author decided (`outcomes.jsonl`) and a day's journal of the turns and closed tasks
//! (`journal/YYYY-MM-DD.md`). Both are literal records of what happened, never a judgment of a model and
//! never something that guides a later turn on its own, so no proposal stands between them and the disk.
//! Every append goes through the store.

use std::path::Path;

use crate::base::assistants::Model;
use crate::base::error::EngineError;
use crate::store::outcomes::{FOLDER, OUTCOMES, append};
use crate::store::{Directory, Store};
use crate::team::assistants::Ran;

const JOURNAL: &str = "journal";

/// The decided proposals the layer remembers, oldest first, as the lines say them.
pub(crate) fn outcomes(directory: &Directory) -> Vec<serde_json::Value> {
    directory
        .read(&Path::new(FOLDER).join(OUTCOMES))
        .ok()
        .map(|bytes| {
            String::from_utf8_lossy(&bytes)
                .lines()
                .filter_map(|line| serde_json::from_str(line).ok())
                .collect()
        })
        .unwrap_or_default()
}

/// One entry of the day's journal.
pub(crate) struct Entry<'a> {
    /// The moment, as `2026-12-12T10:42:00Z` or the like.
    pub(crate) at: &'a str,
    /// A chat turn or a closed task.
    pub(crate) what: &'a str,
    pub(crate) conversation: &'a str,
    pub(crate) work: &'a str,
    pub(crate) branch: &'a str,
    /// The tools that were called, with how many times each.
    pub(crate) tools: &'a [(String, u32)],
    /// The proposals the turn made, each as a short phrase.
    pub(crate) proposals: &'a [String],
    /// The tools Claude's launch listed that are not Vivarium's.
    pub(crate) unknown: &'a [String],
    /// Whether the turn read files brought in from outside.
    pub(crate) archive: bool,
    /// How the reply ended when it did not end well; empty otherwise.
    pub(crate) ended: &'a str,
    /// Who did it, for a task an AI did.
    pub(crate) ran: Option<&'a Ran>,
}

fn listed(tools: &[(String, u32)]) -> String {
    tools
        .iter()
        .map(|(name, times)| format!("{name} ×{times}"))
        .collect::<Vec<_>>()
        .join(", ")
}

fn written(entry: &Entry<'_>) -> String {
    let time = entry.at.get(11..16).unwrap_or(entry.at);
    let mut text = format!("## {time} · {}\n\n", entry.what);
    let mut line = |label: &str, value: String| {
        if !value.is_empty() {
            text.push_str(&format!("- {label}: {value}\n"));
        }
    };
    if let Some(ran) = entry.ran {
        let tool = match ran.tool() {
            Model::Claude => "Claude Code",
            Model::Codex => "Codex",
        };
        line("AI", tool.to_owned());
        line("Model", ran.model().unwrap_or_default());
    }
    line("Work", entry.work.to_owned());
    line("Conversation", entry.conversation.to_owned());
    line("Branch", entry.branch.to_owned());
    line("Tools", listed(entry.tools));
    line("Proposals", entry.proposals.join("; "));
    line(
        "Tools at launch that are not Vivarium's",
        entry.unknown.join(", "),
    );
    line(
        "Read from the brought-in archive",
        if entry.archive {
            "yes".to_owned()
        } else {
            String::new()
        },
    );
    line("Ended", entry.ended.to_owned());
    text.push('\n');
    text
}

/// Adds the entry to the journal of its day.
pub(crate) fn journal(
    store: &mut Store,
    directory: &Directory,
    entry: &Entry<'_>,
) -> Result<(), EngineError> {
    let day = entry.at.get(..10).unwrap_or("undated");
    if !day
        .bytes()
        .all(|byte| byte.is_ascii_digit() || byte == b'-')
    {
        return Err(EngineError::Invalid(
            "the journal's day is not a date".to_owned(),
        ));
    }
    let name = format!("{JOURNAL}/{day}.md");
    append(
        store,
        directory,
        &name,
        &format!("# Journal {day}\n\n"),
        &written(entry),
    )
}

/// The records a close writes, as paths below the work, for the close's own version: the outcomes and the
/// journal of the day, when they are there. The records of chat turns that share those files go with them.
pub(crate) fn close_records(directory: &Directory, now: &str) -> Vec<std::path::PathBuf> {
    let day = now.get(..10).unwrap_or("undated");
    [
        Path::new(FOLDER).join(OUTCOMES),
        Path::new(FOLDER).join(JOURNAL).join(format!("{day}.md")),
    ]
    .into_iter()
    .filter(|relative| directory.read(relative).is_ok())
    .collect()
}

/// Whether the day's journal already tells of the close named `close`.
pub(crate) fn journal_tells(directory: &Directory, now: &str, close: &str) -> bool {
    let day = now.get(..10).unwrap_or("undated");
    directory
        .read(&Path::new(FOLDER).join(JOURNAL).join(format!("{day}.md")))
        .is_ok_and(|held| {
            String::from_utf8_lossy(&held)
                .lines()
                .any(|line| line == format!("- Conversation: {close}"))
        })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::store::outcomes::{KEPT, kept};

    #[test]
    fn an_entry_says_the_time_the_work_the_tools_and_only_what_there_is() {
        let entry = Entry {
            at: "2026-12-12T10:42:09Z",
            what: "chat",
            conversation: "c1",
            work: "tidewater",
            branch: "branches/a.md",
            tools: &[
                ("read_branch".to_owned(), 1),
                ("propose_memory".to_owned(), 2),
            ],
            proposals: &["memory add memory/ritmo".to_owned()],
            unknown: &[],
            archive: false,
            ended: "",
            ran: None,
        };
        let text = written(&entry);
        assert!(text.starts_with("## 10:42 · chat\n\n- Work: tidewater\n"));
        assert!(text.contains("- Tools: read_branch ×1, propose_memory ×2\n"));
        assert!(text.contains("- Proposals: memory add memory/ritmo\n"));
        assert!(!text.contains("launch") && !text.contains("archive"));
    }

    #[test]
    fn the_cut_an_outcome_keeps_counts_characters_and_not_bytes() {
        assert_eq!(kept(&"ñ".repeat(500)).chars().count(), KEPT);
    }
}
