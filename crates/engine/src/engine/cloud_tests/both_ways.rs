//! A computer and a phone on the same copy, each way round: what one does, the other ends up with, byte for byte.

use super::*;

const COMPOSED: &str = "tidewater/N\u{fa}ria.md";
const DECOMPOSED: &str = "tidewater/Nu\u{301}ria.md";

/// Every file of a device that goes to the copy, by the bytes of its name.
fn files(device: &Device) -> Made<BTreeMap<String, Vec<u8>>> {
    let mut found = BTreeMap::new();
    let mut folders = vec![device.root.clone()];
    while let Some(folder) = folders.pop() {
        for entry in fs::read_dir(folder)? {
            let path = entry?.path();
            let name = path
                .strip_prefix(&device.root)?
                .to_string_lossy()
                .into_owned();
            if name == ".git" {
                continue;
            }
            if path.is_dir() {
                folders.push(path);
            } else if cloud::uploads(&name) {
                found.insert(name, fs::read(&path)?);
            }
        }
    }
    Ok(found)
}

/// Both catch up until there is nothing left to pass, and hold the same files.
fn same_on_both(mac: &Device, phone: &Device) -> Test {
    for _ in 0..2 {
        mac.catch_up();
        phone.catch_up();
    }
    let (ours, theirs) = (files(mac)?, files(phone)?);
    let names = |held: &BTreeMap<String, Vec<u8>>| held.keys().cloned().collect::<Vec<_>>();
    assert_eq!(names(&ours), names(&theirs));
    for (path, bytes) in &ours {
        assert_eq!(theirs.get(path), Some(bytes), "{path}");
    }
    Ok(())
}

/// A pair, and the two in the order of who acts first.
fn each_way(scenario: fn(&Device, &Device) -> Test) -> Test {
    PHONES.set(Phones::Named);
    for computer_first in [true, false] {
        let (_remote, mac, phone) = pair()?;
        let (one, other) = match computer_first {
            true => (&mac, &phone),
            false => (&phone, &mac),
        };
        scenario(one, other)?;
        same_on_both(&mac, &phone)?;
    }
    Ok(())
}

fn renamed_and_edited(one: &Device, other: &Device) -> Test {
    let moved = "tidewater/iris.md";
    fs::rename(one.root.join(NORA), one.root.join(moved))?;
    other.change(NORA, "blue", "red")?;
    one.catch_up();
    other.catch_up();
    assert!(!other.root.join(NORA).exists());
    assert!(other.read(moved)?.contains("red"));
    assert!(other.status().questions.is_empty());
    Ok(())
}

#[test]
fn e132_a_rename_on_one_side_takes_what_the_other_wrote_with_it() -> Test {
    each_way(renamed_and_edited)
}

fn accented(one: &Device, other: &Device) -> Test {
    one.write(DECOMPOSED, "Lena.\n")?;
    one.catch_up();
    other.catch_up();
    assert_eq!(other.read(COMPOSED)?, "Lena.\n");
    other.change(COMPOSED, "Lena", "Iris")?;
    other.catch_up();
    one.catch_up();
    assert_eq!(one.read(DECOMPOSED)?, "Iris.\n");
    assert!(one.status().questions.is_empty());
    Ok(())
}

#[test]
fn e132_a_name_with_an_accent_is_one_file_however_it_was_typed() -> Test {
    each_way(accented)
}

/// Each makes the file with the name typed its own way, before either has seen the other's.
fn accented_on_both(one: &Device, other: &Device) -> Test {
    one.write(DECOMPOSED, "Lena.\n")?;
    other.write(COMPOSED, "Theo.\n")?;
    one.catch_up();
    other.catch_up();
    let question = other.only_question()?;
    assert_eq!(question.kind, CloudQuestionKind::Passages);
    let kept = format!("{:?}", question.passages);
    assert!(kept.contains("Lena") && kept.contains("Theo"), "{kept}");
    other
        .engine
        .answer_cloud_question(&question.id, CloudAnswer::Both)?;
    other.catch_up();
    Ok(())
}

