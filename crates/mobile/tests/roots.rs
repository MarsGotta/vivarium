//! The bridge sends the roots, the map, the chronology and the canon of the invented fixture space as the desktop's own payloads, and
//! writes nothing.

use std::fs;
use std::path::Path;

use vivarium_mobile::Space;

type Listing = Vec<(String, Vec<u8>)>;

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

fn open() -> Result<(tempfile::TempDir, Space), Box<dyn std::error::Error>> {
    let dir = tempfile::tempdir()?;
    copy(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("../../fixtures/mobile-space"),
        dir.path(),
    )?;
    let space = Space::open(dir.path().to_string_lossy().into_owned())?;
    Ok((dir, space))
}

fn json(text: &str) -> Result<serde_json::Value, serde_json::Error> {
    serde_json::from_str(text)
}

#[test]
fn it_lists_the_roots_with_their_types_and_opens_one() -> Tested {
    let (_dir, space) = open()?;
    let catalogue = json(&space.roots("tidewater".to_owned())?)?;
    let roots = catalogue["roots"].as_array().ok_or("no roots")?;
    assert!(roots.iter().any(|root| root["name"] == "Nora"));
    assert!(roots.iter().any(|root| root["typeId"] == "Relationship"));
    let view = json(&space.root(
        "tidewater".to_owned(),
        "roots/characters/nora.md".to_owned(),
    )?)?;
    assert_eq!(view["summary"]["name"], "Nora");
    let relations = json(&space.root_relations(
        "tidewater".to_owned(),
        "roots/characters/nora.md".to_owned(),
    )?)?;
    assert!(
        relations
            .as_array()
            .ok_or("no relations")?
            .iter()
            .any(|relation| relation["otherId"] == "roots/characters/iris.md")
    );
    Ok(())
}

#[test]
fn it_refuses_a_root_that_is_not_in_the_work() -> Tested {
    let (_dir, space) = open()?;
    let refused = space.root("tidewater".to_owned(), "../index.md".to_owned());
    assert!(refused.is_err());
    Ok(())
}

#[test]
fn it_says_where_two_people_are_together_and_draws_the_map_and_the_timeline() -> Tested {
    let (_dir, space) = open()?;
    let together = json(&space.relation_scenes(
        "tidewater".to_owned(),
        "roots/relationships/nora-e-iris.md".to_owned(),
    )?)?;
    assert!(together["scenes"].as_u64().unwrap_or(0) > 0);
    let map = json(&space.work_map("tidewater".to_owned(), None, None)?)?;
    assert!(
        map["edges"]
            .as_array()
            .ok_or("no edges")?
            .iter()
            .any(|edge| edge["kind"] == "relationship")
    );
    let timeline = json(&space.work_timeline("tidewater".to_owned(), None, None)?)?;
    assert_eq!(timeline["supported"], true);
    assert!(
        !timeline["episodes"]
            .as_array()
            .ok_or("no episodes")?
            .is_empty()
    );
    Ok(())
}

#[test]
fn it_reads_and_searches_the_canon() -> Tested {
    let (_dir, space) = open()?;
    let documents = json(&space.canon_documents("tidewater".to_owned())?)?;
    assert_eq!(documents.as_array().ok_or("no documents")?.len(), 3);
    let view = json(&space.canon_document("tidewater".to_owned(), "t1e6.md".to_owned())?)?;
    assert_eq!(view["lines"].as_array().ok_or("no lines")?.len(), 7);
    let found = json(&space.canon_search(
        "tidewater".to_owned(),
        r#"{"speaker":"Iris","addressee":"","words":"","scene":"","document":null}"#.to_owned(),
    )?)?;
    assert!(found["total"].as_u64().unwrap_or(0) >= 3);
    assert!(
        space
            .canon_search("tidewater".to_owned(), "not json".to_owned())
            .is_err()
    );
    Ok(())
}

#[test]
fn it_reads_the_roots_without_changing_a_file() -> Tested {
    let (dir, space) = open()?;
    let before = listing(dir.path())?;
    space.roots("tidewater".to_owned())?;
    space.work_map("tidewater".to_owned(), None, None)?;
    space.canon_documents("tidewater".to_owned())?;
    let after = listing(dir.path())?;
    let changed: Vec<_> = before
        .iter()
        .filter(|(path, bytes)| {
            after
                .iter()
                .any(|(other, text)| other == path && text != bytes)
        })
        .collect();
    assert!(changed.is_empty());
    Ok(())
}

/// Every file of the author's folder with its bytes, but what the engine keeps for itself under `.vivarium/`.
fn listing(root: &Path) -> Result<Listing, Box<dyn std::error::Error>> {
    let mut found = Vec::new();
    let mut pending = vec![root.to_path_buf()];
    while let Some(folder) = pending.pop() {
        for entry in fs::read_dir(&folder)? {
            let entry = entry?;
            let path = entry.path();
            if entry.file_type()?.is_dir() {
                if entry.file_name() != ".vivarium" {
                    pending.push(path);
                }
            } else {
                found.push((path.to_string_lossy().into_owned(), fs::read(&path)?));
            }
        }
    }
    Ok(found)
}

#[test]
fn it_creates_a_root_of_the_kit_as_a_file_of_its_own() -> Tested {
    let (dir, space) = open()?;
    let made = json(&space.create_root(
        "tidewater".to_owned(),
        "Character".to_owned(),
        "Bruno".to_owned(),
        "2026-12-22".to_owned(),
    )?)?;
    let id = made["summary"]["id"].as_str().ok_or("no id")?;
    assert_eq!(made["summary"]["name"], "Bruno");
    assert!(dir.path().join("tidewater").join(id).is_file());
    Ok(())
}
