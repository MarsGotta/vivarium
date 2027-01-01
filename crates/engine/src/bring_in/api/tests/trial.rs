//! A trial of the new format over a whole space. It reads everything through the engine, turns every
//! root with the smallest save there is, reads again and says what differs.
//!
//! Run it on a copy, with a file named `.vivarium-trial-copy` at its root:
//! `VIVARIUM_TRIAL_SPACE=/path/to/copy cargo test -p vivarium-engine --lib trial_of_a_space -- --ignored --nocapture`

use std::collections::BTreeMap;
use std::error::Error;
use std::fmt;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::mpsc;
use std::time::{Duration, Instant};

use serde_json::Value;
use vivarium_core::{has_old_fields, split};

use crate::engine::Engine;
use crate::kit::templates::root_types_of;
use crate::library::payload::SpaceStatus;
use crate::roots::api::tests::properties::{NORA, WORK, git, tidewater};
use crate::roots::payload::RootEdits;
use crate::roots::property_views::PropertyChange;
use crate::roots::{RootGraph, kept_old_keys, old_fields_of_file};
use crate::store::Directory;
use crate::store::version_names::NAMED_PREFIX;
use crate::text::payload::Block;

type Test = Result<(), Box<dyn Error>>;
/// What was read, by where it was read and then by key.
type Read = BTreeMap<String, BTreeMap<String, String>>;

const MARK: &str = ".vivarium-trial-copy";

#[derive(Default, Debug, PartialEq, Eq)]
struct Counts {
    roots: usize,
    properties: usize,
    connections: usize,
    who_knows: usize,
}

#[derive(Default)]
struct Report {
    differences: Vec<String>,
    before: Counts,
    after: Counts,
    bodies_changed: Vec<String>,
    kept: Vec<String>,
    refused: Vec<String>,
    second_save: Vec<String>,
    /// Versions and named versions that converting added.
    added: (usize, usize),
    /// How long reading and converting took, and then reading again and saving a second time.
    halves: (Duration, Duration),
}

impl fmt::Display for Report {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        for line in &self.differences {
            writeln!(out, "DIFFERENCE {line}")?;
        }
        writeln!(out, "before: {:?}", self.before)?;
        writeln!(out, "after:  {:?}", self.after)?;
        writeln!(out, "versions added, and named ones: {:?}", self.added)?;
        writeln!(out, "first and second half took: {:?}", self.halves)?;
        writeln!(out, "bodies changed: {:?}", self.bodies_changed)?;
        writeln!(out, "keys kept as they were: {:?}", self.kept)?;
        writeln!(out, "not read or not saved: {:?}", self.refused)?;
        write!(out, "changed by a second save: {:?}", self.second_save)
    }
}

/// The keys of a view that say a revision, which changes with any byte.
const REVISIONS: [&str; 2] = ["revision", "given"];

/// Every leaf of a view under a key that says where it is, but the revisions.
fn flatten(key: &str, value: &Value, out: &mut BTreeMap<String, String>) {
    match value {
        Value::Object(fields) => {
            let said = fields.iter();
            for (name, value) in said.filter(|(name, _)| !REVISIONS.contains(&name.as_str())) {
                flatten(&format!("{key}.{name}"), value, out);
            }
        }
        Value::Array(items) => {
            let mut items: Vec<&Value> = items.iter().collect();
            // The Map draws its lines and facts wherever they fall: their order says nothing.
            if key.ends_with(".edges") || key.ends_with(".facts") {
                items.sort_by_cached_key(|item| item.to_string());
            }
            for (at, value) in items.into_iter().enumerate() {
                flatten(&format!("{key}[{at}]"), value, out);
            }
        }
        leaf => drop(out.insert(key.to_owned(), leaf.to_string())),
    }
}

fn add(read: &mut Read, place: &str, key: &str, value: impl serde::Serialize) -> Test {
    let value = serde_json::to_value(value)?;
    flatten(key, &value, read.entry(place.to_owned()).or_default());
    Ok(())
}

/// The works the engine itself lists for the space.
fn works(engine: &Engine) -> Result<Vec<String>, Box<dyn Error>> {
    let SpaceStatus::Space { works, .. } = engine.space_status() else {
        return Err("the folder is not a space".into());
    };
    let found = works.into_iter().filter(|work| !work.missing);
    Ok(found.map(|work| work.id).collect())
}

