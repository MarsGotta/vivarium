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
        revision, words, ..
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
    assert_eq!(words, view.words + 1);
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
fn a_named_version_is_a_snapshot_under_the_phones_folder_and_a_save_starts_no_git() -> Tested {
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
    assert_eq!(versions.len(), 1);
    assert_eq!(versions[0].name, "Versión con nombre: Antes");
    assert!(
        dir.path()
            .join(".vivarium/phone/versions")
            .join(&versions[0].id)
            .join("manifest.json")
            .is_file()
    );
    assert!(!dir.path().join(".git").exists());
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
