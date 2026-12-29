//! A root's page and the templates over the bridge (E147, E148, E70): an invented space with a root of each kind, converted to the
//! new format and not, read as the desktop reads it and written only through the engine.

use std::fs;
use std::path::Path;

use serde_json::{Value, json};
use vivarium_mobile::{Reviewed, Space};

type Tested = Result<(), Box<dyn std::error::Error>>;

const WORK: &str = "tidewater";
const NORA: &str = "roots/characters/nora.md";
const IRIS: &str = "roots/characters/iris.md";
const ODD: &str = "roots/characters/lena.md";
const BLANK: &str = "roots/root/la-campana.md";
const CONVERTED: &str = "roots/objects/el-farol.md";
const PART: &str = "branches/ep1-first-tide/ch-01-nora/part-1.md";

const ODD_FILE: &str = "---\ntype: Faro\ntitle: Lena\nx-otra-cosa: se queda\nx-vivarium-properties:\n  - name: Rumbo\n    holds: compass\n    values:\n      - value: norte\n---\n\nTexto de Lena.\n";
const BLANK_FILE: &str = "---\ntype: Root\ntitle: La campana\n---\n\nSuena al anochecer.\n";
const CONVERTED_FILE: &str = "---\ntype: Object\ntitle: El farol\nx-vivarium-properties:\n  - name: Cómo es\n    holds: text\n    values:\n      - value: verde\n---\n";

fn copy(from: &Path, to: &Path) -> std::io::Result<()> {
    fs::create_dir_all(to)?;
    for entry in fs::read_dir(from)? {
        let entry = entry?;
        let target = to.join(entry.file_name());
        if entry.file_type()?.is_dir() {
            copy(&entry.path(), &target)?;
        } else {
            fs::copy(entry.path(), target)?;
        }
    }
    Ok(())
}

fn open() -> Result<(tempfile::TempDir, Space), Box<dyn std::error::Error>> {
    let dir = tempfile::tempdir()?;
    copy(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("../../fixtures/mobile-space"),
        dir.path(),
    )?;
    let work = dir.path().join(WORK);
    fs::create_dir_all(work.join("roots/root"))?;
    fs::write(work.join(ODD), ODD_FILE)?;
    fs::write(work.join(BLANK), BLANK_FILE)?;
    fs::write(work.join(CONVERTED), CONVERTED_FILE)?;
    let space = Space::open(dir.path().to_string_lossy().into_owned())?;
    Ok((dir, space))
}

fn parsed(text: &str) -> Result<Value, serde_json::Error> {
    serde_json::from_str(text)
}

fn done(reviewed: Reviewed) -> Result<Value, Box<dyn std::error::Error>> {
    match reviewed {
        Reviewed::Done { json } => Ok(parsed(&json)?),
        other => Err(format!("{other:?}").into()),
    }
}

fn told(space: &Space, root: &str) -> Result<Value, Box<dyn std::error::Error>> {
    Ok(parsed(
        &space.root_properties(WORK.to_owned(), root.to_owned())?,
    )?)
}

fn change(
    space: &Space,
    root: &str,
    base: &Value,
    change: &Value,
) -> Result<Reviewed, Box<dyn std::error::Error>> {
    Ok(space.change_root_property(
        WORK.to_owned(),
        root.to_owned(),
        base["revision"].as_str().ok_or("no revision")?.to_owned(),
        change.to_string(),
    )?)
}

fn value(words: &str, since: Option<&str>) -> Value {
    json!({ "words": [words], "since": since, "source": null, "of": null, "who": null })
}

fn file(dir: &tempfile::TempDir, root: &str) -> Result<String, std::io::Error> {
    fs::read_to_string(dir.path().join(WORK).join(root))
}

