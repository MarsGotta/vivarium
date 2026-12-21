//! The spelling the phone offers has the desktop's shape and follows the author's own dictionary and ignored words. The system's
//! checker itself (`UITextChecker`) only exists on iOS; here a dictionary stands in for it, the same fixed dictionary the desktop's
//! journeys use, and the call on the device is recorded by the simulator proof (`mobile/src/e2e/spelling-proof.ts`).

use std::cell::Cell;
use std::fs;
use std::path::Path;

use serde_json::{Value, json};
use vivarium_engine::{SpellingCheck, SpellingParagraph, fixed_misspellings};

use super::{Ranges, check_with, spanish};
use crate::{Reviewed, Space};

type Tested = Result<(), Box<dyn std::error::Error>>;

const WORK: &str = "tidewater";
/// What the stand-in checker knows: every other word is marked.
const DICTIONARY: &str =
    "Nora subió la cuesta con el farol y una vieja tristeza ¿Sigues Ris miró con";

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
    Ok((dir, space))
}

fn paragraph(id: &str, text: &str) -> SpellingParagraph {
    SpellingParagraph {
        id: id.to_owned(),
        text: text.to_owned(),
    }
}

fn stand_in(texts: &[&str]) -> Result<Ranges, vivarium_engine::EngineError> {
    Ok(texts
        .iter()
        .map(|text| fixed_misspellings(text, DICTIONARY))
        .collect())
}

fn check(
    space: &Space,
    paragraphs: &[SpellingParagraph],
) -> Result<Value, Box<dyn std::error::Error>> {
    let context = space.engine.spelling_context(Some(WORK))?;
    let checked: SpellingCheck = check_with(&context, paragraphs, stand_in)?;
    Ok(serde_json::to_value(checked)?)
}

fn done(reviewed: Reviewed) -> Result<Value, String> {
    match reviewed {
        Reviewed::Done { json } => serde_json::from_str(&json).map_err(|error| error.to_string()),
        Reviewed::Stale => Err("stale".to_owned()),
        Reviewed::Failed { detail } => Err(detail),
    }
}

fn marked(checked: &Value, id: &str) -> Vec<String> {
    checked["results"]
        .as_array()
        .into_iter()
        .flatten()
        .filter(|result| result["id"] == id)
        .flat_map(|result| result["ranges"].as_array().cloned().unwrap_or_default())
        .filter_map(|range| range["word"].as_str().map(str::to_owned))
        .collect()
}

#[test]
fn the_result_has_the_desktops_shape_in_utf16_units() -> Tested {
    let (_dir, space) = opened()?;
    // The emoji takes two UTF-16 units: the ranges are in the units the editor counts in.
    let text = "¿Sigues 😀 con la tristesa vieja?";
    let checked = check(&space, &[paragraph("p1", text)])?;
    assert_eq!(checked["enabled"], json!(true));
    assert!(
        checked["context"]
            .as_str()
            .is_some_and(|hash| !hash.is_empty())
    );
    assert_eq!(checked["results"][0]["id"], json!("p1"));
    let units: Vec<u16> = text.encode_utf16().collect();
    let ranges = checked["results"][0]["ranges"]
        .as_array()
        .cloned()
        .unwrap_or_default();
    assert_eq!(ranges.len(), 1);
    let (start, end) = (
        ranges[0]["start"].as_u64().unwrap_or(0) as usize,
        ranges[0]["end"].as_u64().unwrap_or(0) as usize,
    );
    assert_eq!(String::from_utf16(&units[start..end])?, "tristesa");
    assert_eq!(ranges[0]["word"], json!("tristesa"));
    assert_eq!(start, "¿Sigues 😀 con la ".encode_utf16().count());
    Ok(())
}

#[test]
fn the_names_of_the_roots_are_not_marked() -> Tested {
    let (_dir, space) = opened()?;
    // «Tomás» is a root of the work and the stand-in does not know it: the engine drops it, and keeps the real slip.
    let checked = check(&space, &[paragraph("p1", "Tomás miró la tristesa")])?;
    assert_eq!(marked(&checked, "p1"), ["tristesa"]);
    Ok(())
}

#[test]
fn a_word_added_to_her_dictionary_is_no_longer_marked_and_the_context_changes() -> Tested {
    let (dir, space) = opened()?;
    let text = [paragraph("p1", "Una tristesa y una vieja tormneta")];
    let before = check(&space, &text)?;
    assert_eq!(marked(&before, "p1"), ["tristesa", "tormneta"]);

    let settings = done(space.spelling_settings(Some(
        json!({ "kind": "add", "word": "tormneta" }).to_string(),
    ))?)?;
    assert_eq!(settings["words"], json!(["tormneta"]));
    let after = check(&space, &text)?;
    assert_eq!(marked(&after, "p1"), ["tristesa"]);
    assert_ne!(before["context"], after["context"]);
    // It went through the store into the space's own settings file, where the desktop keeps it.
    let saved = fs::read_to_string(dir.path().join(".vivarium/space.json"))?;
    assert!(saved.contains("tormneta"));

    let removed = done(space.spelling_settings(Some(
        json!({ "kind": "remove", "word": "tormneta" }).to_string(),
    ))?)?;
    assert_eq!(removed["words"], json!([]));
    assert_eq!(
        marked(&check(&space, &text)?, "p1"),
        ["tristesa", "tormneta"]
    );
    Ok(())
}

