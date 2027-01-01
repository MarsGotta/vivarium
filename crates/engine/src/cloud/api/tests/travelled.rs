//! A question travels with the copy, so whoever can write there chooses all its file says.

use super::*;
use crate::cloud::payload::{CloudAnswer, CloudQuestionKind};
use crate::store::hash;

const GUIDE: &str = "voice/index.md";

/// The id git gives these bytes, kept in the device's own git.
fn kept(root: &Path, text: &str) -> Made<String> {
    let folder = tempfile::tempdir()?;
    let file = folder.path().join("kept");
    fs::write(&file, text)?;
    let told = git(root, &["hash-object", "-w", &file.to_string_lossy()])?;
    Ok(told.trim().to_owned())
}

/// The id a question about these versions goes by.
fn id_of(path: &str, kind: &str, versions: [Option<&str>; 3]) -> String {
    let owned = |id: Option<&str>| id.map(str::to_owned);
    let [base, ours, theirs] = versions.map(owned);
    let kind = match kind {
        "passages" => "Passages",
        "whole" => "Whole",
        _ => "Deleted",
    };
    hash(format!("{path}\n{kind}\n{base:?}\n{ours:?}\n{theirs:?}").as_bytes())
}

/// The file of a question under the name of `id`, as somebody else would write it.
fn planted(id: &str, told: serde_json::Value) -> (String, String) {
    let mut whole = serde_json::json!({ "id": id, "device": "iPhone\n\u{7}", "at": 1 });
    if let (Some(whole), Some(told)) = (whole.as_object_mut(), told.as_object()) {
        whole.extend(told.clone());
    }
    (format!(".vivarium/questions/{id}.json"), whole.to_string())
}

/// One whose id is its own.
fn forged(path: &str, kind: &str, ours: &str, theirs: Option<&str>) -> (String, String) {
    let id = id_of(path, kind, [None, Some(ours), theirs]);
    let told = serde_json::json!({
        "path": path, "kind": kind, "ours": ours, "theirs": theirs,
    });
    planted(&id, told)
}

/// What the Mac's voice holds, its id, and the id of another text of the history.
struct Versions {
    mac: Device,
    now: String,
    other: String,
}

fn versions() -> Made<Versions> {
    let (_remote, mac, _phone) = pair()?;
    let now = kept(&mac.root, &mac.read(GUIDE)?)?;
    let other = kept(&mac.root, &mac.read(PART)?)?;
    Ok(Versions { mac, now, other })
}

/// No answer is taken for the question in `file`.
fn assert_unanswerable(mac: &Device, file: &str) -> Test {
    let id = file
        .trim_end_matches(".json")
        .rsplit('/')
        .next()
        .ok_or("id")?;
    for answer in [CloudAnswer::Theirs, CloudAnswer::Remove] {
        assert!(
            mac.engine.answer_cloud_question(id, answer).is_err(),
            "{file}"
        );
    }
    Ok(())
}

#[test]
fn a_question_about_what_is_not_hers_is_no_question() -> Test {
    let Versions { mac, now, other } = versions()?;
    let config = mac.read(".git/config")?;
    for path in [
        ".git/config",
        ".GIT/config",
        "../x",
        "/etc/x",
        "tidewater/../voice/index.md",
        ".vivarium/questions/other.md",
        ".Vivarium/Questions/other.md",
        "tidewater/.vivarium/publication.json",
        ".vivarium/space.json",
        "redes/plan.md",
    ] {
        for (kind, theirs) in [("passages", Some(other.as_str())), ("deleted", None)] {
            let (file, told) = forged(path, kind, &now, theirs);
            mac.write(&file, &told)?;
            assert!(mac.status().questions.is_empty(), "{path} {kind}");
            assert_unanswerable(&mac, &file)?;
            fs::remove_file(mac.root.join(file))?;
        }
    }
    assert_eq!(mac.read(".git/config")?, config);
    let (file, told) = forged("vivarium.yml", "deleted", &now, None);
    mac.write(&file, &told)?;
    assert!(mac.status().questions.is_empty());
    Ok(())
}

/// The ids of two texts that never go to the copy.
fn never_sent(mac: &Device) -> Made<(String, String)> {
    let only_here = kept(&mac.root, "Only on this device.\n")?;
    mac.catch_up();
    let left_out = kept(&mac.root, &mac.read("redes/plan.md")?)?;
    Ok((only_here, left_out))
}

