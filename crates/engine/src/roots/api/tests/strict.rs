//! Every writer of a root, on one converted and one not, changes only the lines it is about: the
//! rest of the file, header and body, stays byte for byte, with its line endings, her comment, a key
//! Vivarium does not know and a key out of its usual place (E134).

use std::fs;
use std::path::Path;

use crate::engine::Engine;
use crate::roots::additions::{AdditionAs, AdditionRequest, AdditionSource};
use crate::roots::api::links::LinkAt;
use crate::roots::api::tests::properties::{LETTERS, NORA, WORK, tidewater};
use crate::roots::payload::{RootEdits, RootFieldEdit};
use crate::roots::property_views::PropertyChange;
use crate::store;
use crate::story::discoveries::{DiscoveryChange, Stands};

type Test = Result<(), Box<dyn std::error::Error>>;
type Writer = fn(&Engine) -> Test;

const HARBOUR: &str = "roots/places/harbour.md";
const RELATION: &str = "roots/relationships/nora-iris.md";
const PART_2: &str = "branches/ep3-harvest-festival/ch-05-iris/part-2.md";
const HERS: [&str; 3] = [
    "x-other-app: { z: 1, a: 'two' } # keep me",
    "# a comment of hers",
    "Un [muelle](../places/harbour.md) al final.",
];
/// The lines a change of properties or connections is made of.
const SHAPE: [&str; 9] = [
    "x-vivarium-properties:",
    "x-vivarium-connections:",
    "- name:",
    "holds:",
    "values:",
    "- value:",
    "- with:",
    "labels:",
    "verified:",
];

/// The fixture with what a writer has no business touching.
fn roughen(work: &Path, id: &str) -> Test {
    let source = fs::read_to_string(work.join(id))?.replace("\r\n", "\n");
    let mut lines: Vec<&str> = source.lines().collect();
    let close = 1 + lines
        .iter()
        .skip(1)
        .position(|line| *line == "---")
        .ok_or("open")?;
    lines.insert(1, HERS[0]);
    lines.insert(2, HERS[1]);
    let title = lines.iter().position(|line| line.starts_with("title:"));
    if let Some(title) = title {
        let title = lines.remove(title);
        lines.insert(close + 1, title);
    }
    lines.extend(["", HERS[2]]);
    fs::write(work.join(id), lines.join("\r\n") + "\r\n")?;
    Ok(())
}

/// How long the common subsequence of what is left of each text is.
fn common_lengths(a: &[&str], b: &[&str]) -> Vec<Vec<usize>> {
    let mut common = vec![vec![0usize; b.len() + 1]; a.len() + 1];
    for i in (0..a.len()).rev() {
        for j in (0..b.len()).rev() {
            common[i][j] = if a[i] == b[j] {
                common[i + 1][j + 1] + 1
            } else {
                common[i + 1][j].max(common[i][j + 1])
            };
        }
    }
    common
}

/// The lines only one of the two texts has, keeping their order.
fn differing<'a>(before: &'a str, after: &'a str) -> (Vec<&'a str>, Vec<&'a str>) {
    let (a, b): (Vec<_>, Vec<_>) = (
        before.split_inclusive('\n').collect(),
        after.split_inclusive('\n').collect(),
    );
    let common = common_lengths(&a, &b);
    let (mut i, mut j, mut gone, mut new) = (0, 0, Vec::new(), Vec::new());
    while i < a.len() || j < b.len() {
        if i < a.len() && j < b.len() && a[i] == b[j] {
            (i, j) = (i + 1, j + 1);
        } else if j >= b.len() || i < a.len() && common[i + 1][j] >= common[i][j + 1] {
            gone.push(a[i]);
            i += 1;
        } else {
            new.push(b[j]);
            j += 1;
        }
    }
    (gone, new)
}

struct Case {
    what: &'static str,
    root: &'static str,
    write: Writer,
    /// What a line the writer takes out or puts in may be about.
    about: &'static [&'static str],
}

