//! The bridge reads the invented fixture space through the engine, and writes nothing.

use std::fs;
use std::path::Path;

use vivarium_mobile::{MobileError, Space};

type Tested = Result<(), Box<dyn std::error::Error>>;
type Listing = Vec<(String, Vec<u8>)>;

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

fn fixture() -> Result<tempfile::TempDir, Box<dyn std::error::Error>> {
    let dir = tempfile::tempdir()?;
    let source = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../fixtures/tidewater-space");
    copy(&source, dir.path())?;
    Ok(dir)
}

#[test]
fn it_lists_the_works_and_their_documents_and_reads_one_as_markdown() -> Tested {
    let dir = fixture()?;
    let space = Space::open(dir.path().to_string_lossy().into_owned())?;
    let works = space.works()?;
    assert_eq!(works.len(), 1);
    let work = &works[0];
    assert_eq!(work.id, "tidewater");
    assert!(!work.title.is_empty());
    let documents = space.documents(work.id.clone())?;
    assert!(!documents.is_empty());
    let last = documents.last().ok_or("no document")?;
    let markdown = space.document_markdown(work.id.clone(), last.id.clone())?;
    let on_disk = fs::read_to_string(dir.path().join("tidewater").join(&last.id))?;
    assert_eq!(markdown, on_disk);
    Ok(())
}

#[test]
fn it_refuses_an_id_that_is_not_in_the_tree() -> Tested {
    let dir = fixture()?;
    let space = Space::open(dir.path().to_string_lossy().into_owned())?;
    let refused = space.document_markdown("tidewater".to_owned(), "../index".to_owned());
    assert!(matches!(refused, Err(MobileError::NotFound { .. })));
    Ok(())
}

#[test]
fn it_refuses_a_folder_that_is_not_a_space() -> Tested {
    let dir = tempfile::tempdir()?;
    let opened = Space::open(dir.path().to_string_lossy().into_owned());
    assert!(matches!(opened, Err(MobileError::NotASpace)));
    Ok(())
}

fn assert_the_status_is_sent(space: &Space) -> Tested {
    let status: serde_json::Value = serde_json::from_str(&space.space_status()?)?;
    assert_eq!(status["kind"], "space");
    assert_eq!(status["works"][0]["id"], "tidewater");
    Ok(())
}

fn assert_the_work_tree_is_sent(space: &Space) -> Tested {
    let work: serde_json::Value = serde_json::from_str(&space.work_tree("tidewater".to_owned())?)?;
    assert_eq!(work["id"], "tidewater");
    assert!(
        work["nodes"]
            .as_array()
            .is_some_and(|nodes| !nodes.is_empty())
    );
    Ok(())
}

fn assert_the_resume_is_sent(space: &Space) -> Tested {
    let resume: serde_json::Value = serde_json::from_str(&space.resume("tidewater".to_owned())?)?;
    assert!(resume.get("follow").is_some());
    Ok(())
}

#[test]
fn it_sends_the_desktop_payloads_as_json_and_writes_nothing() -> Tested {
    let dir = fixture()?;
    let space = Space::open(dir.path().to_string_lossy().into_owned())?;
    let before = tree_listing(dir.path())?;
    assert_the_status_is_sent(&space)?;
    assert_the_work_tree_is_sent(&space)?;
    assert_the_resume_is_sent(&space)?;
    assert_eq!(tree_listing(dir.path())?, before);
    Ok(())
}

#[test]
fn it_refuses_a_work_that_is_not_in_the_space() -> Tested {
    let dir = fixture()?;
    let space = Space::open(dir.path().to_string_lossy().into_owned())?;
    assert!(matches!(
        space.work_tree("../tidewater".to_owned()),
        Err(MobileError::NotFound { .. })
    ));
    Ok(())
}

/// Every file of the folder with its bytes, to prove a read changed nothing.
fn tree_listing(root: &Path) -> Result<Listing, Box<dyn std::error::Error>> {
    fn walk(
        root: &Path,
        folder: &Path,
        into: &mut Listing,
    ) -> Result<(), Box<dyn std::error::Error>> {
        for entry in fs::read_dir(folder)? {
            let path = entry?.path();
            if path.is_dir() {
                walk(root, &path, into)?;
            } else {
                let name = path.strip_prefix(root)?.to_string_lossy().into_owned();
                into.push((name, fs::read(&path)?));
            }
        }
        Ok(())
    }
    let mut found = Vec::new();
    walk(root, root, &mut found)?;
    found.sort();
    Ok(found)
}
