//! The bridge saves a part as the desktop does: the engine composes the Markdown and writes it through its store.

use std::fs;
use std::path::Path;

use serde_json::Value;
use vivarium_mobile::{PartView, SaveOutcome, Space};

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

/// The invented fixture space, open, with the id of a draft part to write in.
fn opened() -> Result<(tempfile::TempDir, Space, String), Box<dyn std::error::Error>> {
    let dir = tempfile::tempdir()?;
    copy(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("../../fixtures/tidewater-space"),
        dir.path(),
    )?;
    let space = Space::open(dir.path().to_string_lossy().into_owned())?;
    let part = space
        .documents("tidewater".to_owned())?
        .into_iter()
        .rev()
        .find(|document| document.id.ends_with("/part-1.md") || document.id.contains("/part-"))
        .ok_or("the fixture has no part")?
        .id;
    Ok((dir, space, part))
}

/// The blocks the screen was shown with the first paragraph's text changed, as the edits the editor sends.
fn typed(
    blocks_json: &str,
    addition: &str,
) -> Result<(String, String), Box<dyn std::error::Error>> {
    let mut blocks: Value = serde_json::from_str(blocks_json)?;
    let (index, before) = blocks
        .as_array()
        .ok_or("blocks are a list")?
        .iter()
        .enumerate()
        .find_map(|(index, block)| {
            let text = block.pointer("/runs/0/text")?.as_str()?;
            Some((index, text.to_owned()))
        })
        .ok_or("no paragraph")?;
    let run = blocks
        .pointer_mut(&format!("/{index}/runs/0/text"))
        .ok_or("no run")?;
    *run = Value::String(format!("{before}{addition}"));
    Ok((blocks.to_string(), before))
}

#[test]
fn a_part_opens_with_what_the_header_shows() -> Tested {
    let (_dir, space, part) = opened()?;
    let view = space.open_part("tidewater".to_owned(), part.clone())?;
    assert_eq!(view.id, part);
    assert!(view.label.starts_with("Parte"), "{}", view.label);
    assert!(view.words > 0);
    assert!(view.reading_minutes >= 1);
    assert_eq!(view.status.as_str(), "draft");
    assert!(view.parent.is_some());
    assert_eq!(space.phone_base()?, "");
    Ok(())
}

/// A second save over the new revision goes through; one over the old one is a conflict.
fn assert_the_old_revision_is_a_conflict(space: &Space, part: &str, view: &PartView) -> Tested {
    let (again, _) = typed(&view.blocks_json, " despacio y más")?;
    assert!(matches!(
        space.save_part(
            "tidewater".to_owned(),
            part.to_owned(),
            again,
            view.revision.clone(),
            false,
            None
        )?,
        SaveOutcome::Conflict
    ));
    Ok(())
}

#[test]
fn a_save_changes_the_file_only_in_the_edited_paragraph_and_returns_the_new_revision() -> Tested {
    let (dir, space, part) = opened()?;
    let file = dir.path().join("tidewater").join(&part);
    let before = fs::read(&file)?;
    let view = space.open_part("tidewater".to_owned(), part.clone())?;
    let (edits, old) = typed(&view.blocks_json, " despacio")?;
    let SaveOutcome::Saved {
        revision,
        reading_minutes,
    } = space.save_part(
        "tidewater".to_owned(),
        part.clone(),
        edits,
        view.revision.clone(),
        false,
        None,
    )?
    else {
        return Err("the save was not made".into());
    };
    let after = fs::read(&file)?;
    assert_ne!(revision, view.revision);
    let expected = String::from_utf8(before.clone())?.replacen(&old, &format!("{old} despacio"), 1);
    assert_eq!(after, expected.into_bytes());
    assert_eq!(after.len(), before.len() + " despacio".len());
    assert_eq!(reading_minutes, view.reading_minutes);
    assert_the_old_revision_is_a_conflict(&space, &part, &view)
}

