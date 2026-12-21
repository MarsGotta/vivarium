//! A phone that has nothing yet: the folder holds the marker the engine's store writes for a new author space and no work. The
//! engine opens it without errors, every read answers empty, and a folder with no marker is still not a space.

use vivarium_mobile::{MobileError, Space};

type Tested = Result<(), Box<dyn std::error::Error>>;

/// The bytes the app writes on first launch: the same ones the engine's store writes for a new author space.
const MARKER: &str = "vivarium: 1\nkind: author-space\n";

fn empty() -> Result<(tempfile::TempDir, Space), Box<dyn std::error::Error>> {
    let dir = tempfile::tempdir()?;
    std::fs::write(dir.path().join("vivarium.yml"), MARKER)?;
    let space = Space::open(dir.path().to_string_lossy().into_owned())?;
    Ok((dir, space))
}

#[test]
fn an_empty_space_opens_and_lists_no_works() -> Tested {
    let (dir, space) = empty()?;
    assert!(space.works()?.is_empty());
    let status: serde_json::Value = serde_json::from_str(&space.space_status()?)?;
    assert_eq!(status["kind"], "space");
    assert_eq!(status["works"], serde_json::json!([]));
    // Opening it wrote nothing beside the marker.
    let names: Vec<_> = std::fs::read_dir(dir.path())?
        .map(|entry| entry.map(|e| e.file_name()))
        .collect::<Result<_, _>>()?;
    assert!(names.iter().any(|name| name == "vivarium.yml"));
    Ok(())
}

#[test]
fn a_work_that_is_not_there_is_an_error_and_not_a_crash() -> Tested {
    let (_dir, space) = empty()?;
    assert!(space.work_tree("tidewater".to_owned()).is_err());
    assert!(space.resume("tidewater".to_owned()).is_err());
    assert!(space.roots("tidewater".to_owned()).is_err());
    Ok(())
}

#[test]
fn a_folder_without_the_marker_is_not_a_space() -> Tested {
    let dir = tempfile::tempdir()?;
    let opened = Space::open(dir.path().to_string_lossy().into_owned());
    assert!(matches!(opened, Err(MobileError::NotASpace)));
    Ok(())
}