#[test]
fn e147_a_root_of_an_unknown_template_reads_blank_and_keeps_what_is_not_understood() -> Tested {
    let (dir, space) = open()?;
    let odd = told(&space, ODD)?;
    assert_eq!(odd["unknownTemplate"], true);
    assert_eq!(odd["properties"][0]["holds"], "compass");
    assert_eq!(file(&dir, ODD)?, ODD_FILE, "reading converts nothing");
    let added = json!({ "kind": "add", "name": "Coche", "holds": "text" });
    done(change(&space, ODD, &odd, &added)?)?;
    let after = file(&dir, ODD)?;
    for kept in [
        "x-otra-cosa: se queda",
        "holds: compass",
        "value: norte",
        "Texto de Lena.",
    ] {
        assert!(after.contains(kept), "{after}");
    }
    let chosen =
        done(space.change_root_template(WORK.to_owned(), ODD.to_owned(), "Character".to_owned()))?;
    assert_eq!(chosen, Value::Null);
    assert_eq!(told(&space, ODD)?["unknownTemplate"], false);
    Ok(())
}

#[test]
fn e148_every_kind_of_root_says_its_properties_without_converting_any() -> Tested {
    let (dir, space) = open()?;
    let before = file(&dir, NORA)?;
    for root in [
        NORA,
        BLANK,
        CONVERTED,
        "roots/places/el-faro.md",
        "roots/secrets/quien-escribio-las-cartas.md",
        "roots/relationships/nora-e-iris.md",
        "roots/threads/las-cartas.md",
        "roots/events/la-llegada.md",
    ] {
        told(&space, root)?;
        parsed(&space.root_page(WORK.to_owned(), root.to_owned())?)?;
    }
    assert!(
        told(&space, NORA)?["properties"]
            .as_array()
            .is_some_and(|all| !all.is_empty())
    );
    assert_eq!(file(&dir, NORA)?, before);
    Ok(())
}

fn text_of(value: &Value) -> Result<String, &'static str> {
    value.as_str().map(str::to_owned).ok_or("no text")
}

/// Describes the root, takes a property out and puts it back.
fn taken_out_and_back(space: &Space, revision: &Value) -> Tested {
    let line = done(space.describe_root(
        WORK.to_owned(),
        CONVERTED.to_owned(),
        text_of(revision)?,
        "La luz del porche".to_owned(),
    ))?;
    let removed = done(space.remove_root_property(
        WORK.to_owned(),
        CONVERTED.to_owned(),
        text_of(&line)?,
        "Cómo es".to_owned(),
    ))?;
    done(space.undo_root_removal(WORK.to_owned(), text_of(&removed["undo"])?))?;
    Ok(())
}

#[test]
fn e148_a_value_changes_from_a_part_on_and_a_moved_file_is_stale_and_untouched() -> Tested {
    let (dir, space) = open()?;
    let start = told(&space, CONVERTED)?;
    let since = format!("../../{PART}");
    let put = json!({ "kind": "put", "name": "Cómo es", "value": value("azul", Some(&since)) });
    let after = done(change(&space, CONVERTED, &start, &put)?)?;
    let values = after["properties"][0]["values"].as_array().map(Vec::len);
    assert_eq!(values, Some(2));
    let written = file(&dir, CONVERTED)?;
    let stale = change(&space, CONVERTED, &start, &put)?;
    assert!(matches!(stale, Reviewed::Stale), "{stale:?}");
    assert_eq!(file(&dir, CONVERTED)?, written);
    taken_out_and_back(&space, &after["revision"])?;
    assert!(file(&dir, CONVERTED)?.contains("value: azul"));
    Ok(())
}

fn template(space: &Space, id: &str) -> Result<Value, Box<dyn std::error::Error>> {
    let all = parsed(&space.templates(WORK.to_owned())?)?;
    let found = all
        .as_array()
        .ok_or("no templates")?
        .iter()
        .find(|one| one["id"] == id)
        .cloned();
    Ok(found.ok_or("no such template")?)
}

fn named_species(space: &Space) -> Tested {
    text_of(&parsed(&space.species(WORK.to_owned())?)?["title"])?;
    Ok(())
}

/// Makes «Sospechoso» from a character's template and returns its id.
fn made_template(space: &Space) -> Result<String, Box<dyn std::error::Error>> {
    let made = done(space.create_template(
        WORK.to_owned(),
        "Sospechoso".to_owned(),
        Some("Sospechosos".to_owned()),
        Some("Character".to_owned()),
    ))?;
    Ok(text_of(&made)?)
}