impl Case {
    fn covers(&self, line: &str, shape: &[&str]) -> bool {
        self.about
            .iter()
            .chain(shape)
            .any(|word| line.contains(word))
    }
}

fn addition(engine: &Engine, root: &str, keep: AdditionAs, words: &str) -> Test {
    let request = AdditionRequest {
        source: AdditionSource {
            document: Some(PART_2.to_owned()),
            words: words.to_owned(),
            block_id: None,
            from_ai: false,
            title: None,
        },
        root_id: root.to_owned(),
        keep,
        text: words.to_owned(),
        resolution: None,
    };
    engine.add_to_root(WORK, &request)?;
    Ok(())
}

fn revision(engine: &Engine, id: &str) -> Result<String, Box<dyn std::error::Error>> {
    Ok(engine.open_root(WORK, id)?.revision)
}

const CASES: [Case; 12] = [
    Case {
        what: "a field kept from a part",
        root: NORA,
        write: |engine| {
            let key = "x-vivarium-desire".to_owned();
            addition(engine, NORA, AdditionAs::Field { key }, "Volver al faro")
        },
        about: &[
            "Volver al faro",
            "## Qué quiere",
            "[^1]",
            "part-2.md",
            "sources",
        ],
    },
    Case {
        what: "a field of her own",
        root: NORA,
        write: |engine| {
            let key = "own:Barca".to_owned();
            addition(engine, NORA, AdditionAs::Field { key }, "Una chalupa gris")
        },
        about: &[
            "Barca",
            "chalupa",
            "part-2.md",
            "sources",
            "x-vivarium-fields",
        ],
    },
    Case {
        what: "who learns it",
        root: LETTERS,
        write: |engine| {
            let keep = AdditionAs::Learns {
                who: HARBOUR.to_owned(),
                suspects: true,
            };
            addition(engine, LETTERS, keep, "Alguien miraba")
        },
        about: &[
            "harbour.md",
            "who",
            "since",
            "suspects",
            "certainty",
            "part-2.md",
            "sources",
            "Alguien miraba",
            "## Quién lo sabe",
        ],
    },
    Case {
        what: "who knows, from its table",
        root: LETTERS,
        write: |engine| {
            engine.change_discovery(
                WORK,
                LETTERS,
                &DiscoveryChange::Stand {
                    who: HARBOUR.to_owned(),
                    state: Some(Stands::Knows),
                    part: PART_2.to_owned(),
                },
            )?;
            Ok(())
        },
        about: &[
            "harbour.md",
            "who",
            "since",
            "knows",
            "known-by",
            "part-2.md",
        ],
    },
    Case {
        what: "a link drawn and changed",
        root: NORA,
        write: |engine| {
            engine.add_link(WORK, NORA, HARBOUR, "vigila")?;
            let drawn = LinkAt {
                owner: NORA,
                to: HARBOUR,
                label: "vigila",
            };
            engine.change_link(WORK, &drawn, None, Some("guarda"))?;
            Ok(())
        },
        about: &["harbour.md", "guarda", "x-vivarium-links"],
    },
    Case {
        what: "a suggestion dismissed",
        root: NORA,
        write: |engine| {
            engine.dismiss_suggestion(WORK, NORA, HARBOUR)?;
            Ok(())
        },
        about: &["harbour.md", "x-vivarium-dismissed-links"],
    },
    Case {
        what: "a link of her text hidden",
        root: NORA,
        write: |engine| {
            engine.hide_text_link(WORK, NORA, HARBOUR)?;
            Ok(())
        },
        about: &["harbour.md", "x-vivarium-hidden-links"],
    },
    Case {
        what: "put away, brought back and renamed",
        root: NORA,
        write: |engine| {
            let gone = engine.deprecate_root(WORK, NORA, &revision(engine, NORA)?, None)?;
            let back = engine.reactivate_root(WORK, NORA, &gone.revision)?;
            engine.rename_root(WORK, NORA, &back.revision, "Nora Vance Hale")?;
            Ok(())
        },
        about: &[
            "title:",
            "status:",
            "Nora Vance",
            "previous",
            "alias",
            "former",
        ],
    },
    Case {
        what: "an alias from a part",
        root: HARBOUR,
        write: |engine| addition(engine, HARBOUR, AdditionAs::Alias, "el muelle"),
        about: &["muelle", "alias", "part-2.md", "sources"],
    },
    Case {
        what: "a field saved from the card",
        root: NORA,
        write: |engine| {
            let desire = RootFieldEdit {
                key: "x-vivarium-desire".to_owned(),
                value: "Volver al faro".to_owned(),
            };
            engine.set_root_fields(WORK, NORA, &revision(engine, NORA)?, vec![desire])?;
            Ok(())
        },
        about: &["desire", "Deseo", "Volver al faro"],
    },
    Case {
        what: "a relationship's label",
        root: RELATION,
        write: |engine| {
            engine.change_relation_label(WORK, RELATION, "Ya no se hablan")?;
            Ok(())
        },
        about: &["label", "Ya no se hablan", "La marea entre ellas"],
    },
    Case {
        what: "a relationship's end",
        root: RELATION,
        write: |engine| {
            let theo = engine.create_root(WORK, "Character", "Theo Marsh", None)?;
            let iris = "roots/characters/iris-calloway.md";
            engine.change_relation_end(WORK, RELATION, iris, &theo.summary.id)?;
            Ok(())
        },
        about: &["iris-calloway.md", "theo-marsh.md"],
    },
];

