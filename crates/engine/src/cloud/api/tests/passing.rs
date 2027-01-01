//! Versions go up and arrive by themselves.

use super::*;

#[test]
pub(super) fn e120_a_new_version_goes_up_by_itself() -> Test {
    let remote = Remote::new()?;
    let mac = Device::with_a_space("Mac")?;
    mac.connect(&remote)?;
    mac.engine.cloud_tick();
    let before = remote.head()?;
    mac.write(PART, &BEFORE.replace("came in", "went out"))?;
    mac.engine
        .record_for_the_copy(&mac.root)
        .ok_or("not recorded")?;
    mac.engine.cloud_tick();
    assert_ne!(remote.head()?, before);
    assert_eq!(mac.state(), CloudState::UpToDate);
    Ok(())
}

/// Every return to the window asks for a turn. The ones asked while another runs are one turn after it, not one each.
#[test]
pub(super) fn e122_coming_back_many_times_during_a_turn_asks_for_one_more() -> Test {
    let (_remote, mac, _phone) = pair()?;
    let quiet = std::time::Duration::from_secs(2);
    let changes = |wait| std::iter::from_fn(|| mac.events.recv_timeout(wait).ok()).count();
    changes(std::time::Duration::ZERO);
    mac.catch_up();
    let one_turn = changes(std::time::Duration::ZERO);
    // A version that is being recorded keeps the first turn from going on.
    let recording = lock(&mac.engine.recording);
    mac.engine.start_cloud()?;
    for _ in 0..20 {
        mac.engine.cloud_come_back();
        std::thread::sleep(std::time::Duration::from_millis(10));
    }
    drop(recording);
    // The one under way, one for all the others, and the first look at a space just opened.
    let told = changes(quiet);
    assert!(told <= 3 * one_turn, "{told} changes, {one_turn} a turn");
    Ok(())
}

#[test]
pub(super) fn e121_what_was_written_on_another_device_arrives_without_a_notice_of_outside_changes()
-> Test {
    let (_remote, mac, phone) = pair()?;
    phone.write("tidewater/notes/idea.md", "Let it ring.\n")?;
    phone.catch_up();
    mac.catch_up();
    assert_eq!(mac.read("tidewater/notes/idea.md")?, "Let it ring.\n");
    let days = mac.engine.cloud_changes()?;
    let change = days
        .iter()
        .flat_map(|day| &day.changes)
        .find(|change| {
            change
                .files
                .iter()
                .any(|file| file.path == "tidewater/notes/idea.md")
        })
        .ok_or("not listed")?;
    assert_eq!(change.device.as_deref(), Some("iPhone"));
    assert!(!change.here);
    let told: Vec<EngineEvent> = mac.events.try_iter().collect();
    assert!(told.iter().any(
        |event| matches!(event, EngineEvent::Cloud(CloudEvent::Arrived { device, .. }) if device == "iPhone")
    ));
    assert!(!told.iter().any(|event| matches!(
        event,
        EngineEvent::Writing(WritingEvent::FilesChangedOutside(_))
    )));
    Ok(())
}

#[test]
pub(super) fn e122_without_a_connection_versions_wait_and_go_up_when_it_returns() -> Test {
    let remote = Remote::new()?;
    let mac = Device::with_a_space("Mac")?;
    mac.connect(&remote)?;
    mac.point_at("https://127.0.0.1:1/x.git")?;
    for text in ["went out", "stood still"] {
        mac.write(PART, &BEFORE.replace("came in", text))?;
        mac.engine
            .record_for_the_copy(&mac.root)
            .ok_or("not recorded")?;
    }
    mac.engine.cloud_upload();
    let status = mac.status();
    assert_eq!((status.state, status.pending), (CloudState::Waiting, 2));
    mac.point_at(&remote.address())?;
    mac.engine.cloud_upload();
    let status = mac.status();
    assert_eq!((status.state, status.pending), (CloudState::UpToDate, 0));
    Ok(())
}

#[test]
pub(super) fn e132_two_devices_pass_changes_with_the_first_one_away() -> Test {
    let (remote, _mac, phone) = pair()?;
    let pad = Device::brought("iPad", &remote)?;
    phone.change(PART, "came in", "went out")?;
    phone.catch_up();
    pad.catch_up();
    assert!(pad.read(PART)?.contains("went out"));
    Ok(())
}
