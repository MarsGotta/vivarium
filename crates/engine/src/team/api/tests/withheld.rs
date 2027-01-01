//! What the author keeps from the team stays kept when text moves to another root, and the open
//! roots say nothing of it to the assistants.

use std::fs;
use std::path::Path;

use serde_json::json;

use crate::base::locks;
use crate::engine::Engine;
use crate::roots;
use crate::roots::api::tests::properties::{NORA, WORK, tidewater};
use crate::roots::property_views::{PropertyChange, PropertyValueView};
use crate::store::Directory;
use crate::team::api::tests::graph_search::said;
use crate::team::tools::Vivarium;

type Test = Result<(), Box<dyn std::error::Error>>;

const THEO: &str = "roots/characters/theo-marsh.md";
const NEVER: &str = "x-vivarium-context: \"never\"";
const SECRET_LABEL: &str = "le oculta algo";

fn text(work: &Path, id: &str) -> Result<String, Box<dyn std::error::Error>> {
    Ok(fs::read_to_string(work.join(id))?)
}

fn keep_back(work: &Path, id: &str) -> Test {
    let source = text(work, id)?.replacen("---\n", &format!("---\n{NEVER}\n"), 1);
    Ok(fs::write(work.join(id), source)?)
}

/// Nora connected with Theo Marsh, the connection written on Nora's side, `hidden` kept back.
fn connected(
    hidden: Option<&str>,
) -> Result<(tempfile::TempDir, Engine, std::path::PathBuf), Box<dyn std::error::Error>> {
    let (space, engine, work) = tidewater()?;
    engine.create_root(WORK, "Character", "Theo Marsh", None)?;
    if let Some(hidden) = hidden {
        keep_back(&work, hidden)?;
    }
    let connect = PropertyChange::Connect {
        with: "./theo-marsh.md".to_owned(),
        label: SECRET_LABEL.to_owned(),
        since: None,
    };
    let base = engine.root_properties(WORK, NORA)?.revision;
    engine.change_root_property(WORK, NORA, &base, &connect)?;
    Ok((space, engine, work))
}

fn made_root(engine: &Engine) -> Result<String, Box<dyn std::error::Error>> {
    let base = engine.root_properties(WORK, NORA)?.revision;
    let made = engine.create_connection_root(WORK, NORA, &base, "./theo-marsh.md")?;
    Ok(made.view.summary.id)
}

#[test]
fn e141_a_root_made_of_a_connection_is_kept_back_when_either_side_is() -> Test {
    for hidden in [NORA, THEO] {
        let (_space, engine, work) = connected(Some(hidden))?;
        let relation = made_root(&engine)?;
        let file = text(&work, &relation)?;
        assert!(file.contains(NEVER), "{hidden}: {file}");
        assert!(file.contains(SECRET_LABEL), "{file}");
    }
    let (_space, engine, work) = connected(None)?;
    let relation = made_root(&engine)?;
    assert!(!text(&work, &relation)?.contains(NEVER));
    Ok(())
}

#[test]
fn e141_a_relationship_the_pair_already_has_is_opened_and_nothing_is_copied() -> Test {
    let (_space, engine, work) = connected(None)?;
    let had = engine.create_relation(WORK, NORA, THEO, "")?;
    keep_back(&work, THEO)?;
    let relation = had.view.summary.id;
    let before = text(&work, &relation)?;
    assert_eq!(made_root(&engine)?, relation);
    assert_eq!(text(&work, &relation)?, before);
    Ok(())
}

/// Nora believes something about Theo Marsh and when, said as who knows.
fn believing(engine: &Engine) -> Test {
    let add = PropertyChange::Add {
        name: "Sospecha".to_owned(),
        holds: "who-knows".to_owned(),
    };
    let put = PropertyChange::Put {
        name: "Sospecha".to_owned(),
        value: PropertyValueView {
            words: vec!["suspects".to_owned()],
            who: Some("./theo-marsh.md".to_owned()),
            believes: Some("que fue él".to_owned()),
            ..PropertyValueView::default()
        },
    };
    for change in [add, put] {
        let base = engine.root_properties(WORK, NORA)?.revision;
        engine.change_root_property(WORK, NORA, &base, &change)?;
    }
    Ok(())
}

