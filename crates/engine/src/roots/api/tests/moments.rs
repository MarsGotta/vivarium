//! What is true at each branch, and properties under any name reaching the Map and the timeline.

use std::fs;
use std::path::Path;

use serde_json::json;

use crate::engine::Engine;
use crate::kit::templates::TemplatePropertyEdit;
use crate::roots::api::tests::properties::{LETTERS, NORA, WORK, tidewater};
use crate::roots::property_views::{PropertyChange, PropertyValueView};
use crate::story::index::MapEdge;
use crate::team::api::tests::graph_search::{Tidewater, said};

type Test = Result<(), Box<dyn std::error::Error>>;

const CHAPTER_4: &str = "branches/ep3-harvest-festival/ch-04-before";
const CHAPTER_5: &str = "branches/ep3-harvest-festival/ch-05-iris/branch.md";
const PART_1: &str = "../../branches/ep3-harvest-festival/ch-05-iris/part-1.md";
const THEO_HERE: &str = "./theo-marsh.md";

fn change(engine: &Engine, root: &str, change: &PropertyChange) -> Test {
    let base = engine.root_properties(WORK, root)?.revision;
    engine.change_root_property(WORK, root, &base, change)?;
    Ok(())
}

/// A chapter told before the fifth, with one part that names nobody.
fn earlier_chapter(work: &Path) -> Test {
    let folder = work.join(CHAPTER_4);
    fs::create_dir_all(&folder)?;
    let header = |level: &str, order: u32| {
        format!(
            "---\ntype: Branch\nx-vivarium-level: {level}\nstatus: draft\nx-vivarium-order: {order}\n---\n"
        )
    };
    fs::write(folder.join("branch.md"), header("chapter", 4))?;
    let part = format!(
        "{}\nNora Vance y Theo Marsh no se hablan.\n",
        header("part", 1)
    );
    fs::write(folder.join("part-1.md"), part)?;
    Ok(())
}

fn label_on_map(engine: &Engine, group: &str, from: &str, to: &str) -> Option<String> {
    let map = engine.work_map(WORK, Some(group), None).ok()?;
    let ends = |edge: &&MapEdge| {
        (edge.from == from && edge.to == to) || (edge.from == to && edge.to == from)
    };
    map.edges.iter().find(ends)?.label.clone()
}

#[test]
fn e139_the_map_of_a_chapter_says_the_labels_that_hold_there() -> Test {
    let (_space, engine, work) = tidewater()?;
    earlier_chapter(&work)?;
    engine.create_root(WORK, "Character", "Theo Marsh", None)?;
    let part = work.join("branches/ep3-harvest-festival/ch-05-iris/part-2.md");
    fs::write(
        &part,
        fs::read_to_string(&part)? + "\nTheo Marsh mira a Nora.\n",
    )?;
    for (label, since) in [("se evitan", None), ("se buscan", Some(PART_1))] {
        let connect = PropertyChange::Connect {
            with: THEO_HERE.to_owned(),
            label: label.to_owned(),
            since: since.map(str::to_owned),
        };
        change(&engine, NORA, &connect)?;
    }
    let theo = "roots/characters/theo-marsh.md";
    let chapter_4 = format!("{CHAPTER_4}/branch.md");
    assert_eq!(
        label_on_map(&engine, &chapter_4, NORA, theo).as_deref(),
        Some("se evitan")
    );
    assert_eq!(
        label_on_map(&engine, CHAPTER_5, NORA, theo).as_deref(),
        Some("se buscan")
    );
    Ok(())
}

#[test]
fn e139_the_team_reads_the_value_that_holds_where_it_works() -> Test {
    let work = Tidewater::new()?;
    let iris = "roots/characters/iris-calloway.md";
    work.change(
        iris,
        "title: Iris Calloway\n",
        "title: Iris Calloway\nx-vivarium-properties:\n  - name: Barca\n    holds: text\n    values:\n      - value: chalupa azul\n      - value: chalupa gris\n        since: ../../branches/ep3-harvest-festival/ch-05-iris/part-2.md\n",
    )?;
    let server = work.chat("branches/ep3-harvest-festival/ch-05-iris/part-1.md")?;
    let (refused, read) = said(&server, "read_root", &json!({ "root": iris }));
    assert!(!refused, "{read}");
    assert!(
        read.contains("chalupa azul") && !read.contains("chalupa gris"),
        "{read}"
    );
    Ok(())
}

