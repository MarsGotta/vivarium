//! Review probes of «Copia en la nube»: each asserts what the author expects, so a failure proves a finding.

use super::*;
use crate::cloud::payload::{CloudAnswer, CloudOutcome, CloudRefusal, CloudState};
use crate::engine::Engine;

/// A download killed (or out of room) while writing the last tree: its contents had arrived, the other folders are written.
fn cut_while_writing_the_tree(root: &Path, remote: &Remote, mac: &Device) -> Test {
    let copy = crate::store::remote::Copy {
        address: remote.address(),
        auth: None,
        github: None,
    };
    let download = cloud::begin_download(root, copy, "iPad")?;
    let files = download.list().map_err(|error| format!("{error:?}"))?;
    let ids: Vec<String> = files.iter().map(|(_, id)| id.clone()).collect();
    download
        .contents(&ids, &mut |_| true)
        .map_err(|error| format!("{error:?}"))?;
    for (path, _) in files
        .iter()
        .filter(|(path, _)| !path.starts_with("tidewater/"))
    {
        write(root, path, &mac.read(path)?)?;
    }
    Ok(())
}

/// A folder whose bringing was cut while the tree was written, opened on another device.
fn half_brought() -> Made<(Remote, Device, Engine, PathBuf, tempfile::TempDir)> {
    let remote = Remote::new()?;
    let mac = Device::with_a_space("Mac")?;
    mac.connect(&remote)?;
    let folder = tempfile::tempdir()?;
    let root = fs::canonicalize(folder.path())?.join("Space");
    cut_while_writing_the_tree(&root, &remote, &mac)?;
    let (engine, _events) = engine("iPad")?;
    // This installation began it, and noted so.
    let began = crate::store::remote::Copy {
        address: remote.address(),
        auth: None,
        github: None,
    };
    engine.note_copy(&root, &began);
    engine.open_space(&root);
    Ok((remote, mac, engine, root, folder))
}

/// R1. A download that was cut, then connected by hand (the way out «Entrar» offers), must not read the files that had not arrived
/// as deleted.
#[test]
fn review_r1_connecting_a_half_brought_folder_deletes_nothing() -> Test {
    let (remote, mac, engine, _root, _folder) = half_brought()?;
    let told = engine.connect_cloud(&request(&remote.address(), "iPad"))?;
    // The second turn is the worker's own retry.
    // The later ones are the worker's own retries.
    for _ in 0..3 {
        engine.cloud_catch_up();
    }
    mac.catch_up();
    assert!(
        mac.root.join(PART).exists() && mac.root.join(NORA).exists(),
        "told {told:?}; the copy now holds {:?}",
        remote.files()?
    );
    Ok(())
}

/// R2. Two versions of one passage are asked about, never decided: the device whose passage is replaced must either keep it or ask.
#[test]
fn review_r2_the_other_device_does_not_lose_its_passage_without_being_asked() -> Test {
    let (_remote, mac, phone) = pair()?;
    mac.change(PART, "came in", "went out")?;
    mac.catch_up();
    phone.change(PART, "came in", "stood still")?;
    phone.catch_up();
    mac.catch_up();
    let text = mac.read(PART)?;
    assert!(
        text.contains("went out") || !mac.status().questions.is_empty(),
        "the Mac's file: {text:?}; state {:?}; questions {:?}",
        mac.state(),
        mac.status().questions
    );
    Ok(())
}

/// R4. A folder emptied by something else (its history left) must not be read as «she deleted everything» on every device.
#[test]
fn review_r4_an_emptied_folder_does_not_empty_the_other_devices() -> Test {
    let (_remote, mac, phone) = pair()?;
    for entry in fs::read_dir(&mac.root)? {
        let path = entry?.path();
        if path.file_name().is_some_and(|name| name == ".git") {
            continue;
        }
        if path.is_dir() {
            fs::remove_dir_all(path)?;
        } else {
            fs::remove_file(path)?;
        }
    }
    mac.catch_up();
    phone.catch_up();
    assert!(
        phone.root.join(PART).exists() && phone.root.join("voice/index.md").exists(),
        "Mac says {:?}",
        mac.state()
    );
    Ok(())
}

/// Brings the space again after a text was written where one had not arrived yet.
fn written_before_it_arrived(remote: &Remote) -> Made<(Engine, tempfile::TempDir)> {
    let folder = tempfile::tempdir()?;
    let root = fs::canonicalize(folder.path())?.join("Space");
    cut_after_the_list(&root, remote)?;
    write(&root, "voice/index.md", "A new line.\n")?;
    let (engine, _events) = engine("iPad")?;
    let mut asked = request(&remote.address(), "iPad");
    asked.folder = Some(root.to_string_lossy().into_owned());
    let told = engine.bring_cloud_space(&asked);
    assert!(matches!(told, CloudOutcome::Done { .. }), "{told:?}");
    engine.cloud_catch_up();
    Ok((engine, folder))
}