/// How many versions the space's history holds, and how many of them have a name.
fn versions(space: &Path) -> Result<(usize, usize), Box<dyn Error>> {
    let out = std::process::Command::new("git")
        .arg("-C")
        .arg(space)
        .args(["log", "--format=%s"])
        .output()?;
    let text = String::from_utf8_lossy(&out.stdout);
    let named = text.lines().filter(|line| line.starts_with(NAMED_PREFIX));
    Ok((text.lines().count(), named.count()))
}

fn ids(engine: &Engine, work: &str) -> Result<Vec<String>, Box<dyn Error>> {
    let catalogue = engine.list_roots(work)?;
    Ok(catalogue.roots.into_iter().map(|root| root.id).collect())
}

/// What the assistants are given of the graph.
fn graph(engine: &Engine, work: &str, read: &mut Read) -> Test {
    let path = engine.work(work)?;
    let types = root_types_of(&path);
    let found =
        RootGraph::read_at(&Directory::open(&path)?, &types, None, "", None).ok_or("no graph")?;
    let place = format!("{work}: what the assistants read");
    for root in found.roots {
        let said = (
            root.name,
            root.type_id,
            root.summary,
            root.says,
            root.deprecated,
        );
        add(read, &place, &root.id, said)?;
    }
    let mut links: Vec<_> = found
        .links
        .into_iter()
        .map(|link| (link.from, link.to, link.kind))
        .collect();
    links.sort();
    add(read, &place, "links", links)
}

fn of_work(engine: &Engine, work: &str, read: &mut Read) -> Test {
    add(
        read,
        &format!("{work}: map"),
        "map",
        engine.work_map(work, None, None)?,
    )?;
    let timeline = engine.work_timeline(work, None, None)?;
    add(
        read,
        &format!("{work}: timeline and moments"),
        "timeline",
        timeline,
    )?;
    for drafts in [false, true] {
        let knows = engine.who_knows(work, None, drafts)?;
        add(
            read,
            &format!("{work}: who knows (drafts: {drafts})"),
            "knows",
            knows,
        )?;
    }
    graph(engine, work, read)
}

fn of_root(engine: &Engine, work: &str, id: &str, read: &mut Read, counts: &mut Counts) -> Test {
    let place = format!("{work}/{id}");
    add(read, &place, "root", engine.open_root(work, id)?)?;
    add(read, &place, "relations", engine.root_relations(work, id)?)?;
    let properties = engine.root_properties(work, id)?;
    counts.roots += 1;
    counts.properties += properties.properties.len();
    counts.connections += properties.connections.len();
    let values = properties.properties.iter().flat_map(|one| &one.values);
    counts.who_knows += values.filter(|value| value.who.is_some()).count();
    add(read, &place, "said", properties)
}

/// The whole space as the engine reads it.
fn everything(engine: &Engine, report: &mut Vec<String>) -> (Read, Counts) {
    let (mut read, mut counts) = (Read::new(), Counts::default());
    for work in works(engine).unwrap_or_default() {
        let opened = engine.open_work(&work).map(|_| engine.serve_work(&work));
        let found = opened.map_err(Box::<dyn Error>::from).and_then(|()| {
            of_work(engine, &work, &mut read)?;
            ids(engine, &work)
        });
        match found {
            Ok(found) => {
                for id in found {
                    if let Err(why) = of_root(engine, &work, &id, &mut read, &mut counts) {
                        report.push(format!("{work}/{id}: {why}"));
                    }
                }
            }
            Err(why) => report.push(format!("{work}: {why}")),
        }
    }
    (read, counts)
}

/// A save of the text as it is turns nothing, because it changes nothing. The smallest save that
/// turns a root is a property added and taken out again; a root with nothing to turn is only saved.
fn smallest_save(engine: &Engine, work: &str, id: &str) -> Test {
    let source = fs::read_to_string(engine.work(work)?.join(id))?;
    let fields = old_fields_of_file(&source);
    if !has_old_fields(split(&source).front, fields) {
        return save_as_it_is(engine, work, id);
    }
    let name = "Vivarium trial".to_owned();
    let add = PropertyChange::Add {
        name: name.clone(),
        holds: "text".to_owned(),
    };
    for change in [add, PropertyChange::Remove { name }] {
        let base = engine.root_properties(work, id)?.revision;
        engine.change_root_property(work, id, &base, &change)?;
    }
    Ok(())
}

fn save_as_it_is(engine: &Engine, work: &str, id: &str) -> Test {
    let view = engine.open_root(work, id)?;
    let changes = RootEdits {
        dropped: None,
        blocks: Some(view.blocks.into_iter().map(Block::unchanged_edit).collect()),
        ..RootEdits::default()
    };
    engine.save_root(work, id, &view.revision, changes)?;
    Ok(())
}

