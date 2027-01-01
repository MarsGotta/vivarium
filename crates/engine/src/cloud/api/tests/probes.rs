//! What the copy had not been tried against: clocks that are wrong, a device that comes back weeks later, two Vivarium on one
//! folder, and things deleted while a turn is under way.

use super::both_ways::{ROPE, flag, locked_and_changed};
use super::*;
use crate::cloud::api::land::DURING;
use crate::cloud::payload::{CloudAnswer, CloudState};
use crate::engine::{Engine, EngineEvent};
use crate::store::SKEW;

const DAY: i64 = 86_400;
const DOOR: &str = "tidewater/notes/door.md";

/// Catches up with the device's own clock.
fn on_clock(device: &Device, skew: i64) {
    SKEW.set(skew);
    device.catch_up();
    SKEW.set(0);
}

/// Every text she can read on the device, with the versions its questions name.
pub(super) fn readable(device: &Device) -> Made<String> {
    Ok(files_said(&device.root)? + &asked_said(device)?)
}

fn files_said(folder: &Path) -> Made<String> {
    let mut said = String::new();
    for entry in fs::read_dir(folder)? {
        let entry = entry?;
        let kind = entry.file_type()?;
        if kind.is_dir() && entry.file_name() != ".git" {
            said.push_str(&files_said(&entry.path())?);
        } else if kind.is_file() {
            said.push_str(&String::from_utf8_lossy(&fs::read(entry.path())?));
        }
    }
    Ok(said)
}

fn asked_said(device: &Device) -> Made<String> {
    let mut said = String::new();
    for question in device.status().questions {
        let file = device.read(&format!(".vivarium/questions/{}.json", question.id))?;
        let told: serde_json::Value = serde_json::from_str(&file)?;
        for version in ["ours", "theirs"]
            .iter()
            .filter_map(|side| told[*side].as_str())
        {
            said.push_str(&git(&device.root, &["cat-file", "blob", version])?);
        }
    }
    Ok(said)
}

/// Each device is up to date and reads every one of these.
fn all_read(devices: &[&Device], words: &[&str]) -> Test {
    for device in devices {
        reads(device, words)?;
    }
    Ok(())
}

fn reads(device: &Device, words: &[&str]) -> Test {
    let status = device.status();
    if status.state != CloudState::UpToDate {
        return Err(format!("{}: {status:?}", device.name).into());
    }
    let said = readable(device)?;
    match words.iter().find(|word| !said.contains(**word)) {
        None => Ok(()),
        Some(word) => {
            let held = git(
                &device.root,
                &["log", "--all", "--format=%h %s", "-S", word],
            )?;
            Err(format!("{}: {word} is nowhere; in: {held}", device.name).into())
        }
    }
}

#[test]
fn e132_clocks_a_day_apart_lose_no_word() -> Test {
    clocks(DAY, -DAY)?;
    clocks(-DAY, DAY)
}

/// The Mac and the iPhone write the same note, each by its own clock.
fn clocks(ahead: i64, behind: i64) -> Test {
    let (_remote, mac, phone) = pair()?;
    mac.write(DOOR, "Shut.\n")?;
    on_clock(&mac, ahead);
    on_clock(&phone, behind);
    for round in 0..3 {
        mac.write(DOOR, &format!("Mac{round}.\n"))?;
        phone.write(DOOR, &format!("Phone{round}.\n"))?;
        on_clock(&mac, ahead);
        on_clock(&phone, behind);
        on_clock(&mac, ahead);
        keeps_both(&phone, behind)?;
        on_clock(&mac, ahead);
    }
    settle_on_clocks(&mac, &phone, (ahead, behind));
    all_read(&[&mac, &phone], &["Mac2", "Phone2"])?;
    assert_eq!(mac.read(DOOR)?, phone.read(DOOR)?, "{ahead}");
    assert_eq!(mac.status().questions.len(), phone.status().questions.len());
    Ok(())
}

fn settle_on_clocks(mac: &Device, phone: &Device, (ahead, behind): (i64, i64)) {
    for _ in 0..3 {
        on_clock(phone, behind);
        on_clock(mac, ahead);
    }
}

/// Answers the first question the device has, when it has one.
fn keeps_both(device: &Device, skew: i64) -> Test {
    if let Some(question) = device.status().questions.first() {
        SKEW.set(skew);
        device
            .engine
            .answer_cloud_question(&question.id, CloudAnswer::Both)?;
        on_clock(device, skew);
    }
    Ok(())
}

/// What the iPhone wrote four weeks ago, without a connection.
fn four_weeks_ago(phone: &Device) -> Test {
    SKEW.set(-28 * DAY);
    phone.write(DOOR, "Ajar, said the iPhone.\n")?;
    phone.write(PART, &BEFORE.replace("came in", "crept in"))?;
    phone.write("neap/notes/oar.md", "Oar, mended.\n")?;
    phone.write("neap/notes/sail.md", "Sail.\n")?;
    let kept = phone.engine.record_for_the_copy(&phone.root);
    SKEW.set(0);
    kept.map(|_| ()).ok_or_else(|| "not recorded".into())
}