/// Turns the root by the card, as her first save of it does.
fn turn(engine: &Engine, id: &str) -> Test {
    let base = engine.root_properties(WORK, id)?.revision;
    let add = PropertyChange::Add {
        name: "Turned".to_owned(),
        holds: "text".to_owned(),
    };
    engine.change_root_property(WORK, id, &base, &add)?;
    Ok(())
}

fn check(case: &Case, converted: bool) -> Test {
    let (_space, engine, work) = tidewater()?;
    roughen(&work, case.root)?;
    if converted {
        turn(&engine, case.root)?;
    }
    let before = fs::read_to_string(work.join(case.root))?;
    for hers in HERS {
        assert!(
            before.contains(hers),
            "the conversion lost {hers}:\n{before}"
        );
    }
    (case.write)(&engine)?;
    let after = fs::read_to_string(work.join(case.root))?;
    let what = format!("{} (converted: {converted})", case.what);
    assert_ne!(before, after, "{what} wrote nothing");
    assert_eq!(
        after.contains("x-vivarium-properties"),
        converted,
        "{what}:\n{after}"
    );
    let (gone, new) = differing(&before, &after);
    let shape: &[&str] = if converted { &SHAPE } else { &["verified:"] };
    // A section added to her text comes with its blank lines.
    let added = new.iter().filter(|line| !line.trim().is_empty());
    let touched: Vec<_> = gone
        .iter()
        .chain(added)
        .filter(|line| !case.covers(line, shape))
        .collect();
    assert!(
        touched.is_empty(),
        "{what} touched {touched:?}\nGONE {gone:?}\nNEW {new:?}"
    );
    let ended = gone.iter().chain(&new).all(|line| line.ends_with("\r\n"));
    assert!(ended, "{what} changed an ending: {gone:?} {new:?}");
    Ok(())
}

/// Every case is run, so that one failure does not hide another.
fn all(converted: bool) -> Test {
    let failed: Vec<_> = CASES
        .iter()
        .filter(|case| {
            std::panic::catch_unwind(|| check(case, converted).is_ok()).ok() != Some(true)
        })
        .map(|case| case.what)
        .collect();
    assert!(failed.is_empty(), "{failed:?}");
    Ok(())
}

#[test]
fn e134_every_writer_changes_only_its_lines_of_a_root_in_the_old_format() -> Test {
    all(false)
}

