//! The bridge reads what the Cuaderno and the pages of Tú show, from the invented fixture space, and makes the few writes those pages
//! make through the engine's store.

use std::fs;
use std::path::Path;

use serde_json::Value;
use vivarium_mobile::{Space, pin_clock};

type Tested = Result<(), Box<dyn std::error::Error>>;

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

fn opened() -> Result<(tempfile::TempDir, Space), Box<dyn std::error::Error>> {
    let dir = tempfile::tempdir()?;
    copy(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("../../fixtures/mobile-space"),
        dir.path(),
    )?;
    let space = Space::open(dir.path().to_string_lossy().into_owned())?;
    // Every test of this file is on 15 December 2026 at 09:41, one hour east.
    pin_clock(Some(1_797_324_060), 3_600);
    Ok((dir, space))
}

fn json(text: &str) -> Result<Value, serde_json::Error> {
    serde_json::from_str(text)
}

#[test]
fn it_reads_the_notebook_and_where_a_decision_is_still_told() -> Tested {
    let (_dir, space) = opened()?;
    let book = json(&space.notebook("tidewater".to_owned())?)?;
    let decisions = book["sections"]
        .as_array()
        .and_then(|sections| {
            sections
                .iter()
                .find(|section| section["kind"] == "decision")
        })
        .and_then(|section| section["entries"].as_array())
        .ok_or("no decisions")?;
    assert_eq!(decisions.len(), 5);
    let retired = json(&space.retired_everywhere("tidewater".to_owned())?)?;
    assert_eq!(retired.as_array().map(Vec::len), Some(1));
    assert_eq!(
        retired[0]["hits"][0]["phrase"],
        "Nora sabía que Marta se había ido"
    );
    Ok(())
}

#[test]
fn it_starts_a_decision_as_a_file_of_the_notebook() -> Tested {
    let (dir, space) = opened()?;
    let entry =
        json(&space.create_decision("tidewater".to_owned(), "Iris no sube al faro".to_owned())?)?;
    let id = entry["id"].as_str().ok_or("no id")?;
    assert!(id.starts_with("notebook/"), "{id}");
    assert!(dir.path().join("tidewater").join(id).is_file());
    Ok(())
}

#[test]
fn it_reads_the_calendar_and_the_words_of_a_part() -> Tested {
    let (_dir, space) = opened()?;
    let calendar = json(&space.work_calendar("tidewater".to_owned())?)?;
    let planned: Vec<&Value> = calendar["entries"]
        .as_array()
        .ok_or("no entries")?
        .iter()
        .filter(|entry| entry["status"] == "draft")
        .collect();
    assert_eq!(planned.len(), 6);
    assert_eq!(planned[0]["date"], "2026-12-15");
    let empty = space.part_words(
        "tidewater".to_owned(),
        "branches/ep3-harvest-festival/ch-06-nora/part-1.md".to_owned(),
    )?;
    assert_eq!(empty, 0);
    Ok(())
}

#[test]
fn it_reads_where_we_are_on_the_authors_own_clock() -> Tested {
    let (_dir, space) = opened()?;
    let view = json(&space.where_we_are_view("tidewater".to_owned())?)?;
    assert_eq!(view["today"]["date"], "2026-12-15");
    assert_eq!(view["plan"]["perDay"], 1);
    assert_eq!(view["plan"]["until"]["day"], 20);
    Ok(())
}

#[test]
fn it_counts_the_mentions_and_finds_what_asks_for_a_fix() -> Tested {
    let (_dir, space) = opened()?;
    let metrics = json(&space.work_metrics("tidewater".to_owned())?)?;
    let nora = metrics["roots"]
        .as_array()
        .and_then(|roots| roots.iter().find(|root| root["name"] == "Nora"))
        .ok_or("no Nora")?;
    assert!(nora["count"].as_u64().unwrap_or(0) > 10);
    let health = json(&space.project_health("tidewater".to_owned())?)?;
    let kinds: Vec<&str> = health
        .as_array()
        .ok_or("no findings")?
        .iter()
        .filter_map(|finding| finding["kind"].as_str())
        .collect();
    assert!(kinds.contains(&"repeatedAlias"), "{kinds:?}");
    // The index is read once a work is opened: a fresh copy is never reported as stale.
    assert!(!kinds.contains(&"indexStale"), "{kinds:?}");
    Ok(())
}

#[test]
fn it_puts_a_repeated_alias_right_by_keeping_it_in_one_root() -> Tested {
    let (dir, space) = opened()?;
    space.resolve_alias(
        "tidewater".to_owned(),
        "el muelle".to_owned(),
        "roots/places/la-lonja.md".to_owned(),
    )?;
    let kept = fs::read_to_string(dir.path().join("tidewater/roots/places/la-lonja.md"))?;
    let dropped = fs::read_to_string(dir.path().join("tidewater/roots/places/el-embarcadero.md"))?;
    assert!(kept.contains("el muelle"));
    assert!(!dropped.contains("el muelle"));
    let health = json(&space.project_health("tidewater".to_owned())?)?;
    assert!(
        health
            .as_array()
            .ok_or("no findings")?
            .iter()
            .all(|finding| finding["kind"] != "repeatedAlias")
    );
    Ok(())
}

#[test]
fn it_reads_the_voice_and_writes_it_by_hand_through_the_store() -> Tested {
    let (dir, space) = opened()?;
    let voice = json(&space.voice()?)?;
    assert_eq!(voice["polish"], false);
    assert_eq!(
        voice["kinds"][0]["traits"].as_array().map(Vec::len),
        Some(3)
    );
    space.edit_voice(
        false,
        "**Frases breves.** Casi siempre.".to_owned(),
        "narrative".to_owned(),
    )?;
    let after = json(&space.voice()?)?;
    assert_eq!(
        after["kinds"][0]["traits"],
        serde_json::json!(["**Frases breves.** Casi siempre."])
    );
    assert!(
        fs::read_to_string(dir.path().join("voice/current/narrative.md"))?
            .contains("Frases breves")
    );
    Ok(())
}

/// E77: «Quiero cambiarlo» keeps the trait in the current voice, shows it in La distancia and notes it in the Registro.
#[test]
fn it_changes_a_trait_and_remembers_what_is_not_her() -> Tested {
    let (dir, space) = opened()?;
    let voice = json(&space.voice()?)?;
    let trait_ = &voice["kinds"][0]["items"][0];
    let at = serde_json::json!({"index": 0, "stamp": trait_["stamp"]});
    let after = json(&space.change_voice(
        "narrative".to_owned(),
        serde_json::json!({"type": "markTrait", "at": at, "change": true}).to_string(),
    )?)?;
    assert_eq!(after["kinds"][0]["items"][0]["change"], true);
    assert!(after["log"].as_array().is_some_and(|log| !log.is_empty()));
    assert!(dir.path().join(".vivarium/voice.json").exists());
    Ok(())
}

#[test]
fn it_searches_her_parts_and_the_versions_of_a_trait_for_tu_voz() -> Tested {
    let (_dir, space) = opened()?;
    let voice = json(&space.voice()?)?;
    let name = voice["kinds"][0]["items"][0]["name"]
        .as_str()
        .ok_or("no name")?
        .to_owned();
    space.voice_history("narrative".to_owned(), name)?;
    let found = json(&space.voice_sentences("barca".to_owned())?)?;
    assert!(found.as_array().is_some_and(|found| !found.is_empty()));
    space.decline_voice("Explica de más.".to_owned())?;
    Ok(())
}