/// R5. What she writes in a page before the download brings it must not take the copy's text away from the other devices unasked.
#[test]
fn review_r5_a_text_written_before_it_arrived_is_asked_about() -> Test {
    let remote = Remote::new()?;
    let mac = Device::with_a_space("Mac")?;
    mac.connect(&remote)?;
    let (engine, _folder) = written_before_it_arrived(&remote)?;
    mac.catch_up();
    let text = mac.read("voice/index.md")?;
    assert!(
        text.contains("# Voice") || !engine.cloud_status().questions.is_empty(),
        "the Mac's voice: {text:?}"
    );
    Ok(())
}

/// R6. A rename that differs from the other's only in case, on a disk that takes both for one, must not stop the turns for good.
#[test]
fn review_r6_two_files_that_differ_only_in_case_do_not_stop_the_copy() -> Test {
    let (_remote, mac, phone) = pair()?;
    mac.write("tidewater/notes/idea.md", "From the Mac.\n")?;
    mac.catch_up();
    phone.catch_up();
    mac.catch_up();
    phone.write("tidewater/notes/Other.md", "From the phone.\n")?;
    fs::rename(
        phone.root.join("tidewater/notes/idea.md"),
        phone.root.join("tidewater/notes/Idea.md"),
    )?;
    phone.change("tidewater/notes/Idea.md", "Mac.", "Mac, and more.")?;
    phone.catch_up();
    mac.catch_up();
    mac.write("tidewater/notes/later.md", "Written after.\n")?;
    mac.catch_up();
    assert_eq!(mac.state(), CloudState::UpToDate);
    assert!(mac.read("tidewater/notes/Idea.md")?.contains("and more"));
    assert!(mac.root.join("tidewater/notes/Other.md").exists());
    Ok(())
}

/// R7. A comment's text rewritten on both devices: neither writing is dropped without a word.
#[test]
fn review_r7_two_rewordings_of_one_comment_are_not_decided_alone() -> Test {
    let (_remote, mac, phone) = pair()?;
    const FILE: &str = "tidewater/.vivarium/comments/part-1.json";
    mac.write(
        FILE,
        "{\"comments\": [{\"id\": \"c1\", \"text\": \"Too slow.\"}]}\n",
    )?;
    mac.catch_up();
    phone.catch_up();
    phone.change(FILE, "Too slow.", "Too slow: cut the lamp.")?;
    phone.catch_up();
    mac.change(FILE, "Too slow.", "Too slow, and the door twice.")?;
    mac.catch_up();
    phone.catch_up();
    let (here, there) = (mac.read(FILE)?, phone.read(FILE)?);
    assert!(
        (here.contains("cut the lamp") && here.contains("door twice"))
            || !mac.status().questions.is_empty(),
        "Mac {here:?}; iPhone {there:?}"
    );
    Ok(())
}

/// R8. The same through two devices: the file on the noticing device must not be left without a paragraph it never touched.
#[test]
fn review_r8_a_paragraph_nobody_took_out_stays_in_the_file() -> Test {
    let (_remote, mac, phone) = pair()?;
    let base = "---\ntype: part\n---\n\nThe tide came in over the flats.\n\nNora waited.\n";
    mac.write(PART, base)?;
    mac.catch_up();
    phone.catch_up();
    phone.change(PART, "flats.\n\nNora waited.", "flats. Nora left early.")?;
    phone.catch_up();
    mac.change(PART, "The tide came in over the flats.\n\n", "")?;
    mac.catch_up();
    let text = mac.read(PART)?;
    assert!(
        text.contains("Nora "),
        "the Mac's file: {text:?}; asked {:?}",
        mac.status().questions
    );
    Ok(())
}

