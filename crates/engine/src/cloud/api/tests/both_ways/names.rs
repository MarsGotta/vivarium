//! Renames, moves and names with accents made on one side or on both.

use super::*;

const COMPOSED: &str = "tidewater/N\u{fa}ria.md";

const DECOMPOSED: &str = "tidewater/Nu\u{301}ria.md";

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

/// A text that waits for an answer is moved: the question goes with it, and nothing is made again where the text was.
fn moved_while_it_is_asked(one: &Device, other: &Device) -> Test {
    let moved = "tidewater/branches/evening.md";
    one.change(PART, "came in", "went out")?;
    one.catch_up();
    other.change(PART, "came in", "stood still")?;
    other.catch_up();
    one.catch_up();
    let asked = one.only_question()?.id;
    fs::rename(one.root.join(PART), one.root.join(moved))?;
    for device in [one, other, one, other] {
        device.catch_up();
    }
    for device in [one, other] {
        let question = device.only_question()?;
        assert_eq!(
            (&question.id, question.path.as_str()),
            (&asked, moved),
            "{}",
            device.name
        );
        assert!(!device.root.join(PART).exists(), "{}", device.name);
    }
    Ok(())
}

#[test]
fn e124_a_question_about_a_text_goes_where_the_text_is_moved() -> Test {
    each_way(moved_while_it_is_asked)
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

fn clone_without_files(remote: &Remote, run: &dyn Fn(&[&str]) -> Made<String>) -> Test {
    run(&["clone", "--quiet", "--no-checkout", &remote.address(), "."])?;
    run(&["update-ref", "refs/heads/main", "refs/remotes/origin/main"])?;
    run(&["symbolic-ref", "HEAD", "refs/heads/main"])?;
    run(&["read-tree", "HEAD"])?;
    Ok(())
}

/// Has the copy hold a second file under `path`, as a device whose disk tells the two spellings apart would.
pub(super) fn copy_also_holds(remote: &Remote, path: &str, text: impl AsRef<[u8]>) -> Test {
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

/// The phone's words that wait for a part go by where the copy took it.
#[test]
fn a_part_the_copy_moved_is_told_to_what_waits_on_the_phone() -> Test {
    PHONES.set(Phones::Named);
    let (_remote, mac, phone) = pair()?;
    let moved = "tidewater/branches/evening.md";
    fs::rename(mac.root.join(PART), mac.root.join(moved))?;
    mac.catch_up();
    phone.catch_up();
    let told = phone.engine.take_moved();
    assert_eq!(told, [(PART.to_owned(), moved.to_owned())]);
    Ok(())
}
