//! A permanent harness for bringing a real folder in, driven by environment variables. It is `#[ignore]`d:
//! it copies a source folder into a target folder and brings the copy in with the decisions it is given.
//! It never runs on the author's own folder: the target may not be the source, nor a protected folder, nor
//! anything under either.
//!
//! - `VIVARIUM_BRING_SOURCE`: the folder to copy (its bytes and modification times are kept).
//! - `VIVARIUM_BRING_PROTECTED`: folders no run may write in, separated by `:`. The folders listed one per
//!   line in `~/.config/vivarium/harness-protected` are protected too. Both live outside the repository, so
//!   no author's folder is ever named in it.
//! - `VIVARIUM_BRING_TARGET`: where the copy goes; it must not exist yet or be empty.
//! - `VIVARIUM_BRING_DECISIONS`: optional path of a JSON file with the decisions (see [`Decisions`]).
//! - `VIVARIUM_BRING_NOW`: optional fixed clock (RFC 3339); the real clock when absent.

use std::collections::BTreeMap;
use std::error::Error;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::mpsc;
use std::time::{Duration, Instant};

use serde::Deserialize;

use super::Engine;
use crate::migration::{BibleKind, FileDecision, GroupDecision, MigrationStage};

type Test = Result<(), Box<dyn Error>>;

/// The folders no harness may write in, whatever it is told: those of `VIVARIUM_BRING_PROTECTED` and of the
/// file `~/.config/vivarium/harness-protected`.
fn protected_folders() -> Vec<PathBuf> {
    let listed = std::env::var("VIVARIUM_BRING_PROTECTED").unwrap_or_default();
    let file = std::env::var_os("HOME")
        .map(|home| PathBuf::from(home).join(".config/vivarium/harness-protected"))
        .and_then(|path| fs::read_to_string(path).ok())
        .unwrap_or_default();
    protected_in(&listed, &file)
}

/// The folders named in a `:`-separated list and in a file with one per line; blank lines and lines that
/// start with `#` are skipped.
fn protected_in(listed: &str, file: &str) -> Vec<PathBuf> {
    listed
        .split(':')
        .chain(file.lines())
        .map(str::trim)
        .filter(|line| !line.is_empty() && !line.starts_with('#'))
        .map(PathBuf::from)
        .collect()
}

/// What the author decides in the plan of the space and in the proposal of each folder in her own format, as
/// a JSON file. Everything is optional: what is not said is what the plan offers by itself.
#[derive(Debug, Default, Deserialize)]
#[serde(default, rename_all = "camelCase")]
struct Decisions {
    /// The name of the space.
    space_name: Option<String>,
    /// What the author says of each work of the plan, by the folder or file it is made of.
    works: BTreeMap<String, WorkDecision>,
    /// For each pair of duplicates, `first|second`, the path left out or `both`.
    duplicates: BTreeMap<String, String>,
    /// What the author says in the proposal of each folder in her own format, by folder.
    novels: BTreeMap<String, NovelDecision>,
}

#[derive(Debug, Default, Deserialize)]
#[serde(default, rename_all = "camelCase")]
struct WorkDecision {
    title: Option<String>,
    kit: Option<String>,
    included: Option<bool>,
}

#[derive(Debug, Default, Deserialize)]
#[serde(default, rename_all = "camelCase")]
struct NovelDecision {
    title: Option<String>,
    /// What each item of the bible is, by its id.
    kinds: BTreeMap<String, String>,
    /// The day each branch was published, by its id.
    published: BTreeMap<String, String>,
}

fn resolved(path: &Path) -> PathBuf {
    let mut base = path.to_path_buf();
    let mut rest = Vec::new();
    while !base.exists() {
        match (base.file_name().map(ToOwned::to_owned), base.parent()) {
            (Some(name), Some(parent)) => {
                rest.push(name);
                base = parent.to_path_buf();
            }
            _ => break,
        }
    }
    let mut full = fs::canonicalize(&base).unwrap_or(base);
    full.extend(rest.iter().rev());
    full
}

/// Refuses a target the harness may not write in.
fn check_target(source: &Path, target: &Path, protected: &[PathBuf]) -> Result<(), String> {
    let (source, target) = (resolved(source), resolved(target));
    if target == source || target.starts_with(&source) || source.starts_with(&target) {
        return Err(format!(
            "the target {} overlaps the source",
            target.display()
        ));
    }
    for protected in protected {
        let protected = resolved(protected);
        if target == protected || target.starts_with(&protected) {
            return Err(format!("{} is protected", target.display()));
        }
    }
    Ok(())
}

