//! The settings of the space, which the author and a version both write.

use super::*;

#[test]
fn spelling_2_and_4_a_late_version_cannot_revert_shared_settings() -> Tested {
    use crate::store::review::SPACE_SETTINGS;

    let space = Space::new("shared-settings")?.with_repository()?;
    let root = &space.0;
    let older = queued_spelling_edit(root, "noray", false)?;
    let newer = queued_spelling_edit(root, "caleta", true)?;
    let head = recorded(record_snapshots(root, &newer, true))?;
    assert_eq!(record_snapshots(root, &older, true), Outcome::Nothing);
    assert_eq!(space.ask(&["rev-parse", "HEAD"])?.trim(), head);
    let latest = space.ask(&["show", &format!("HEAD:{SPACE_SETTINGS}")])?;
    assert_eq!(latest.as_bytes(), fs::read(space.file(SPACE_SETTINGS))?);
    let decoded: serde_json::Value = serde_json::from_str(&latest)?;
    assert_eq!(
        decoded["spelling"],
        serde_json::json!({"enabled": true, "words": ["noray", "caleta"]})
    );
    Ok(())
}

#[test]
fn spelling_2_reformatting_settings_keeps_the_queued_dictionary_version() -> Tested {
    use crate::store::review::SPACE_SETTINGS;

    let space = Space::new("reformatted-settings")?.with_repository()?;
    let files = queued_spelling_edit(&space.0, "noray", true)?;
    let reformatted = "{\n  \"spelling\": {\"words\": [\"noray\"], \"enabled\": true}\n}\n";
    space.write(SPACE_SETTINGS, reformatted)?;

    recorded(record_snapshots(&space.0, &files, true))?;
    let latest = space.ask(&["show", &format!("HEAD:{SPACE_SETTINGS}")])?;
    assert_eq!(latest.as_bytes(), files[0].bytes);
    assert_eq!(fs::read_to_string(space.file(SPACE_SETTINGS))?, reformatted);
    Ok(())
}

fn queued_spelling_edit(
    root: &Path,
    word: &str,
    enabled: bool,
) -> Result<Vec<SavedFile>, Box<dyn std::error::Error>> {
    use crate::language::{SpellingEdit, settings};
    use crate::store::{Moment, Store};

    let mut store = Store::default();
    settings(
        root,
        &mut store,
        Some(SpellingEdit::Add { word: word.into() }),
    )?;
    settings(root, &mut store, Some(SpellingEdit::Enable { enabled }))?;
    let (files, _) = store.take(Moment::Now).ok_or("missing queued settings")?;
    Ok(files)
}

#[test]
fn spelling_2_interrupted_replacement_restores_settings_with_the_original_bytes() -> Tested {
    use crate::{
        language::settings,
        store::{Store, review::SPACE_SETTINGS},
    };

    let space = Space::new("aside-settings")?;
    let original = "{\"spelling\":{\"enabled\":false,\"words\":[\"noray\"]}}\n";
    space.write(".vivarium/.space.json.vivarium-old-123-1", original)?;
    store::restore_space_files(&space.0);
    let restored = settings(&space.0, &mut Store::default(), None)?;
    assert!(!restored.enabled);
    assert_eq!(restored.words, ["noray"]);
    assert_eq!(fs::read_to_string(space.file(SPACE_SETTINGS))?, original);
    Ok(())
}
