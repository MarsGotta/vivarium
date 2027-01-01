//! Two devices changed the same thing: what joins and what is asked.

use super::*;

/// What one device changes: a passage, a property and a line of the log.
fn change_three(device: &Device, passage: [&str; 2], property: [&str; 2], date: &str) -> Test {
    device.change(PART, passage[0], passage[1])?;
    device.change(NORA, property[0], property[1])?;
    let log = format!("{{\"date\":\"2026-12-01\"}}\n{{\"date\":\"{date}\"}}\n");
    device.write(LOG, &log)
}

fn holds_both(device: &Device) -> Test {
    let part = device.read(PART)?;
    assert!(
        part.contains("turned") && part.contains("came on"),
        "{part}"
    );
    let root = device.read(NORA)?;
    assert!(root.contains("grey") && root.contains("the Gull"), "{root}");
    let log = device.read(LOG)?;
    assert_eq!(log.lines().count(), 3, "{log}");
    assert!(device.status().questions.is_empty());
    Ok(())
}

#[test]
pub(super) fn e123_changes_to_different_passages_and_properties_join_and_nothing_is_asked() -> Test
{
    let (_remote, mac, phone) = pair()?;
    let passage = ["The tide came in.", "The tide turned."];
    change_three(
        &phone,
        passage,
        ["value: blue", "value: grey"],
        "2026-12-02",
    )?;
    phone.catch_up();
    let passage = ["The lamp stayed off.", "The lamp came on."];
    change_three(
        &mac,
        passage,
        ["value: none", "value: the Gull"],
        "2026-12-03",
    )?;
    mac.catch_up();
    phone.catch_up();
    holds_both(&mac).and_then(|()| holds_both(&phone))?;
    let versions = mac.versions_of(PART)?;
    let only = |has: &str, not: &str| versions.iter().any(|v| v.contains(has) && !v.contains(not));
    assert!(
        only("turned", "came on"),
        "the phone's version: {versions:?}"
    );
    assert!(only("came on", "turned"), "the Mac's version: {versions:?}");
    Ok(())
}

#[test]
pub(super) fn e124_one_passage_changed_twice_is_asked_and_the_other_version_stays_listed() -> Test {
    let (_remote, mac, _phone) = same_passage()?;
    assert!(
        mac.read(PART)?.contains("did not wait"),
        "she sees this device's"
    );
    let question = mac.only_question()?;
    assert_eq!(question.kind, CloudQuestionKind::Passages);
    assert_eq!(question.device.as_deref(), Some("iPhone"));
    assert_eq!(question.passages.len(), 1);
    assert!(question.passages[0].here.contains("did not wait"));
    assert!(question.passages[0].there.contains("waited outside"));
    listed(&mac, "waited outside")?;
    // Deciding later, she goes on writing and it goes up.
    mac.change(PART, "The lamp stayed off.", "The lamp came on.")?;
    mac.catch_up();
    assert_eq!(mac.state(), CloudState::UpToDate);
    mac.only_question()?;
    mac.engine
        .answer_cloud_question(&question.id, CloudAnswer::Theirs)?;
    let part = mac.read(PART)?;
    assert!(
        part.contains("waited outside") && part.contains("came on"),
        "{part}"
    );
    assert!(!part.contains("did not wait"));
    assert!(mac.status().questions.is_empty());
    listed(&mac, "did not wait")
}

#[test]
pub(super) fn e124_she_may_keep_both_or_this_one() -> Test {
    let (_remote, mac, _phone) = same_passage()?;
    let question = mac.only_question()?;
    mac.engine
        .answer_cloud_question(&question.id, CloudAnswer::Both)?;
    let part = mac.read(PART)?;
    assert!(
        part.contains("Nora did not wait.\n\nNora waited outside."),
        "{part}"
    );
    let (_remote, mac, _phone) = same_passage()?;
    let question = mac.only_question()?;
    let before = mac.read(PART)?;
    mac.engine
        .answer_cloud_question(&question.id, CloudAnswer::Mine)?;
    assert_eq!(mac.read(PART)?, before);
    assert!(mac.status().questions.is_empty());
    Ok(())
}

#[test]
pub(super) fn e125_deleted_on_one_device_and_changed_on_another_stays_until_she_answers() -> Test {
    deleted_and_changed(true).and_then(|()| deleted_and_changed(false))
}

const OLD_ROOT: &str =
    "---\ntype: Character\ntitle: Nora\nx-vivarium-role: Vigía\n---\n\nNora mira el agua.\n";

const NEW_ROOT: &str = "---\ntype: Character\ntitle: Nora\nx-vivarium-properties:\n  - name: Papel\n    holds: text\n    values:\n      - value: Vigía\n---\n\nNora mira el agua.\n";

#[test]
pub(super) fn a_root_turned_on_another_device_keeps_its_version_here_before_it_lands() -> Test {
    let (_remote, mac, phone) = pair()?;
    let path = "tidewater/roots/characters/turned.md";
    mac.write(path, OLD_ROOT)?;
    mac.engine.version(Moment::Now);
    mac.catch_up();
    phone.catch_up();
    phone.write(path, NEW_ROOT)?;
    phone.catch_up();
    mac.catch_up();
    assert_eq!(mac.read(path)?, NEW_ROOT);
    let named = git(&mac.root, &["log", "--all", "--format=%H %s"])?;
    let commit = named
        .lines()
        .find(|line| line.ends_with("Antes de convertir al formato nuevo"))
        .and_then(|line| line.split(' ').next())
        .ok_or("no version before")?;
    let held = git(&mac.root, &["show", &format!("{commit}:{path}")])?;
    assert_eq!(held.trim_end(), OLD_ROOT.trim_end());
    Ok(())
}