/// Shows what changing what it holds would do, and does it.
fn holds_changed(space: &Space, id: &str) -> Tested {
    let (work, id, name) = (|| WORK.to_owned(), id.to_owned(), || "Coartada".to_owned());
    let seen = space.preview_template_holds(work(), id.clone(), name(), "root".to_owned())?;
    parsed(&seen)?;
    done(space.change_template_holds(work(), id, name(), "list".to_owned()))?;
    Ok(())
}

/// Adds a property to the template, changes it, moves it, changes what it holds and takes it out.
fn property_life(space: &Space, id: &str) -> Tested {
    let (work, id, name) = (|| WORK.to_owned(), id.to_owned(), || "Coartada".to_owned());
    let new = json!({ "name": "Coartada", "holds": "text", "shownAtCreation": true });
    done(space.add_template_property(work(), id.clone(), new.to_string())?)?;
    let help = json!({ "help": "Dónde estaba" }).to_string();
    done(space.change_template_property(work(), id.clone(), name(), help)?)?;
    let order = json!([{ "name": "Coartada", "shownAtCreation": false }]).to_string();
    done(space.arrange_template(work(), id.clone(), order)?)?;
    holds_changed(space, &id)?;
    done(space.remove_template_property(work(), id, name()))?;
    Ok(())
}

/// Renames it, deletes it and takes the deletion back.
fn deleted_and_back(space: &Space, id: &str) -> Tested {
    let (work, id) = (|| WORK.to_owned(), id.to_owned());
    done(space.rename_template(work(), id.clone(), "Testigo".to_owned(), None))?;
    assert_eq!(template(space, &id)?["title"], "Testigo");
    done(space.delete_template(work(), id.clone()))?;
    assert!(template(space, &id).is_err());
    done(space.undo_template_change(work()))?;
    assert_eq!(template(space, &id)?["title"], "Testigo");
    Ok(())
}

/// Nora keeps what she says under the other template.
fn keeps_what_is_written(space: &Space, id: &str) -> Tested {
    let gains = space.preview_root_template(WORK.to_owned(), NORA.to_owned(), id.to_owned())?;
    let kept = parsed(&gains)?;
    assert!(kept["keeps"].as_array().is_some_and(|all| !all.is_empty()));
    Ok(())
}

/// Renames the character's template and goes back to the species' one.
fn back_to_the_species(space: &Space) -> Tested {
    let work = || WORK.to_owned();
    done(space.rename_template(work(), "Character".to_owned(), "Gente".to_owned(), None))?;
    done(space.reset_template(work(), "Character".to_owned()))?;
    assert_eq!(template(space, "Character")?["title"], "Personaje");
    Ok(())
}

#[test]
fn e148_templates_are_made_edited_and_taken_back_as_on_the_mac() -> Tested {
    let (dir, space) = open()?;
    let work = || WORK.to_owned();
    named_species(&space)?;
    let id = made_template(&space)?;
    property_life(&space, &id)?;
    deleted_and_back(&space, &id)?;
    keeps_what_is_written(&space, &id)?;
    back_to_the_species(&space)?;
    done(space.copy_template(work(), id, "cuentos-de-casa".to_owned()))?;
    let copied = dir.path().join("cuentos-de-casa/templates/sospechoso.md");
    assert!(copied.exists());
    Ok(())
}

/// A field of Nora's that already says something.
fn written_field(space: &Space) -> Result<Value, Box<dyn std::error::Error>> {
    let target = parsed(&space.addition_target(WORK.to_owned(), NORA.to_owned())?)?;
    let found = target["fields"]
        .as_array()
        .ok_or("no fields")?
        .iter()
        .find(|field| field["value"].is_string())
        .cloned();
    Ok(found.ok_or("nothing written")?)
}

