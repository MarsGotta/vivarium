//! The phone's git: libgit2 in the app, over the space's own repository. An iOS app cannot start a `git`, so what the store asks of
//! the Mac's is answered here, command by command and in the same words: the rules above it (nothing rewritten, forced or lost,
//! what a version holds, how two histories join) are one code for both.

mod index;
mod log;
pub(crate) mod net;
mod objects;
mod refs;

use std::path::Path;

use git2::{Oid, Repository, RepositoryOpenFlags, Signature, Time};

use super::git::Writing;
use crate::base::trouble_log::{Level, Line, note};

/// The repository at `root` itself, never one around it.
fn open(root: &Path) -> Option<Repository> {
    let none: [&Path; 0] = [];
    Repository::open_ext(root, RepositoryOpenFlags::NO_SEARCH, none).ok()
}

/// A command as it is asked: the settings git takes before it say nothing here.
struct Asked<'a> {
    repo: Repository,
    root: &'a Path,
    args: &'a [&'a str],
    paths: &'a [&'a str],
    writing: Writing<'a>,
}

impl Asked<'_> {
    fn has(&self, flag: &str) -> bool {
        self.args.contains(&flag)
    }

    /// The arguments that are not flags.
    fn words(&self) -> Vec<&str> {
        self.args
            .iter()
            .copied()
            .filter(|arg| !arg.starts_with('-') || *arg == "--empty")
            .collect()
    }

    fn input(&self) -> &[u8] {
        self.writing.input.unwrap_or_default()
    }

    fn commit_of(&self, rev: &str) -> Option<Oid> {
        let object = self.repo.revparse_single(rev).ok()?;
        Some(object.peel_to_commit().ok()?.id())
    }
}

fn line(text: impl std::fmt::Display) -> Vec<u8> {
    format!("{text}\n").into_bytes()
}

/// The options each command is asked with, the only ones answered here. One that ends in a space takes its value from the next
/// argument, and one that ends in `=` has it with it.
const UNDERSTOOD: &[(&str, &[&str])] = &[
    ("cat-file", &["--batch-check", "-e"]),
    ("check-ignore", &["--stdin", "-z"]),
    ("commit-tree", &["-F ", "-m ", "-p "]),
    ("config", &["--get", "--list", "--remove-section"]),
    (
        "diff-tree",
        &["--diff-filter=R", "--name-status", "-M", "-r", "-z"],
    ),
    (
        "for-each-ref",
        &["--format=%(refname)%00%(committerdate:unix)%00%(contents:subject)"],
    ),
    (
        "hash-object",
        &["--no-filters", "--stdin", "--stdin-paths", "-w"],
    ),
    (
        "log",
        &[
            "--date=format-local:%Y-%m-%d",
            "--date=raw",
            "--diff-filter=D",
            "--diff-filter=R",
            "--fixed-strings",
            "--format=",
            "--full-history",
            "--grep ",
            "--grep=",
            "--merges",
            "--name-only",
            "--name-status",
            "--no-abbrev",
            "--no-merges",
            "--no-renames",
            "--no-show-signature",
            "--raw",
            "--reverse",
            "--topo-order",
            "-1",
            "-M",
            "-M30%",
            "-m",
            "-n ",
            "-z",
        ],
    ),
    (
        "ls-files",
        &["--debug", "--exclude-standard", "--stage", "-co", "-z"],
    ),
    ("ls-tree", &["--full-tree", "--name-only", "-l", "-r", "-z"]),
    ("merge-base", &["--is-ancestor"]),
    ("mktree", &[]),
    ("read-tree", &["--empty", "--no-sparse-checkout"]),
    (
        "rev-list",
        &[
            "--count",
            "--first-parent",
            "--missing=print",
            "--no-merges",
            "--objects",
            "--reverse",
        ],
    ),
    (
        "rev-parse",
        &["--quiet", "--show-object-format", "--verify"],
    ),
    ("symbolic-ref", &["--quiet"]),
    ("update-index", &["--index-info", "-z"]),
    ("update-ref", &["-d"]),
    ("write-tree", &[]),
];

