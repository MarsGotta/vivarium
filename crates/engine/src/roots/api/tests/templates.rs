//! Templates and the species (P26, P28).

use std::fs;
use std::path::Path;

use crate::engine::Engine;
use crate::kit::templates::{TemplatePlace, TemplatePropertyEdit};
use crate::roots::api::tests::properties::{LETTERS, NORA, WORK, tidewater};
use crate::roots::payload::RootView;
use crate::roots::property_views::{
    MomentView, PlannedView, PropertyChange, PropertyValueView, RootProperties,
};
use crate::store;
use crate::story::index::HealthFinding;

type Test = Result<(), Box<dyn std::error::Error>>;

fn uses(engine: &Engine, id: &str) -> Result<Option<u32>, Box<dyn std::error::Error>> {
    let all = engine.templates(WORK)?;
    Ok(all.into_iter().find(|one| one.id == id).map(|one| one.uses))
}

fn names(engine: &Engine, id: &str) -> Result<Vec<String>, Box<dyn std::error::Error>> {
    let all = engine.templates(WORK)?;
    let found = all
        .into_iter()
        .find(|one| one.id == id)
        .ok_or("no template")?;
    Ok(found.properties.into_iter().map(|one| one.name).collect())
}

#[test]
fn a_work_without_the_folder_reads_the_species_templates_and_writes_nothing() -> Test {
    let (_space, engine, work) = tidewater()?;
    assert!(uses(&engine, "Character")?.is_some_and(|used| used > 0));
    assert!(names(&engine, "Character")?.contains(&"Cómo habla".to_owned()));
    assert!(uses(&engine, "Decision")?.is_none());
    assert!(!work.join("templates").exists());
    Ok(())
}

#[test]
fn e144_a_template_is_made_renamed_arranged_and_put_back() -> Test {
    let (_space, engine, work) = tidewater()?;
    let id = engine.create_template(WORK, "Barca", Some("Object"))?;
    assert!(work.join("templates/barca.md").exists());
    assert!(work.join("templates/character.md").exists());
    assert!(engine.create_template(WORK, "barca", None).is_err());
    let listed: Vec<_> = engine
        .templates(WORK)?
        .into_iter()
        .map(|one| one.id)
        .collect();
    assert_eq!(listed.first().map(String::as_str), Some("Character"));
    assert_eq!(listed.last().map(String::as_str), Some(id.as_str()));
    engine.rename_template(WORK, &id, "Barcas")?;
    let place = TemplatePlace {
        name: "Quién lo tiene".to_owned(),
        shown_at_creation: false,
    };
    engine.arrange_template(WORK, &id, &[place])?;
    assert_eq!(names(&engine, &id)?[0], "Quién lo tiene");
    engine.remove_template_property(WORK, &id, "Cómo es")?;
    assert!(!names(&engine, &id)?.contains(&"Cómo es".to_owned()));
    Ok(())
}

#[test]
fn a_species_template_is_put_back() -> Test {
    let (_space, engine, _work) = tidewater()?;
    engine.rename_template(WORK, "Character", "Gente")?;
    engine.reset_template(WORK, "Character")?;
    let all = engine.templates(WORK)?;
    let character = all.iter().find(|one| one.id == "Character");
    assert_eq!(character.ok_or("none")?.title, "Personaje");
    Ok(())
}

fn role(view: &RootView) -> usize {
    view.fields
        .iter()
        .filter(|row| row.field.key == "x-vivarium-role")
        .map(|row| row.values.len())
        .sum()
}

#[test]
fn e143_another_template_keeps_what_the_root_has() -> Test {
    let (_space, engine, work) = tidewater()?;
    let preview = engine.preview_root_template(WORK, NORA, "Place")?;
    assert!(preview.keeps.contains(&"Papel".to_owned()));
    assert!(preview.gains.contains(&"Dónde está".to_owned()));
    engine.change_root_template(WORK, NORA, "Place")?;
    let after = fs::read_to_string(work.join(NORA))?;
    assert!(after.contains("type: Place"), "{after}");
    assert!(after.contains("Vigila el puerto"), "{after}");
    engine.change_root_template(WORK, NORA, "Character")?;
    assert_eq!(role(&engine.open_root(WORK, NORA)?), 1);
    Ok(())
}