#[test]
fn a_file_changed_on_disk_is_kept_and_the_save_says_so() -> Tested {
    let (dir, space, part) = opened()?;
    let file = dir.path().join("tidewater").join(&part);
    let view = space.open_part("tidewater".to_owned(), part.clone())?;
    let theirs = format!("{}\nOtra mano.\n", fs::read_to_string(&file)?);
    fs::write(&file, &theirs)?;
    let (edits, _) = typed(&view.blocks_json, " mío")?;
    assert!(matches!(
        space.save_part(
            "tidewater".to_owned(),
            part,
            edits,
            view.revision,
            false,
            None
        )?,
        SaveOutcome::Conflict
    ));
    assert_eq!(fs::read_to_string(&file)?, theirs);
    Ok(())
}

/// Her choice: the text is written over what is there now, and over nothing else.
fn keep_her_text(space: &Space, part: &str, edits: String) -> Tested {
    let theirs = space
        .part_stamp("tidewater".to_owned(), part.to_owned())?
        .revision;
    let SaveOutcome::Saved { .. } = space.save_part(
        "tidewater".to_owned(),
        part.to_owned(),
        edits,
        theirs,
        true,
        None,
    )?
    else {
        return Err("her choice was not saved".into());
    };
    Ok(())
}

#[test]
fn the_author_may_keep_her_text_over_the_one_that_changed_on_disk() -> Tested {
    let (dir, space, part) = opened()?;
    let file = dir.path().join("tidewater").join(&part);
    let view = space.open_part("tidewater".to_owned(), part.clone())?;
    let original = fs::read_to_string(&file)?;
    fs::write(&file, format!("{original}\nOtra mano.\n"))?;
    let (edits, old) = typed(&view.blocks_json, " mío")?;
    assert!(matches!(
        space.save_part(
            "tidewater".to_owned(),
            part.clone(),
            edits.clone(),
            view.revision,
            false,
            None
        )?,
        SaveOutcome::Conflict
    ));
    keep_her_text(&space, &part, edits)?;
    assert!(fs::read_to_string(&file)?.contains(&format!("{old} mío")));
    Ok(())
}

#[test]
fn a_named_version_is_kept_as_a_version_and_as_a_snapshot_for_the_mac() -> Tested {
    let (dir, space, part) = opened()?;
    let view = space.open_part("tidewater".to_owned(), part.clone())?;
    let (edits, _) = typed(&view.blocks_json, " despacio")?;
    space.save_part(
        "tidewater".to_owned(),
        part.clone(),
        edits,
        view.revision,
        false,
        None,
    )?;
    assert_eq!(
        space.save_named_version("tidewater".to_owned(), part.clone(), "Antes".to_owned())?,
        "saved"
    );
    let versions = space.part_versions("tidewater".to_owned(), part.clone())?;
    // The one from before she wrote, made when the space was given its history, and the one she named.
    assert_eq!(versions.len(), 2);
    assert_eq!(versions[0].name, "Versión con nombre: Antes");
    assert!(dir.path().join(".git").is_dir());
    let waiting = fs::read_dir(dir.path().join(".vivarium/phone/versions"))?;
    assert!(
        waiting
            .filter_map(Result::ok)
            .any(|entry| entry.path().join("manifest.json").is_file())
    );
    Ok(())
}

/// Types `words` into the part as the phone does, and saves it.
fn add_words(space: &Space, work: &str, part: &str, words: &str) -> Tested {
    let view = space.open_part(work.to_owned(), part.to_owned())?;
    let (edits, _) = typed(&view.blocks_json, words)?;
    space.save_part(
        work.to_owned(),
        part.to_owned(),
        edits,
        view.revision,
        false,
        None,
    )?;
    Ok(())
}