#[test]
fn e134_every_writer_changes_only_its_lines_of_a_converted_root() -> Test {
    all(true)
}

fn given_a_type(converted: bool) -> Test {
    let (_space, engine, work) = tidewater()?;
    roughen(&work, HARBOUR)?;
    if converted {
        turn(&engine, HARBOUR)?;
    }
    let typed = fs::read_to_string(work.join(HARBOUR))?;
    let before = typed.replacen("type: Place\r\n", "", 1);
    assert_ne!(typed, before);
    fs::write(work.join(HARBOUR), &before)?;
    engine.set_root_type(WORK, HARBOUR, &revision(&engine, HARBOUR)?, "Place")?;
    let after = fs::read_to_string(work.join(HARBOUR))?;
    // The type is written quoted or bare as the rest of the header is.
    let (gone, new) = differing(&before, &after);
    let new: Vec<_> = new.iter().map(|line| line.replace('"', "")).collect();
    assert_eq!(
        (gone.len(), new),
        (0, vec!["type: Place\r\n".to_owned()]),
        "{after}"
    );
    Ok(())
}

#[test]
fn e134_giving_a_type_to_a_root_without_one_changes_only_that_line() -> Test {
    given_a_type(false)?;
    given_a_type(true)
}

const BEFORE: &str = "Antes de convertir al formato nuevo";

/// Whether the history of the space holds the root as it was, under the name of that version.
fn kept(space: &Path, root: &str, as_it_was: &str) -> Result<bool, Box<dyn std::error::Error>> {
    let git = |args: &[&str]| -> Result<String, Box<dyn std::error::Error>> {
        let out = std::process::Command::new("git")
            .arg("-C")
            .arg(space)
            .args(args)
            .output()?;
        Ok(String::from_utf8(out.stdout)?)
    };
    let named = git(&["log", "--all", "--format=%H %s"])?;
    let path = format!("{WORK}/{root}");
    for line in named.lines().filter(|line| line.ends_with(BEFORE)) {
        let commit = line.split(' ').next().unwrap_or_default();
        if git(&["show", &format!("{commit}:{path}")])? == as_it_was {
            return Ok(true);
        }
    }
    Ok(false)
}

/// Every way an existing root is turned for the first time.
const CONVERTERS: [(&str, Writer); 3] = [
    ("a property added on its page", |engine| turn(engine, NORA)),
    ("a save of its text", |engine| {
        let base = revision(engine, NORA)?;
        let changes = RootEdits {
            dropped: None,
            aliases: vec!["La vigía".to_owned()],
            ..RootEdits::default()
        };
        engine.save_root(WORK, NORA, &base, changes)?;
        Ok(())
    }),
    ("a property added to its template", |engine| {
        engine.change_template_holds(WORK, "Character", "Papel", "list")?;
        Ok(())
    }),
];

#[test]
fn the_first_conversion_of_a_space_always_keeps_the_version_before_it() -> Test {
    for (what, convert) in CONVERTERS {
        let (space, engine, work) = tidewater()?;
        let before = fs::read_to_string(work.join(NORA))?;
        convert(&engine)?;
        let after = fs::read_to_string(work.join(NORA))?;
        assert!(
            after.contains("x-vivarium-properties"),
            "{what} did not convert:\n{after}"
        );
        assert!(kept(space.path(), NORA, &before)?, "{what} kept no version");
    }
    Ok(())
}

#[test]
fn a_writer_that_converts_nothing_adds_no_key_and_names_no_version() -> Test {
    for case in &CASES {
        let (space, engine, work) = tidewater()?;
        roughen(&work, case.root)?;
        let before = fs::read_to_string(work.join(case.root))?;
        (case.write)(&engine)?;
        let after = fs::read_to_string(work.join(case.root))?;
        assert!(
            !after.contains("x-vivarium-properties"),
            "{}:\n{after}",
            case.what
        );
        assert!(!kept(space.path(), case.root, &before)?, "{}", case.what);
    }
    Ok(())
}