#[test]
fn e146_deleting_a_template_leaves_its_roots_blank_with_everything() -> Test {
    let (_space, engine, work) = tidewater()?;
    let used = uses(&engine, "Secret")?.ok_or("none")?;
    assert_eq!(engine.delete_template(WORK, "Secret")?, used);
    let after = fs::read_to_string(work.join(LETTERS))?;
    assert!(after.contains("type: Root"), "{after}");
    assert!(after.contains("name: Quién lo sabe"), "{after}");
    assert!(!work.join("templates/secret.md").exists());
    assert!(uses(&engine, "Secret")?.is_none());
    let versions = store::list(_space.path(), &work.join(LETTERS)).ok_or("no versions")?;
    assert!(!versions.is_empty());
    Ok(())
}

#[test]
fn a_template_renamed_while_the_work_is_open_is_called_so_in_the_metrics() -> Test {
    let (_space, engine, _work) = tidewater()?;
    engine.work_metrics(WORK, None)?;
    engine.rename_template(WORK, "Character", "Gente")?;
    let metrics = serde_json::to_value(engine.work_metrics(WORK, None)?)?;
    let types = metrics["types"].as_array().ok_or("no types")?;
    let people = types.iter().find(|kind| kind["id"] == "Character");
    assert_eq!(people.ok_or("no people")?["singular"], "Gente");
    Ok(())
}

#[test]
fn a_template_made_while_the_work_is_open_says_what_its_roots_are() -> Test {
    let (_space, engine, _work) = tidewater()?;
    let work = engine.work(WORK)?;
    let root = "roots/casa.md";
    let house = "---\ntype: Casa\ntitle: El faro viejo\nx-vivarium-alias: [Vance]\n---\n";
    fs::write(work.join(root), house)?;
    engine.refresh_mentions(&work, WORK);
    // A house is called by the surname of its family: nobody knows yet that a «Casa» is not a person.
    assert!(vance_names(&engine, root)? && !alias_in_a_name(&engine, root)?);
    engine.create_template(WORK, "Casa", None)?;
    assert!(
        !vance_names(&engine, root)?,
        "«Vance» in the text is the person"
    );
    assert!(alias_in_a_name(&engine, root)?, "and Salud asks her");
    Ok(())
}

/// Whether «Vance» in a text is taken for the root.
fn vance_names(engine: &Engine, root: &str) -> Result<bool, Box<dyn std::error::Error>> {
    let names = engine.root_names(&engine.work(WORK)?)?;
    let vance = (root.to_owned(), "Vance".to_owned());
    Ok(names.entries().contains(&vance))
}

fn alias_in_a_name(engine: &Engine, root: &str) -> Result<bool, Box<dyn std::error::Error>> {
    let findings = engine.project_health(WORK)?;
    let said = |found: &HealthFinding| matches!(found, HealthFinding::AliasInName { root_id, .. } if root_id == root);
    Ok(findings.iter().any(said))
}

#[test]
fn e145_what_a_property_holds_changes_with_a_preview_of_what_links() -> Test {
    let (_space, engine, work) = tidewater()?;
    let path = work.join(NORA);
    let source = fs::read_to_string(&path)?.replace("'Vigila el puerto'", "Iris Calloway");
    fs::write(&path, source)?;
    let preview = engine.preview_template_holds(WORK, "Character", "Papel", "root")?;
    assert_eq!(preview.linked, 1);
    engine.change_template_holds(WORK, "Character", "Papel", "root")?;
    let after = fs::read_to_string(&path)?;
    assert!(after.contains("holds: root"), "{after}");
    assert!(after.contains("./iris-calloway.md"), "{after}");
    Ok(())
}

#[test]
fn the_species_says_its_words_and_reading_it_writes_nothing() -> Test {
    let (_space, engine, work) = tidewater()?;
    let narrative = engine.species(WORK)?;
    assert_eq!(narrative.outline_name, "Escaleta");
    assert!(!narrative.levels.is_empty());
    assert!(!work.join("species.md").exists());
    let own = "---\ntype: Species\ntitle: Recetario\nx-vivarium-species: recipes\n---\n";
    fs::write(work.join("species.md"), own)?;
    let read = engine.species(WORK)?;
    assert_eq!(
        (read.id.as_str(), read.outline_name.as_str()),
        ("recipes", "Índice")
    );
    assert_eq!(fs::read_to_string(work.join("species.md"))?, own);
    Ok(())
}