#[test]
fn a_question_names_its_versions_by_ids_the_copy_holds() -> Test {
    let Versions { mac, now, other } = versions()?;
    let (only_here, left_out) = never_sent(&mac)?;
    let spaced = format!("{other}\n{now}");
    for theirs in [
        "HEAD:tidewater/index.md",
        spaced.as_str(),
        only_here.as_str(),
        left_out.as_str(),
        &other[..12],
    ] {
        let (file, told) = forged(GUIDE, "passages", &now, Some(theirs));
        mac.write(&file, &told)?;
        assert!(mac.status().questions.is_empty(), "{theirs:?}");
        assert_unanswerable(&mac, &file)?;
        fs::remove_file(mac.root.join(file))?;
    }
    // The same with ids that are right shows it was the ids that were refused.
    let (file, told) = forged(GUIDE, "passages", &now, Some(&other));
    mac.write(&file, &told)?;
    assert_eq!(mac.only_question()?.device.as_deref(), Some("iPhone"));
    Ok(())
}

#[test]
fn a_file_that_is_not_named_as_its_question_is_left_alone() -> Test {
    let Versions { mac, now, other } = versions()?;
    let (_, told) = forged(GUIDE, "passages", &now, Some(&other));
    let file = ".vivarium/questions/other-name.json";
    mac.write(file, &told)?;
    assert!(mac.status().questions.is_empty());
    assert_eq!(mac.read(file)?, told);
    Ok(())
}

#[test]
fn a_question_whose_file_was_moved_where_none_may_be_is_dropped() -> Test {
    let Versions { mac, now, other } = versions()?;
    mac.write(
        "tidewater/notes/idea.md",
        "A longer note about the lamp by the door.\n",
    )?;
    mac.catch_up();
    let records = mac.root.join("tidewater/.vivarium");
    fs::create_dir_all(&records)?;
    fs::rename(
        mac.root.join("tidewater/notes/idea.md"),
        records.join("idea.json"),
    )?;
    mac.catch_up();
    let (file, told) = forged("tidewater/notes/idea.md", "whole", &now, Some(&other));
    mac.write(&file, &told)?;
    assert!(mac.status().questions.is_empty());
    Ok(())
}

/// A question asked with no connection names a version that is not up yet, and is still hers to answer, on a computer and a phone.
#[test]
fn an_honest_question_is_answered_on_either_device_even_before_it_goes_up() -> Test {
    for phones in [Phones::None, Phones::Named] {
        PHONES.set(phones);
        let (_remote, mac, phone) = pair()?;
        mac.change(PART, "came in", "went out")?;
        mac.catch_up();
        phone.change(PART, "came in", "stood still")?;
        phone.catch_up();
        mac.catch_up();
        assert_eq!(mac.only_question()?.id, phone.only_question()?.id);
        let asked = phone.only_question()?;
        phone
            .engine
            .answer_cloud_question(&asked.id, CloudAnswer::Mine)?;
        phone.catch_up();
        mac.catch_up();
        assert!(mac.read(PART)?.contains("stood still"));
        assert!(mac.status().questions.is_empty());
    }
    PHONES.set(Phones::None);
    Ok(())
}

/// This volume takes `Phone` for `phone`: a path the copy spells its own way is still the device's own.
#[test]
fn what_stays_on_a_device_stays_however_the_copy_spells_it() {
    for path in [
        ".vivarium/PHONE/records.json",
        ".vivarium/Cache/a.png",
        "tidewater/.vivarium/Index.SQLite",
        ".vivarium/space.LOCK",
        "Redes/plan.md",
    ] {
        assert!(!cloud::uploads(path), "{path}");
    }
    assert!(cloud::uploads("tidewater/.vivarium/comments/part-1.json"));
}

/// The files of the questions the space holds.
fn filed(device: &Device) -> Made<usize> {
    let folder = device.root.join(".vivarium/questions");
    Ok(match fs::read_dir(folder) {
        Ok(entries) => entries.count(),
        Err(_) => 0,
    })
}

/// What one side has reaches the other, and back.
fn meet(mac: &Device, phone: &Device) {
    mac.catch_up();
    phone.catch_up();
    mac.catch_up();
}

/// Keeps what a device's part holds now, and gives its id.
fn text_id(device: &Device) -> Made<String> {
    kept(&device.root, &device.read(PART)?)
}

/// Each device words the same passage its own way: the ids of what was there, the Mac's and the phone's.
fn both_reword(mac: &Device, phone: &Device) -> Made<[String; 3]> {
    let base = text_id(mac)?;
    mac.change(PART, "came in", "went out")?;
    phone.change(PART, "came in", "stood still")?;
    let theirs = text_id(mac)?;
    let ours = text_id(phone)?;
    Ok([base, theirs, ours])
}

