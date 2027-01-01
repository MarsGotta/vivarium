//! A copy that is gone, or disconnected.

use super::*;

#[test]
pub(super) fn e130_a_copy_that_is_gone_is_said_and_the_space_stays_whole() -> Test {
    let remote = Remote::new()?;
    let mac = Device::with_a_space("Mac")?;
    mac.connect(&remote)?;
    let address = remote.address();
    drop(remote);
    mac.catch_up();
    assert_eq!(mac.state(), CloudState::Gone);
    assert_eq!(mac.read(PART)?, BEFORE);
    // An empty repository in its place is not filled by itself either.
    fs::create_dir_all(&address)?;
    git(Path::new(&address), &["init", "--quiet", "--bare", "."])?;
    mac.engine.cloud_upload();
    assert_eq!(mac.state(), CloudState::Gone);
    fs::remove_dir_all(&address)?;
    Ok(())
}

fn kept_what_she_has(device: &Device) -> Test {
    assert!(device.read(PART)?.contains("went out"));
    assert!(!device.engine.cloud_changes()?.is_empty(), "the list stays");
    Ok(())
}

fn connects_again(mac: &Device, remote: &Remote, before: &str) -> Test {
    mac.connect(remote)?;
    assert_eq!(mac.state(), CloudState::UpToDate);
    assert_ne!(remote.head()?, before);
    Ok(())
}

/// The thread of the copy keeps nothing of the engine it works for, and ends with it.
#[test]
pub(super) fn the_thread_of_the_copy_ends_with_its_engine() -> Test {
    let (engine, _events) = engine("Mac")?;
    engine.start_cloud()?;
    let state = std::sync::Arc::downgrade(&engine.state);
    drop(engine);
    let deadline = std::time::Instant::now() + Duration::from_secs(10);
    while state.strong_count() > 0 {
        assert!(std::time::Instant::now() < deadline, "it holds the engine");
        std::thread::sleep(Duration::from_millis(50));
    }
    Ok(())
}

#[test]
pub(super) fn e131_disconnecting_stops_and_deletes_nothing() -> Test {
    let remote = Remote::new()?;
    let mac = Device::with_a_space("Mac")?;
    mac.connect(&remote)?;
    let before = remote.head()?;
    mac.engine.disconnect_cloud()?;
    assert_eq!(mac.state(), CloudState::NotConnected);
    mac.change(PART, "came in", "went out")?;
    mac.catch_up();
    assert_eq!(remote.head()?, before);
    kept_what_she_has(&mac)?;
    connects_again(&mac, &remote, &before)
}