#[test]
fn e136_a_property_is_invented_said_from_a_part_on_and_removed() -> Test {
    let (_space, engine, work) = tidewater()?;
    let base = engine.root_properties(WORK, NORA)?.revision;
    let add = PropertyChange::Add {
        name: "Barca".to_owned(),
        holds: "text".to_owned(),
    };
    let added = engine.change_root_property(WORK, NORA, &base, &add)?;
    let put = PropertyChange::Put {
        name: "barca".to_owned(),
        value: PropertyValueView {
            words: vec!["azul".to_owned()],
            since: Some("../../branches/ep3-harvest-festival/ch-05-iris/part-2.md".to_owned()),
            ..PropertyValueView::default()
        },
    };
    let said = engine.change_root_property(WORK, NORA, &added.revision, &put)?;
    let boat = said.properties.iter().find(|one| one.name == "Barca");
    assert_eq!(boat.ok_or("none")?.values[0].words, ["azul"]);
    assert!(said.properties.iter().any(|one| one.name == "Papel"));
    let stale = PropertyChange::Remove {
        name: "Barca".to_owned(),
    };
    assert!(
        engine
            .change_root_property(WORK, NORA, &base, &stale)
            .is_err()
    );
    engine.change_root_property(WORK, NORA, &said.revision, &stale)?;
    let after = fs::read_to_string(work.join(NORA))?;
    assert!(!after.contains("Barca"), "{after}");
    assert!(after.contains("name: Papel"), "{after}");
    Ok(())
}

const IRIS_PATH: &str = "../characters/iris-calloway.md";
const PART_1: &str = "../../branches/ep3-harvest-festival/ch-05-iris/part-1.md";

fn change(
    engine: &Engine,
    root: &str,
    change: PropertyChange,
) -> Result<RootProperties, Box<dyn std::error::Error>> {
    let base = engine.root_properties(WORK, root)?.revision;
    Ok(engine.change_root_property(WORK, root, &base, &change)?)
}

fn said(words: &str) -> PropertyValueView {
    PropertyValueView {
        words: vec![words.to_owned()],
        ..PropertyValueView::default()
    }
}

fn connect_twice(engine: &Engine) -> Test {
    for (label, since) in [("se evitan", None), ("se buscan", Some(PART_1))] {
        let connect = PropertyChange::Connect {
            with: "./theo-marsh.md".to_owned(),
            label: label.to_owned(),
            since: since.map(str::to_owned),
        };
        change(engine, NORA, connect)?;
    }
    Ok(())
}

#[test]
fn e141_a_connection_gets_a_root_of_its_own_with_its_labels_and_since() -> Test {
    let (_space, engine, work) = tidewater()?;
    let theo = "Theo Marsh";
    engine.create_root(WORK, "Character", theo, None)?;
    connect_twice(&engine)?;
    let base = engine.root_properties(WORK, NORA)?.revision;
    let with = "./theo-marsh.md";
    let made = engine.create_connection_root(WORK, NORA, &base, with)?;
    let relation = made.view.summary.id;
    let told = engine.root_properties(WORK, &relation)?;
    let between = told.properties.iter().find(|one| one.name == "Entre");
    assert_eq!(between.ok_or("none")?.values[0].words.len(), 2);
    assert_labels(&told);
    assert!(engine.root_properties(WORK, NORA)?.connections.is_empty());
    assert_born_new(&fs::read_to_string(work.join(&relation))?)
}

fn assert_labels(told: &RootProperties) {
    let labels: Vec<&str> = told.label.iter().map(|one| one.value.as_str()).collect();
    assert_eq!(labels, ["se evitan", "se buscan"]);
    assert_eq!(told.label[1].since.as_deref(), Some(PART_1));
}

fn assert_born_new(file: &str) -> Test {
    assert!(!file.contains("x-vivarium-between"), "{file}");
    assert!(file.contains("x-vivarium-properties"), "{file}");
    Ok(())
}

