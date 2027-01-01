//! What may be written of a value. Anything of the author's carries spaces, quotes or an address, so
//! only words, ids and paths pass; every other free text is turned into one of a closed list of kinds.

use std::path::Path;
use std::sync::OnceLock;

/// What stands where a value was dropped.
pub(super) const OMITTED: &str = "(omitted)";
/// The longest an id or a path may be.
const LONGEST_ID: usize = 240;
/// The longest a code or a command's name may be.
const LONGEST_WORD: usize = 64;
/// How the keys and tokens of the services she uses begin.
const SECRETS: [&str; 7] = ["sk-", "sk_", "ghp_", "gho_", "ghu_", "github_pat_", "eyj"];

static HOME: OnceLock<String> = OnceLock::new();

/// Remembers the home folder, written as `~` from here on.
pub(super) fn keep_home(home: &Path) {
    let home = home.to_string_lossy().trim_end_matches('/').to_owned();
    if !home.is_empty() {
        drop(HOME.set(home));
    }
}

/// A path with the home folder as `~`.
pub(super) fn from_home(text: &str) -> String {
    match HOME.get() {
        Some(home) => text.replace(home.as_str(), "~"),
        None => text.to_owned(),
    }
}

/// One plain word of the program: a command, a code, a kind.
pub(super) fn word(text: &str) -> String {
    let plain = !text.is_empty()
        && text.len() <= LONGEST_WORD
        && text
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || "-_.:".contains(c));
    if plain && !secret(text) {
        text.to_owned()
    } else {
        OMITTED.to_owned()
    }
}

/// An id or a path: no spaces, no quotes, no address of any kind.
pub(super) fn id(value: &str) -> String {
    let value = from_home(value);
    let looks = !value.is_empty()
        && value.chars().count() <= LONGEST_ID
        && value
            .chars()
            .all(|c| c.is_alphanumeric() || "-_./~+".contains(c) || combining(c));
    if looks && !value.split('/').any(secret) {
        value
    } else {
        OMITTED.to_owned()
    }
}

/// The accents of a name macOS wrote apart from their letters.
fn combining(c: char) -> bool {
    ('\u{300}'..='\u{36f}').contains(&c)
}

fn secret(text: &str) -> bool {
    let start = text.to_ascii_lowercase();
    SECRETS.iter().any(|prefix| start.starts_with(prefix))
}

/// The kinds of trouble a program's own words are read into: what to look for, and the kind.
const KINDS: [(&[&str], &str); 8] = [
    (
        &[
            "401",
            "403",
            "unauthorized",
            "authentication",
            "log in",
            "logged in",
            "login",
            "api key",
        ],
        "signed-out",
    ),
    (
        &[
            "429",
            "rate limit",
            "usage limit",
            "quota",
            "overloaded",
            "529",
        ],
        "limit",
    ),
    (
        &[
            "model not",
            "unknown model",
            "model_not_found",
            "invalid model",
        ],
        "model",
    ),
    (
        &[
            "enotfound",
            "econnrefused",
            "econnreset",
            "network",
            "offline",
            "dns",
            "could not resolve",
        ],
        "network",
    ),
    (&["timed out", "timeout", "etimedout"], "timeout"),
    (
        &[
            "permission denied",
            "eacces",
            "eperm",
            "operation not permitted",
        ],
        "permission",
    ),
    (&["no space left", "enospc", "disk full"], "disk-full"),
    (
        &["no such file", "enoent", "command not found", "not found"],
        "not-found",
    ),
];

/// The kind of trouble a text speaks of, never the text itself.
#[must_use]
pub fn error_kind(text: &str) -> &'static str {
    let text = text.to_lowercase();
    KINDS
        .iter()
        .find(|(signs, _)| signs.iter().any(|sign| text.contains(sign)))
        .map_or("other", |(_, kind)| kind)
}

/// The things git says first that are safe to repeat: fixed words of its own, with no name in them.
const GIT_SAYS: [&str; 16] = [
    "index.lock",
    "another git process seems to be running",
    "not a git repository",
    "detected dubious ownership",
    "please tell me who you are",
    "unable to auto-detect email address",
    "unable to index file",
    "unable to write",
    "unable to create",
    "bad object",
    "loose object",
    "corrupt",
    "cannot lock ref",
    "no space left on device",
    "permission denied",
    "nothing to commit",
];

/// Which of those git's words hold, or `other`.
#[must_use]
pub fn git_kind(said: &str) -> &'static str {
    let said = said.to_lowercase();
    GIT_SAYS
        .iter()
        .find(|sign| said.contains(*sign))
        .map_or("other", |sign| sign)
}

/// The number the system gave an input or output error, which says why and carries nothing else.
pub(super) fn os_error(detail: &str) -> Option<i64> {
    let (_, after) = detail.rsplit_once("(os error ")?;
    after.split_once(')')?.0.parse().ok()
}
