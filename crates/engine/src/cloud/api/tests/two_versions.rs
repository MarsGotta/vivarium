//! The two versions of a passage as the screens draw them in the text, what she writes while she decides, and «Deshacer».

use super::*;
use crate::cloud::payload::{CloudAnswer, CloudQuestion, CloudQuestionKind};
use crate::text::payload::Block;

const PASSAGE: &str = "Nora did not wait.";
const WRITTEN: &str = "Nora did not wait at all.";

fn words(blocks: &[Block]) -> String {
    blocks
        .iter()
        .filter_map(|block| match block {
            Block::Paragraph { runs, .. } => {
                Some(runs.iter().map(|run| run.text.as_str()).collect::<String>())
            }
            _ => None,
        })
        .collect::<Vec<_>>()
        .join("\n")
}

/// Both changed the passage, and then she writes in it on the Mac while the question waits.
fn written_over() -> Made<(Device, Device, CloudQuestion)> {
    let (_remote, mac, phone) = same_passage()?;
    mac.change(PART, PASSAGE, WRITTEN)?;
    mac.catch_up();
    let question = mac.only_question()?;
    Ok((mac, phone, question))
}

#[test]
fn e124_what_she_writes_in_that_very_passage_is_kept_whatever_she_answers() -> Test {
    for answer in [CloudAnswer::Mine, CloudAnswer::Theirs, CloudAnswer::Both] {
        let (mac, _phone, question) = written_over()?;
        mac.engine.answer_cloud_question(&question.id, answer)?;
        let part = mac.read(PART)?;
        assert!(part.contains(WRITTEN), "{answer:?}: {part}");
        assert!(part.contains("The tide came in.") && part.contains("The lamp stayed off."));
        if answer != CloudAnswer::Mine {
            assert!(part.contains("waited outside"), "{answer:?}: {part}");
        }
        assert!(!part.contains(PASSAGE), "only what she saw: {part}");
        listed(&mac, "waited outside")?;
    }
    Ok(())
}

#[test]
fn e124_the_two_versions_say_where_they_stand_and_show_what_she_has_written() -> Test {
    let (mac, _phone, question) = written_over()?;
    assert!(
        !question.file_holds_second && question.here_at.is_some(),
        "{question:?}"
    );
    let [place] = question.places.as_slice() else {
        return Err(format!("{:?}", question.places).into());
    };
    assert_eq!((place.from, place.to, place.written), (1, 2, true));
    assert_eq!(words(&place.first), WRITTEN);
    assert_eq!(words(&place.second), "Nora waited outside.");
    mac.change(PART, WRITTEN, PASSAGE)?;
    let place = mac.only_question()?.places.remove(0);
    assert!(!place.written);
    assert_eq!(words(&place.first), PASSAGE);
    Ok(())
}

#[test]
fn e124_the_place_of_a_passage_is_its_block_though_the_same_words_stand_twice() -> Test {
    let (_remote, mac, phone) = pair()?;
    mac.change(
        PART,
        "The lamp stayed off.",
        "The lamp stayed off.\n\nNora waited by the door.",
    )?;
    mac.catch_up();
    phone.catch_up();
    let second = "off.\n\nNora waited by the door.";
    phone.change(PART, second, "off.\n\nNora waited outside.")?;
    phone.catch_up();
    mac.change(PART, second, "off.\n\nNora did not wait.")?;
    mac.catch_up();
    let place = mac.only_question()?.places.remove(0);
    assert_eq!((place.from, place.to), (3, 4));
    // She writes a new paragraph above: the passage is further down, and is still only itself.
    mac.change(
        PART,
        "The tide came in.",
        "The tide came in.\n\nThe gulls left.",
    )?;
    let place = mac.only_question()?.places.remove(0);
    assert_eq!((place.from, place.to, place.written), (4, 5, false));
    assert_eq!(words(&place.first), PASSAGE);
    Ok(())
}

#[test]
fn e124_on_the_other_device_the_first_version_is_its_own() -> Test {
    let (_remote, mac, phone) = same_passage()?;
    mac.catch_up();
    phone.catch_up();
    let question = phone.only_question()?;
    assert!(question.file_holds_second, "{question:?}");
    let place = &question.places[0];
    assert_eq!(words(&place.first), "Nora waited outside.");
    assert_eq!(words(&place.second), PASSAGE);
    Ok(())
}

#[test]
fn e124_a_passage_in_the_data_of_a_file_has_no_place_in_its_text() -> Test {
    let (_remote, mac, phone) = pair()?;
    phone.change(PART, "type: part", "type: part\ntitle: Low water")?;
    phone.catch_up();
    mac.change(PART, "type: part", "type: part\ntitle: High water")?;
    mac.catch_up();
    let question = mac.only_question()?;
    assert!(
        !question.passages.is_empty() && question.places.is_empty(),
        "{question:?}"
    );
    Ok(())
}