#[test]
fn e136_a_property_is_added_to_a_template_and_changed() -> Test {
    let (_space, engine, work) = tidewater()?;
    let edit = TemplatePropertyEdit {
        name: Some("Barca".to_owned()),
        holds: Some("option".to_owned()),
        options: Some(vec!["azul".to_owned(), "gris".to_owned()]),
        ..TemplatePropertyEdit::default()
    };
    let before = fs::read_to_string(work.join(NORA))?;
    engine.add_template_property(WORK, "Character", &edit)?;
    assert!(
        engine
            .add_template_property(WORK, "Character", &edit)
            .is_err()
    );
    assert_eq!(fs::read_to_string(work.join(NORA))?, before);
    let shown = TemplatePropertyEdit {
        help: Some("La que usa".to_owned()),
        shown_at_creation: Some(true),
        ..TemplatePropertyEdit::default()
    };
    engine.change_template_property(WORK, "Character", "barca", &shown)?;
    let all = engine.templates(WORK)?;
    let character = all.iter().find(|one| one.id == "Character").ok_or("none")?;
    let boat = character.properties.iter().find(|one| one.name == "Barca");
    let boat = boat.ok_or("none")?;
    assert!(boat.shown_at_creation);
    assert_eq!(boat.options, ["azul", "gris"]);
    Ok(())
}

#[test]
fn e142_who_knows_and_a_moment_keep_what_is_planned_and_understood() -> Test {
    let (_space, engine, _work) = tidewater()?;
    for (name, holds) in [("Cuándo pasa", "moment"), ("Quién se entera", "who-knows")] {
        let add = PropertyChange::Add {
            name: name.to_owned(),
            holds: holds.to_owned(),
        };
        change(&engine, NORA, add)?;
    }
    let mut when = said("el verano de la riada");
    when.understood = Some(MomentView {
        kind: "span".to_owned(),
        from: Some("2001-06".to_owned()),
        to: Some("2001-09".to_owned()),
        approximate: true,
    });
    let mut knows = said("not-yet");
    knows.who = Some(IRIS_PATH.to_owned());
    knows.believes = Some("que se perdieron".to_owned());
    knows.planned = Some(PlannedView {
        was: None,
        value: "suspects".to_owned(),
        within: Some(PART_1.to_owned()),
    });
    let put = |name: &str, value: &PropertyValueView| PropertyChange::Put {
        name: name.to_owned(),
        value: value.clone(),
    };
    change(&engine, NORA, put("Cuándo pasa", &when))?;
    let told = change(&engine, NORA, put("Quién se entera", &knows))?;
    assert_kept_values(&told, &when, &knows)?;
    // Other words for the moment do not keep what the old ones were understood as.
    let told = change(&engine, NORA, put("Cuándo pasa", &said("otro día")))?;
    let moment = told.properties.iter().find(|one| one.name == "Cuándo pasa");
    assert!(moment.ok_or("none")?.values[0].understood.is_none());
    Ok(())
}

fn assert_kept_values(
    told: &RootProperties,
    when: &PropertyValueView,
    knows: &PropertyValueView,
) -> Test {
    let value = |name: &str| {
        let found = told.properties.iter().find(|one| one.name == name);
        found.and_then(|one| one.values.first()).ok_or("none")
    };
    assert_eq!(value("Cuándo pasa")?.understood, when.understood);
    assert_eq!(value("Quién se entera")?.planned, knows.planned);
    assert_eq!(value("Quién se entera")?.believes, knows.believes);
    Ok(())
}

#[test]
fn e147_an_unknown_template_reads_as_blank_and_keeps_everything() -> Test {
    let (_space, engine, work) = tidewater()?;
    let source = "---\ntitle: El faro\nrumbo: norte\nx-vivarium-properties:\n  - name: Luz\n    holds: compass\n    values:\n      - value: blanca\n---\n\nAlto.\n";
    let id = "roots/places/faro.md";
    fs::write(work.join(id), source)?;
    let told = engine.root_properties(WORK, id)?;
    assert!(told.unknown_template && told.template.is_none());
    assert_eq!(told.properties[0].holds, "compass");
    let connect = PropertyChange::Connect {
        with: "./harbour.md".to_owned(),
        label: "junto a".to_owned(),
        since: None,
    };
    change(&engine, id, connect)?;
    let add = PropertyChange::Add {
        name: "Altura".to_owned(),
        holds: "text".to_owned(),
    };
    change(&engine, id, add)?;
    let after = fs::read_to_string(work.join(id))?;
    for line in source.lines() {
        assert!(after.contains(line), "{line} is gone:\n{after}");
    }
    assert!(!engine.root_properties(WORK, NORA)?.unknown_template);
    Ok(())
}