#[test]
fn the_team_reads_nothing_an_open_root_says_of_one_kept_back() -> Test {
    let (_space, engine, work) = connected(Some(THEO))?;
    believing(&engine)?;
    let server = serving(&engine)?;
    let (refused, read) = said(&server, "read_root", &json!({ "root": NORA }));
    assert!(!refused, "{read}");
    for kept in ["theo-marsh", SECRET_LABEL, "que fue él"] {
        assert!(!read.contains(kept), "{kept}: {read}");
        let (_, found) = said(&server, "search_work", &json!({ "words": kept }));
        assert!(!found.contains(NORA), "{kept}: {found}");
    }
    assert!(read.contains("Vigila el puerto"), "{read}");
    assert!(text(&work, NORA)?.contains(SECRET_LABEL));
    assert!(said(&server, "read_root", &json!({ "root": THEO })).0);
    Ok(())
}

#[test]
fn the_team_reads_nothing_of_a_connection_kept_on_the_other_side() -> Test {
    let (_space, engine, _work) = connected(Some(NORA))?;
    let server = serving(&engine)?;
    assert!(said(&server, "read_root", &json!({ "root": NORA })).0);
    let (refused, read) = said(&server, "read_root", &json!({ "root": THEO }));
    assert!(!refused && !read.contains(SECRET_LABEL), "{read}");
    Ok(())
}

/// What the team reads of the root `id`.
fn read_by_the_team(engine: &Engine, id: &str) -> Result<String, Box<dyn std::error::Error>> {
    let server = serving(engine)?;
    let (refused, read) = said(&server, "read_root", &json!({ "root": id }));
    assert!(!refused, "{read}");
    Ok(read)
}

/// An open root in the old format with `lines` in its header, as the team reads it.
fn old_root(
    engine: &Engine,
    work: &Path,
    lines: &str,
) -> Result<String, Box<dyn std::error::Error>> {
    let source = format!("---\ntype: Character\ntitle: Vigía\n{lines}---\n\nEl texto es suyo.\n");
    fs::write(work.join("roots/characters/vigia.md"), source)?;
    read_by_the_team(engine, "roots/characters/vigia.md")
}

/// Every way a header can say a reference, under old keys, new ones and keys nobody thought of.
#[test]
fn no_header_tells_the_team_of_a_root_kept_back_wherever_it_names_it() -> Test {
    let references = [
        "./theo-marsh.md",
        "theo-marsh.md",
        "../characters/theo-marsh.md",
        "/roots/characters/theo-marsh.md",
        "\"[Theo Marsh](./theo-marsh.md)\"",
        "\"vive con [él](./theo-marsh.md#casa)\"",
        "\"[[theo-marsh.md]]\"",
        "Theo Marsh",
    ];
    let (_space, engine, work) = connected(Some(THEO))?;
    let places = [
        "x-vivarium-known-by:\n  - @\n  - ./iris-calloway.md\n",
        "x-vivarium-unknown-by: [@]\n",
        "x-vivarium-between:\n  - @\n  - ./iris-calloway.md\n",
        "x-vivarium-hidden-links: [@]\n",
        "x-vivarium-dismissed-links:\n  - @\n",
        "x-vivarium-links:\n  - { to: @, label: oculto }\n",
        "x-vivarium-owner: @\n",
        "x-vivarium-fields:\n  - { name: Barca, value: @ }\n",
        "inventada:\n  honda:\n    - hondisima: { quien: @ }\n",
        "x-vivarium-properties:\n  - name: Sospecha\n    holds: who-knows\n    values:\n      - { who: @, value: knows }\n",
        "x-vivarium-properties:\n  - name: Vive\n    holds: root\n    values:\n      - value: [@]\n        since: ../../branches/a.md\n",
    ];
    for place in places {
        for reference in references {
            let lines = place.replace('@', reference);
            let read = old_root(&engine, &work, &lines)?;
            let told = read.to_lowercase();
            assert!(!told.contains("theo"), "{lines}: {read}");
            assert!(read.contains("El texto es suyo."), "{read}");
        }
    }
    Ok(())
}

#[test]
fn what_cannot_be_told_apart_does_not_go_to_the_team() -> Test {
    let (_space, engine, work) = connected(Some(THEO))?;
    let read = old_root(&engine, &work, "x-vivarium-owner: ../../../fuera/otro.md\n")?;
    assert!(!read.contains("fuera/otro"), "{read}");
    let directory = Directory::open(&work)?;
    let broken = "---\nx-vivarium-owner: [Theo\n---\n\nEl texto es suyo.\n";
    let told = roots::for_the_team(&directory, NORA, broken);
    assert!(
        !told.contains("Theo") && told.contains("El texto es suyo."),
        "{told}"
    );
    Ok(())
}