/// After «Deshacer» the question is the same one on both devices, is taken back once, and can be answered again.
fn asked_again_everywhere(mac: &Device, phone: &Device, question: &CloudQuestion) -> Test {
    assert_eq!(mac.only_question()?.id, question.id);
    mac.catch_up();
    phone.catch_up();
    assert_eq!(phone.only_question()?.kind, CloudQuestionKind::Passages);
    assert!(mac.engine.undo_cloud_answer(&question.id).is_err());
    mac.engine
        .answer_cloud_question(&question.id, CloudAnswer::Theirs)?;
    assert!(mac.read(PART)?.contains("waited outside"));
    Ok(())
}

#[test]
fn e124_undo_brings_back_the_text_and_the_question() -> Test {
    for answer in [CloudAnswer::Mine, CloudAnswer::Theirs, CloudAnswer::Both] {
        let (_remote, mac, phone) = same_passage()?;
        let question = mac.only_question()?;
        let before = mac.read(PART)?;
        mac.engine.answer_cloud_question(&question.id, answer)?;
        mac.catch_up();
        mac.engine.undo_cloud_answer(&question.id)?;
        assert_eq!(mac.read(PART)?, before, "{answer:?}");
        asked_again_everywhere(&mac, &phone, &question)?;
    }
    Ok(())
}

#[test]
fn e124_undo_keeps_what_she_wrote_after_answering() -> Test {
    let (_remote, mac, _phone) = same_passage()?;
    let question = mac.only_question()?;
    mac.engine
        .answer_cloud_question(&question.id, CloudAnswer::Theirs)?;
    mac.change(PART, "The lamp stayed off.", "The lamp came on.")?;
    mac.change(PART, "waited outside.", "waited outside, soaked.")?;
    mac.engine.undo_cloud_answer(&question.id)?;
    let part = mac.read(PART)?;
    for kept in [PASSAGE, "The lamp came on.", "waited outside, soaked."] {
        assert!(part.contains(kept), "{kept}: {part}");
    }
    mac.only_question().map(|_| ())
}

fn flag_part(device: &Device, flag: &str) -> Test {
    let done = Command::new("chflags")
        .arg(flag)
        .arg(device.root.join(PART))
        .status()?;
    Ok(done.success().then_some(()).ok_or("chflags failed")?)
}

fn refused_while_locked(device: &Device, question: &str) -> Test {
    let answered = device.read(PART)?;
    flag_part(device, "uchg")?;
    let refused = device.engine.undo_cloud_answer(question);
    flag_part(device, "nouchg")?;
    assert!(refused.is_err());
    assert_eq!(device.read(PART)?, answered);
    Ok(())
}

#[test]
fn e124_an_undo_that_could_not_write_can_be_asked_for_again() -> Test {
    let (_remote, mac, _phone) = same_passage()?;
    let question = mac.only_question()?;
    let before = mac.read(PART)?;
    mac.engine
        .answer_cloud_question(&question.id, CloudAnswer::Theirs)?;
    refused_while_locked(&mac, &question.id)?;
    mac.engine.undo_cloud_answer(&question.id)?;
    assert_eq!(mac.read(PART)?, before);
    assert_eq!(mac.only_question()?.id, question.id);
    Ok(())
}

/// What the Versions tab of both apps lists and opens: the Mac by `branch_versions` and `version_text`, the phone by the
/// bridge's `part_versions` and `version_blocks`, which call them.
fn opens_in_versions(device: &Device, asked: &CloudQuestion, text: &str) -> Test {
    let work = asked.work_id.as_deref().ok_or("no work")?;
    let branch = asked.branch_id.as_deref().ok_or("no branch")?;
    let listed = device.engine.branch_versions(work, branch)?;
    for version in listed.versions {
        let read = device.engine.version_text(work, branch, &version.id)?;
        if words(&read.blocks).contains(text) {
            return Ok(());
        }
    }
    Err(format!("no version opens {text}").into())
}

#[test]
fn e124_what_is_left_out_can_be_opened_in_versions_after_each_answer() -> Test {
    for (answer, left_out) in [
        (CloudAnswer::Mine, "Nora waited outside."),
        (CloudAnswer::Theirs, PASSAGE),
    ] {
        let (_remote, mac, phone) = same_passage()?;
        let question = mac.only_question()?;
        mac.engine.answer_cloud_question(&question.id, answer)?;
        opens_in_versions(&mac, &question, left_out)?;
        mac.catch_up();
        phone.catch_up();
        opens_in_versions(&phone, &question, left_out)?;
    }
    // Written in the passage and then the other taken: both stay in the text, and what she had before is there to open.
    let (mac, _phone, question) = written_over()?;
    mac.engine
        .answer_cloud_question(&question.id, CloudAnswer::Mine)?;
    opens_in_versions(&mac, &question, "Nora waited outside.")
}