fn save_all(engine: &Engine, refused: &mut Vec<String>) -> Test {
    for work in works(engine)? {
        engine.open_work(&work)?;
        engine.serve_work(&work);
        for id in ids(engine, &work)? {
            if let Err(why) = smallest_save(engine, &work, &id) {
                refused.push(format!("{work}/{id}: {why}"));
            }
        }
    }
    Ok(())
}

/// Every file of the space that is hers.
fn files(folder: &Path, out: &mut BTreeMap<PathBuf, Vec<u8>>) -> Test {
    for entry in fs::read_dir(folder)? {
        let entry = entry?;
        if entry.file_name().to_string_lossy().starts_with('.') {
            continue;
        }
        let path = entry.path();
        if path.is_dir() {
            files(&path, out)?;
        } else {
            out.insert(path.clone(), fs::read(path)?);
        }
    }
    Ok(())
}

fn differences(before: &Read, after: &Read) -> Vec<String> {
    let none = BTreeMap::new();
    let places = before.keys().chain(after.keys());
    let places: std::collections::BTreeSet<_> = places.collect();
    let mut found = Vec::new();
    for place in places {
        let was = before.get(place).unwrap_or(&none);
        let is = after.get(place).unwrap_or(&none);
        let keys: std::collections::BTreeSet<_> = was.keys().chain(is.keys()).collect();
        for key in keys.into_iter().filter(|key| was.get(*key) != is.get(*key)) {
            let (was, is) = (was.get(key), is.get(key));
            found.push(format!("{place} | {key} | {was:?} -> {is:?}"));
        }
    }
    found
}

/// The bodies that changed, and the old keys still in a header after the save.
fn texts(before: &BTreeMap<PathBuf, Vec<u8>>, space: &Path, report: &mut Report) -> Test {
    let mut after = BTreeMap::new();
    files(space, &mut after)?;
    for (path, bytes) in before {
        let name = path.strip_prefix(space)?.display().to_string();
        let was = String::from_utf8_lossy(bytes);
        let is = String::from_utf8_lossy(after.get(path).map_or(&[], Vec::as_slice));
        if split(&was).body != split(&is).body {
            report.bodies_changed.push(name.clone());
        }
        if name.contains("/roots/") && name.ends_with(".md") {
            let kept = kept_old_keys(&is);
            report
                .kept
                .extend(kept.into_iter().map(|key| format!("{name}: {key}")));
        }
    }
    Ok(())
}

/// The files that are not as `once` holds them.
fn changed_since(
    once: &BTreeMap<PathBuf, Vec<u8>>,
    space: &Path,
) -> Result<Vec<String>, Box<dyn Error>> {
    let mut twice = BTreeMap::new();
    files(space, &mut twice)?;
    let changed = once
        .iter()
        .filter(|(path, bytes)| twice.get(*path) != Some(bytes));
    Ok(changed
        .map(|(path, _)| path.display().to_string())
        .collect())
}

fn marked_copy(space: &Path) -> Result<Engine, Box<dyn Error>> {
    if !space.join(MARK).is_file() {
        return Err(format!("{} is not a trial copy: it has no {MARK}", space.display()).into());
    }
    let (events, _inbox) = mpsc::channel();
    let engine = Engine::start(events, || "2026-12-28T10:00:00Z".to_owned())?;
    engine.open_space(space);
    Ok(engine)
}

/// Reads the whole space and saves every root, saying what was read and how many versions that added.
fn convert_all(engine: &Engine, space: &Path, report: &mut Report) -> Result<Read, Box<dyn Error>> {
    let history = versions(space)?;
    let started = Instant::now();
    let (was, counts) = everything(engine, &mut report.refused);
    report.before = counts;
    save_all(engine, &mut report.refused)?;
    report.halves.0 = started.elapsed();
    let now = versions(space)?;
    report.added = (now.0 - history.0, now.1 - history.1);
    Ok(was)
}

/// Reads it all again, and saves a second time.
fn check_all(engine: &Engine, space: &Path, was: &Read, report: &mut Report) -> Test {
    let started = Instant::now();
    let (is, counts) = everything(engine, &mut report.refused);
    report.after = counts;
    report.differences = differences(was, &is);
    let mut once = BTreeMap::new();
    files(space, &mut once)?;
    save_all(engine, &mut Vec::new())?;
    report.second_save = changed_since(&once, space)?;
    report.halves.1 = started.elapsed();
    Ok(())
}

