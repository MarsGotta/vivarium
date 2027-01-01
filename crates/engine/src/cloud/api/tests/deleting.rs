//! A deletion travels and comes back; what is only missing does not.

use super::*;

fn whole_again(device: &Device) -> Test {
    assert_eq!(device.read(PART)?, BEFORE);
    assert_eq!(device.read("tidewater/media/map.png")?, "a picture");
    assert!(device.engine.cloud_deleted_trees()?.is_empty());
    Ok(())
}

#[test]
pub(super) fn e127_e79_a_deleted_tree_leaves_every_device_and_comes_back_whole() -> Test {
    let (_remote, mac, phone) = pair()?;
    mac.write("tidewater/media/map.png", "a picture")?;
    mac.write("tidewater/media/film.mov", &"x".repeat(70_000))?;
    let lost = mac.engine.cloud_would_lose("tidewater")?;
    let lost: Vec<&str> = lost.iter().map(|file| file.path.as_str()).collect();
    assert_eq!(lost, ["tidewater/media/film.mov"]);
    mac.catch_up();
    phone.catch_up();
    assert!(phone.root.join("tidewater/media/map.png").exists());
    trash(&mac)?;
    mac.catch_up();
    phone.catch_up();
    for gone in ["tidewater/index.md", PART, "tidewater/media/map.png"] {
        assert!(!phone.root.join(gone).exists(), "{gone}");
    }
    let deleted = phone.engine.cloud_deleted_trees()?;
    let deleted: Vec<&str> = deleted.iter().map(|tree| tree.folder.as_str()).collect();
    assert_eq!(deleted, ["tidewater"]);
    phone.engine.recover_tree("tidewater")?;
    phone.catch_up();
    mac.catch_up();
    whole_again(&mac).and_then(|()| whole_again(&phone))
}

/// Leaves a file as a save that was cut does: under the name it was moved aside to, and nowhere else.
fn cut_a_save(root: &Path, path: &str) -> Test {
    let file = root.join(path);
    let name = file.file_name().ok_or("no name")?.to_string_lossy();
    fs::rename(
        &file,
        file.with_file_name(format!(".{name}.vivarium-old-1-1")),
    )?;
    Ok(())
}

fn no_deletion_went(remote: &Remote) -> Test {
    let told = git(
        remote.0.path(),
        &["log", "--diff-filter=D", "--name-only", "--format=", "main"],
    )?;
    assert_eq!(told, "", "told as deleted");
    Ok(())
}

#[test]
pub(super) fn a_save_that_was_cut_does_not_go_to_the_copy_as_a_deletion() -> Test {
    let (remote, mac, phone) = pair()?;
    let cut = [PART, LOG, "practice/practice-log.md"];
    for path in cut {
        cut_a_save(&mac.root, path)?;
    }

    mac.catch_up();

    no_deletion_went(&remote)?;
    phone.catch_up();
    for path in cut {
        assert_eq!(mac.read(path)?, phone.read(path)?);
    }
    Ok(())
}

#[test]
pub(super) fn a_file_that_cannot_be_put_back_does_not_go_as_a_deletion_either() -> Test {
    let (remote, mac, _phone) = pair()?;
    cut_a_save(&mac.root, "practice/practice-log.md")?;
    let folder = mac.root.join("practice");
    fs::set_permissions(&folder, fs::Permissions::from_mode(0o555))?;

    mac.catch_up();

    fs::set_permissions(&folder, fs::Permissions::from_mode(0o755))?;
    no_deletion_went(&remote)
}

#[test]
pub(super) fn e128_e163_the_material_reaches_a_second_device_and_comes_back_with_its_tree() -> Test
{
    let (_remote, mac, phone) = pair()?;
    let id = mac.engine.add_material_file(
        "tidewater",
        "faro.srt",
        b"1\n00:00:05,000 --> 00:00:08,000\nNora: La marea.\n",
        None,
    )?;
    let note = format!("tidewater/{id}");
    let kept = note.replace(".md", ".assets");
    let original = format!(
        "{kept}/{}",
        kept.rsplit('/')
            .next()
            .ok_or("no name")?
            .replace(".assets", ".srt")
    );
    the_same_on_both(&mac, &phone, &[&note, &original])?;
    back_with_its_tree(&mac, &phone, &note, &original)?;
    mac.engine.remove_material("tidewater", &id)?;
    gone_from_both(&mac, &phone, &note, &original);
    mac.engine.restore_material("tidewater", &id)?;
    the_same_on_both(&mac, &phone, &[&note, &original])
}

fn back_with_its_tree(mac: &Device, phone: &Device, note: &str, original: &str) -> Test {
    trash(mac)?;
    mac.catch_up();
    phone.catch_up();
    assert!(!phone.root.join(note).exists());
    phone.engine.recover_tree("tidewater")?;
    phone.catch_up();
    mac.catch_up();
    assert_eq!(mac.read(original)?, phone.read(original)?);
    Ok(())
}

fn gone_from_both(mac: &Device, phone: &Device, note: &str, original: &str) {
    mac.catch_up();
    phone.catch_up();
    assert!(!phone.root.join(note).exists() && !phone.root.join(original).exists());
    assert!(!phone.root.join("tidewater/.vivarium/removed").exists());
}

fn the_same_on_both(mac: &Device, phone: &Device, paths: &[&String]) -> Test {
    mac.catch_up();
    phone.catch_up();
    for path in paths {
        assert_eq!(phone.read(path)?, mac.read(path)?, "{path}");
    }
    Ok(())
}
