//! The phone searches the invented fixture space through the bridge, and gets the desktop's payloads.

use std::fs;
use std::os::unix::fs::PermissionsExt;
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

async fn searched(space: &Space, words: &str) -> Result<Value, Box<dyn std::error::Error>> {
    Ok(json(&space.search_work(work(), words.to_owned()).await?)?)
}

/// Damages the file, or shuts it.
fn spoil(path: &Path, damaged: bool) -> std::io::Result<()> {
    if damaged {
        fs::write(path, [0xff, 0xfe])
    } else {
        fs::set_permissions(path, fs::Permissions::from_mode(0o000))
    }
}

/// The one thing the report says it could not read is `name`.
fn assert_told_alone(report: &Value, name: &str, file: &str) {
    assert_eq!(report["unread"][0]["label"], name, "{file}");
    assert_eq!(report["unread"].as_array().map(Vec::len), Some(1), "{file}");
}

/// Gives the file back as it was.
fn mend(path: &Path, kept: &[u8]) -> std::io::Result<()> {
    fs::set_permissions(path, fs::Permissions::from_mode(0o644))?;
    fs::write(path, kept)
}

/// Damaged and then shut, the file is told by `name`; one with no word of the search changes no count.
async fn told_each_way(space: &Space, path: &Path, name: &str, whole: &Value) -> Tested {
    let kept = fs::read(path)?;
    let own = String::from_utf8(kept.clone())?.contains("Iris");
    let file = path.display();
    for damaged in [true, false] {
        spoil(path, damaged)?;
        let report = searched(space, "iris").await?;
        assert_told_alone(&report, name, &file.to_string());
        assert!(own || report["counts"]["branches"] == *whole, "{file}");
        mend(path, &kept)?;
    }
    Ok(())
}

/// E96, on a device that keeps no version to fall back on: a part or a whole group whose file is damaged or
/// shut is told by a name she can find, and nothing else is lost with it.
#[tokio::test]
async fn a_part_or_a_group_that_cannot_be_read_is_told_and_takes_nothing_with_it() -> Tested {
    let (dir, space) = opened()?;
    let branches = dir.path().join("tidewater/branches");
    let cases = [
        ("ep4-the-storm/ch-08-nora/part-2.md", "Capítulo 8 · part-2"),
        (
            "ep4-the-storm/ch-08-nora/branch.md",
            "4 · El temporal · ch-08-nora",
        ),
        ("ep4-the-storm/branch.md", "ep4-the-storm"),
    ];
    let whole = searched(&space, "iris").await?["counts"]["branches"].clone();
    for (file, name) in cases {
        told_each_way(&space, &branches.join(file), name, &whole).await?;
    }
    Ok(())
}