/// The blocks of every version the part keeps, the newest first.
fn texts_of(
    space: &Space,
    work: &str,
    part: &str,
) -> Result<Vec<(String, String)>, Box<dyn std::error::Error>> {
    let mut texts = Vec::new();
    for version in space.part_versions(work.to_owned(), part.to_owned())? {
        let blocks = space.version_blocks(work.to_owned(), part.to_owned(), version.id.clone())?;
        texts.push((version.id, blocks));
    }
    Ok(texts)
}

#[test]
fn a_version_is_read_and_brought_back_with_the_text_of_now_kept() -> Tested {
    let (_dir, space, part) = opened()?;
    let work = "tidewater".to_owned();
    add_words(&space, &work, &part, " despacio")?;
    space.save_named_version(work.clone(), part.clone(), "Antes".to_owned())?;
    let (oldest, before) = texts_of(&space, &work, &part)?.pop().ok_or("no version")?;
    assert!(!before.contains("despacio"));
    add_words(&space, &work, &part, " y sin prisa")?;
    space.restore_version(work.clone(), part.clone(), oldest)?;
    let now = space.open_part(work.clone(), part.clone())?;
    assert!(!now.blocks_json.contains("despacio"));
    let kept = texts_of(&space, &work, &part)?;
    assert!(kept.iter().any(|(_, text)| text.contains("y sin prisa")));
    Ok(())
}

/// Whether some version of the part holds these words, now or in a moment: what another hand wrote is put in one by itself.
fn a_version_says(space: &Space, part: &str, words: &str) -> Tested {
    for _ in 0..300 {
        if texts_of(space, "tidewater", part)?
            .iter()
            .any(|(_, text)| text.contains(words))
        {
            return Ok(());
        }
        std::thread::sleep(std::time::Duration::from_millis(100));
    }
    Err(format!("no version says «{words}»").into())
}

#[test]
fn both_texts_are_in_a_version_when_she_has_to_choose_between_them() -> Tested {
    let (dir, space, part) = opened()?;
    let file = dir.path().join("tidewater").join(&part);
    let view = space.open_part("tidewater".to_owned(), part.clone())?;
    let theirs = format!("{}\nOtra mano.\n", fs::read_to_string(&file)?);
    fs::write(&file, &theirs)?;
    let (edits, old) = typed(&view.blocks_json, " mío")?;
    assert!(space.keep_unsaved_text("tidewater".to_owned(), part.clone(), edits)?);
    assert_eq!(fs::read_to_string(&file)?, theirs, "nothing is written");
    a_version_says(&space, &part, &format!("{old} mío"))?;
    a_version_says(&space, &part, "Otra mano.")
}

#[test]
fn a_part_is_not_chosen_over_while_no_version_can_be_made_of_it() -> Tested {
    let (dir, space, part) = opened()?;
    let view = space.open_part("tidewater".to_owned(), part.clone())?;
    let (edits, _) = typed(&view.blocks_json, " mío")?;
    let keep = || space.keep_unsaved_text("tidewater".to_owned(), part.clone(), edits.clone());

    // What the file already holds goes into a version like any other text.
    let (same, _) = typed(&view.blocks_json, "")?;
    assert!(space.keep_unsaved_text("tidewater".to_owned(), part.clone(), same)?);

    // A join of her own left half done in the folder: git takes no version until it is over.
    fs::write(dir.path().join(".git/MERGE_HEAD"), "")?;
    assert!(keep().is_err(), "what she typed is in no version");

    // Where the space keeps none, none is owed: she is told so and chooses.
    fs::remove_dir_all(dir.path().join(".git"))?;
    keep()?;
    Ok(())
}

#[test]
fn an_id_outside_the_tree_is_refused() -> Tested {
    let (_dir, space, _) = opened()?;
    assert!(
        space
            .open_part("tidewater".to_owned(), "../index.md".to_owned())
            .is_err()
    );
    assert!(
        space
            .save_part(
                "tidewater".to_owned(),
                "../../x.md".to_owned(),
                "[]".to_owned(),
                "x".to_owned(),
                false,
                None
            )
            .is_err()
    );
    Ok(())
}
