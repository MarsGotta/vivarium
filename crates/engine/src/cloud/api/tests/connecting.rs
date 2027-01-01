//! Connecting a space to a copy, and what is refused.

use super::*;

#[test]
pub(super) fn e116_connecting_uploads_the_space_and_what_stays_out_stays() -> Test {
    let remote = Remote::new()?;
    let mac = Device::with_a_space("Mac")?;
    mac.write("marca/logo.md", "x")
        .and_then(|()| mac.write("tidewater/.vivarium/index.sqlite", "cache"))?;
    mac.connect(&remote)?;
    assert_eq!(mac.state(), CloudState::UpToDate);
    let files = remote.files()?;
    for there in [
        "vivarium.yml",
        PART,
        NORA,
        "voice/index.md",
        "practice/practice-log.md",
        "tidewater/.vivarium/decisions.jsonl",
    ] {
        assert!(files.iter().any(|file| file == there), "{there}: {files:?}");
    }
    let ever = remote.every_path_ever()?;
    assert!(!ever.contains("redes/") && !ever.contains("marca/") && !ever.contains("sqlite"));
    Ok(())
}

#[test]
pub(super) fn e117_in_another_place_the_key_is_kept_and_never_written_in_the_space() -> Test {
    let remote = Remote::new()?;
    let mac = Device::with_a_space("Mac")?;
    let keys = Arc::new(Keys::default());
    mac.engine.hand_services(keeping(keys.clone()));
    let mut asked = request(&remote.address(), "Mac");
    asked.user = Some("nora".to_owned());
    asked.key = Some("not-a-real-key".to_owned());
    let connected = mac.engine.connect_cloud(&asked)?;
    assert!(
        matches!(connected, CloudOutcome::Done { .. }),
        "{connected:?}"
    );
    mac.catch_up();
    assert_eq!(mac.state(), CloudState::UpToDate);
    assert_eq!(
        keys.key(&remote.address(), "nora").as_deref(),
        Some("not-a-real-key")
    );
    let found = Command::new("grep")
        .args(["-r", "not-a-real-key"])
        .arg(&mac.root)
        .status()?;
    assert_eq!(found.code(), Some(1), "the key is in the folder");
    Ok(())
}

/// A repository that holds something that is no space.
fn with_other_things() -> Made<Remote> {
    let other = Remote::new()?;
    let seed = tempfile::tempdir()?;
    write(seed.path(), "code.txt", "x")?;
    let address = other.address();
    for args in [
        &["init", "--quiet", "-b", "main", "."][..],
        &["add", "code.txt"],
        &[
            "-c",
            "user.name=t",
            "-c",
            "user.email=t@t",
            "commit",
            "-qm",
            "x",
        ],
        &["push", "-q", &address, "main"],
    ] {
        git(seed.path(), args)?;
    }
    Ok(other)
}

#[test]
pub(super) fn e117_a_repository_with_other_things_is_left_alone() -> Test {
    let other = with_other_things()?;
    let before = other.head()?;
    let mac = Device::with_a_space("Mac")?;
    let refused = mac
        .engine
        .connect_cloud(&request(&other.address(), "Mac"))?;
    assert!(
        matches!(
            refused,
            CloudOutcome::Refused {
                why: CloudRefusal::NotEmpty
            }
        ),
        "{refused:?}"
    );
    assert_eq!(other.head()?, before);
    assert_eq!(mac.state(), CloudState::NotConnected);
    Ok(())
}

#[test]
pub(super) fn e117_a_copy_that_is_already_there_is_asked_about_first() -> Test {
    let (remote, _mac, _phone) = pair()?;
    let second = Device::with_a_space("iPad")?;
    let asked = second
        .engine
        .connect_cloud(&request(&remote.address(), "iPad"))?;
    assert!(
        matches!(
            &asked,
            CloudOutcome::Refused { why: CloudRefusal::AlreadyACopy { found } } if found.trees == 1
        ),
        "{asked:?}"
    );
    Ok(())
}