#[test]
fn a_word_added_on_the_phone_for_her_mac_too_is_used_here_at_once() -> Tested {
    let (_dir, space) = opened()?;
    let text = [paragraph("p1", "Una tristesa y una vieja tormneta")];
    // The editor's «Añadir al diccionario» on the phone: kept here and waiting for the Mac, whose dictionary it is too.
    done(space.change_spelling(json!({ "kind": "add", "word": "tormneta" }).to_string())?)?;
    assert_eq!(marked(&check(&space, &text)?, "p1"), ["tristesa"]);
    let queue: Value = serde_json::from_str(&space.ai_queue()?)?;
    assert_eq!(queue[0]["kind"], json!("spelling"));
    Ok(())
}

#[test]
fn a_word_she_ignores_in_a_work_is_left_alone_there_until_she_marks_it_again() -> Tested {
    let (dir, space) = opened()?;
    let text = [paragraph("p1", "Una tristesa y una vieja tormneta")];
    let ignored = done(space.ignore_spelling(
        WORK.to_owned(),
        json!({ "kind": "word", "word": "tristesa" }).to_string(),
    )?)?;
    assert_eq!(ignored["words"], json!(["tristesa"]));
    assert_eq!(marked(&check(&space, &text)?, "p1"), ["tormneta"]);
    assert!(
        dir.path()
            .join(WORK)
            .join(".vivarium/spelling-ignored.json")
            .exists()
    );

    let restored = done(space.ignore_spelling(
        WORK.to_owned(),
        json!({ "kind": "restore", "word": "tristesa" }).to_string(),
    )?)?;
    assert_eq!(restored["words"], json!([]));
    assert_eq!(
        marked(&check(&space, &text)?, "p1"),
        ["tristesa", "tormneta"]
    );
    // One word and nothing else: a phrase is refused and nothing is written.
    assert!(
        done(space.ignore_spelling(
            WORK.to_owned(),
            json!({ "kind": "word", "word": "dos palabras" }).to_string()
        )?)
        .is_err()
    );
    Ok(())
}

#[test]
fn with_spelling_off_the_checker_is_not_asked() -> Tested {
    let (_dir, space) = opened()?;
    done(space.spelling_settings(Some(
        json!({ "kind": "enable", "enabled": false }).to_string(),
    ))?)?;
    let asked = Cell::new(0);
    let context = space.engine.spelling_context(Some(WORK))?;
    let checked = serde_json::to_value(check_with(
        &context,
        &[paragraph("p1", "una tormneta")],
        |texts| {
            asked.set(asked.get() + texts.len());
            stand_in(texts)
        },
    )?)?;
    assert_eq!(asked.get(), 0);
    assert_eq!(checked["enabled"], json!(false));
    assert_eq!(checked["results"], json!([{ "id": "p1", "ranges": [] }]));
    Ok(())
}

#[test]
fn a_paragraph_with_no_words_is_not_asked_and_the_rest_are_asked_in_short_batches() -> Tested {
    let (_dir, space) = opened()?;
    let mut paragraphs: Vec<SpellingParagraph> = (0..19)
        .map(|n| paragraph(&format!("p{n}"), "una tormneta"))
        .collect();
    paragraphs.push(paragraph("blank", "   "));
    let batches = Cell::new(Vec::<usize>::new());
    let context = space.engine.spelling_context(Some(WORK))?;
    let checked = check_with(&context, &paragraphs, |texts| {
        let mut sizes = batches.take();
        sizes.push(texts.len());
        batches.set(sizes);
        stand_in(texts)
    })?;
    assert_eq!(batches.take(), [8, 8, 3]);
    assert_eq!(checked.results.len(), 20);
    assert!(
        checked
            .results
            .iter()
            .filter(|result| result.id != "blank")
            .all(|result| result.ranges.len() == 1)
    );
    assert!(checked.results[19].ranges.is_empty());
    Ok(())
}

#[test]
fn a_checker_that_fails_is_a_failure_and_never_an_empty_check() -> Tested {
    let (_dir, space) = opened()?;
    let context = space.engine.spelling_context(Some(WORK))?;
    let failed = check_with(&context, &[paragraph("p1", "una tormneta")], |_| {
        Err(vivarium_engine::EngineError::Io("no dictionary".into()))
    });
    assert!(failed.is_err());
    // Off iOS the bridge has no system checker, and says so as the desktop does off macOS.
    let reply = space.check_spelling(
        Some(WORK.to_owned()),
        json!([{ "id": "p1", "text": "una tormneta" }]).to_string(),
    )?;
    assert!(matches!(reply, Reviewed::Failed { .. }));
    assert!(matches!(
        space.spelling_suggestions("tormneta".to_owned()),
        Reviewed::Failed { .. }
    ));
    assert!(space.check_spelling(None, "not json".to_owned()).is_err());
    Ok(())
}

#[test]
fn the_spanish_the_device_names_is_found_among_its_languages() {
    let list = |names: &[&str]| {
        names
            .iter()
            .map(|name| (*name).to_owned())
            .collect::<Vec<_>>()
    };
    assert_eq!(spanish(&list(&["en_US", "es", "es_ES"])), Some("es"));
    assert_eq!(spanish(&list(&["en_US", "es_MX", "es_ES"])), Some("es_ES"));
    assert_eq!(spanish(&list(&["en_US", "es_419"])), Some("es_419"));
    assert_eq!(spanish(&list(&["en_US", "fr_FR"])), None);
}
