//! The phone searches the invented fixture space through the bridge, and gets the desktop's payloads.

use std::fs;
use std::path::Path;

use serde_json::Value;
use vivarium_mobile::Space;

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

fn json(text: &str) -> Result<Value, serde_json::Error> {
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

fn work() -> String {
    "tidewater".to_owned()
}

#[tokio::test]
async fn it_searches_the_whole_work_through_the_bridge() -> Tested {
    let (_dir, space) = opened()?;
    let asked = || "nora".to_owned();

    let report = json(&space.search_work(work(), asked()).await?)?;
    assert!(report["counts"]["total"].as_u64() > Some(0));

    let page = json(
        &space
            .search_page(work(), asked(), Some("roots".to_owned()), None, 0)
            .await?,
    )?;
    let first = &page["results"][0];
    assert_eq!(first["place"]["area"], "roots");
    let again = json(
        &space
            .search_recheck(work(), asked(), first.to_string())
            .await?,
    )?;
    assert_eq!(again["state"], "same");
    Ok(())
}

#[test]
fn it_keeps_the_last_searches_on_the_phone() -> Tested {
    let (_dir, space) = opened()?;
    let device = tempfile::tempdir()?;
    space.keep_device_files_in(device.path().to_string_lossy().into_owned())?;

    space.remember_search(work(), "nora".to_owned())?;
    assert_eq!(json(&space.recent_searches(work())?)?[0], "nora");
    space.forget_searches(work())?;
    assert_eq!(space.recent_searches(work())?, "[]");
    Ok(())
}

#[test]
fn it_reads_the_conversation_a_result_is_in_from_its_own_files() -> Tested {
    let (dir, space) = opened()?;
    let folder = dir.path().join("tidewater/.vivarium/conversations");
    fs::create_dir_all(&folder)?;
    let id = "22222222-3333-4444-5555-666666666666";
    fs::write(
        folder.join(format!("{id}.json")),
        format!(
            r#"{{"version":1,"id":"{id}","title":"The bell","updatedAt":"2026-12-14T20:00:00+01:00","turns":[]}}"#
        ),
    )?;

    let found = json(&space.stored_conversation(work(), id.to_owned())?)?;
    assert_eq!(found["title"], "The bell");
    let other = "11111111-3333-4444-5555-666666666666".to_owned();
    assert_eq!(space.stored_conversation(work(), other)?, "null");
    assert_eq!(
        space.stored_conversation(work(), "../index".to_owned())?,
        "null"
    );
    Ok(())
}