/// Thirty days of the Mac: a note written over and over, a part moved, a tree thrown away.
fn a_month_on_the_mac(mac: &Device) -> Test {
    for day in (0..30).rev() {
        SKEW.set(-day * DAY);
        mac.write(DOOR, &format!("Day {day}.\n"))?;
        mac.write(&format!("tidewater/notes/day-{day}.md"), "A day.\n")?;
        if day == 15 {
            fs::remove_file(mac.root.join(PART))?;
            fs::remove_dir_all(mac.root.join("neap"))?;
        }
        on_clock(mac, -day * DAY);
    }
    Ok(())
}

#[test]
fn e132_a_device_back_after_weeks_keeps_what_it_wrote_and_what_was_written() -> Test {
    let (_remote, mac, phone) = pair()?;
    mac.write("neap/index.md", "---\ntitle: Neap\n---\n")?;
    mac.write("neap/notes/oar.md", "Oar.\n")?;
    mac.write(DOOR, "Shut.\n")?;
    mac.catch_up();
    phone.catch_up();
    four_weeks_ago(&phone)?;
    a_month_on_the_mac(&mac)?;
    for device in [&phone, &mac, &phone, &mac, &phone] {
        device.catch_up();
    }
    let words = ["Ajar", "crept in", "Oar, mended", "Sail.", "Day 0."];
    all_read(&[&mac, &phone], &words)
}

/// Another Vivarium with the same folder open.
fn second(device: &Device) -> Made<(Engine, mpsc::Receiver<EngineEvent>)> {
    opened(&device.root)
}

#[test]
fn e132_two_vivarium_on_one_folder_taking_turns_lose_no_word() -> Test {
    let (_remote, mac, phone) = pair()?;
    let (other, _events) = second(&mac)?;
    for round in 0..4 {
        mac.write(DOOR, &format!("First{round}.\n"))?;
        phone.write(
            &format!("tidewater/notes/p{round}.md"),
            &format!("Phone{round}.\n"),
        )?;
        phone.catch_up();
        other.cloud_catch_up();
        mac.write(
            &format!("tidewater/notes/m{round}.md"),
            &format!("Second{round}.\n"),
        )?;
        mac.catch_up();
        phone.catch_up();
    }
    other.cloud_catch_up();
    mac.catch_up();
    phone.catch_up();
    let words = ["First3", "Second0", "Second3", "Phone0", "Phone3"];
    all_read(&[&mac, &phone], &words)
}

#[test]
fn e132_two_vivarium_on_one_folder_at_once_lose_no_word() -> Test {
    let (_remote, mac, phone) = pair()?;
    let (other, _events) = second(&mac)?;
    let (stop, stopped) = mpsc::channel::<()>();
    let turns = std::thread::spawn(move || {
        while stopped.try_recv().is_err() {
            other.cloud_catch_up();
        }
    });
    let mut words = Vec::new();
    for round in 0..12 {
        for (device, who) in [(&mac, "Mine"), (&phone, "Theirs")] {
            let word = format!("{who}{round}.");
            device.write(
                &format!("tidewater/notes/{who}-{round}.md"),
                &format!("{word}\n"),
            )?;
            words.push(word);
            device.catch_up();
        }
    }
    let _ = stop.send(());
    turns.join().map_err(|_| "the other stopped")?;
    for device in [&mac, &phone, &mac, &phone] {
        device.catch_up();
    }
    let words: Vec<&str> = words.iter().map(String::as_str).collect();
    all_read(&[&mac, &phone], &words)
}

/// The Mac and the iPhone each with something new, and `does` to the Mac's folder at one point of its turn.
fn during_a_turn(at: &'static str, does: fn(&Path)) -> Made<(Remote, Device, Device)> {
    let (remote, mac, phone) = pair()?;
    mac.write("neap/index.md", "---\ntitle: Neap\n---\n")?;
    mac.write("neap/notes/oar.md", "Oar.\n")?;
    mac.catch_up();
    phone.catch_up();
    phone.write(PART, &BEFORE.replace("came in", "crept in"))?;
    phone.write("neap/notes/sail.md", "Sail, said the iPhone.\n")?;
    phone.catch_up();
    mac.write(DOOR, "Ajar, said the Mac.\n")?;
    let root = mac.root.clone();
    DURING.set(Some((at, Box::new(move || does(&root)))));
    mac.catch_up();
    let ran = DURING.take().is_none();
    assert!(ran, "{at}: the turn never got there");
    Ok((remote, mac, phone))
}

fn the_part_goes(root: &Path) {
    drop(fs::remove_file(root.join(PART)));
}

fn a_tree_goes(root: &Path) {
    drop(fs::remove_dir_all(root.join("neap")));
}