/// Tries the copy at `space`. `tamper` runs after the first save, to prove a loss is seen.
fn trial(space: &Path, tamper: impl Fn(&Path) -> Test) -> Result<Report, Box<dyn Error>> {
    let engine = marked_copy(space)?;
    let mut report = Report::default();
    let mut original = BTreeMap::new();
    files(space, &mut original)?;
    let was = convert_all(&engine, space, &mut report)?;
    tamper(space)?;
    texts(&original, space, &mut report)?;
    check_all(&engine, space, &was, &mut report)?;
    Ok(report)
}

#[test]
#[ignore = "run by hand on a copy of a space"]
fn trial_of_a_space() -> Test {
    let space = std::env::var_os("VIVARIUM_TRIAL_SPACE").ok_or("no VIVARIUM_TRIAL_SPACE")?;
    let report = trial(Path::new(&space), |_| Ok(()))?;
    println!("{report}");
    Ok(())
}

/// The fixture, which has a root of every type, with a relationship, a secret and old fields.
fn fixture() -> Result<(tempfile::TempDir, PathBuf), Box<dyn Error>> {
    let (space, engine, work) = tidewater()?;
    drop(engine);
    fs::write(space.path().join(MARK), "")?;
    // One of each kind the fixture does not have: a labelled connection written the old way.
    let harbour = work.join("roots/places/harbour.md");
    let linked = fs::read_to_string(&harbour)?.replacen(
        "---\n",
        "---\nx-vivarium-links:\n  - to: /roots/characters/iris-calloway.md\n    label: la vigila\n",
        1,
    );
    fs::write(harbour, linked)?;
    fs::write(
        work.join("roots/places/from-the-start.md"),
        "---\ntype: Place\ntitle: El dique\nx-vivarium-known-by:\n  - who: /roots/characters/nora-vance.md\n    since: always\n---\n",
    )?;
    // Both are in the last version. Left out of it, the engine's watcher takes them for changes made while it was closed and
    // gives them a version of their own, unless the trial's first save gets there first: the count would depend on the Mac.
    git(space.path(), &["add", "-A"])?;
    git(
        space.path(),
        &["commit", "-q", "-m", "What the trial starts from"],
    )?;
    Ok((space, work))
}

#[test]
fn the_trial_refuses_a_folder_that_is_not_marked_as_a_copy() -> Test {
    let (space, _work) = fixture()?;
    fs::remove_file(space.path().join(MARK))?;
    let before = {
        let mut out = BTreeMap::new();
        files(space.path(), &mut out)?;
        out
    };
    assert!(trial(space.path(), |_| Ok(())).is_err());
    let mut after = BTreeMap::new();
    files(space.path(), &mut after)?;
    assert_eq!(before, after);
    Ok(())
}

#[test]
fn the_trial_of_the_fixture_counts_it_and_a_second_save_changes_nothing() -> Test {
    let (space, work) = fixture()?;
    let report = trial(space.path(), |_| Ok(()))?;
    println!("{report}");
    assert!(
        report.before.roots > 5 && report.before.properties > 0,
        "{report}"
    );
    assert!(
        report.before.connections > 0 && report.before.who_knows > 0,
        "{report}"
    );
    assert_eq!(report.before, report.after, "{report}");
    // Who knows from the start included: once converted it is said by having no «since».
    assert!(report.differences.is_empty(), "{report}");
    assert!(report.bodies_changed.is_empty(), "{report}");
    assert!(report.second_save.is_empty(), "{report}");
    // The one root whose header cannot be read is said, and left as it is.
    assert_eq!(report.refused.len(), 1, "{report}");
    assert!(report.refused[0].contains("unreadable"), "{report}");
    assert!(fs::read_to_string(work.join(NORA))?.contains("x-vivarium-properties"));
    assert_eq!(report.added, (1, 1), "{report}");
    Ok(())
}

#[test]
fn the_trial_reports_a_loss() -> Test {
    let (space, _work) = fixture()?;
    let report = trial(space.path(), |space| {
        let nora = space.join(WORK).join(NORA);
        let text = fs::read_to_string(&nora)?;
        let value = text
            .lines()
            .find(|line| line.trim_start().starts_with("- value:"))
            .ok_or("no value")?;
        let lost = text.replacen(value, &value.replace("value: ", "value: lost "), 1);
        Ok(fs::write(&nora, lost)?)
    })?;
    let said = report.to_string();
    assert!(
        said.contains(&format!("{NORA} | said.properties")),
        "{said}"
    );
    assert!(said.contains("lost "), "{said}");
    Ok(())
}