fn copy_preserving(source: &Path, target: &Path) -> Test {
    fs::create_dir_all(target)?;
    let status = Command::new("cp")
        .args(["-Rp"])
        .arg(format!("{}/.", source.display()))
        .arg(target)
        .status()?;
    assert!(status.success(), "cp failed");
    Ok(())
}

fn kind_named(word: &str) -> Option<BibleKind> {
    serde_json::from_value(serde_json::Value::String(word.to_owned())).ok()
}

/// What the harness is asked: where to copy from and to, and what the author decides.
fn asked() -> Result<(PathBuf, PathBuf, Decisions), Box<dyn Error>> {
    let source = PathBuf::from(std::env::var("VIVARIUM_BRING_SOURCE")?);
    let target = PathBuf::from(std::env::var("VIVARIUM_BRING_TARGET")?);
    check_target(&source, &target, &protected_folders())?;
    if target.exists() && fs::read_dir(&target)?.next().is_some() {
        return Err("the target is not empty".into());
    }
    let decisions = match std::env::var("VIVARIUM_BRING_DECISIONS") {
        Ok(path) => serde_json::from_slice(&fs::read(path)?)?,
        Err(_) => Decisions::default(),
    };
    Ok((source, target, decisions))
}

/// Every relative link of the Markdown files under `root`, with the file that holds it and whether it
/// points at something that is there. Web addresses, anchors inside the file and mail are not counted.
fn links_of(root: &Path) -> Vec<(String, String, bool)> {
    let mut found = Vec::new();
    let mut pending = vec![root.to_path_buf()];
    while let Some(dir) = pending.pop() {
        let Ok(entries) = fs::read_dir(&dir) else {
            continue;
        };
        for entry in entries.flatten() {
            let path = entry.path();
            let name = entry.file_name().to_string_lossy().into_owned();
            if matches!(name.as_str(), ".git" | ".vivarium" | "node_modules") {
                continue;
            }
            match entry.file_type() {
                Ok(kind) if kind.is_dir() => pending.push(path),
                Ok(kind) if kind.is_file() && name.ends_with(".md") => {
                    found.extend(links_in(root, &path));
                }
                _ => {}
            }
        }
    }
    found
}

/// The relative links of one Markdown file.
fn links_in(root: &Path, file: &Path) -> Vec<(String, String, bool)> {
    let Ok(text) = fs::read_to_string(file) else {
        return Vec::new();
    };
    let rel = file
        .strip_prefix(root)
        .map(|rel| rel.to_string_lossy().into_owned())
        .unwrap_or_default();
    let mut out = Vec::new();
    let mut rest = text.as_str();
    while let Some(at) = rest.find("](") {
        let after = &rest[at + 2..];
        let end = after.find([')', ' ', '\n']).unwrap_or(after.len());
        let target = &after[..end];
        rest = &after[end..];
        let path = target.split(['#', '?']).next().unwrap_or_default();
        if path.is_empty() || path.contains(':') || path.starts_with('/') {
            continue;
        }
        let decoded = percent_encoding::percent_decode_str(path)
            .decode_utf8_lossy()
            .into_owned();
        let there = file.parent().is_some_and(|dir| dir.join(&decoded).exists())
            && !decoded.starts_with("../../../../");
        out.push((rel.clone(), target.to_owned(), there));
    }
    out
}

/// What the links of a folder come to, for the report of a bring-in: how many there are, how many are broken
/// inside the archive (originals kept as they were) and how many outside it.
fn print_links(label: &str, root: &Path) {
    let all = links_of(root);
    type Link = (String, String, bool);
    let broken: Vec<&Link> = all.iter().filter(|link| !link.2).collect();
    let in_archive = |file: &str| file.split('/').any(|part| part == "archive");
    let (kept, live): (Vec<&Link>, Vec<&Link>) =
        broken.iter().partition(|link| in_archive(&link.0));
    println!(
        "LINKS {label} total={} broken={} broken_outside_archive={} broken_in_archive={}",
        all.len(),
        broken.len(),
        live.len(),
        kept.len()
    );
    let mut by_file: std::collections::BTreeMap<&str, usize> = std::collections::BTreeMap::new();
    for link in &live {
        *by_file.entry(link.0.as_str()).or_default() += 1;
    }
    for (file, count) in by_file {
        println!("LINKS {label} broken {count:>4} {file}");
    }
}

