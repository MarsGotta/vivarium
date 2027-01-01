//! A new device brings the copy down.

use super::*;

#[test]
pub(super) fn e128_a_new_device_brings_the_trees_the_voice_the_practice_the_log_and_the_history()
-> Test {
    let (_remote, mac, phone) = pair()?;
    for path in [
        "vivarium.yml",
        PART,
        NORA,
        "voice/index.md",
        "practice/practice-log.md",
        "tidewater/.vivarium/decisions.jsonl",
    ] {
        assert_eq!(phone.read(path)?, mac.read(path)?, "{path}");
    }
    assert!(!phone.root.join("redes").exists());
    assert_eq!(phone.state(), CloudState::UpToDate);
    assert!(
        !phone.root.join(".git/shallow").exists(),
        "the history came too"
    );
    assert_eq!(phone.versions_of(PART)?, mac.versions_of(PART)?);
    assert_eq!(phone.status().pending, 0);
    git(&phone.root, &["fsck", "--connectivity-only"])?;
    Ok(())
}

#[test]
pub(super) fn e128_a_download_that_was_cut_goes_on_without_writing_over_what_arrived() -> Test {
    let remote = Remote::new()?;
    let mac = Device::with_a_space("Mac")?;
    mac.connect(&remote)?;
    let folder = tempfile::tempdir()?;
    let root = fs::canonicalize(folder.path())?.join("Space");
    // Cut after the list of files, with one of them already written and then written in.
    cut_after_the_list(&root, &remote)
        .and_then(|()| write(&root, PART, "What she wrote while it was coming.\n"))?;
    let (engine, _events) = engine("iPad")?;
    let mut asked = request(&remote.address(), "iPad");
    asked.folder = Some(root.to_string_lossy().into_owned());
    let told = engine.bring_cloud_space(&asked);
    assert!(matches!(told, CloudOutcome::Done { .. }), "{told:?}");
    assert_eq!(
        fs::read_to_string(root.join(PART))?,
        "What she wrote while it was coming.\n"
    );
    arrived(&root, NORA, NORA_BEFORE)?;
    let again = engine.bring_cloud_space(&asked);
    assert!(
        matches!(
            again,
            CloudOutcome::Refused {
                why: CloudRefusal::FolderTaken
            }
        ),
        "{again:?}"
    );
    Ok(())
}

fn opened_half(started_here: bool) -> Test {
    let remote = Remote::new()?;
    let mac = Device::with_a_space("Mac")?;
    mac.connect(&remote)?;
    let folder = tempfile::tempdir()?;
    let root = fs::canonicalize(folder.path())?.join("Space");
    half_brought(&root, &remote, &mac)?;
    let (engine, _events) = engine("iPad")?;
    engine.open_space(&root);
    if started_here {
        let copy = crate::store::remote::Copy {
            address: remote.address(),
            auth: None,
            github: None,
        };
        engine.note_copy(&root, &copy);
    }
    engine.cloud_tick();
    assert_eq!(root.join(PART).exists(), started_here);
    Ok(())
}

#[test]
pub(super) fn e128_a_download_that_was_cut_goes_on_by_itself_when_this_installation_started_it()
-> Test {
    opened_half(true).and_then(|()| opened_half(false))
}

#[test]
pub(super) fn e128_a_download_is_not_taken_up_from_another_address() -> Test {
    let (remote, mac, _phone) = pair()?;
    let other = Remote::new()?;
    let second = Device::with_a_space("Mac")?;
    second.connect(&other)?;
    let folder = tempfile::tempdir()?;
    let root = fs::canonicalize(folder.path())?.join("Space");
    half_brought(&root, &remote, &mac)?;
    let (engine, _events) = engine("iPad")?;
    let mut asked = request(&other.address(), "iPad");
    asked.folder = Some(root.to_string_lossy().into_owned());
    let told = engine.bring_cloud_space(&asked);
    assert!(
        matches!(
            told,
            CloudOutcome::Refused {
                why: CloudRefusal::FolderTaken
            }
        ),
        "{told:?}"
    );
    assert!(!root.join(PART).exists());
    Ok(())
}