#[test]
fn e132_the_same_accented_name_made_on_both_loses_neither_text() -> Test {
    each_way(accented_on_both)
}

fn deleted_while_changed(one: &Device, other: &Device) -> Test {
    fs::remove_file(one.root.join(NORA))?;
    other.change(NORA, "blue", "red")?;
    one.catch_up();
    other.catch_up();
    let question = other.only_question()?;
    assert_eq!(question.kind, CloudQuestionKind::Deleted);
    assert!(other.read(NORA)?.contains("red"));
    other
        .engine
        .answer_cloud_question(&question.id, CloudAnswer::Keep)?;
    Ok(())
}

#[test]
fn e132_a_deletion_against_a_change_leaves_both_the_same_after_her_answer() -> Test {
    each_way(deleted_while_changed)
}

fn clone_without_files(remote: &Remote, run: &dyn Fn(&[&str]) -> Made<String>) -> Test {
    run(&["clone", "--quiet", "--no-checkout", &remote.address(), "."])?;
    run(&["update-ref", "refs/heads/main", "refs/remotes/origin/main"])?;
    run(&["symbolic-ref", "HEAD", "refs/heads/main"])?;
    run(&["read-tree", "HEAD"])?;
    Ok(())
}

/// Has the copy hold a second file under `path`, as a device whose disk tells the two spellings apart would.
fn copy_also_holds(remote: &Remote, path: &str, text: impl AsRef<[u8]>) -> Test {
    let clone = tempfile::tempdir()?;
    let at = clone.path();
    let apart = [
        "-c",
        "core.ignorecase=false",
        "-c",
        "core.precomposeunicode=false",
    ];
    let run = |args: &[&str]| git(at, &[&apart[..], args].concat());
    clone_without_files(remote, &run)?;
    let said = tempfile::NamedTempFile::new()?;
    fs::write(said.path(), text)?;
    let id = run(&["hash-object", "-w", &said.path().to_string_lossy()])?;
    let entry = format!("100644,{},{path}", id.trim());
    run(&["update-index", "--add", "--cacheinfo", &entry])?;
    let who = ["-c", "user.name=Other", "-c", "user.email=other@localhost"];
    run(&[&who[..], &["commit", "--quiet", "-m", "other"]].concat())?;
    run(&["push", "--quiet", "origin", "HEAD:main"])?;
    Ok(())
}

/// R6. A copy that already holds one name spelled two ways is folded into the one this device has, with what each says.
#[test]
fn e132_a_copy_that_holds_one_name_spelled_two_ways_is_folded_into_one() -> Test {
    for [kept, other] in [
        ["tidewater/notes/idea.md", "tidewater/notes/Idea.md"],
        [
            "tidewater/notes/caf\u{e9}.md",
            "tidewater/notes/cafe\u{301}.md",
        ],
    ] {
        let (remote, mac, phone) = pair()?;
        mac.write(kept, "What the Mac wrote.\n")?;
        mac.catch_up();
        phone.catch_up();
        mac.catch_up();
        copy_also_holds(&remote, other, "What the other wrote.\n")?;
        for device in [&mac, &phone, &mac] {
            device.catch_up();
            assert_eq!(device.state(), CloudState::UpToDate, "{kept}");
        }
        for device in [&mac, &phone] {
            let said = device.read(kept)?;
            assert!(said.contains("What the Mac wrote."), "{kept}: {said}");
            assert!(said.contains("What the other wrote."), "{kept}: {said}");
        }
        // One that downloads it afterwards lands its turns too.
        let third = Device::brought("iPad", &remote)?;
        third.catch_up();
        assert_eq!(third.state(), CloudState::UpToDate, "{kept}");
        let held = remote.files()?;
        let notes = held.iter().filter(|path| path.contains("notes/")).count();
        assert_eq!(notes, 1, "{held:?}");
    }
    Ok(())
}

