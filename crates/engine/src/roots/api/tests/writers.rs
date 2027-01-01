//! One format, whoever writes (formato.md): a turned root never gets an old key back, and one in
//! the old format changes only in its own lines.

use std::fs;
use std::path::Path;

use crate::engine::Engine;
use crate::roots::additions::{AdditionAs, AdditionRequest, AdditionSource};
use crate::roots::api::links::LinkAt;
use crate::roots::api::tests::properties::{LETTERS, NORA, WORK, tidewater};
use crate::roots::payload::RootFieldEdit;
use crate::roots::property_views::PropertyChange;
use crate::story::discoveries::{DiscoveryChange, Stands};
use crate::story::index::HealthFinding;

type Test = Result<(), Box<dyn std::error::Error>>;
type Writer = fn(&Engine) -> Test;

const HARBOUR: &str = "roots/places/harbour.md";
const PART_2: &str = "branches/ep3-harvest-festival/ch-05-iris/part-2.md";
const OLD: [&str; 8] = [
    "x-vivarium-role:",
    "x-vivarium-desire:",
    "x-vivarium-known-by:",
    "x-vivarium-unknown-by:",
    "x-vivarium-between:",
    "x-vivarium-links:",
    "x-vivarium-fields:",
    "x-vivarium-label: \"",
];

fn add(engine: &Engine, root: &str, keep: AdditionAs, words: &str) -> Test {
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

fn field(engine: &Engine) -> Test {
    let keep = AdditionAs::Field {
        key: "x-vivarium-desire".to_owned(),
    };
    add(engine, NORA, keep, "Volver al faro")
}

fn own_field(engine: &Engine) -> Test {
    let keep = AdditionAs::Field {
        key: "own:Barca".to_owned(),
    };
    add(engine, NORA, keep, "Una chalupa gris")
}

fn learns(engine: &Engine) -> Test {
    let keep = AdditionAs::Learns {
        who: HARBOUR.to_owned(),
        suspects: true,
    };
    add(engine, LETTERS, keep, "Alguien miraba")
}

fn knows(engine: &Engine) -> Test {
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
}

fn links(engine: &Engine) -> Test {
    engine.add_link(WORK, NORA, HARBOUR, "vigila")?;
    let drawn = LinkAt {
        owner: NORA,
        to: HARBOUR,
        label: "vigila",
    };
    engine.change_link(WORK, &drawn, None, Some("guarda"))?;
    engine.dismiss_suggestion(WORK, NORA, HARBOUR)?;
    Ok(())
}

fn status(engine: &Engine) -> Test {
    let base = engine.open_root(WORK, NORA)?.revision;
    let gone = engine.deprecate_root(WORK, NORA, &base, None)?;
    let back = engine.reactivate_root(WORK, NORA, &gone.revision)?;
    engine.rename_root(WORK, NORA, &back.revision, "Nora Vance Hale")?;
    Ok(())
}

const WRITERS: [(&str, &str, Writer); 7] = [
    ("a field kept from a part", NORA, field),
    ("a field of her own", NORA, own_field),
    ("who learns it, from a part", LETTERS, learns),
    ("who knows, from its table", LETTERS, knows),
    ("links", NORA, links),
    ("status and name", NORA, status),
    ("a field on a root of no kit's", HARBOUR, |engine| {
        add(engine, HARBOUR, AdditionAs::Alias, "el muelle")
    }),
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

fn text(work: &Path, id: &str) -> Result<String, Box<dyn std::error::Error>> {
    Ok(fs::read_to_string(work.join(id))?)
}

#[test]
fn e134_no_writer_gives_a_turned_root_an_old_key_back() -> Test {
    for (what, root, write) in WRITERS {
        let (_space, engine, work) = tidewater()?;
        turn(&engine, root)?;
        let before = text(&work, root)?;
        write(&engine)?;
        let after = text(&work, root)?;
        assert_ne!(before, after, "{what} wrote nothing");
        for key in OLD {
            assert!(!after.contains(key), "{what} wrote {key}:\n{after}");
        }
    }
    Ok(())
}

/// The lines of `before` that `after` no longer has.
fn lost<'a>(before: &'a str, after: &str) -> Vec<&'a str> {
    let kept: Vec<&str> = after.lines().collect();
    before.lines().filter(|line| !kept.contains(line)).collect()
}

#[test]
fn a_root_in_the_old_format_keeps_it_and_changes_only_its_lines() -> Test {
    for (what, root, write) in WRITERS {
        let (_space, engine, work) = tidewater()?;
        let before = text(&work, root)?;
        write(&engine)?;
        let after = text(&work, root)?;
        assert!(!after.contains("x-vivarium-properties"), "{what}:\n{after}");
        let gone = lost(&before, &after);
        assert!(gone.len() <= 2, "{what} lost {gone:?}:\n{after}");
    }
    Ok(())
}

const RELATION: &str = "roots/relationships/nora-iris.md";

fn relabelled(engine: &Engine) -> Test {
    engine.change_relation_label(WORK, RELATION, "Ya no se hablan")?;
    Ok(())
}

fn saved_from_its_card(engine: &Engine) -> Test {
    let base = engine.open_root(WORK, NORA)?.revision;
    let desire = RootFieldEdit {
        key: "x-vivarium-desire".to_owned(),
        value: "Volver al faro".to_owned(),
    };
    engine.set_root_fields(WORK, NORA, &base, vec![desire])?;
    Ok(())
}

#[test]
fn e134_the_card_and_a_relationship_keep_the_format_of_their_root() -> Test {
    let writers: [(&str, Writer); 2] = [(NORA, saved_from_its_card), (RELATION, relabelled)];
    for (root, write) in writers {
        let (_space, engine, work) = tidewater()?;
        turn(&engine, root)?;
        write(&engine)?;
        let after = text(&work, root)?;
        for key in OLD {
            assert!(!after.contains(key), "{key}:\n{after}");
        }
    }
    Ok(())
}

#[test]
fn health_says_which_old_keys_could_not_be_turned() -> Test {
    let (_space, engine, work) = tidewater()?;
    let kept = text(&work, LETTERS)?.replacen(
        "x-vivarium-unknown-by: [../characters/iris-calloway.md]",
        "x-vivarium-unknown-by: {nobody: knows}",
        1,
    );
    fs::write(work.join(LETTERS), kept)?;
    let said: Vec<_> = engine
        .project_health(WORK)?
        .into_iter()
        .filter_map(|finding| match finding {
            HealthFinding::OldKeys { root_id, keys, .. } => Some((root_id, keys)),
            _ => None,
        })
        .collect();
    let unknown = vec!["x-vivarium-unknown-by".to_owned()];
    assert_eq!(said, [(LETTERS.to_owned(), unknown)]);
    Ok(())
}