/// R9. A round that stops between taking a file from its old name and writing it at the new one (no room, the app killed) and is
/// tried again keeps what she wrote in it.
#[test]
fn review_r9_a_cut_between_the_two_halves_of_a_rename_keeps_what_she_wrote() -> Test {
    use std::os::unix::fs::PermissionsExt as _;
    let (_remote, mac, phone) = pair()?;
    let moved = "tidewater/iris.md";
    fs::rename(phone.root.join(NORA), phone.root.join(moved))?;
    phone.catch_up();
    mac.change(NORA, "blue", "red")?;
    // Nothing can be written beside the tree's mark, as with a full disk; the old name can still be taken away.
    let tree = mac.root.join("tidewater");
    fs::set_permissions(&tree, fs::Permissions::from_mode(0o555))?;
    mac.catch_up();
    let cut = (
        mac.state(),
        mac.root.join(NORA).exists(),
        mac.root.join(moved).exists(),
    );
    fs::set_permissions(&tree, fs::Permissions::from_mode(0o755))?;
    mac.catch_up();
    mac.catch_up();
    let text = mac.read(moved)?;
    assert!(
        text.contains("red") || !mac.status().questions.is_empty(),
        "cut (state, old, new) {cut:?}; after: {:?} {text:?}",
        mac.state()
    );
    Ok(())
}

fn is_cut(told: &CloudOutcome) -> bool {
    matches!(told, CloudOutcome::Refused { why: CloudRefusal::Cut { progress } } if progress.done < progress.total)
}

/// R1's neighbours: while a download is unfinished, connecting says why, the state says how far it got and no turn uploads.
#[test]
fn review_r1_a_half_brought_folder_says_it_was_cut_and_goes_on() -> Test {
    let (remote, _mac, engine, _root, _folder) = half_brought()?;
    let head = remote.head()?;
    let told = engine.connect_cloud(&request(&remote.address(), "iPad"))?;
    assert!(is_cut(&told), "{told:?}");
    assert!(engine.cloud_status().cut.is_some());
    engine.cloud_upload();
    assert_eq!(remote.head()?, head);
    Ok(())
}

const MOVED: &str = "tidewater/iris.md";
const NOTE: &str = "tidewater/notes/lamp.md";

fn respell_and_delete(phone: &Device) -> Test {
    let notes = phone.root.join("tidewater/notes");
    fs::rename(notes.join("door.md"), notes.join("Door.md"))?;
    fs::remove_file(notes.join("oar.md"))?;
    Ok(())
}

/// The phone moves a file, respells another, deletes one and adds one, while the Mac writes in what moved.
fn a_landing_of_every_kind() -> Made<(Remote, Device, Device)> {
    let (remote, mac, phone) = pair()?;
    mac.write("tidewater/notes/door.md", "The door.\n")?;
    mac.write("tidewater/notes/oar.md", "The oar.\n")?;
    mac.catch_up();
    phone.catch_up();
    fs::rename(phone.root.join(NORA), phone.root.join(MOVED))?;
    respell_and_delete(&phone)?;
    phone.write(NOTE, "The lamp.\n")?;
    phone.change(PART, "The tide came in.", "The tide went out.")?;
    phone.catch_up();
    mac.change(NORA, "blue", "red")?;
    mac.change(PART, "The lamp stayed off.", "The lamp stayed lit.")?;
    Ok((remote, mac, phone))
}

fn assert_landed(device: &Device, step: u32) -> Test {
    assert!(device.read(MOVED)?.contains("red"), "step {step}");
    assert!(!device.root.join(NORA).exists(), "step {step}");
    let part = device.read(PART)?;
    assert!(part.contains("went out"), "step {step}");
    assert!(part.contains("stayed lit"), "step {step}");
    assert!(device.read(NOTE)?.contains("lamp"), "step {step}");
    assert!(device.read("tidewater/notes/Door.md")?.contains("door"));
    assert!(!device.root.join("tidewater/notes/oar.md").exists());
    Ok(())
}

/// R9. Whatever step a landing is cut at, what she wrote is in the folder, and the next round finishes it without asking.
#[test]
fn review_r9_a_landing_cut_at_any_step_is_finished_by_the_next_round() -> Test {
    use crate::cloud::api::land::STEPS_LEFT;
    for step in 0.. {
        let (_remote, mac, phone) = a_landing_of_every_kind()?;
        STEPS_LEFT.set(Some(step));
        mac.catch_up();
        let uncut = STEPS_LEFT.replace(None) != Some(0) && mac.state() == CloudState::UpToDate;
        let there = [NORA, MOVED].iter().filter_map(|path| mac.read(path).ok());
        assert!(there.into_iter().any(|text| text.contains("red")), "{step}");
        for device in [&mac, &phone, &mac] {
            device.catch_up();
        }
        assert!(mac.status().questions.is_empty(), "step {step}");
        for device in [&mac, &phone] {
            assert_landed(device, step)?;
        }
        if uncut {
            assert!(step > 6, "only {step} steps");
            break;
        }
    }
    Ok(())
}