/// The same two spellings holding files that are no text: neither writes over the other.
#[test]
fn e132_two_spellings_of_a_file_that_is_no_text_are_two_files() -> Test {
    let (remote, mac, phone) = pair()?;
    let kept = "tidewater/notes/map.bin";
    fs::write(mac.root.join("tidewater/notes").join("map.bin"), b"\0mac")
        .or_else(|_| mac.write(kept, "\0mac"))?;
    mac.catch_up();
    phone.catch_up();
    mac.catch_up();
    copy_also_holds(&remote, "tidewater/notes/Map.bin", b"\0\xffother")?;
    for device in [&mac, &phone, &mac] {
        device.catch_up();
        assert_eq!(device.state(), CloudState::UpToDate);
    }
    for device in [&mac, &phone] {
        assert_eq!(fs::read(device.root.join(kept))?, b"\0mac");
        let second = device.root.join("tidewater/notes/map-2.bin");
        assert_eq!(fs::read(second)?, b"\0\xffother");
    }
    Ok(())
}

/// Two spellings of a file of records are joined by their records, and stay what they were.
#[test]
fn e132_two_spellings_of_a_file_of_records_stay_records() -> Test {
    let (remote, mac, phone) = pair()?;
    mac.write("tidewater/.vivarium/seen.json", "{\"mac\": 1}\n")?;
    mac.write("tidewater/.vivarium/seen.jsonl", "{\"mac\": 1}\n")?;
    mac.catch_up();
    phone.catch_up();
    mac.catch_up();
    copy_also_holds(&remote, "tidewater/.vivarium/Seen.json", "{\"other\": 2}\n")?;
    copy_also_holds(
        &remote,
        "tidewater/.vivarium/Seen.jsonl",
        "{\"other\": 2}\n",
    )?;
    for device in [&mac, &phone, &mac] {
        device.catch_up();
        assert_eq!(device.state(), CloudState::UpToDate);
    }
    let whole = mac.read("tidewater/.vivarium/seen.json")?;
    let read: serde_json::Value = serde_json::from_str(&whole)?;
    assert_eq!(read, serde_json::json!({"mac": 1, "other": 2}));
    let log = mac.read("tidewater/.vivarium/seen.jsonl")?;
    assert_eq!(log, "{\"mac\": 1}\n{\"other\": 2}\n");
    Ok(())
}

/// Both change a file too big to be asked about, beside other things that can land. What the Mac wrote there.
fn clash_that_cannot_be_asked(mac: &Device, phone: &Device, file: &str) -> Made<String> {
    mac.write(file, "\0small")?;
    mac.catch_up();
    phone.catch_up();
    mac.catch_up();
    let big = format!("\0{}", "m".repeat(70 * 1024));
    mac.write(file, &big)?;
    phone.write(file, "\0phone")?;
    phone.change(PART, "came in", "stood still")?;
    phone.write("tidewater/notes/new.md", "From the phone.\n")?;
    mac.change("voice/index.md", "# Voice", "# Our voice")?;
    phone.catch_up();
    Ok(big)
}

fn assert_the_rest_landed(device: &Device) -> Test {
    let status = device.status();
    let name = &device.name;
    assert_eq!(status.state, CloudState::UpToDate, "{name} {status:?}");
    assert!(device.read(PART)?.contains("stood still"));
    assert!(device.read("voice/index.md")?.contains("# Our voice"));
    assert!(device.read("tidewater/notes/new.md")?.contains("phone"));
    assert_eq!(device.read("tidewater/notes/scan-2.bin")?, "\0phone");
    Ok(())
}

/// A file that grew past what the copy takes, changed on the other device too, cannot be asked about: the other's version stays
/// beside it, and everything else comes and goes as ever.
#[test]
fn e132_a_clash_that_cannot_be_asked_does_not_stop_the_rest() -> Test {
    let (_remote, mac, phone) = pair()?;
    let file = "tidewater/notes/scan.bin";
    let big = clash_that_cannot_be_asked(&mac, &phone, file)?;
    for _ in 0..2 {
        mac.catch_up();
        phone.catch_up();
    }
    for device in [&mac, &phone] {
        assert_the_rest_landed(device)?;
    }
    assert_eq!(mac.read(file)?, big);
    let left = mac.status().left_out;
    assert!(left.iter().any(|left| left.path == file), "{left:?}");
    Ok(())
}