#[test]
fn e140_a_value_from_a_branch_that_is_gone_says_so() -> Test {
    let (_space, engine, _work) = tidewater()?;
    let mut lost = said("Se va");
    lost.since = Some("../../branches/no-such/part.md".to_owned());
    let put = PropertyChange::Put {
        name: "Papel".to_owned(),
        value: lost,
    };
    let told = change(&engine, NORA, put)?;
    let role = told.properties.iter().find(|one| one.name == "Papel");
    let values = &role.ok_or("none")?.values;
    assert_eq!(values.len(), 2);
    assert!(values[1].branch.as_ref().ok_or("none")?.gone);
    assert!(values[0].branch.is_none());
    Ok(())
}

#[test]
fn e146_a_change_to_the_templates_is_taken_back_byte_for_byte() -> Test {
    let (_space, engine, work) = tidewater()?;
    assert!(engine.undo_template_change(WORK).is_err());
    let before = fs::read(work.join(NORA))?;
    assert!(engine.delete_template(WORK, "Character")? > 0);
    assert_eq!(uses(&engine, "Character")?, None);
    engine.undo_template_change(WORK)?;
    assert_eq!(fs::read(work.join(NORA))?, before);
    assert!(uses(&engine, "Character")?.is_some_and(|used| used > 0));
    Ok(())
}

#[test]
fn e146_a_template_made_with_a_group_is_taken_back_whole() -> Test {
    let (_space, engine, work) = tidewater()?;
    let id = engine.create_template_in(WORK, "Barca", Some("Flota"), None)?;
    let all = engine.templates(WORK)?;
    let made = all.iter().find(|one| one.id == id).ok_or("none")?;
    assert_eq!((made.group.as_str(), made.icon.as_str()), ("Flota", "file"));
    assert_eq!((made.shipped, all.last()), (false, Some(made)));
    engine.undo_template_change(WORK)?;
    assert!(!work.join("templates/barca.md").exists());
    assert!(work.join("templates/character.md").exists());
    Ok(())
}

#[test]
fn a_renamed_template_leaves_its_first_name_free() -> Test {
    let (_space, engine, _work) = tidewater()?;
    let first = engine.create_template(WORK, "Barca", None)?;
    engine.rename_template_in(WORK, &first, "Navio", Some("Navios"))?;
    assert!(engine.rename_template(WORK, &first, "Personaje").is_err());
    let second = engine.create_template(WORK, "Barca", None)?;
    assert_ne!(first, second);
    Ok(())
}

#[test]
fn e144_another_tree_starts_with_the_species_templates_and_a_copy_is_loose() -> Test {
    let (_space, engine, work) = tidewater()?;
    let other = work.with_file_name("otra");
    fs::create_dir_all(&other)?;
    fs::copy(work.join("index.md"), other.join("index.md"))?;
    engine.remove_template_property(WORK, "Character", "Cómo habla")?;
    let theirs = engine.templates("otra")?;
    assert!(
        theirs
            .iter()
            .any(|one| one.id == "Character" && !one.changed)
    );
    Ok(())
}

#[test]
fn a_copy_in_another_tree_is_renamed_on_its_own() -> Test {
    let (_space, engine, work) = tidewater()?;
    let other = work.with_file_name("otra");
    fs::create_dir_all(&other)?;
    fs::copy(work.join("index.md"), other.join("index.md"))?;
    let id = engine.create_template(WORK, "Barca", None)?;
    engine.copy_template(WORK, &id, "otra")?;
    assert!(other.join("templates/barca.md").exists());
    assert!(engine.copy_template(WORK, &id, "otra").is_err());
    engine.rename_template("otra", &id, "Bote")?;
    let ours = engine.templates(WORK)?;
    assert!(ours.iter().any(|one| one.id == id && one.title == "Barca"));
    Ok(())
}

#[test]
fn e145_the_preview_counts_the_roots_that_have_it_written_and_writes_nothing() -> Test {
    let (_space, engine, work) = tidewater()?;
    let before = fs::read(work.join(NORA))?;
    let preview = engine.preview_template_holds(WORK, "Character", "Papel", "root")?;
    assert_eq!((preview.roots, preview.kept, preview.linked), (1, 1, 0));
    assert_eq!(fs::read(work.join(NORA))?, before);
    Ok(())
}