/// Leaves only a part of each file that the landing the device keeps was going to write.
fn cut_what_is_kept(device: &Device) -> Test {
    let mut cut = 0;
    for entry in fs::read_dir(device.root.join(".git/vivarium-cloud-landing"))? {
        let kept = entry?.path();
        if kept.extension().is_some_and(|kind| kind == "now") {
            let bytes = fs::read(&kept)?;
            fs::write(&kept, &bytes[..bytes.len() / 2])?;
            cut += 1;
        }
    }
    assert!(cut > 0, "nothing was kept");
    Ok(())
}

/// The power goes while a landing is being kept: its plan is on the disk, and what it was going to write is there only in part.
#[test]
fn a_landing_that_was_not_kept_whole_is_made_again() -> Test {
    use crate::cloud::api::land::STEPS_LEFT;
    let (_remote, mac, phone) = a_landing_of_every_kind()?;
    STEPS_LEFT.set(Some(0));
    mac.catch_up();
    STEPS_LEFT.set(None);
    cut_what_is_kept(&mac)?;

    for device in [&mac, &phone, &mac] {
        device.catch_up();
    }

    assert!(mac.status().questions.is_empty());
    for device in [&mac, &phone] {
        assert_landed(device, 0)?;
    }
    Ok(())
}

/// The Mac and the iPhone write the same sentence their own way; the iPhone notices, and asks.
fn two_versions() -> Made<(Remote, Device, Device)> {
    let (remote, mac, phone) = pair()?;
    mac.change(PART, "came in", "went out")?;
    mac.catch_up();
    phone.change(PART, "came in", "stood still")?;
    phone.catch_up();
    mac.catch_up();
    Ok((remote, mac, phone))
}

/// R2. The question is on both devices, each told from its own side, and holds no prose.
#[test]
fn review_r2_a_question_is_asked_on_every_device_from_its_own_side() -> Test {
    let (remote, mac, phone) = two_versions()?;
    let (on_mac, on_phone) = (mac.only_question()?, phone.only_question()?);
    assert_eq!(on_mac.id, on_phone.id);
    assert!(on_mac.passages[0].here.contains("went out"), "{on_mac:?}");
    assert!(on_mac.passages[0].there.contains("stood still"));
    assert!(on_phone.passages[0].here.contains("stood still"));
    assert_eq!(on_mac.device.as_deref(), Some("iPhone"));
    assert_eq!(on_phone.device.as_deref(), Some("Mac"));
    assert_eq!((on_mac.mine_device, on_phone.mine_device), (None, None));
    let file = remote
        .files()?
        .into_iter()
        .find(|path| path.starts_with(".vivarium/questions/"))
        .ok_or("the copy holds no question")?;
    assert!(!mac.read(&file)?.contains("stood"));
    let third = Device::brought("iPad", &remote)?;
    let on_third = third.only_question()?;
    assert_eq!(on_third.mine_device.as_deref(), Some("iPhone"));
    assert_eq!(on_third.device.as_deref(), Some("Mac"));
    Ok(())
}

/// R2. Answered on the device that did not ask, the answer and the end of the question reach the others.
#[test]
fn review_r2_a_question_answered_anywhere_is_answered_everywhere() -> Test {
    let (_remote, mac, phone) = two_versions()?;
    let asked = mac.only_question()?;
    mac.engine
        .answer_cloud_question(&asked.id, CloudAnswer::Mine)?;
    assert!(mac.read(PART)?.contains("went out"));
    mac.catch_up();
    phone.catch_up();
    assert!(phone.read(PART)?.contains("went out"));
    assert!(mac.status().questions.is_empty() && phone.status().questions.is_empty());
    Ok(())
}

/// Both answers wanted a version: the ones both wanted are in the text or in front of her.
fn assert_both_wanted_are_in_front_of_her(
    mac: &Device,
    first: CloudAnswer,
    second: CloudAnswer,
) -> Test {
    let asked: String = mac
        .status()
        .questions
        .iter()
        .flat_map(|question| &question.passages)
        .map(|passage| format!("{}{}", passage.here, passage.there))
        .collect();
    let told = mac.read(PART)? + &asked;
    let chose = |answer, mine: &str, other: &str| match answer {
        CloudAnswer::Mine => vec![mine.to_owned()],
        CloudAnswer::Theirs => vec![other.to_owned()],
        _ => vec![mine.to_owned(), other.to_owned()],
    };
    let wanted = chose(second, "stood still", "went out");
    let also = chose(first, "went out", "stood still");
    for words in wanted.iter().filter(|words| also.contains(words)) {
        assert!(told.contains(words.as_str()), "{first:?} {second:?} {told}");
    }
    Ok(())
}