#[test]
#[ignore = "brings a real folder in; give it VIVARIUM_BRING_SOURCE and VIVARIUM_BRING_TARGET"]
fn bring_in_a_folder() -> Test {
    let (source, target, decisions) = asked()?;
    copy_preserving(&source, &target)?;
    print_links("before", &target);
    let space = fs::canonicalize(&target)?;
    let (events, _inbox) = mpsc::channel();
    let fixed = std::env::var("VIVARIUM_BRING_NOW").ok();
    let engine = Engine::start(events, move || fixed.clone().unwrap_or_else(real_now))?;
    engine.open_space(&space);
    let _ = engine.create_space_here();
    let _ = engine.start_versions();
    bring_in(&engine, &space, &decisions)?;
    print_links("after", &space);
    Ok(())
}

fn real_now() -> String {
    let out = Command::new("date")
        .args(["+%Y-%m-%dT%H:%M:%S%z"])
        .output()
        .map(|out| String::from_utf8_lossy(&out.stdout).trim().to_owned())
        .unwrap_or_default();
    // `+0100` becomes `+01:00`.
    let (head, zone) = out.split_at(out.len().saturating_sub(2));
    format!("{head}:{zone}")
}

/// What the author says of each work of the plan, put to the engine.
fn decide_works(engine: &Engine, works: &BTreeMap<String, WorkDecision>) -> Test {
    for (source, said) in works {
        if let Some(title) = &said.title {
            engine.set_work_title(source, title)?;
        }
        if let Some(kit) = &said.kit {
            engine.set_work_kit(source, Some(kit.clone()))?;
        }
        if let Some(included) = said.included {
            engine.set_work_included(source, Some(included))?;
        }
    }
    Ok(())
}

/// What the author says in the plan, put to the engine.
fn decide_plan(engine: &Engine, decisions: &Decisions) -> Test {
    if let Some(name) = &decisions.space_name {
        engine.set_space_name(name)?;
    }
    decide_works(engine, &decisions.works)?;
    for (pair, said) in &decisions.duplicates {
        let (first, second) = pair.split_once('|').ok_or("a pair is first|second")?;
        engine.decide_duplicate(first, second, Some(said.clone()))?;
    }
    Ok(())
}

/// The plan, one line for each work, the name of the space and the pairs.
fn print_plan(plan: &crate::migration::SpacePlan) {
    for work in &plan.works {
        println!(
            "PLAN {} -> {} [{:?}] kit={} by={:?} title={:?} files={} included={}",
            work.source,
            work.id,
            work.how,
            work.kit,
            work.kit_by,
            work.title,
            work.files,
            work.included
        );
    }
    println!("NAME {:?} {:?}", plan.name.value, plan.name.source);
    for pair in &plan.duplicates {
        println!(
            "DUPLICATE {} | {} same={} decision={:?}",
            pair.first, pair.second, pair.same, pair.decision
        );
    }
}

/// The plan after the author's decisions, applied.
fn apply_plan(
    engine: &Engine,
    decisions: &Decisions,
) -> Result<crate::migration::SpacePlan, Box<dyn Error>> {
    decide_plan(engine, decisions)?;
    let plan = engine.space_plan()?;
    print_plan(&plan);
    if !plan.ready {
        return Err("the plan still asks something of the author".into());
    }
    if let Some(problem) = engine.bring_in_space()? {
        return Err(format!("the plan could not be applied: {problem:?}").into());
    }
    Ok(plan)
}

/// The plan of the space applied as decided, then each folder in the author's own format through the
/// deterministic proposal, every group accepted and the conversion applied.
fn bring_in(engine: &Engine, space: &Path, decisions: &Decisions) -> Test {
    let plan = apply_plan(engine, decisions)?;
    let made = |novel: bool| {
        plan.works
            .iter()
            .filter(move |work| {
                work.included && (work.how == crate::migration::WorkHow::Novel) == novel
            })
            .map(|work| work.id.clone())
    };
    for id in made(false) {
        wait_done(engine, &id)?;
        let view = engine.migration(&id)?;
        println!(
            "DONE {id} problem={:?} branches={:?}",
            view.problem,
            view.report.map(|report| report.branches)
        );
    }
    for folder in made(true) {
        novel(engine, space, &folder, decisions)?;
    }
    Ok(())
}