#[test]
fn e124_undo_does_not_act_once_the_file_is_asked_about_again() -> Test {
    let (_remote, mac, phone) = same_passage()?;
    let first = mac.only_question()?;
    mac.engine
        .answer_cloud_question(&first.id, CloudAnswer::Theirs)?;
    mac.catch_up();
    phone.catch_up();
    phone.change(PART, "waited outside.", "waited by the gate.")?;
    phone.catch_up();
    mac.change(PART, "waited outside.", "waited in the hall.")?;
    mac.catch_up();
    let second = mac.only_question()?;
    assert_ne!(second.id, first.id);
    let before = mac.read(PART)?;
    assert!(mac.engine.undo_cloud_answer(&first.id).is_err());
    assert_eq!(mac.read(PART)?, before);
    assert_eq!(mac.only_question()?.id, second.id);
    Ok(())
}

const GONE_WITH: &str = "Nora locked the door behind her.";

/// One device deletes the part and the other changes it; `asked` is the one that finds both.
fn deleted_and_changed(deleter_asks: bool) -> Made<(Remote, Device, Device, CloudQuestion)> {
    let (remote, mac, phone) = pair()?;
    // «Borrados» knows a part by its type, which the files of these spaces do not say.
    mac.change(PART, "type: part", "type: Branch")?;
    mac.engine.record_version();
    mac.catch_up();
    phone.catch_up();
    let (changer, deleter) = (&mac, &phone);
    changer.change(PART, "The lamp stayed off.", GONE_WITH)?;
    fs::remove_file(deleter.root.join(PART))?;
    let (first, second) = match deleter_asks {
        true => (changer, deleter),
        false => (deleter, changer),
    };
    first.engine.record_version();
    first.catch_up();
    second.engine.record_version();
    second.catch_up();
    let question = second.only_question()?;
    assert_eq!(question.kind, CloudQuestionKind::Deleted);
    Ok((remote, mac, phone, question))
}

/// «Borrados» lists the part, and bringing it back gives the text that was changed, not an older one.
fn is_in_borrados(device: &Device) -> Test {
    let gone = device.engine.deleted_files("tidewater")?;
    let found = gone
        .iter()
        .find(|file| PART.ends_with(&file.id))
        .ok_or_else(|| format!("not listed: {gone:?}"))?;
    device.engine.restore_deleted("tidewater", &found.id)?;
    let back = device.read(PART)?;
    assert!(back.contains(GONE_WITH), "{back}");
    fs::remove_file(device.root.join(PART))?;
    Ok(())
}

#[test]
fn e125_a_part_she_eliminates_in_the_question_is_in_borrados_on_both_devices() -> Test {
    for deleter_asks in [false, true] {
        let (_remote, mac, phone, question) = deleted_and_changed(deleter_asks)?;
        let (asked, other) = match deleter_asks {
            true => (&phone, &mac),
            false => (&mac, &phone),
        };
        asked
            .engine
            .answer_cloud_question(&question.id, CloudAnswer::Remove)?;
        assert!(!asked.root.join(PART).exists());
        is_in_borrados(asked).map_err(|why| format!("asked {deleter_asks}: {why}"))?;
        asked.catch_up();
        other.catch_up();
        asked.catch_up();
        assert!(!other.root.join(PART).exists(), "{deleter_asks}");
        is_in_borrados(asked).map_err(|why| format!("after {deleter_asks}: {why}"))?;
        is_in_borrados(other).map_err(|why| format!("other {deleter_asks}: {why}"))?;
    }
    Ok(())
}

#[test]
fn e125_undo_after_eliminating_brings_back_the_part_and_the_question() -> Test {
    for deleter_asks in [false, true] {
        let (_remote, mac, phone, question) = deleted_and_changed(deleter_asks)?;
        let asked = if deleter_asks { &phone } else { &mac };
        let before = asked.read(PART)?;
        asked
            .engine
            .answer_cloud_question(&question.id, CloudAnswer::Remove)?;
        asked.engine.undo_cloud_answer(&question.id)?;
        assert_eq!(asked.read(PART)?, before);
        assert_eq!(asked.only_question()?.id, question.id);
    }
    Ok(())
}

#[test]
fn e124_a_passage_removed_on_one_side_has_a_place_with_one_version_empty() -> Test {
    let (_remote, mac, phone) = pair()?;
    phone.change(PART, "\n\nNora waited by the door.", "")?;
    phone.catch_up();
    mac.change(PART, "by the door.", "in the hall.")?;
    mac.catch_up();
    let question = mac.only_question()?;
    let [place] = question.places.as_slice() else {
        return Err(format!("{question:?}").into());
    };
    assert_eq!(words(&place.first), "Nora waited in the hall.");
    assert!(place.second.is_empty(), "{place:?}");
    mac.engine
        .answer_cloud_question(&question.id, CloudAnswer::Theirs)?;
    assert!(!mac.read(PART)?.contains("Nora waited"));
    Ok(())
}