#[test]
pub(super) fn e117_the_first_upload_says_which_tree_goes() -> Test {
    let remote = Remote::new()?;
    let mac = Device::with_a_space("Mac")?;
    mac.engine
        .connect_cloud(&request(&remote.address(), "Mac"))?;
    let held = hold(&remote)?;
    let engine = mac.engine.clone();
    let upload = std::thread::spawn(move || engine.cloud_catch_up());
    let told = (0..600).find_map(|_| {
        std::thread::sleep(std::time::Duration::from_millis(20));
        match mac.state() {
            CloudState::CatchingUp {
                progress: Some(all),
                ..
            } if all.done == all.total => all.tree,
            _ => None,
        }
    });
    fs::remove_file(held)?;
    upload.join().map_err(|_| "the upload broke")?;
    assert_eq!(told.as_deref(), Some("Tidewater"));
    assert_eq!(mac.state(), CloudState::UpToDate);
    Ok(())
}

#[test]
pub(super) fn e118_an_address_that_cannot_be_entered_says_why_and_uploads_nothing() -> Test {
    let mac = Device::with_a_space("Mac")?;
    for (address, expected) in [
        ("git@example.invalid:x", CloudRefusal::BadAddress),
        ("https://nora:key@127.0.0.1/x.git", CloudRefusal::BadAddress),
        ("/nothing/is/here", CloudRefusal::BadAddress),
        ("https://127.0.0.1:1/x.git", CloudRefusal::Offline),
    ] {
        let told = mac.engine.connect_cloud(&request(address, "Mac"))?;
        assert!(
            matches!(&told, CloudOutcome::Refused { why } if *why == expected),
            "{address}: {told:?}"
        );
        assert_eq!(mac.state(), CloudState::NotConnected);
    }
    Ok(())
}

#[test]
pub(super) fn e119_a_space_inside_icloud_is_not_connected_until_it_is_moved() -> Test {
    let remote = Remote::new()?;
    let folder = tempfile::tempdir()?;
    let drive = fs::canonicalize(folder.path())?.join("Library/Mobile Documents/Space");
    write(&drive, "vivarium.yml", "vivarium: 1\nkind: author-space\n")?;
    let (engine, _events) = opened(&drive)?;
    let told = engine.connect_cloud(&request(&remote.address(), "Mac"))?;
    assert!(
        matches!(
            told,
            CloudOutcome::Refused {
                why: CloudRefusal::InICloud
            }
        ),
        "{told:?}"
    );
    assert!(remote.head().is_err(), "nothing was uploaded");
    let moved = fs::canonicalize(folder.path())?.join("Space");
    engine.move_space_out_of_icloud(&moved.to_string_lossy())?;
    let told = engine.connect_cloud(&request(&remote.address(), "Mac"))?;
    assert!(matches!(told, CloudOutcome::Done { .. }), "{told:?}");
    Ok(())
}

#[test]
pub(super) fn e116_a_folder_s_own_word_of_a_copy_is_not_obeyed() -> Test {
    let remote = Remote::new()?;
    let mac = Device::with_a_space("Mac")?;
    mac.connect(&remote)?;
    let before = remote.head()?;
    // The same folder, opened by an installation that never connected it.
    let (engine, _events) = engine("iPad")?;
    engine.open_space(&mac.root);
    mac.write(PART, &BEFORE.replace("came in", "went out"))?;
    engine.cloud_catch_up();
    engine.cloud_tick();
    assert_eq!(engine.cloud_status().state, CloudState::NotConnected);
    assert_eq!(remote.head()?, before);
    Ok(())
}

#[test]
pub(super) fn e116_a_setting_of_the_folder_never_turns_the_talk_elsewhere() -> Test {
    let remote = Remote::new()?;
    let mac = Device::with_a_space("Mac")?;
    mac.connect(&remote)?;
    let elsewhere = Remote::new()?;
    let key = format!("url.{}.insteadOf", elsewhere.address());
    git(&mac.root, &["config", &key, &remote.address()])?;
    let before = remote.head()?;
    mac.change(PART, "came in", "went out")?;
    mac.catch_up();
    assert!(elsewhere.head().is_err(), "it went elsewhere");
    // The computer's git would obey the setting, so it is not asked to talk. A phone's talk reads no setting of the folder.
    let (state, went_up) = match is_phone(mac.name) {
        true => (CloudState::UpToDate, true),
        false => (CloudState::Failed, false),
    };
    assert_eq!((mac.state(), remote.head()? != before), (state, went_up));
    Ok(())
}

#[test]
pub(super) fn a_device_named_in_another_alphabet_connects() -> Test {
    let remote = Remote::new()?;
    Device::with_a_space("Ноутбук Новака")?.connect(&remote)
}