const POINTS: [&str; 4] = ["record", "found", "landing", "send"];

#[test]
fn e132_what_is_deleted_while_a_turn_runs_loses_no_word() -> Test {
    for (what, does) in [("part", the_part_goes as fn(&Path)), ("tree", a_tree_goes)] {
        for at in POINTS {
            deleted_at(what, at, does)?;
        }
    }
    Ok(())
}

fn deleted_at(what: &str, at: &'static str, does: fn(&Path)) -> Test {
    let (_remote, mac, phone) = during_a_turn(at, does)?;
    for device in [&mac, &phone, &mac, &phone, &mac] {
        device.catch_up();
    }
    // By «send» the Mac has the iPhone's words: taking away then what holds them is taking them out.
    let seen = |lost: &str| at == "send" && what == lost;
    let words = [
        if seen("part") { "" } else { "crept in" },
        if seen("tree") { "" } else { "Sail, said" },
        "Ajar, said",
    ];
    all_read(&[&mac, &phone], &words).map_err(|error| format!("{what} {at}: {error}"))?;
    assert_eq!(mac.read(PART).ok(), phone.read(PART).ok(), "{at}");
    Ok(())
}

fn the_space_goes(root: &Path) {
    drop(fs::rename(root, root.with_extension("away")));
}

#[test]
fn e132_a_space_taken_away_while_a_turn_runs_leaves_the_copy_whole() -> Test {
    for at in POINTS {
        space_taken_at(at)?;
    }
    Ok(())
}

fn space_taken_at(at: &'static str) -> Test {
    let (remote, mac, phone) = during_a_turn(at, the_space_goes)?;
    mac.catch_up();
    phone.catch_up();
    let kept = remote.files()?;
    let paths = [PART, "neap/notes/sail.md", "neap/notes/oar.md", NORA];
    let left = paths
        .iter()
        .find(|path| !kept.iter().any(|file| file == *path));
    assert_eq!(left, None, "{at}: it left the copy");
    // Back where it was, it goes on.
    drop(fs::remove_dir_all(&mac.root));
    fs::rename(mac.root.with_extension("away"), &mac.root)?;
    for device in [&mac, &phone, &mac, &phone] {
        device.catch_up();
    }
    let words = ["crept in", "Sail, said", "Ajar, said"];
    all_read(&[&mac, &phone], &words).map_err(|error| format!("{at}: {error}").into())
}

/// Both copies of the note of what waits cannot be read.
fn spoil_the_note(device: &Device) -> Test {
    for name in ["note.json", "note.bak.json"] {
        let file = device.root.join(".git/vivarium-cloud-unwritten").join(name);
        assert!(file.exists(), "{name}");
        fs::write(file, "{ half")?;
    }
    Ok(())
}

fn travels_with_the_note_spoilt(lose_the_ref: bool) -> Test {
    let (_remote, mac, phone) = locked_and_changed()?;
    spoil_the_note(&mac)?;
    if lose_the_ref {
        git(&mac.root, &["update-ref", "-d", "refs/vivarium/unwritten"])?;
    }
    mac.write(DOOR, "Written on the Mac.\n")?;
    phone.write("tidewater/notes/oar.md", "Written on the iPhone.\n")?;
    for device in [&phone, &mac, &phone, &mac, &phone] {
        device.catch_up();
    }
    the_rest_travelled(&mac, &phone)?;
    lands_once_unlocked(&mac, &phone)
}

fn lands_once_unlocked(mac: &Device, phone: &Device) -> Test {
    flag(mac, "nouchg")?;
    for device in [mac, mac, phone] {
        device.catch_up();
    }
    let read = [mac.read(ROPE)?, phone.read(ROPE)?];
    assert_eq!(read, ["Lantern.\n", "Lantern.\n"]);
    Ok(())
}

/// What each reads of the other's, and of the file the Mac has locked.
fn what_reached(mac: &Device, phone: &Device) -> Made<[String; 3]> {
    let door = phone.read(DOOR)?;
    let oar = mac.read("tidewater/notes/oar.md")?;
    Ok([door, oar, phone.read(ROPE)?])
}

/// What each wrote elsewhere reached the other, the locked file did not go back up, and it is said.
fn the_rest_travelled(mac: &Device, phone: &Device) -> Test {
    let status = mac.status();
    let read = what_reached(mac, phone)?;
    let there = [
        "Written on the Mac.\n",
        "Written on the iPhone.\n",
        "Lantern.\n",
    ];
    assert_eq!(read, there, "{status:?}");
    let said = status.left_out.iter().any(|file| file.path == ROPE);
    assert!(said, "not said: {status:?}");
    Ok(())
}

#[test]
fn e132_a_note_that_cannot_be_read_stops_nothing_else_and_is_said() -> Test {
    travels_with_the_note_spoilt(false)?;
    travels_with_the_note_spoilt(true)
}