/// The subjects of every version of the space, newest first.
fn subjects(space: &Path) -> Result<Vec<String>, Box<dyn std::error::Error>> {
    let out = std::process::Command::new("git")
        .arg("-C")
        .arg(space)
        .args(["log", "--format=%s"])
        .output()?;
    Ok(String::from_utf8(out.stdout)?
        .lines()
        .map(str::to_owned)
        .collect())
}

fn named(space: &Path, name: &str) -> Result<usize, Box<dyn std::error::Error>> {
    let all = subjects(space)?;
    Ok(all.iter().filter(|subject| subject.ends_with(name)).count())
}

fn held_by(
    space: &Path,
    version: &str,
    file: &Path,
) -> Result<Option<String>, std::string::FromUtf8Error> {
    let bytes = store::bytes_of(space, version, file);
    bytes.map(String::from_utf8).transpose()
}

/// The versions of a root that carry the name, and the root as the first of them holds it.
fn listed(space: &Path, root: &str) -> Result<(usize, Option<String>), Box<dyn std::error::Error>> {
    let file = space.join(WORK).join(root);
    let found = store::list(space, &file).ok_or("no versions")?;
    let before: Vec<_> = found
        .iter()
        .filter(|version| version.subject.ends_with(BEFORE))
        .collect();
    let held = before
        .first()
        .and_then(|version| store::bytes_of(space, &version.id, &file));
    Ok((before.len(), held.map(String::from_utf8).transpose()?))
}

/// Each root of the work with its file as it is.
fn every_root(
    engine: &Engine,
    work: &Path,
) -> Result<Vec<(String, String)>, Box<dyn std::error::Error>> {
    let mut all = Vec::new();
    for root in engine.list_roots(WORK)?.roots {
        let text = fs::read_to_string(work.join(&root.id))?;
        all.push((root.id, text));
    }
    Ok(all)
}

#[test]
fn e134_a_committed_space_gets_one_version_for_all_the_roots_of_a_work() -> Test {
    let (space, engine, work) = tidewater()?;
    let all = every_root(&engine, &work)?;
    let before = subjects(space.path())?.len();
    for root in [NORA, HARBOUR] {
        turn(&engine, root)?;
    }
    engine.change_template_holds(WORK, "Character", "Papel", "list")?;
    // The one before the conversion and the one before the template changed.
    assert_counts(space.path(), before + 2)?;
    assert_each_is_listed_as_it_was(space.path(), all)
}

/// One named version before the conversion, and this many versions in all.
fn assert_counts(space: &Path, all: usize) -> Test {
    assert_eq!(named(space, BEFORE)?, 1);
    let found = subjects(space)?;
    assert_eq!(found.len(), all, "{found:?}");
    Ok(())
}

fn assert_each_is_listed_as_it_was(space: &Path, all: Vec<(String, String)>) -> Test {
    for (root, as_it_was) in all {
        let (count, held) = listed(space, &root)?;
        assert_eq!((count, held), (1, Some(as_it_was)), "{root}");
    }
    Ok(())
}

#[test]
fn e134_a_root_edited_after_the_first_conversion_goes_into_an_ordinary_version_first() -> Test {
    let (space, engine, work) = tidewater()?;
    turn(&engine, NORA)?;
    let edited = fs::read_to_string(work.join(HARBOUR))? + "\nUna línea de fuera.\n";
    fs::write(work.join(HARBOUR), &edited)?;
    let before = subjects(space.path())?.len();
    turn(&engine, HARBOUR)?;
    assert_counts(space.path(), before + 1)?;
    let versions = store::list(space.path(), &work.join(HARBOUR)).ok_or("no versions")?;
    let newest = &versions[0];
    assert!(newest.automatic, "{}", newest.subject);
    assert_eq!(
        held_by(space.path(), &newest.id, &work.join(HARBOUR))?,
        Some(edited)
    );
    Ok(())
}
