//! Refs and settings: `rev-parse`, `symbolic-ref`, `update-ref`, `merge-base`, `for-each-ref`, `config` and `init`.

use std::io::{self, Write as _};
use std::path::Path;

use git2::{Config, Oid, Repository, RepositoryInitOptions};

use super::{Asked, line, open};

/// An empty repository at `root` whose branch is `main`, as the Mac makes it.
pub(in crate::store) fn init(root: &Path) -> io::Result<()> {
    let failed = |error: git2::Error| io::Error::other(error.message().to_owned());
    let mut options = RepositoryInitOptions::new();
    options.external_template(false).mkdir(true);
    options.initial_head("main").map_err(failed)?;
    Repository::init_opts(root, &options)
        .map(drop)
        .map_err(failed)
}

pub(in crate::store) fn missing_ref(root: &Path, name: &str) -> bool {
    open(root).is_some_and(|repo| {
        repo.find_reference(name)
            .is_err_and(|error| error.code() == git2::ErrorCode::NotFound)
    })
}

/// Where the ref is; none inside when there is none yet.
fn stands(repo: &Repository, name: &str) -> Option<Option<Oid>> {
    match repo.find_reference(name) {
        Ok(reference) => Some(Some(reference.target()?)),
        Err(error) if error.code() == git2::ErrorCode::NotFound => Some(None),
        Err(_) => None,
    }
}

/// Moves `name` from `old` to `new` with it locked: nothing moves when it is not where it was, or `ready` says no. A `name` of
/// `HEAD` moves HEAD itself.
pub(in crate::store) fn advance(
    root: &Path,
    name: &str,
    (new, old): (&str, &str),
    ready: impl FnOnce() -> bool,
) -> Option<()> {
    let repo = open(root)?;
    let mut transaction = repo.transaction().ok()?;
    transaction.lock_ref(name).ok()?;
    let was = Oid::from_str(old).ok()?;
    if stands(&repo, name)? != (!was.is_zero()).then_some(was) || !ready() {
        return None;
    }
    transaction
        .set_target(name, Oid::from_str(new).ok()?, None, "vivarium")
        .ok()?;
    transaction.commit().ok()
}

pub(super) fn answer(command: &str, asked: &Asked<'_>) -> Option<Vec<u8>> {
    match command {
        "rev-parse" => rev_parse(asked),
        "symbolic-ref" => symbolic_ref(asked),
        "update-ref" => update_ref(asked),
        "merge-base" => merge_base(asked),
        "for-each-ref" => for_each_ref(asked),
        "config" => config(asked),
        _ => None,
    }
}

fn rev_parse(asked: &Asked<'_>) -> Option<Vec<u8>> {
    if asked.has("--show-object-format") {
        return Some(line("sha1"));
    }
    let object = asked.repo.revparse_single(asked.words().last()?).ok()?;
    Some(line(object.id()))
}

fn symbolic_ref(asked: &Asked<'_>) -> Option<Vec<u8>> {
    let reference = asked.repo.find_reference(asked.words().last()?).ok()?;
    reference.symbolic_target().ok().flatten().map(line)
}

fn update_ref(asked: &Asked<'_>) -> Option<Vec<u8>> {
    let words = asked.words();
    if asked.has("-d") {
        if let Ok(mut reference) = asked.repo.find_reference(words.first()?) {
            reference.delete().ok()?;
        }
    } else {
        let object = asked.repo.revparse_single(words.get(1)?).ok()?;
        asked
            .repo
            .reference(words.first()?, object.id(), true, "vivarium")
            .ok()?;
    }
    Some(Vec::new())
}

fn merge_base(asked: &Asked<'_>) -> Option<Vec<u8>> {
    let words = asked.words();
    let one = asked.commit_of(words.first()?)?;
    let other = asked.commit_of(words.get(1)?)?;
    if asked.has("--is-ancestor") {
        let holds = one == other || asked.repo.graph_descendant_of(other, one).ok()?;
        return holds.then(Vec::new);
    }
    Some(line(asked.repo.merge_base(one, other).ok()?))
}

/// Only the refs of the devices are listed: each one's name, committer date and subject.
fn for_each_ref(asked: &Asked<'_>) -> Option<Vec<u8>> {
    let prefix = *asked.words().last()?;
    let mut found = Vec::new();
    for reference in asked.repo.references().ok()? {
        let reference = reference.ok()?;
        let Ok(name) = reference.name() else { continue };
        if !name.starts_with(prefix) {
            continue;
        }
        let commit = reference.peel_to_commit().ok()?;
        let subject = commit
            .summary()
            .ok()
            .flatten()
            .unwrap_or_default()
            .to_owned();
        found.push((name.to_owned(), commit.time().seconds(), subject));
    }
    found.sort();
    let mut told = Vec::new();
    for (name, at, subject) in found {
        writeln!(told, "{name}\0{at}\0{subject}").ok()?;
    }
    Some(told)
}

/// The repository's own settings, never the device's.
fn local(asked: &Asked<'_>) -> Option<Config> {
    Config::open(&asked.repo.path().join("config")).ok()
}

fn list(config: &Config) -> Option<Vec<u8>> {
    let mut told = Vec::new();
    let mut entries = config.entries(None).ok()?;
    while let Some(entry) = entries.next() {
        let entry = entry.ok()?;
        told.extend(entry.name_bytes());
        told.push(b'\n');
        told.extend(entry.value_bytes());
        told.push(0);
    }
    Some(told)
}

fn remove_section(config: &mut Config, section: &str) -> Option<()> {
    let begins = format!("{section}.");
    let mut names = Vec::new();
    let mut entries = config.entries(None).ok()?;
    while let Some(entry) = entries.next() {
        let name = entry.ok()?.name().ok()?.to_owned();
        if name.starts_with(&begins) {
            names.push(name);
        }
    }
    drop(entries);
    for name in names {
        config.remove_multivar(&name, ".*").ok()?;
    }
    Some(())
}

/// `--list` or `--get`.
fn told(asked: &Asked<'_>, config: &Config) -> Option<Vec<u8>> {
    if asked.has("--list") {
        return list(config);
    }
    config.get_string(asked.words().first()?).ok().map(line)
}

fn config(asked: &Asked<'_>) -> Option<Vec<u8>> {
    let mut config = local(asked)?;
    let words = asked.words();
    if asked.has("--list") || asked.has("--get") {
        return told(asked, &config);
    }
    if asked.has("--remove-section") {
        remove_section(&mut config, words.first()?)?;
    } else {
        config.set_str(words.first()?, words.get(1)?).ok()?;
    }
    Some(Vec::new())
}
