//! What comes while she writes or the folder cannot take it: it waits, and nothing of hers is written over.

use super::names::copy_also_holds;
use super::*;

/// «Al día» only when it is true: a space just opened says it is catching up until the copy has answered, and without a
/// connection that it waits.
#[test]
fn e132_a_space_just_opened_is_not_up_to_date_before_the_copy_answers() -> Test {
    let remote = Remote::new()?;
    let mac = Device::with_a_space("Mac")?;
    let notes = tempfile::tempdir()?;
    mac.engine.keep_cloud_notes_in(notes.path());
    mac.connect(&remote)?;
    mac.catch_up();
    assert_eq!(mac.state(), CloudState::UpToDate);
    // The app, started again.
    let (again, _events) = engine("Mac")?;
    again.keep_cloud_notes_in(notes.path());
    again.open_space(&mac.root);
    let status = again.cloud_status();
    assert!(
        matches!(status.state, CloudState::CatchingUp { .. }),
        "{:?}",
        status.state
    );
    fs::remove_dir_all(remote.0.path())?;
    again.cloud_catch_up();
    let state = again.cloud_status().state;
    assert!(
        !matches!(state, CloudState::UpToDate | CloudState::CatchingUp { .. }),
        "{state:?}"
    );
    Ok(())
}

/// Her editor holds words that are in no file yet: nothing is written under it, and what came lands once she is not typing.
#[test]
fn e132_what_comes_is_not_written_under_the_part_she_is_typing_in() -> Test {
    let (_remote, mac, phone) = pair()?;
    mac.change(PART, "came in", "went out")?;
    mac.catch_up();
    let before = phone.read(PART)?;
    let (work, branch) = PART.split_once('/').ok_or("no work")?;
    phone.engine.open_branch(work, branch)?;
    phone.engine.still_typing();
    phone.catch_up();
    assert_eq!(phone.read(PART)?, before);
    assert_ne!(phone.state(), CloudState::UpToDate);
    phone.engine.close_work();
    phone.catch_up();
    assert!(phone.read(PART)?.contains("went out"));
    Ok(())
}

const SCAN: &str = "tidewater/notes/scan.txt";

fn grown() -> String {
    "g".repeat(70 * 1024)
}

/// The other device, the copy and her own folder, after the file on the Mac stops fitting.
fn assert_keeps_the_last(remote: &Remote, mac: &Device, phone: &Device, last: &str) -> Test {
    for device in [mac, phone, mac, phone] {
        device.catch_up();
        assert_eq!(device.state(), CloudState::UpToDate, "{}", device.name);
    }
    assert_eq!(phone.read(SCAN)?, last);
    assert_eq!(
        git(remote.0.path(), &["show", &format!("main:{SCAN}")])?,
        last
    );
    assert!(phone.status().questions.is_empty());
    let left = mac.status().left_out;
    let told = |file: &CloudFile| file.path == SCAN && file.why == CloudLeftWhy::TooBig;
    assert!(left.iter().any(told), "{left:?}");
    Ok(())
}

#[test]
fn e129_a_file_that_stops_fitting_is_not_taken_from_the_other_devices() -> Test {
    let (remote, mac, phone) = pair()?;
    mac.write(SCAN, "Small.\n")?;
    mac.catch_up();
    phone.catch_up();
    mac.write(SCAN, &grown())?;
    assert_keeps_the_last(&remote, &mac, &phone, "Small.\n")?;
    phone.change(PART, "came in", "went out")?;
    assert_keeps_the_last(&remote, &mac, &phone, "Small.\n")?;
    assert_eq!(mac.read(SCAN)?, grown());
    // When it fits again it goes up.
    mac.write(SCAN, "Small again.\n")?;
    mac.catch_up();
    phone.catch_up();
    assert_eq!(phone.read(SCAN)?, "Small again.\n");
    Ok(())
}

#[test]
fn e129_a_file_over_a_limit_it_was_sent_under_stays_as_the_copy_has_it() -> Test {
    let (remote, mac, phone) = pair()?;
    let sent = "s".repeat(70 * 1024);
    copy_also_holds(&remote, SCAN, &sent)?;
    mac.catch_up();
    phone.catch_up();
    assert_eq!(mac.read(SCAN)?, sent);
    mac.write(SCAN, &grown())?;
    assert_keeps_the_last(&remote, &mac, &phone, &sent)?;
    assert_eq!(mac.read(SCAN)?, grown());
    Ok(())
}

/// Cause 1 of the second read, by its other steps: a removal, a new file and a rename of only its spelling, each saved by her
/// while the landing writes.
#[test]
fn e132_what_she_saves_while_a_landing_writes_is_never_written_over() -> Test {
    for case in ["removed", "new", "respelt", "changed"] {
        saved_while_it_lands(case)?;
    }
    Ok(())
}