#[test]
fn templates_and_species_are_kept_in_the_versions() -> Test {
    let (space, engine, _work) = tidewater()?;
    let id = engine.create_template(WORK, "Barca", None)?;
    for (from, to) in [(id.as_str(), "Barcas"), (id.as_str(), "Barca")] {
        engine.rename_template(WORK, from, to)?;
    }
    let kept = std::process::Command::new("git")
        .arg("-C")
        .arg(space.path())
        .args(["log", "--all", "--name-only", "--format="])
        .output()?;
    let kept = String::from_utf8(kept.stdout)?;
    assert!(kept.contains("tidewater/templates/barca.md"), "{kept}");
    Ok(())
}

const IRIS: &str = "roots/characters/iris-calloway.md";
const THEO: &str = "roots/characters/theo.md";

/// A character file with the properties given, each with a value and since when it holds.
fn with_properties(work: &std::path::Path, root: &str, names: &[&str]) -> Test {
    let mut front = String::from("---\ntype: Character\ntitle: Alguien\nx-vivarium-properties:\n");
    for name in names {
        front.push_str(&format!(
            "  - name: {name}\n    holds: text\n    values:\n      - value: corto\n        since: branches/x.md\n"
        ));
    }
    front.push_str("---\n\nSu texto.\n");
    fs::write(work.join(root), front)?;
    Ok(())
}

fn renaming(name: &str) -> TemplatePropertyEdit {
    TemplatePropertyEdit {
        name: Some(name.to_owned()),
        ..Default::default()
    }
}

#[test]
fn p26_a_renamed_property_reaches_the_roots_that_have_it_with_all_it_says() -> Test {
    let (_space, engine, work) = tidewater()?;
    with_properties(&work, NORA, &["Edad", "Cómo habla", "Papel"])?;
    let before = fs::read_to_string(work.join(NORA))?;
    let changed =
        engine.change_template_property(WORK, "Character", "Cómo habla", &renaming("Voz"))?;
    assert_eq!(changed, 1);
    let after = fs::read_to_string(work.join(NORA))?;
    assert_eq!(after, before.replace("name: Cómo habla", "name: Voz"));
    Ok(())
}

/// The bytes of the files, as they are now.
fn bytes(work: &std::path::Path, roots: &[&str]) -> std::io::Result<Vec<Vec<u8>>> {
    roots.iter().map(|root| fs::read(work.join(root))).collect()
}

#[test]
fn p26_a_root_that_renamed_it_or_has_the_new_name_is_left_as_it_is() -> Test {
    let (_space, engine, work) = tidewater()?;
    with_properties(&work, NORA, &["Su voz"])?;
    with_properties(&work, IRIS, &["Cómo habla", "Voz"])?;
    with_properties(&work, THEO, &["Cómo habla"])?;
    let left = bytes(&work, &[NORA, IRIS])?;
    let changed =
        engine.change_template_property(WORK, "Character", "Cómo habla", &renaming("Voz"))?;
    assert_eq!(changed, 1);
    assert_eq!(bytes(&work, &[NORA, IRIS])?, left);
    assert!(fs::read_to_string(work.join(THEO))?.contains("name: Voz"));
    Ok(())
}

/// Whether some version of the space says it was kept before a change to the templates.
fn kept_first(space: &std::path::Path) -> std::io::Result<bool> {
    let kept = std::process::Command::new("git")
        .args(["log", "--all", "--format=%s"])
        .current_dir(space)
        .output()?;
    Ok(String::from_utf8_lossy(&kept.stdout).contains("Antes de cambiar las plantillas"))
}

#[test]
fn p26_a_renamed_property_keeps_a_version_first_and_is_undone_in_one_go() -> Test {
    let (space, engine, work) = tidewater()?;
    with_properties(&work, NORA, &["Cómo habla"])?;
    with_properties(&work, IRIS, &["Cómo habla"])?;
    let held = bytes(&work, &[NORA, IRIS])?;
    engine.change_template_property(WORK, "Character", "Cómo habla", &renaming("Voz"))?;
    assert!(kept_first(space.path())?);
    engine.undo_template_change(WORK)?;
    assert_eq!(bytes(&work, &[NORA, IRIS])?, held);
    Ok(())
}