fn knows_at(engine: &Engine, group: &str) -> Result<Vec<String>, Box<dyn std::error::Error>> {
    let all = engine.root_knowledge(WORK, LETTERS)?;
    let here = all.into_iter().find(|one| one.group_id == group);
    let here = here.ok_or("the chapter is not listed")?;
    Ok(here.knows.into_iter().map(|fact| fact.root_id).collect())
}

#[test]
fn e28_someone_does_not_know_before_the_branch_where_they_learn_it() -> Test {
    let (_space, engine, work) = tidewater()?;
    earlier_chapter(&work)?;
    let add = PropertyChange::Add {
        name: "Turned".to_owned(),
        holds: "text".to_owned(),
    };
    change(&engine, LETTERS, &add)?;
    assert!(fs::read_to_string(work.join(LETTERS))?.contains("x-vivarium-properties"));
    let before = knows_at(&engine, &format!("{CHAPTER_4}/branch.md"))?;
    assert!(!before.contains(&NORA.to_owned()), "{before:?}");
    assert!(knows_at(&engine, CHAPTER_5)?.contains(&NORA.to_owned()));
    Ok(())
}

/// The template «Canción», with who sings it and where it sounds, and one song of it.
fn song(engine: &Engine) -> Result<String, Box<dyn std::error::Error>> {
    let template = engine.create_template(WORK, "Canción", None)?;
    for (name, holds) in [("Quién la canta", "root"), ("Dónde suena", "moment")] {
        let edit = TemplatePropertyEdit {
            name: Some(name.to_owned()),
            holds: Some(holds.to_owned()),
            ..TemplatePropertyEdit::default()
        };
        engine.add_template_property(WORK, &template, &edit)?;
    }
    let made = engine.create_root(WORK, &template, "La marea alta", None)?;
    Ok(made.summary.id)
}

fn put(engine: &Engine, root: &str, name: &str, word: &str) -> Test {
    let add = PropertyChange::Add {
        name: name.to_owned(),
        holds: if word.ends_with(".md") {
            "root"
        } else {
            "moment"
        }
        .to_owned(),
    };
    change(engine, root, &add)?;
    let value = PropertyValueView {
        words: vec![word.to_owned()],
        ..PropertyValueView::default()
    };
    let put = PropertyChange::Put {
        name: name.to_owned(),
        value,
    };
    change(engine, root, &put)
}

#[test]
fn e137_a_property_of_her_own_draws_the_line_and_reaches_the_timeline() -> Test {
    let (_space, engine, _work) = tidewater()?;
    let id = song(&engine)?;
    put(
        &engine,
        &id,
        "Quién la canta",
        "../characters/nora-vance.md",
    )?;
    // A moment brings a root to the timeline only when its words are understood (E161).
    put(&engine, &id, "Dónde suena", "día 3 · noche")?;
    let map = engine.work_map(WORK, None, None)?;
    let drawn = map
        .edges
        .iter()
        .any(|edge| (edge.from == NORA && edge.to == id) || (edge.to == NORA && edge.from == id));
    assert!(drawn, "no line between the song and Nora");
    let timeline = engine.work_timeline(WORK, None, None)?;
    assert!(timeline.events.iter().any(|event| event.root.id == id));
    Ok(())
}

/// The name, template and state every root has.
fn assert_base(engine: &Engine, id: &str) -> Test {
    let told = engine.root_properties(WORK, id)?;
    assert!(told.template.is_some() && !told.unknown_template, "{id}");
    let view = engine.open_root(WORK, id)?;
    assert!(
        view.status.is_some() && !view.summary.name.is_empty(),
        "{id}"
    );
    Ok(())
}