fn wait_done(engine: &Engine, folder: &str) -> Test {
    let deadline = Instant::now() + Duration::from_secs(600);
    while engine.migration(folder)?.stage != MigrationStage::Done {
        assert!(Instant::now() < deadline, "{folder} never ended");
        std::thread::sleep(Duration::from_millis(100));
    }
    std::thread::sleep(Duration::from_millis(500));
    Ok(())
}

/// What the author says in the proposal of a folder in her own format.
fn decide_novel(engine: &Engine, folder: &str, said: Option<&NovelDecision>) -> Test {
    let Some(said) = said else { return Ok(()) };
    if let Some(title) = &said.title {
        engine.set_migration_title(folder, title)?;
    }
    for (id, kind) in &said.kinds {
        if let Some(kind) = kind_named(kind) {
            engine.set_migration_kind(folder, id, kind)?;
        }
    }
    for (id, day) in &said.published {
        engine.set_migration_published(folder, id, Some(Some(day.clone())))?;
    }
    Ok(())
}

/// The groups of the proposal accepted, and what cannot be read made canon.
fn accept_proposal(engine: &Engine, folder: &str) -> Test {
    for file in engine.migration(folder)?.unreadable {
        engine.decide_migration_file(folder, &file.path, Some(FileDecision::Canon))?;
    }
    for group in &engine.migration(folder)?.groups {
        engine.decide_migration_group(folder, group.kind, GroupDecision::Accepted)?;
    }
    Ok(())
}

fn novel(engine: &Engine, space: &Path, folder: &str, decisions: &Decisions) -> Test {
    {
        let mut state = super::lock(&engine.state);
        crate::migration::start_proposal(&mut state.store, space, folder, &engine.kit)?;
        crate::migration::finish_proposal(&mut state.store, space, folder)?;
    }
    decide_novel(engine, folder, decisions.novels.get(folder))?;
    accept_proposal(engine, folder)?;
    if let Some(problem) = engine.apply_migration(folder)? {
        return Err(format!("{folder}: {problem:?}").into());
    }
    wait_done(engine, folder)?;
    let view = engine.migration(folder)?;
    println!(
        "DONE {folder} problem={:?} report={:?}",
        view.problem, view.report
    );
    let _ = engine.open_work(folder);
    let summary = crate::space::summary(&space.join(folder), &engine.kit);
    println!(
        "SUMMARY {folder} following={:?}",
        summary.map(|work| work.following)
    );
    Ok(())
}

#[cfg(test)]
mod guard {
    use super::{check_target, protected_in};
    use std::path::{Path, PathBuf};

    const MANUSCRIPT: &str = "/private/tmp/vivarium-guard/author/manuscript";
    const SPACE: &str = "/private/tmp/vivarium-guard/author/space";

    fn protected() -> Vec<PathBuf> {
        protected_in(MANUSCRIPT, &format!("# the author's own\n\n{SPACE}\n"))
    }

    #[test]
    fn the_protected_folders_come_from_the_list_and_the_file() {
        assert_eq!(
            protected(),
            [PathBuf::from(MANUSCRIPT), PathBuf::from(SPACE)]
        );
        assert!(protected_in("", "").is_empty());
        assert_eq!(protected_in("/a::/b", "").len(), 2);
    }

    #[test]
    fn the_harness_refuses_the_protected_folders_and_the_source() {
        let source = Path::new("/private/tmp/vivarium-guard/work/harness-source");
        for target in [
            MANUSCRIPT.to_owned(),
            format!("{MANUSCRIPT}/nuevo"),
            format!("{MANUSCRIPT}/../manuscript/x"),
            SPACE.to_owned(),
            format!("{SPACE}/fanfic"),
            "/private/tmp/vivarium-guard/work/harness-source".to_owned(),
            "/private/tmp/vivarium-guard/work/harness-source/inside".to_owned(),
            "/private/tmp/vivarium-guard/work".to_owned(),
        ] {
            assert!(
                check_target(source, Path::new(&target), &protected()).is_err(),
                "{target} was accepted"
            );
        }
        assert!(
            check_target(
                source,
                Path::new("/private/tmp/vivarium-guard/work/harness-target"),
                &protected()
            )
            .is_ok()
        );
    }

    #[test]
    fn a_source_that_is_a_protected_folder_is_copied_never_written() {
        // The source is only read: the protected folders are refused as targets whoever the source is.
        let source = Path::new(MANUSCRIPT);
        let copy = Path::new("/private/tmp/vivarium-guard/work/copy");
        assert!(check_target(source, copy, &protected()).is_ok());
        assert!(check_target(source, Path::new(MANUSCRIPT), &protected()).is_err());
    }
}
