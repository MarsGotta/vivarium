//! What the screens of the Mac and the phone tell the record: a command that failed or was slow, and
//! an error they did not expect. Everything in it is untrusted text and is cleaned here.

use serde::Deserialize;
use ts_rs::TS;

use super::{Level, Line, clean};

/// The arguments of a command that are ids, and the word each is written under. Every other argument
/// is left out, whatever it holds.
const IDS: [(&str, &str); 17] = [
    ("workId", "work"),
    ("toWorkId", "to-work"),
    ("branchId", "branch"),
    ("partId", "part"),
    ("rootId", "root"),
    ("typeId", "type"),
    ("conversationId", "conversation"),
    ("documentId", "document"),
    ("versionId", "version"),
    ("decisionId", "decision"),
    ("proposalId", "proposal"),
    ("commentId", "comment"),
    ("sceneId", "scene"),
    ("groupId", "group"),
    ("noteId", "note"),
    ("owner", "owner"),
    ("id", "id"),
];
/// The lines of a stack that are kept.
const FRAMES: usize = 5;

/// What a screen noticed.
#[derive(Debug, Clone, Deserialize, TS)]
#[serde(
    tag = "kind",
    rename_all = "camelCase",
    rename_all_fields = "camelCase"
)]
pub enum ScreenTrouble {
    /// A command that did not do what was asked.
    Failed {
        /// The command's name.
        command: String,
        /// The stable code it was refused with.
        code: String,
        /// The error's details, read only for the system's error number.
        detail: Option<String>,
        /// Pairs of argument name and value; only the ids are kept.
        ids: Vec<(String, String)>,
        /// How long it took.
        ms: u32,
    },
    /// A command that answered, but took long.
    Slow {
        /// The command's name.
        command: String,
        /// Pairs of argument name and value; only the ids are kept.
        ids: Vec<(String, String)>,
        /// How long it took.
        ms: u32,
    },
    /// An error no part of the screen was waiting for.
    Unexpected {
        /// Where it was caught: `error`, `promise` or `render`.
        caught: String,
        /// The error's class.
        name: String,
        /// Its message, kept only when it is one of the engine's own words.
        message: String,
        /// Its stack, of which only functions and places are kept.
        stack: String,
    },
}

/// Writes what a screen noticed.
pub fn note_from_screen(trouble: &ScreenTrouble) {
    let (level, line) = line_of(trouble);
    super::note(level, line);
}

pub(super) fn line_of(trouble: &ScreenTrouble) -> (Level, Line) {
    match trouble {
        ScreenTrouble::Failed {
            command,
            code,
            detail,
            ids,
            ms,
        } => {
            let mut line = with_ids(Line::named("command", command).code(code), ids);
            if let Some(why) = detail.as_deref().and_then(own_reason) {
                line = line.why(why);
            }
            if let Some(number) = detail.as_deref().and_then(clean::os_error) {
                line = line.num("os-error", number);
            }
            (Level::Error, line.took(u64::from(*ms)))
        }
        ScreenTrouble::Slow { command, ids, ms } => {
            let line = with_ids(Line::named("command", command).code("slow"), ids);
            (Level::Warn, line.took(u64::from(*ms)))
        }
        ScreenTrouble::Unexpected {
            caught,
            name,
            message,
            stack,
        } => (Level::Error, unexpected(caught, name, message, stack)),
    }
}

/// The reasons written as literals in the engine's and the core's sources, gathered when they are built.
const REASONS: &[&str] = include!(concat!(env!("OUT_DIR"), "/reasons.rs"));

/// The program's own copy of `detail`, when it is one of its sentences to the letter: a composed
/// one, which may carry a name or her words, is none of them.
fn own_reason(detail: &str) -> Option<&'static str> {
    REASONS.iter().find(|reason| **reason == detail).copied()
}

fn with_ids(mut line: Line, ids: &[(String, String)]) -> Line {
    for (name, value) in ids {
        if let Some((_, key)) = IDS.iter().find(|(known, _)| known == name) {
            line = line.id(key, value);
        }
    }
    line
}

fn unexpected(caught: &str, name: &str, message: &str, stack: &str) -> Line {
    let mut line = Line::named("screen", caught)
        .code(name)
        .safe("says", said(message));
    for frame in stack.lines().filter_map(frame).take(FRAMES) {
        line = line.safe("at", frame);
    }
    line
}

/// What may be repeated of a message. A library's message can quote the text it failed on, so only
/// the engine's own messages about the program's code pass; of the rest, how long it was.
fn said(message: &str) -> String {
    let message = message.lines().next().unwrap_or_default();
    if let Some(known) = of_the_code(message) {
        return format!("\"{known}\"");
    }
    format!(
        "(message of {} characters omitted)",
        message.chars().count()
    )
}

/// The messages of `WebKit`, Hermes and Angular that name only the program's own code.
fn of_the_code(message: &str) -> Option<String> {
    if let Some(code) = angular_code(message) {
        return Some(code);
    }
    let code_only = |part: &str| {
        part.chars()
            .all(|c| c.is_ascii_alphanumeric() || " _$.?()[]#".contains(c))
    };
    for start in ["undefined is not ", "null is not "] {
        if let Some(rest) = message.strip_prefix(start)
            && let Some((what, code)) = rest.split_once(" (evaluating '")
            && code_only(what)
            && code.strip_suffix("')").is_some_and(code_only)
        {
            return Some(message.to_owned());
        }
    }
    let fixed = [
        "Maximum call stack size exceeded.",
        "Maximum call stack size exceeded",
        "The operation was aborted.",
        "Load failed",
    ];
    let missing = message
        .strip_prefix("Can't find variable: ")
        .is_some_and(code_only);
    (missing || fixed.contains(&message)).then(|| message.to_owned())
}

/// `NG0100`, which Angular's documentation explains.
fn angular_code(message: &str) -> Option<String> {
    let at = message.find("NG0")?;
    let code: String = message[at..]
        .chars()
        .take_while(char::is_ascii_alphanumeric)
        .collect();
    (code.len() <= 8).then_some(code)
}

/// The file, line and column a frame ends with.
fn spot(place: &str) -> Option<(&str, u32, u32)> {
    let mut pieces = place.rsplit('/').next()?.split(':');
    let file = pieces.next()?;
    let row = pieces.next()?.parse().ok()?;
    let column = pieces.next()?.parse().ok()?;
    Some((file.split('?').next()?, row, column))
}

/// A line of a stack as `function@file:line:column`, from `WebKit`'s `name@url` or `at name (url)`.
fn frame(line: &str) -> Option<String> {
    let line = line.trim();
    let (name, place) = match line.strip_prefix("at ") {
        Some(rest) => rest.split_once(" (").map_or(("", rest), |(name, place)| {
            (name, place.trim_end_matches(')'))
        }),
        None => line.split_once('@')?,
    };
    let (file, row, column) = spot(place)?;
    let compiled = [".js", ".ts", "bundle", ".hbc"]
        .iter()
        .any(|end| file.ends_with(end));
    // A function's name is one word of the code: anything else is not a name.
    let named = name.len() <= 60
        && name
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || "_$.<>".contains(c));
    let name = if named { name } else { "" };
    let file = compiled.then(|| clean::id(file))?;
    Some(format!("{name}@{file}:{row}:{column}"))
}
