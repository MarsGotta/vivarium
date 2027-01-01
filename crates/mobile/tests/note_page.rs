//! The phone writes, saves and takes out a note through the bridge, and keeps a conversation its Mac told it.

use std::fs;
use std::path::Path;

use serde_json::{Value, json};
use vivarium_mobile::{Reviewed, Space};

type Tested = Result<(), Box<dyn std::error::Error>>;

const WORK: &str = "tidewater";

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

fn parsed(text: &str) -> Result<Value, serde_json::Error> {
    serde_json::from_str(text)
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

fn words(text: &str) -> Value {
    json!({ "kind": "paragraph", "id": null, "runs": [{ "text": text, "bold": false, "italic": false }] })
}

/// The draft the open page sends for a note whose one paragraph now says `text`.
fn draft(page: &Value, revision: &Value, text: &str) -> String {
    json!({
        "revision": revision,
        "source": page["source"],
        "title": page["title"],
        "parts": [[words(text)]],
    })
    .to_string()
}

/// A new note, by its id and as it is read back.
fn made_note(space: &Space) -> Result<(String, Value), Box<dyn std::error::Error>> {
    let made = json!([words("Nora cuenta las barcas.")]).to_string();
    let page = parsed(&space.create_note_page(WORK.to_owned(), "Barcas".to_owned(), made)?)?;
    let id = page["entry"]["id"].as_str().ok_or("no id")?.to_owned();
    let read = parsed(&space.read_note(WORK.to_owned(), id.clone())?)?;
    Ok((id, read))
}

#[test]
fn a_note_is_written_saved_and_taken_out_through_the_bridge() -> Tested {
    let (_dir, space) = opened()?;
    let (id, read) = made_note(&space)?;
    assert_eq!(read["title"], "Barcas");
    let first = read["entry"]["revision"].clone();
    let saved = space.save_note(WORK.to_owned(), id.clone(), draft(&read, &first, "Siete."))?;
    let saved = parsed(&saved)?;

    // What she had open is no longer what the file says, so nothing is written over it.
    let late = space.save_note(WORK.to_owned(), id.clone(), draft(&read, &first, "Ocho."))?;
    assert_eq!(late, "null");
    space.keep_both_notes(WORK.to_owned(), id.clone(), draft(&read, &first, "Ocho."))?;

    let revision = saved["revision"].as_str().ok_or("no revision")?;
    space.remove_note(WORK.to_owned(), id.clone(), revision.to_owned())?;
    assert!(space.read_note(WORK.to_owned(), id).is_err());
    Ok(())
}

#[test]
fn a_note_is_not_chosen_over_while_no_version_can_be_made_of_it() -> Tested {
    let (dir, space) = opened()?;
    let (id, read) = made_note(&space)?;
    let first = read["entry"]["revision"].clone();
    let keep = || space.keep_both_notes(WORK.to_owned(), id.clone(), draft(&read, &first, "Ocho."));

    // A join of her own left half done in the folder: git takes no version until it is over.
    fs::write(dir.path().join(".git/MERGE_HEAD"), "")?;
    assert!(keep().is_err(), "what she wrote is in no version");

    // Where the space keeps none, none is owed: she chooses, as with the text of a part.
    fs::remove_dir_all(dir.path().join(".git"))?;
    keep()?;
    Ok(())
}

#[test]
fn a_conversation_the_mac_told_is_kept_as_a_note_and_taken_back() -> Tested {
    let (_dir, space) = opened()?;
    let turn = |question: &str, answer: &str| {
        json!({
            "id": question, "quote": null, "question": question, "model": null, "reading": [],
            "answer": answer, "stage": "done", "resetAt": null,
            "proposals": [], "branchProposals": [], "selection": null,
        })
    };
    let talk = json!({
        "version": 1, "id": "c1", "title": "El faro", "updatedAt": "2026-12-20T10:00:00Z",
        "turns": [turn("¿Quién enciende el faro?", "Nora."), turn("¿Y después?", "")],
    })
    .to_string();

    let kept = parsed(&space.save_talk_as_note(WORK.to_owned(), talk)?)?;
    let id = kept["entry"]["id"].as_str().ok_or("no id")?.to_owned();
    let page = parsed(&space.read_note(WORK.to_owned(), id.clone())?)?;
    assert_eq!(page["title"], "El faro");
    assert_eq!(page["entry"]["conversation"], "c1");
    assert_eq!(page["parts"].as_array().map(Vec::len), Some(2));

    let token = kept["undo"]["undo"]
        .as_str()
        .ok_or("no way back")?
        .to_owned();
    let back = space.take_back(WORK.to_owned(), token);
    assert!(matches!(back, Reviewed::Done { .. }), "{back:?}");
    assert!(space.read_note(WORK.to_owned(), id).is_err());
    Ok(())
}