/// Whoever checks a work reads its files under their lock, and nothing changes them meanwhile: what comes from the copy waits too.
#[test]
fn nothing_lands_in_a_work_while_its_files_are_read() -> Test {
    let (_remote, mac, phone) = pair()?;
    phone.change(PART, "came in", "went out")?;
    phone.catch_up();
    let work = store::Directory::open(&mac.root.join("tidewater"))?;
    let (engine, (reads, read)) = (mac.engine.clone(), std::sync::mpsc::channel());
    let turn = std::thread::spawn(move || {
        // As another instance of Vivarium holds them.
        let starts = move || {
            let folder = work.reopen();
            drop(reads.send(folder.and_then(|folder| folder.lock().map(|()| folder))));
        };
        DURING.set(Some(("landing", Box::new(starts))));
        engine.cloud_catch_up();
    });
    let reading = read.recv()??;
    std::thread::sleep(Duration::from_millis(500));
    assert!(mac.read(PART)?.contains("came in"), "it landed meanwhile");
    drop(reading);
    turn.join().map_err(|_| "the turn stopped")?;
    assert!(mac.read(PART)?.contains("went out"));
    Ok(())
}

/// What the iPhone does to the file of this case, and where she saves meanwhile.
fn changed_on_the_iphone(phone: &Device, case: &str) -> Made<&'static str> {
    let door = "tidewater/notes/door.md";
    Ok(match case {
        "removed" => {
            fs::remove_file(phone.root.join(door))?;
            door
        }
        "new" => {
            phone.write("tidewater/notes/oar.md", "Oar.\n")?;
            "tidewater/notes/oar.md"
        }
        "respelt" => {
            let notes = phone.root.join("tidewater/notes");
            fs::rename(notes.join("door.md"), notes.join("Door.md"))?;
            door
        }
        _ => {
            phone.write(door, "Open.\n")?;
            door
        }
    })
}

fn saved_while_it_lands(case: &str) -> Test {
    let door = "tidewater/notes/door.md";
    let (_remote, mac, phone) = pair()?;
    phone.write(door, "Shut.\n")?;
    phone.catch_up();
    mac.catch_up();
    let at = changed_on_the_iphone(&phone, case)?;
    phone.catch_up();
    let saved = (at.to_owned(), "Iris was here.\n".to_owned());
    MEANWHILE.set(Some(saved));
    mac.catch_up();
    MEANWHILE.set(None);
    assert_eq!(mac.read(at)?, "Iris was here.\n", "{case}: as it lands");
    for device in [&mac, &phone, &mac] {
        device.catch_up();
    }
    assert_eq!(mac.state(), CloudState::UpToDate, "{case}");
    let held = [&mac, &phone].map(|device| {
        let asked = !device.status().questions.is_empty();
        let said = ["door.md", "Door.md", "oar.md", "oar-2.md", "door-2.md"]
            .iter()
            .any(|name| {
                let read = device.read(&format!("tidewater/notes/{name}"));
                read.is_ok_and(|text| text.contains("Iris"))
            });
        said || asked
    });
    assert_eq!(held, [true, true], "{case}: her words or a question");
    Ok(())
}

/// Cause 4: what the folder does not take is said, is not «Al día», is never read as her change, and lands when it can.
#[test]
fn e132_a_file_the_folder_does_not_take_waits_and_lands_when_it_can() -> Test {
    let (_remote, mac, phone) = locked_and_changed()?;
    assert_eq!(mac.state(), CloudState::NotBrought);
    let waits = mac.status().left_out;
    assert!(
        waits.iter().any(|file| file.path == ROPE),
        "it is not said: {waits:?}"
    );
    phone.catch_up();
    assert_eq!(phone.read(ROPE)?, "Lantern.\n", "her change was undone");
    flag(&mac, "nouchg")?;
    mac.catch_up();
    assert_eq!(mac.read(ROPE)?, "Lantern.\n");
    assert_eq!(mac.state(), CloudState::UpToDate, "{:?}", mac.status());
    assert!(mac.status().left_out.is_empty());
    Ok(())
}

/// Cause 4: changed by her while it waited, it is joined with what the version holds, or asked about.
#[test]
fn e132_a_file_she_changes_while_it_waits_is_asked_about() -> Test {
    let (_remote, mac, phone) = locked_and_changed()?;
    flag(&mac, "nouchg")?;
    mac.write(ROPE, "Sail.\n")?;
    for device in [&mac, &mac, &phone, &mac] {
        device.catch_up();
    }
    for device in [&mac, &phone] {
        let text = device.read(ROPE)?;
        let asked = device.status().questions;
        assert_eq!(asked.len(), 1, "{}: {text} {asked:?}", device.name);
        let passages = format!("{:?}", asked[0].passages);
        assert!(
            passages.contains("Sail") && passages.contains("Lantern"),
            "{passages}"
        );
    }
    Ok(())
}