/// What would be passed over: the first option of a command that is not answered here, or the command itself.
fn not_understood<'a>(command: &str, args: &[&'a str]) -> Option<&'a str> {
    let Some((_, known)) = UNDERSTOOD.iter().find(|(name, _)| *name == command) else {
        return Some("command");
    };
    let mut args = args.iter().copied();
    while let Some(arg) = args.next() {
        if known
            .iter()
            .any(|option| option.strip_suffix(' ') == Some(arg))
        {
            args.next();
        } else if arg.starts_with('-') && !known.iter().any(|option| is(option, arg)) {
            return arg.split('=').next();
        }
    }
    None
}

/// Whether an argument is this option.
fn is(option: &str, arg: &str) -> bool {
    option == arg || (option.ends_with('=') && arg.starts_with(option))
}

/// Answers a git command about the space at `root`: what git would print, or none where git would refuse. What is not answered
/// here is refused and noted: an option passed over would make it the answer to another question.
pub(super) fn run(
    root: &Path,
    args: &[&str],
    paths: &[&str],
    writing: Writing<'_>,
) -> Option<Vec<u8>> {
    let mut args = args;
    while let ["-c", _, rest @ ..] = args {
        args = rest;
    }
    let (command, args) = args.split_first()?;
    // Some callers name their paths among the arguments, after `--`.
    let split = args.iter().position(|arg| *arg == "--");
    let (args, paths) = match split {
        Some(at) => (&args[..at], &args[at + 1..]),
        None => (args, paths),
    };
    if let Some(option) = not_understood(command, args) {
        note(Level::Error, Line::named("git", command).code(option));
        return None;
    }
    let asked = Asked {
        repo: open(root)?,
        root,
        args,
        paths,
        writing,
    };
    answer(command, &asked)
}

fn answer(command: &str, asked: &Asked<'_>) -> Option<Vec<u8>> {
    match command {
        "log" | "rev-list" | "diff-tree" => log::answer(command, asked),
        "read-tree" | "update-index" | "write-tree" | "ls-files" | "check-ignore" => {
            index::answer(command, asked)
        }
        "ls-tree" | "cat-file" | "hash-object" | "mktree" | "commit-tree" => {
            objects::answer(command, asked)
        }
        _ => refs::answer(command, asked),
    }
}

pub(super) use objects::blobs;
pub(super) use refs::{advance, init, missing_ref};

/// Who a version is recorded under and when: what the command says, or now on this device's clock.
fn signature<'a>(writing: &Writing<'_>, author: (&str, &str)) -> Option<Signature<'a>> {
    let (name, email) = writing
        .identity
        .map_or(author, |who| (who.name.as_str(), who.email.as_str()));
    match writing.date.and_then(time_of) {
        Some(at) => Signature::new(name, email, &at).ok(),
        None => Signature::now(name, email).ok(),
    }
}

/// A date as the store writes them: `@seconds +0100`, `seconds +0100` or `2026-12-27T10:00:00+01:00`.
fn time_of(date: &str) -> Option<Time> {
    if let Some((seconds, zone)) = date.trim_start_matches('@').split_once(' ') {
        return Some(Time::new(seconds.parse().ok()?, minutes(zone)?));
    }
    let seconds = vivarium_core::instant_of(date)?;
    let zone = date.get(19..).unwrap_or_default();
    let zone = zone.trim_start_matches(|ch: char| ch == '.' || ch.is_ascii_digit());
    Some(Time::new(seconds, minutes(zone).unwrap_or(0)))
}

/// `+01:00`, `-0230` or `Z` as minutes.
fn minutes(zone: &str) -> Option<i32> {
    if zone == "Z" {
        return Some(0);
    }
    let sign = match zone.chars().next()? {
        '+' => 1,
        '-' => -1,
        _ => return None,
    };
    let digits: String = zone.chars().filter(char::is_ascii_digit).collect();
    let value: i32 = digits.parse().ok()?;
    Some(sign * (value / 100 * 60 + value % 100))
}

#[cfg(test)]
mod tests;