fn assert_listed(engine: &Engine, ids: [&str; 2]) -> Test {
    let listed = engine.list_roots(WORK)?.roots;
    let map = engine.work_map(WORK, Some(CHAPTER_5), None)?;
    for id in ids {
        assert!(
            listed.iter().any(|root| root.id == id),
            "{id} is not listed"
        );
        let drawn = map.nodes.iter().any(|node| node.root.id == id);
        assert!(drawn, "{id} is not on the Map");
    }
    Ok(())
}

#[test]
fn e133_a_blank_root_and_one_of_her_template_have_what_every_root_has() -> Test {
    let (_space, engine, work) = tidewater()?;
    let blank = engine.create_root(WORK, "Root", "La campana rota", None)?;
    let sung = song(&engine)?;
    let part = work.join("branches/ep3-harvest-festival/ch-05-iris/part-2.md");
    let text = fs::read_to_string(&part)? + "\nSonó La marea alta junto a La campana rota.\n";
    fs::write(&part, text)?;
    for id in [NORA, blank.summary.id.as_str(), sung.as_str()] {
        assert_base(&engine, id)?;
    }
    assert_listed(&engine, [blank.summary.id.as_str(), sung.as_str()])?;
    Ok(())
}

#[test]
fn e133_a_blank_root_and_one_of_her_template_count_in_metrics() -> Test {
    let (_space, engine, work) = tidewater()?;
    let blank = engine.create_root(WORK, "Root", "La campana rota", None)?;
    let sung = song(&engine)?;
    let part = work.join("branches/ep3-harvest-festival/ch-05-iris/part-2.md");
    let text = fs::read_to_string(&part)? + "\nSonó La marea alta junto a La campana rota.\n";
    fs::write(&part, text)?;
    let metrics = engine.work_metrics(WORK, None)?;
    for id in [blank.summary.id.as_str(), sung.as_str()] {
        let counted = metrics.roots.iter().find(|root| root.id == id);
        assert_eq!(counted.map(|root| root.count), Some(1), "{id}");
    }
    Ok(())
}

#[test]
fn e139_revisar_reads_the_value_that_holds_in_the_part_it_reviews() -> Test {
    let work = Tidewater::new()?;
    let iris = "roots/characters/iris-calloway.md";
    work.change(
        iris,
        "title: Iris Calloway\n",
        "title: Iris Calloway\nx-vivarium-properties:\n  - name: Barca\n    holds: text\n    values:\n      - value: chalupa azul\n      - value: chalupa gris\n        since: ../../branches/ep3-harvest-festival/ch-05-iris/part-2.md\n",
    )?;
    for (part, holds, not) in [
        ("part-1.md", "chalupa azul", "chalupa gris"),
        ("part-2.md", "chalupa gris", "chalupa azul"),
    ] {
        let server = work.review(&format!("branches/ep3-harvest-festival/ch-05-iris/{part}"))?;
        let (refused, read) = said(&server, "read_root", &json!({ "root": iris }));
        assert!(!refused, "{read}");
        assert!(
            read.contains(holds) && !read.contains(not),
            "{part}: {read}"
        );
    }
    Ok(())
}

#[test]
fn e135_a_property_of_the_template_is_added_to_a_root_that_lacks_it() -> Test {
    let (_space, engine, _work) = tidewater()?;
    let character = engine
        .templates(WORK)?
        .into_iter()
        .find(|one| one.id == "Character");
    let proposed = character.ok_or("no template")?.properties;
    assert!(proposed.iter().any(|one| one.name == "Qué se juega"));
    let has = |engine: &Engine| -> Result<usize, Box<dyn std::error::Error>> {
        let told = engine.root_properties(WORK, NORA)?;
        let named = told
            .properties
            .iter()
            .filter(|one| one.name == "Qué se juega");
        Ok(named.count())
    };
    assert_eq!(has(&engine)?, 0);
    let add = PropertyChange::Add {
        name: "Qué se juega".to_owned(),
        holds: "text".to_owned(),
    };
    change(&engine, NORA, &add)?;
    assert_eq!(has(&engine)?, 1);
    assert!(change(&engine, NORA, &add).is_err());
    assert_eq!(has(&engine)?, 1);
    Ok(())
}