/// Cause 4: with the note damaged, its copy says it; with neither, nothing goes up.
#[test]
fn e132_a_damaged_note_of_what_waits_takes_nothing_for_hers() -> Test {
    let (_remote, mac, phone) = locked_and_changed()?;
    let notes = mac.root.join(".git/vivarium-cloud-unwritten");
    fs::write(notes.join("note.json"), "{")?;
    mac.catch_up();
    phone.catch_up();
    assert_eq!(phone.read(ROPE)?, "Lantern.\n");
    fs::write(notes.join("note.json"), "{")?;
    fs::write(notes.join("note.bak.json"), "{")?;
    mac.write("tidewater/notebook/notes/mine.md", "Mine.\n")?;
    mac.catch_up();
    phone.catch_up();
    assert_eq!(phone.read(ROPE)?, "Lantern.\n");
    assert_ne!(mac.state(), CloudState::UpToDate);
    flag(&mac, "nouchg")?;
    Ok(())
}

/// Cause 4: the note of what waits keeps ids and not the files, however big they are.
#[test]
fn e132_the_note_of_what_waits_stays_small_whatever_the_file_weighs() -> Test {
    let (_remote, mac, phone) = pair()?;
    let big = "Rope. ".repeat(6_000);
    mac.write(ROPE, &big)?;
    mac.catch_up();
    phone.catch_up();
    flag(&mac, "uchg")?;
    phone.write(ROPE, &format!("{big}Lantern.\n"))?;
    phone.catch_up();
    mac.catch_up();
    mac.catch_up();
    assert_eq!(mac.state(), CloudState::NotBrought, "{:?}", mac.status());
    let note = mac.root.join(".git/vivarium-cloud-unwritten/note.json");
    let weighs = fs::metadata(note)?.len();
    assert!(weighs < 2_000, "{weighs}");
    // Git's own cleaning takes nothing the note names.
    git(&mac.root, &["gc", "--quiet", "--prune=now"])?;
    flag(&mac, "nouchg")?;
    mac.catch_up();
    assert!(mac.read(ROPE)?.ends_with("Lantern.\n"));
    assert_eq!(mac.state(), CloudState::UpToDate, "{:?}", mac.status());
    Ok(())
}

fn with_no_hashing(turn: impl FnOnce()) {
    HASH_FAILS.set(true);
    turn();
    HASH_FAILS.set(false);
}

/// Cause 4: when git cannot keep what is to be written, that is not «the version takes the file away».
#[test]
fn e132_a_version_git_could_not_keep_takes_nothing_away() -> Test {
    let (_remote, mac, phone) = pair()?;
    mac.write(ROPE, "Rope.\n")?;
    mac.catch_up();
    phone.catch_up();
    flag(&mac, "uchg")?;
    phone.write(ROPE, "Lantern.\n")?;
    phone.catch_up();
    with_no_hashing(|| mac.catch_up());
    flag(&mac, "nouchg")?;
    assert_eq!(mac.state(), CloudState::Failed, "{:?}", mac.status());
    assert_eq!(mac.read(ROPE)?, "Rope.\n");
    assert!(!mac.root.join(".git/vivarium-cloud-unwritten").exists());
    for device in [&mac, &mac, &phone] {
        device.catch_up();
    }
    assert_eq!(mac.read(ROPE)?, "Lantern.\n");
    assert_eq!(phone.read(ROPE)?, "Lantern.\n");
    Ok(())
}

/// Cause 4: with no id for what the disk holds, it is neither hers nor the same: the file waits and nothing of it goes up.
#[test]
fn e132_a_file_git_cannot_name_waits_and_is_not_taken_for_her_change() -> Test {
    let (_remote, mac, phone) = locked_and_changed()?;
    flag(&mac, "nouchg")?;
    with_no_hashing(|| mac.catch_up());
    assert_eq!(mac.read(ROPE)?, "Rope.\n");
    phone.catch_up();
    assert_eq!(
        phone.read(ROPE)?,
        "Lantern.\n",
        "the old text went up as hers"
    );
    mac.catch_up();
    assert_eq!(mac.read(ROPE)?, "Lantern.\n");
    assert_eq!(mac.state(), CloudState::UpToDate, "{:?}", mac.status());
    Ok(())
}
