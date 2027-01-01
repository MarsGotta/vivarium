//! What is asked when both sides changed the same thing, and what each answer leaves.

use super::*;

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