/// A comment as the app writes it, reworded on both, with a reply reworded on both: every wording is in the thread.
#[test]
fn e132_a_comment_reworded_on_both_keeps_the_other_wording_in_its_thread() -> Test {
    let (_remote, mac, phone) = pair()?;
    let file = "tidewater/.vivarium/leaves/branches/part-1.md.json";
    let leaves = |note: &str, reply: &str| {
        format!(
            "{{\"version\": 1, \"comments\": [{{\"id\": \"c1\", \"author\": \"author\", \"rationale\": \"{note}\", \
             \"thread\": [{{\"author\": \"author\", \"text\": \"{reply}\", \"at\": \"2026-12-27T10:00:00Z\"}}]}}]}}\n"
        )
    };
    mac.write(file, &leaves("Too slow.", "And the lamp."))?;
    mac.catch_up();
    phone.catch_up();
    phone.write(file, &leaves("Cut the lamp.", "The lamp goes."))?;
    phone.catch_up();
    mac.write(file, &leaves("The door twice.", "The lamp stays."))?;
    mac.catch_up();
    phone.catch_up();
    for device in [&mac, &phone] {
        let held: serde_json::Value = serde_json::from_str(&device.read(file)?)?;
        let comment = &held["comments"][0];
        assert_eq!(comment["rationale"], "The door twice.");
        let thread = comment["thread"].as_array().ok_or("no thread")?;
        for said in ["The lamp goes.", "The lamp stays.", "Cut the lamp."] {
            assert!(
                thread.iter().any(|message| message["text"] == said),
                "{said}: {thread:?}"
            );
        }
        let dated = |message: &serde_json::Value| {
            message["at"]
                .as_str()
                .is_some_and(|at| at.starts_with("20"))
        };
        assert!(thread.iter().all(dated), "{thread:?}");
    }
    Ok(())
}

/// The titles of the conversations a device holds, each in a file named by its id.
fn conversation_titles(device: &Device) -> Made<Vec<String>> {
    let folder = device.root.join("tidewater/.vivarium/conversations");
    let mut titles = Vec::new();
    for entry in fs::read_dir(folder)? {
        let entry = entry?;
        let held: serde_json::Value = serde_json::from_slice(&fs::read(entry.path())?)?;
        let name = entry.file_name().to_string_lossy().into_owned();
        let id = held["id"].as_str().ok_or("no id")?;
        assert_eq!(name, format!("{id}.json"));
        titles.push(held["title"].as_str().ok_or("no title")?.to_owned());
    }
    titles.sort();
    Ok(titles)
}

#[test]
fn e132_a_conversation_renamed_on_both_is_kept_under_both_names() -> Test {
    let (_remote, mac, phone) = pair()?;
    let id = "0f8b6c1e-2222-4a4a-9b9b-123456789abc";
    let file = format!("tidewater/.vivarium/conversations/{id}.json");
    let told = |title: &str| {
        format!(
            "{{\"version\": 1, \"id\": \"{id}\", \"title\": \"{title}\", \"updatedAt\": \"2026-12-27T10:00:00Z\", \"turns\": []}}\n"
        )
    };
    mac.write(&file, &told("The door"))?;
    mac.catch_up();
    phone.catch_up();
    phone.write(&file, &told("The lamp"))?;
    phone.catch_up();
    mac.write(&file, &told("The tide"))?;
    mac.catch_up();
    phone.catch_up();
    for device in [&mac, &phone] {
        let titles = conversation_titles(device)?;
        assert_eq!(titles, ["The lamp", "The tide"]);
    }
    Ok(())
}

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

/// The title the kept conversation holds, and the file it is in.
fn kept_conversation(device: &Device, other_than: &str) -> Made<String> {
    let folder = device.root.join("tidewater/.vivarium/conversations");
    for entry in fs::read_dir(folder)? {
        let name = entry?.file_name().to_string_lossy().into_owned();
        if name != format!("{other_than}.json") {
            return Ok(format!("tidewater/.vivarium/conversations/{name}"));
        }
    }
    Err("none was kept".into())
}