#[test]
fn p26_arco_and_motivo_stay_the_authors_own_where_a_root_is_of_them() -> Test {
    let (_space, engine, work) = tidewater()?;
    let fresh = engine.templates(WORK)?;
    let ids: Vec<&str> = fresh.iter().map(|one| one.id.as_str()).collect();
    assert_eq!(
        ids,
        [
            "Character",
            "Place",
            "Object",
            "Relationship",
            "Secret",
            "Event",
            "Thread",
            "Group",
            "Reference"
        ]
    );
    for (kind, folder) in [("Arc", "arcs"), ("Motif", "motifs")] {
        fs::create_dir_all(work.join("roots").join(folder))?;
        fs::write(
            work.join(format!("roots/{folder}/marea.md")),
            format!("---\ntype: {kind}\ntitle: La marea\n---\n"),
        )?;
    }
    let given = engine.templates(WORK)?;
    let own: Vec<(&str, bool, usize)> = given
        .iter()
        .filter(|one| !one.shipped)
        .map(|one| (one.title.as_str(), one.shipped, one.properties.len()))
        .collect();
    assert_eq!(own, [("Arco", false, 2), ("Motivo", false, 2)]);
    engine.create_template(WORK, "Barca", None)?;
    assert!(work.join("templates/arc.md").exists() && work.join("templates/motif.md").exists());
    Ok(())
}

#[test]
fn a_root_written_from_outside_during_a_change_of_templates_is_not_written_over() -> Test {
    let (_space, engine, work) = tidewater()?;
    with_properties(&work, NORA, &["Cómo habla"])?;
    with_properties(&work, IRIS, &["Cómo habla"])?;
    let iris = fs::read(work.join(IRIS))?;
    let outside = "---\ntype: Character\ntitle: Nora\n---\n\nEscrito desde fuera.\n";
    let changed = engine.change_templates(WORK, |held| {
        let changes = held.renaming("Character", "Cómo habla", "Voz");
        fs::write(work.join(NORA), outside)?;
        Ok(changes)
    });
    assert!(changed.is_err(), "the change says it could not be made");
    assert_eq!(fs::read_to_string(work.join(NORA))?, outside);
    assert_eq!(fs::read(work.join(IRIS))?, iris);
    assert!(!work.join("templates").exists());
    Ok(())
}

#[test]
fn p26_a_root_that_cannot_be_written_leaves_the_template_and_every_root_as_they_were() -> Test {
    use std::os::unix::fs::PermissionsExt;
    let (_space, engine, work) = tidewater()?;
    let locked = "roots/zz/theo.md";
    fs::create_dir_all(work.join("roots/zz"))?;
    with_properties(&work, NORA, &["Cómo habla"])?;
    with_properties(&work, locked, &["Cómo habla"])?;
    let held = bytes(&work, &[NORA, locked])?;
    fs::set_permissions(work.join("roots/zz"), fs::Permissions::from_mode(0o555))?;
    let changed =
        engine.change_template_property(WORK, "Character", "Cómo habla", &renaming("Voz"));
    fs::set_permissions(work.join("roots/zz"), fs::Permissions::from_mode(0o755))?;
    assert!(changed.is_err());
    assert_eq!(bytes(&work, &[NORA, locked])?, held);
    assert!(!work.join("templates").exists(), "no template was given");
    assert!(uses(&engine, "Character")?.is_some_and(|used| used > 0));
    Ok(())
}

/// Gives Nora a property and renames it in the template: what her file held before and after.
fn nora_renamed(
    engine: &Engine,
    work: &Path,
) -> Result<(Vec<u8>, Vec<u8>), Box<dyn std::error::Error>> {
    with_properties(work, NORA, &["Cómo habla"])?;
    let before = fs::read(work.join(NORA))?;
    engine.change_template_property(WORK, "Character", "Cómo habla", &renaming("Voz"))?;
    Ok((before, fs::read(work.join(NORA))?))
}

#[test]
fn a_refused_undo_of_a_change_of_templates_can_be_asked_again() -> Test {
    let (_space, engine, work) = tidewater()?;
    let (before, changed) = nora_renamed(&engine, &work)?;
    fs::write(work.join(NORA), "Escrito desde fuera.\n")?;
    assert!(engine.undo_template_change(WORK).is_err());
    assert_eq!(
        fs::read_to_string(work.join(NORA))?,
        "Escrito desde fuera.\n"
    );
    fs::write(work.join(NORA), changed)?;
    engine.undo_template_change(WORK)?;
    assert_eq!(fs::read(work.join(NORA))?, before);
    Ok(())
}