/// R2. Answered on two devices before they meet: nothing is lost, and at worst there is another question.
#[test]
fn review_r2_two_answers_before_the_devices_meet_lose_nothing() -> Test {
    for (first, second) in [
        (CloudAnswer::Mine, CloudAnswer::Mine),
        (CloudAnswer::Both, CloudAnswer::Mine),
        (CloudAnswer::Mine, CloudAnswer::Both),
        (CloudAnswer::Both, CloudAnswer::Both),
        (CloudAnswer::Theirs, CloudAnswer::Theirs),
    ] {
        let (_remote, mac, phone) = two_versions()?;
        let id = mac.only_question()?.id;
        mac.engine.answer_cloud_question(&id, first)?;
        phone.engine.answer_cloud_question(&id, second)?;
        for device in [&mac, &phone, &mac, &phone] {
            device.catch_up();
        }
        assert_eq!(mac.read(PART)?, phone.read(PART)?, "{first:?} {second:?}");
        assert_both_wanted_are_in_front_of_her(&mac, first, second)?;
    }
    Ok(())
}

/// R2. A question about something deleted on one device and changed on another is on both too.
#[test]
fn review_r2_a_deletion_is_asked_on_both_devices() -> Test {
    let (_remote, mac, phone) = pair()?;
    fs::remove_file(mac.root.join(NORA))?;
    mac.catch_up();
    phone.change(NORA, "blue", "red")?;
    phone.catch_up();
    mac.catch_up();
    let (on_mac, on_phone) = (mac.only_question()?, phone.only_question()?);
    assert!(on_mac.deleted_here && !on_phone.deleted_here);
    mac.engine
        .answer_cloud_question(&on_mac.id, CloudAnswer::Remove)?;
    mac.catch_up();
    phone.catch_up();
    assert!(!phone.root.join(NORA).exists() && phone.status().questions.is_empty());
    Ok(())
}

fn assert_turn_fails(mac: &Device, remote: &Remote, head: &str) -> Test {
    mac.catch_up();
    mac.engine.cloud_upload();
    assert_eq!(mac.state(), CloudState::Failed);
    assert_eq!(remote.head()?, head);
    Ok(())
}

fn assert_left_alone_without_its_mark(mac: &Device, remote: &Remote, head: &str) -> Test {
    let mark = mac.read("vivarium.yml")?;
    fs::remove_file(mac.root.join("vivarium.yml"))?;
    fs::remove_file(mac.root.join(NORA))?;
    assert_turn_fails(mac, remote, head)?;
    assert!(mac.read(PART)?.contains("came in"));
    mac.write("vivarium.yml", &mark)?;
    Ok(())
}

fn assert_left_alone_when_moved(mac: &Device, remote: &Remote, head: &str) -> Test {
    let aside = mac.root.with_file_name("Elsewhere");
    fs::rename(&mac.root, &aside)?;
    assert_turn_fails(mac, remote, head)?;
    fs::rename(&aside, &mac.root)?;
    Ok(())
}

/// R4's neighbours: a folder that lost its own file, or that is not there at all, records, uploads and brings nothing, and says so.
#[test]
fn review_r4_a_folder_that_is_no_space_is_left_alone_and_said() -> Test {
    let (remote, mac, phone) = pair()?;
    phone.change(PART, "came in", "went out")?;
    phone.catch_up();
    let head = remote.head()?;
    assert_left_alone_without_its_mark(&mac, &remote, &head)?;
    assert_left_alone_when_moved(&mac, &remote, &head)?;
    mac.catch_up();
    assert!(mac.read(PART)?.contains("went out"));
    Ok(())
}

#[test]
fn e123_which_version_is_this_devices_comes_from_its_own_mark_not_its_name() -> Test {
    let remote = Remote::new()?;
    let first = Device::with_a_space("Mac")?;
    first.connect(&remote)?;
    let asker = Device::brought("iPad", &remote)?;
    first.change(PART, "came in", "went out")?;
    first.catch_up();
    asker.change(PART, "came in", "stood still")?;
    asker.catch_up();
    // Another Mac, called as the one that wrote the other version.
    let second = Device::brought("Mac", &remote)?;
    let asked = second.only_question()?;
    assert_eq!(asked.mine_device.as_deref(), Some("iPad"), "{asked:?}");
    assert_eq!(asked.device.as_deref(), Some("Mac"));
    assert!(asked.mine_at.is_some_and(|at| at > 0), "{asked:?}");
    assert!(asked.passages[0].here.contains("stood still"), "{asked:?}");
    first.catch_up();
    let on_first = first.only_question()?;
    assert_eq!(on_first.mine_device, None, "{on_first:?}");
    assert!(
        on_first.passages[0].here.contains("went out"),
        "{on_first:?}"
    );
    Ok(())
}