/// The conversation kept beside gets a turn more: its file and what the Mac then holds in it.
fn goes_on_with_a_turn(mac: &Device, phone: &Device, id: &str) -> Made<(String, String)> {
    let kept = kept_conversation(mac, id)?;
    phone.change(&kept, "\"turns\": []", "\"turns\": [{\"id\": \"t1\"}]")?;
    phone.catch_up();
    mac.catch_up();
    let went_on = mac.read(&kept)?;
    assert!(went_on.contains("t1"), "{went_on}");
    Ok((kept, went_on))
}

/// The same clash twice finds the conversation already kept, which went on meanwhile: the turn lands, and nothing of it is written
/// over.
#[test]
fn e132_the_same_renaming_twice_leaves_the_kept_conversation_as_it_went_on() -> Test {
    let (_remote, mac, phone) = pair()?;
    let id = "0f8b6c1e-2222-4a4a-9b9b-123456789abc";
    let file = format!("tidewater/.vivarium/conversations/{id}.json");
    let told = |title: &str| {
        format!("{{\"version\": 1, \"id\": \"{id}\", \"title\": \"{title}\", \"turns\": []}}\n")
    };
    mac.write(&file, &told("The door"))?;
    mac.catch_up();
    phone.catch_up();
    let clash = |mine: &str| -> Test {
        phone.write(&file, &told("The lamp"))?;
        phone.catch_up();
        mac.write(&file, &told(mine))?;
        mac.catch_up();
        Ok(())
    };
    clash("The tide")?;
    phone.catch_up();
    let (kept, went_on) = goes_on_with_a_turn(&mac, &phone, id)?;
    clash("The flats")?;
    assert_eq!(mac.state(), CloudState::UpToDate, "{:?}", mac.status());
    assert_eq!(mac.read(&kept)?, went_on);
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

/// She deletes a text while a question about it waits: the other wording is in no file, so it comes back with the file, which
/// stays until she says.
#[test]
fn e125_deleting_a_text_with_a_question_waiting_does_not_hide_the_other_wording() -> Test {
    let (_remote, mac, phone) = pair()?;
    worded_both_ways(&mac, &phone)?;
    let (_, other) = wordings(&phone)?;
    fs::remove_file(phone.root.join(PART))?;
    phone.catch_up();
    mac.catch_up();
    phone.catch_up();
    for device in [&mac, &phone] {
        assert_asks_to_delete(device, other)?;
    }
    let asked = mac.only_question()?;
    mac.engine
        .answer_cloud_question(&asked.id, CloudAnswer::Remove)?;
    mac.catch_up();
    phone.catch_up();
    for device in [&mac, &phone] {
        assert!(!device.root.join(PART).exists());
        assert!(device.status().questions.is_empty());
    }
    Ok(())
}

fn assert_asks_to_delete(device: &Device, other: &str) -> Test {
    assert!(device.read(PART)?.contains(other), "{}", device.name);
    assert_eq!(device.only_question()?.kind, CloudQuestionKind::Deleted);
    Ok(())
}

/// Each words the same passage its own way, and the question reaches the Mac.
fn worded_both_ways(mac: &Device, phone: &Device) -> Test {
    mac.change(PART, "came in", "went out")?;
    mac.catch_up();
    phone.change(PART, "came in", "stood still")?;
    phone.catch_up();
    mac.catch_up();
    assert_eq!(mac.only_question()?.kind, CloudQuestionKind::Passages);
    let text = mac.read(PART)?;
    assert!(!text.contains("went out") || !text.contains("stood still"));
    Ok(())
}

/// The wording a device's text holds, and the one it does not.
fn wordings(device: &Device) -> Made<(&'static str, &'static str)> {
    let both = ["went out", "stood still"];
    let [one, other] = both;
    Ok(if device.read(PART)?.contains(one) {
        (one, other)
    } else {
        (other, one)
    })
}

/// What she wrote after a question was asked is in no version the question shows: an answer does not write over it.
#[test]
fn e125_keeping_a_text_keeps_what_was_written_in_it_since_it_was_asked() -> Test {
    let (_remote, mac, phone) = pair()?;
    mac.change(PART, "came in", "went out")?;
    mac.catch_up();
    fs::remove_file(phone.root.join(PART))?;
    phone.catch_up();
    for first in [CloudAnswer::Mine, CloudAnswer::Theirs] {
        mac.catch_up();
        mac.change(PART, "by the door", "by the window")?;
        let asked = mac.only_question()?;
        assert_eq!(asked.kind, CloudQuestionKind::Deleted);
        // The one of the two that is the deletion is refused.
        if mac.engine.answer_cloud_question(&asked.id, first).is_ok() {
            break;
        }
    }
    assert!(mac.read(PART)?.contains("by the window"));
    assert!(mac.status().questions.is_empty());
    Ok(())
}

/// Each words the same passage its own way, and the phone is the one asked.
fn phone_asked(mac: &Device, phone: &Device) -> Made<CloudQuestion> {
    mac.change(PART, "came in", "went out")?;
    mac.catch_up();
    phone.change(PART, "came in", "stood still")?;
    phone.catch_up();
    phone.only_question()
}

/// The answer that takes these words.
fn answer_that_takes(asked: &CloudQuestion, words: &str) -> Made<CloudAnswer> {
    let first = asked.passages.first().ok_or("no passage")?;
    Ok(if first.here.contains(words) {
        CloudAnswer::Mine
    } else {
        CloudAnswer::Theirs
    })
}

#[test]
fn e123_the_other_wording_of_a_passage_rewritten_since_is_put_beside_the_new_one() -> Test {
    let (_remote, mac, phone) = pair()?;
    let asked = phone_asked(&mac, &phone)?;
    let (here, other) = wordings(&phone)?;
    phone.change(PART, here, "turned back")?;
    let answer = answer_that_takes(&asked, other)?;
    phone.engine.answer_cloud_question(&asked.id, answer)?;
    let text = phone.read(PART)?;
    assert!(
        text.contains(other) && text.contains("turned back"),
        "{text}"
    );
    Ok(())
}

/// Each device writes the same whole file its own way.
fn both_write_the_file(mac: &Device, phone: &Device, file: &str) -> Test {
    fs::write(mac.root.join(file), b"\0base")?;
    mac.catch_up();
    phone.catch_up();
    fs::write(mac.root.join(file), b"\0mac")?;
    mac.catch_up();
    fs::write(phone.root.join(file), b"\0phone")?;
    phone.catch_up();
    Ok(())
}

/// Writes over the file after the question was made: what it held then.
fn written_since(phone: &Device, file: &str) -> Made<Vec<u8>> {
    let here = fs::read(phone.root.join(file))?;
    fs::write(phone.root.join(file), b"\0later")?;
    Ok(here)
}

#[test]
fn e124_taking_the_other_whole_file_keeps_what_was_written_since_beside_it() -> Test {
    let (_remote, mac, phone) = pair()?;
    let (file, beside) = ("tidewater/map.bin", "tidewater/map-2.bin");
    both_write_the_file(&mac, &phone, file)?;
    let asked = phone.only_question()?;
    assert_eq!(asked.kind, CloudQuestionKind::Whole);
    let here = written_since(&phone, file)?;
    // The answer that takes the version the file does not hold.
    let other = if here == b"\0phone" {
        CloudAnswer::Theirs
    } else {
        CloudAnswer::Mine
    };
    phone.engine.answer_cloud_question(&asked.id, other)?;
    assert_ne!(fs::read(phone.root.join(file))?, b"\0later");
    assert_eq!(fs::read(phone.root.join(beside))?, b"\0later");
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
    super::super::cloud::land::MEANWHILE.set(Some(saved));
    mac.catch_up();
    super::super::cloud::land::MEANWHILE.set(None);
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

/// Cause 2: what is asked about a thing is one question, and her answer takes the whole of it, or leaves the whole of it.
#[test]
fn e125_a_tree_deleted_on_one_side_and_written_in_on_the_other_is_one_question() -> Test {
    deleted_tree_answered(CloudAnswer::Keep)?;
    deleted_tree_answered(CloudAnswer::Remove)
}

fn deleted_tree_answered(answer: CloudAnswer) -> Test {
    let added = "tidewater/branches/part-2.md";
    let (_remote, mac, phone) = pair()?;
    phone.write(added, "---\ntype: part\n---\n\nTheo rowed out alone.\n")?;
    trash(&mac)?;
    for device in [&mac, &phone, &mac] {
        device.catch_up();
    }
    let asked = mac.status().questions;
    assert_eq!(asked.len(), 1, "{asked:?}");
    assert!(mac.root.join("tidewater/index.md").exists(), "it stays");
    mac.engine.answer_cloud_question(&asked[0].id, answer)?;
    for device in [&mac, &phone, &mac] {
        device.catch_up();
    }
    stays_or_goes_whole(&[&mac, &phone], added, answer == CloudAnswer::Keep);
    match answer {
        CloudAnswer::Remove => can_be_recovered(&mac, added),
        _ => Ok(()),
    }
}

fn can_be_recovered(mac: &Device, added: &str) -> Test {
    assert_eq!(mac.engine.cloud_deleted_trees()?.len(), 1);
    mac.engine.recover_tree("tidewater")?;
    assert!(mac.read(added)?.contains("Theo rowed"));
    Ok(())
}

/// The tree and what was written in it are both there, or neither is, and nothing is left to ask.
fn stays_or_goes_whole(devices: &[&Device], added: &str, stays: bool) {
    for device in devices {
        let tree = device.root.join("tidewater/index.md").exists();
        let text = device.root.join(added).exists();
        assert_eq!((tree, text), (stays, stays), "{}", device.name);
        assert!(device.status().questions.is_empty());
    }
}

/// Cause 2: a tree whose folder takes another name takes with it what the other device wrote in it meanwhile.
#[test]
fn e132_a_renamed_tree_takes_what_the_other_device_wrote_in_it() -> Test {
    for retitled in [false, true] {
        renamed_tree(retitled)?;
    }
    Ok(())
}

fn moved_with_the_tree(devices: &[&Device], paths: [&str; 3]) -> Test {
    for device in devices {
        for path in paths {
            let moved = path.replacen("tidewater", "neap", 1);
            let there = device.root.join(&moved).exists();
            assert!(there, "{}: {moved}", device.name);
        }
        let old = device.root.join(paths[0]).exists();
        assert!(!old, "{}: left behind", device.name);
        assert!(device.root.join("neap/index.md").exists());
    }
    Ok(())
}

fn renamed_tree(retitled: bool) -> Test {
    let (_remote, mac, phone) = pair()?;
    let part = "tidewater/branches/part-9.md";
    let root = "tidewater/undertow.md";
    let comment = "tidewater/.vivarium/leaves/branches/part-9.md.json";
    phone.write(part, "---\ntype: part\n---\n\nTheo rowed out alone.\n")?;
    phone.write(root, "Under the pier.\n")?;
    phone.write(comment, "{\"notes\":[\"Iris would never\"]}\n")?;
    fs::rename(mac.root.join("tidewater"), mac.root.join("neap"))?;
    if retitled {
        mac.write("neap/index.md", "---\ntitle: Neap\n---\n")?;
    }
    mac.catch_up();
    for device in [&phone, &mac, &phone, &mac] {
        device.catch_up();
    }
    moved_with_the_tree(&[&mac, &phone], [part, root, comment])
}

/// Cause 3: a question answered on two devices with the same result is closed, and asks nothing again.
#[test]
fn e123_the_same_answer_on_two_devices_closes_the_question() -> Test {
    let (_remote, mac, phone) = pair()?;
    phone.change(PART, "The lamp stayed off.", "The iPhone slept.")?;
    phone.catch_up();
    mac.change(PART, "The lamp stayed off.", "Theo lit the lamp.")?;
    mac.catch_up();
    phone.catch_up();
    // Each keeps the Mac's text: its own on the Mac, the other one on the iPhone.
    let id = phone.status().questions[0].id.clone();
    phone
        .engine
        .answer_cloud_question(&id, CloudAnswer::Theirs)?;
    phone.catch_up();
    let id = mac.status().questions[0].id.clone();
    mac.engine.answer_cloud_question(&id, CloudAnswer::Mine)?;
    for device in [&mac, &phone, &mac, &phone] {
        device.catch_up();
    }
    for device in [&mac, &phone] {
        let asked = device.status().questions;
        assert!(asked.is_empty(), "{}: {asked:?}", device.name);
        assert!(device.read(PART)?.contains("Theo lit"), "{}", device.name);
    }
    Ok(())
}

pub(super) const ROPE: &str = "tidewater/notebook/notes/rope.md";

pub(super) fn flag(device: &Device, flag: &str) -> Test {
    let done = Command::new("chflags")
        .arg(flag)
        .arg(device.root.join(ROPE))
        .status()?;
    Ok(done.success().then_some(()).ok_or("chflags failed")?)
}

/// A file both hold, locked on the Mac and then changed on the iPhone.
pub(super) fn locked_and_changed() -> Made<(Remote, Device, Device)> {
    let (remote, mac, phone) = pair()?;
    mac.write(ROPE, "Rope.\n")?;
    mac.catch_up();
    phone.catch_up();
    flag(&mac, "uchg")?;
    phone.write(ROPE, "Lantern.\n")?;
    phone.catch_up();
    mac.catch_up();
    mac.catch_up();
    Ok((remote, mac, phone))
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

/// Cause 2 with «Deshacer»: what an answer took with the thing comes back with it.
#[test]
fn e125_undoing_an_answer_brings_back_all_that_went_with_the_thing() -> Test {
    let below = "tidewater/branches/act/branch.md";
    let parts = [
        "tidewater/branches/act/one.md",
        "tidewater/branches/act/two.md",
    ];
    undone(below, below, parts)?;
    undone("tidewater/index.md", below, parts)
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
    crate::store::cloud::HASH_FAILS.set(true);
    turn();
    crate::store::cloud::HASH_FAILS.set(false);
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

/// The thing is deleted on the Mac, the iPhone having written in it; she says no to it and takes the answer back.
fn undone(thing: &str, below: &str, parts: [&str; 2]) -> Test {
    let (_remote, mac, phone) = pair()?;
    mac.write(below, "---\ntype: part\n---\n\nThe act.\n")?;
    mac.write(parts[0], "---\ntype: part\n---\n\nOne.\n")?;
    mac.write(parts[1], "---\ntype: part\n---\n\nTwo.\n")?;
    mac.catch_up();
    phone.catch_up();
    phone.write(parts[0], "---\ntype: part\n---\n\nOne, on the iPhone.\n")?;
    phone.catch_up();
    deleted_on(&mac, thing)?;
    mac.catch_up();
    let asked = mac.status().questions;
    assert_eq!(asked.len(), 1, "{thing}: {asked:?}");
    assert_eq!(asked[0].path, thing);
    mac.engine
        .answer_cloud_question(&asked[0].id, CloudAnswer::Remove)?;
    assert!(!mac.root.join(parts[1]).exists(), "{thing}");
    mac.engine.undo_cloud_answer(&asked[0].id)?;
    all_back(&mac, [thing, below, parts[0], parts[1]]);
    assert_eq!(mac.status().questions.len(), 1, "{thing}");
    Ok(())
}

fn deleted_on(mac: &Device, thing: &str) -> Test {
    match thing {
        "tidewater/index.md" => trash(mac)?,
        _ => fs::remove_dir_all(mac.root.join("tidewater/branches/act"))?,
    }
    Ok(())
}

fn all_back(device: &Device, paths: [&str; 4]) {
    for path in paths {
        assert!(device.root.join(path).exists(), "{path} did not come back");
    }
}