#[test]
fn e70_a_root_that_says_something_else_can_change_from_a_part_on() -> Tested {
    let (dir, space) = open()?;
    let source = json!({ "document": PART, "words": "Nora lleva el pelo corto", "blockId": null,
        "fromAi": false, "title": null });
    let taken = written_field(&space)?;
    let request = |resolution: Value| {
        json!({ "source": source, "rootId": NORA,
            "keep": { "kind": "field", "key": taken["key"] }, "text": "Pelo corto",
            "resolution": resolution })
        .to_string()
    };
    let asked = parsed(&space.add_to_root(WORK.to_owned(), request(Value::Null))?)?;
    assert_eq!(asked["kind"], "conflict");
    assert!(asked["since"].is_string(), "{asked}");
    let kept = parsed(&space.add_to_root(WORK.to_owned(), request(json!("since")))?)?;
    assert_eq!(kept["kind"], "added");
    let written = file(&dir, NORA)?;
    assert!(written.contains("Pelo corto"), "{written}");
    let said = text_of(&taken["value"])?;
    assert!(written.contains(&said), "the value before stays: {written}");
    Ok(())
}

/// The secret with a «Quién lo sabe» property, and its name.
fn who_knows(space: &Space, secret: &str) -> Result<(Value, String), Box<dyn std::error::Error>> {
    let found = |at: &Value| {
        let all = at["properties"].as_array()?;
        let one = all.iter().find(|one| one["holds"] == "who-knows")?;
        one["name"].as_str().map(str::to_owned)
    };
    let start = told(space, secret)?;
    if let Some(name) = found(&start) {
        return Ok((start, name));
    }
    let knows = json!({ "kind": "add", "name": "Quién lo sabe", "holds": "who-knows" });
    let added = done(change(space, secret, &start, &knows)?)?;
    let name = found(&added).ok_or("no property")?;
    Ok((added, name))
}

#[test]
fn e148_who_knows_goes_through_the_engines_one_function() -> Tested {
    let (dir, space) = open()?;
    let secret = "roots/secrets/quien-escribio-las-cartas.md";
    let (at, name) = who_knows(&space, secret)?;
    let planned = json!({ "words": ["not-yet"], "since": null, "source": null, "of": null,
        "who": "../characters/iris.md",
        "planned": { "value": "knows", "within": format!("../../{PART}") } });
    let put = json!({ "kind": "put", "name": name, "value": planned });
    done(change(&space, secret, &at, &put)?)?;
    let set = |state: &str| {
        let reached = json!({ "kind": "reached", "who": IRIS, "know": state, "part": PART,
            "quote": null, "property": name });
        space.change_discovery(WORK.to_owned(), secret.to_owned(), reached.to_string())
    };
    set("suspects")?;
    let suspected = file(&dir, secret)?;
    assert!(suspected.contains("planned:"), "suspecting keeps it");
    set("knows")?;
    let known = file(&dir, secret)?;
    assert!(!known.contains("planned:"), "knowing takes it away");
    Ok(())
}

#[test]
fn the_free_text_is_saved_only_over_the_file_it_was_read_in() -> Tested {
    let (dir, space) = open()?;
    let read = parsed(&space.root(WORK.to_owned(), BLANK.to_owned())?)?;
    let base = read["revision"].as_str().ok_or("no revision")?.to_owned();
    let mut blocks = read["blocks"].clone();
    blocks[0]["runs"][0]["text"] = json!("Calla al amanecer.");
    let save = |base: String| {
        space.save_root_text(WORK.to_owned(), BLANK.to_owned(), base, blocks.to_string())
    };
    done(save(base.clone())?)?;
    let file = dir.path().join(WORK).join(BLANK);
    let written = fs::read_to_string(&file)?;
    assert!(written.contains("Calla al amanecer."));
    assert!(written.starts_with("---\ntype: Root\ntitle: La campana\n"));
    assert!(matches!(save(base)?, Reviewed::Stale));
    assert_eq!(fs::read_to_string(&file)?, written);
    Ok(())
}

#[test]
fn a_new_group_is_a_folder_of_its_type() -> Tested {
    let (dir, space) = open()?;
    space.create_root_group(WORK.to_owned(), "Character".to_owned(), "Faro".to_owned())?;
    assert!(dir.path().join(WORK).join("roots/characters/faro").is_dir());
    Ok(())
}