/// A file under the name the real question will take, naming what nobody has, does not stand for it.
#[test]
fn a_file_she_is_never_shown_does_not_silence_the_question_of_its_name() -> Test {
    let (_remote, mac, phone) = pair()?;
    let [base, theirs, ours] = both_reword(&mac, &phone)?;
    let id = id_of(PART, "passages", [Some(&base), Some(&ours), Some(&theirs)]);
    let nobody = "1".repeat(40);
    let (file, told) = planted(
        &id,
        serde_json::json!({ "path": PART, "kind": "passages", "ours": nobody, "theirs": nobody }),
    );
    mac.write(&file, &told)?;
    meet(&mac, &phone);
    assert_eq!(phone.only_question()?.id, id);
    assert_eq!(mac.only_question()?.id, id);
    Ok(())
}

#[test]
fn a_deletion_she_is_never_shown_does_not_silence_the_real_one() -> Test {
    let (_remote, mac, phone) = pair()?;
    let base = text_id(&mac)?;
    fs::remove_file(mac.root.join(PART))?;
    phone.change(PART, "came in", "stood still")?;
    let left = text_id(&phone)?;
    let nobody = "1".repeat(40);
    let id = id_of(PART, "deleted", [Some(&nobody), Some(&left), None]);
    let told = serde_json::json!({
        "path": PART, "kind": "deleted", "asker": "iPhone", "base": nobody, "ours": left,
    });
    let (file, told) = planted(&id, told);
    mac.write(&file, &told)?;
    meet(&mac, &phone);
    assert_ne!(base, left);
    assert_eq!(phone.only_question()?.kind, CloudQuestionKind::Deleted);
    assert_eq!(mac.only_question()?.kind, CloudQuestionKind::Deleted);
    Ok(())
}

#[test]
fn a_question_under_an_id_that_is_not_its_own_is_no_question() -> Test {
    let Versions { mac, now, other } = versions()?;
    let told =
        serde_json::json!({ "path": GUIDE, "kind": "passages", "ours": now, "theirs": other });
    let (file, told) = planted(&"2".repeat(64), told);
    mac.write(&file, &told)?;
    assert!(mac.status().questions.is_empty());
    Ok(())
}

/// Two devices that noticed one clash at once: each asked naming the versions the other way round.
#[test]
fn one_clash_asked_from_both_sides_is_asked_once_and_answered_once() -> Test {
    for kind in ["passages", "deleted"] {
        let Versions { mac, now, other } = versions()?;
        let deleted = kind == "deleted";
        let second = (!deleted).then_some(other.as_str());
        let (file, told) = forged(GUIDE, kind, &now, second);
        mac.write(&file, &told)?;
        let (ours, theirs) = (second, Some(now.as_str()));
        let id = id_of(GUIDE, kind, [None, ours, theirs]);
        let told = serde_json::json!({
            "path": GUIDE, "kind": kind, "ours": ours, "theirs": theirs,
        });
        let (file, told) = planted(&id, told);
        mac.write(&file, &told)?;
        let asked = mac.only_question()?;
        mac.engine
            .answer_cloud_question(&asked.id, CloudAnswer::Keep)?;
        assert!(mac.status().questions.is_empty());
        assert_eq!(filed(&mac)?, 0, "{kind}");
    }
    Ok(())
}

fn assert_filed_once(devices: [&Device; 2]) -> Test {
    for device in devices {
        assert_eq!(filed(device)?, 1, "{}", device.name);
    }
    Ok(())
}

/// Deleted and changed, then deleted again and changed again: the newer wording is asked, and only it.
#[test]
fn a_later_wording_of_what_was_deleted_takes_the_place_of_the_older_question() -> Test {
    let (_remote, mac, phone) = pair()?;
    let mut wording = "came in";
    for next in ["stood still", "sat down"] {
        fs::remove_file(mac.root.join(PART))?;
        phone.change(PART, wording, next)?;
        wording = next;
        meet(&mac, &phone);
    }
    let left = text_id(&mac)?;
    assert!(mac.read(PART)?.contains("sat down"));
    assert_filed_once([&mac, &phone])?;
    let asked = mac.only_question()?;
    let file = format!(".vivarium/questions/{}.json", asked.id);
    assert!(mac.read(&file)?.contains(&left));
    Ok(())
}

/// Two texts join by their passages: a question that would take one of them whole was not asked by any join.
#[test]
fn a_question_that_would_take_a_text_whole_is_no_question() -> Test {
    let Versions { mac, now, other } = versions()?;
    let (file, told) = forged(GUIDE, "whole", &now, Some(&other));
    mac.write(&file, &told)?;
    assert!(mac.status().questions.is_empty());
    Ok(())
}