/// A root of a place that Nora replaced: what she says relatively is said from her folder.
#[test]
fn a_root_read_by_an_id_it_replaced_is_resolved_from_where_it_is() -> Test {
    let (_space, engine, work) = connected(Some(THEO))?;
    let old = "roots/places/antes.md";
    let source = "---\ntype: Place\ntitle: Antes\n---\n";
    fs::write(work.join(old), source)?;
    // An open root where the same words would land from the old folder.
    let namesake = "---\ntype: Place\ntitle: Otro\n---\n";
    fs::write(work.join("roots/places/theo-marsh.md"), namesake)?;
    let base = engine.open_root(WORK, old)?.revision;
    engine.deprecate_root(WORK, old, &base, Some(NORA))?;
    let read = read_by_the_team(&engine, old)?;
    assert!(read.contains("Vigila el puerto"), "{read}");
    assert!(
        !read.contains("theo-marsh") && !read.contains(SECRET_LABEL),
        "{read}"
    );
    Ok(())
}

#[test]
fn e141_a_pair_asked_by_the_id_of_a_root_kept_back_is_born_kept_back() -> Test {
    let (_space, engine, work) = tidewater()?;
    engine.create_root(WORK, "Character", "Theo Marsh", None)?;
    let old = "roots/characters/antes.md";
    let source = format!("---\ntype: Character\ntitle: Antes\n{NEVER}\n---\n");
    fs::write(work.join(old), source)?;
    let base = engine.open_root(WORK, old)?.revision;
    engine.deprecate_root(WORK, old, &base, Some(NORA))?;
    let made = engine.create_relation(WORK, old, THEO, "aliados")?;
    assert!(text(&work, &made.view.summary.id)?.contains(NEVER));
    Ok(())
}

#[test]
fn a_list_of_references_that_loses_one_takes_what_speaks_of_it() -> Test {
    let (_space, engine, work) = connected(Some(THEO))?;
    let lines = "secreto:\n  quien: [./theo-marsh.md, ./iris-calloway.md]\n  nota: lo vio todo\nx-vivarium-properties:\n  - name: Sospecha\n    holds: who-knows\n    values:\n      - { who: ./theo-marsh.md, value: knows, believes: fue ella }\n      - { who: ./iris-calloway.md, value: suspects, believes: nadie fue }\nvistos: [./theo-marsh.md, ./iris-calloway.md]\n";
    let read = old_root(&engine, &work, lines)?;
    for gone in ["lo vio todo", "fue ella", "theo-marsh"] {
        assert!(!read.contains(gone), "{gone}: {read}");
    }
    for stays in ["Sospecha", "nadie fue", "vistos", "iris-calloway"] {
        assert!(read.contains(stays), "{stays}: {read}");
    }
    Ok(())
}

#[test]
fn a_reference_is_known_in_every_form_it_is_written() -> Test {
    let (_space, engine, work) = connected(Some(THEO))?;
    let source = text(&work, THEO)?.replacen("---\n", "---\nx-vivarium-alias: [El barquero]\n", 1);
    let source = source.replace("x-vivarium-alias: []\n", "");
    fs::write(work.join(THEO), source)?;
    for reference in [
        "\"[[theo-marsh]]\"",
        "\"[[theo-marsh.md|él]]\"",
        "\"[[Theo Marsh|él]]\"",
        "\"[[../characters/theo-marsh|él]]\"",
        "\"ver [[El barquero]] hoy\"",
        "El barquero",
        "theo-marsh",
    ] {
        let read = old_root(&engine, &work, &format!("x-vivarium-owner: {reference}\n"))?;
        assert!(!read.contains("x-vivarium-owner"), "{reference}: {read}");
    }
    let open = old_root(&engine, &work, "x-vivarium-owner: \"[[Iris Calloway]]\"\n")?;
    assert!(open.contains("Iris Calloway"), "{open}");
    Ok(())
}

#[test]
fn an_open_root_that_only_names_one_kept_back_is_read_whole() -> Test {
    let (_space, engine, work) = connected(Some(THEO))?;
    let line = "description: Vigila a Theo Marsh desde el faro\n";
    let read = old_root(&engine, &work, line)?;
    assert!(read.contains("Vigila a Theo Marsh desde el faro"), "{read}");
    Ok(())
}

fn serving(engine: &Engine) -> Result<Vivarium, Box<dyn std::error::Error>> {
    engine.serve_work(WORK);
    lock_server(engine)
}

fn lock_server(engine: &Engine) -> Result<Vivarium, Box<dyn std::error::Error>> {
    let server = locks::lock(&engine.server).vivarium.clone();
    Ok(server.ok_or("no serving work")?)
}
