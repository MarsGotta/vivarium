//! What is told of each change that waits or arrived.

use super::*;

#[test]
pub(super) fn e126_a_change_says_what_it_added_and_removed_and_each_device_when_it_caught_up()
-> Test {
    let (_remote, mac, phone) = pair()?;
    phone.change(PART, "came in", "went out")?;
    phone.catch_up();
    mac.catch_up();
    let days = mac.engine.cloud_changes()?;
    let change = days
        .first()
        .and_then(|day| day.changes.iter().find(|change| !change.here))
        .ok_or("none")?;
    let detail = mac.engine.cloud_change(&change.id, PART)?;
    assert!(detail.before.ok_or("no before")?.contains("came in"));
    assert!(detail.after.ok_or("no after")?.contains("went out"));
    let devices = mac.status().devices;
    let names: Vec<(&str, bool)> = devices.iter().map(|d| (d.name.as_str(), d.here)).collect();
    assert!(
        names.contains(&("Mac", true)) && names.contains(&("iPhone", false)),
        "{names:?}"
    );
    assert!(devices.iter().all(|device| device.at > 0));
    Ok(())
}

#[test]
pub(super) fn e126_a_change_of_data_says_what_each_property_said_and_says() -> Test {
    let (_remote, mac, phone) = pair()?;
    phone.change(NORA, "value: blue", "value: grey")?;
    phone.change(NORA, "value: none", "value: the skiff")?;
    phone.catch_up();
    mac.catch_up();
    let days = mac.engine.cloud_changes()?;
    let mut changes = days.iter().flat_map(|day| &day.changes);
    let change = changes.find(|change| !change.here).ok_or("none")?;
    let detail = mac.engine.cloud_change(&change.id, NORA)?;
    let told: Vec<String> = detail
        .data
        .iter()
        .map(|field| {
            let words: String = field.pieces.iter().map(|one| one.text.as_str()).collect();
            format!("{}: {words}", field.label.as_deref().unwrap_or_default())
        })
        .collect();
    assert_eq!(told, ["Coat: blue grey", "Boat: none the skiff"]);
    Ok(())
}

#[test]
pub(super) fn e126_a_change_and_a_deleted_tree_say_their_titles() -> Test {
    let (_remote, mac, phone) = pair()?;
    phone.change(PART, "type: part", "type: part\ntitle: Low water")?;
    phone.catch_up();
    mac.catch_up();
    let days = mac.engine.cloud_changes()?;
    let file = days
        .iter()
        .flat_map(|day| &day.changes)
        .filter(|change| !change.here)
        .flat_map(|change| &change.files)
        .find(|file| file.path == PART)
        .ok_or("no change of the part")?;
    assert_eq!(file.title.as_deref(), Some("Low water"));
    assert!(file.tree.is_some(), "{file:?}");
    trash(&mac)?;
    let gone = mac.engine.cloud_deleted_trees()?;
    assert!(
        gone.first().is_some_and(|tree| tree.title.is_some()),
        "{gone:?}"
    );
    Ok(())
}

const ODD_NAME: &str = "tidewater/notebook/two\nlines.md";

const MISSING_NAME: &str = "tidewater/notebook/what is missing";

const MISSING_TEXT: &str = "tidewater/notebook/a 7 missing.md";

/// Writes on a device the names and sizes a reading of titles can trip on.
fn odd_names(phone: &Device) -> Test {
    let note = |title: &str| format!("---\ntype: Note\ntitle: {title}\n---\n\nWords.\n");
    phone.write("tidewater/notebook/old-name.md", &note("The renamed one"))?;
    phone.catch_up();
    // Vivarium's own versions leave this name out; another program may have put it in one.
    phone.write(ODD_NAME, &note("Two lines"))?;
    git(&phone.root, &["add", "--", ODD_NAME])?;
    git(&phone.root, &["commit", "-q", "-m", "By hand"])?;
    phone.write(MISSING_NAME, &note("Not a text"))?;
    phone.write(MISSING_TEXT, &note("Missing"))?;
    let long = note("Too long to read") + &"w ".repeat(20_000);
    phone.write("tidewater/notebook/long.md", &long)?;
    phone.write("tidewater/media/big.png", &"p".repeat(60_000))?;
    fs::rename(
        phone.root.join("tidewater/notebook/old-name.md"),
        phone.root.join("tidewater/notebook/new-name.md"),
    )?;
    Ok(())
}

#[test]
pub(super) fn e126_every_title_goes_with_its_own_file_whatever_the_names() -> Test {
    let (_remote, mac, phone) = pair()?;
    odd_names(&phone)?;
    phone.catch_up();
    mac.catch_up();
    let days = mac.engine.cloud_changes()?;
    let told: std::collections::BTreeMap<(&str, bool), Option<&str>> = days
        .iter()
        .flat_map(|day| &day.changes)
        .flat_map(|change| &change.files)
        .map(|file| {
            let gone = file.kind == FileChangeKind::Removed;
            ((file.path.as_str(), gone), file.title.as_deref())
        })
        .collect();
    for (path, gone, title) in [
        (ODD_NAME, false, Some("Two lines")),
        (MISSING_NAME, false, None),
        (MISSING_TEXT, false, Some("Missing")),
        ("tidewater/media/big.png", false, None),
        ("tidewater/notebook/long.md", false, None),
        (
            "tidewater/notebook/new-name.md",
            false,
            Some("The renamed one"),
        ),
        (
            "tidewater/notebook/old-name.md",
            true,
            Some("The renamed one"),
        ),
    ] {
        assert_eq!(told.get(&(path, gone)), Some(&title), "{path:?} {told:#?}");
    }
    Ok(())
}

const UNTITLED: &str = "tidewater/branches/low-water.md";

/// A part with no title of its own, which both devices then change in the same line, and a note with none.
fn two_versions_of_an_untitled_part(mac: &Device, phone: &Device) -> Test {
    let part = "---\ntype: Branch\nx-vivarium-level: part\nx-vivarium-order: 2\n---\n\nThe tide came in.\n";
    phone.write(UNTITLED, part)?;
    phone.catch_up();
    mac.catch_up();
    let note = "---\ntype: Note\n---\n\nNora leaves the lamp on. Then more.\n";
    phone.write(UNTITLED_NOTE, note)?;
    phone.change(UNTITLED, "came in", "went out")?;
    phone.catch_up();
    mac.change(UNTITLED, "came in", "rose")?;
    mac.catch_up();
    Ok(())
}

const UNTITLED_NOTE: &str = "tidewater/notebook/notes/lamp.md";

#[test]
pub(super) fn e126_e124_a_text_without_a_title_is_called_as_the_lists_call_it() -> Test {
    let (_remote, mac, phone) = pair()?;
    two_versions_of_an_untitled_part(&mac, &phone)?;
    let inside = UNTITLED
        .strip_prefix("tidewater/")
        .ok_or("outside the work")?;
    let nodes = mac.engine.open_work("tidewater")?.nodes;
    let node = nodes.iter().find(|node| node.id == inside);
    let label = node
        .map(|node| node.label.clone())
        .ok_or("no such branch")?;
    let questions = mac.engine.cloud_status().questions;
    let question = questions.first().ok_or("nothing asked")?;
    assert_eq!(question.title.as_ref(), Some(&label), "{question:?}");
    assert_eq!(question.work_id.as_deref(), Some("tidewater"));
    assert_eq!(question.branch_id.as_deref(), Some(inside));
    let level = node.map(|node| (node.level.noun.clone(), node.level.gender));
    let days = mac.engine.cloud_changes()?;
    for (path, name, level) in [
        (UNTITLED_NOTE, "Nora leaves the lamp on", None),
        (UNTITLED, label.as_str(), level),
    ] {
        let mut files = days
            .iter()
            .flat_map(|day| &day.changes)
            .flat_map(|change| &change.files);
        let found = files.find(|file| file.path == path).ok_or("not told")?;
        assert_eq!(found.title.as_deref(), Some(name), "{path}");
        let told = found.level.clone().map(|level| (level.noun, level.gender));
        assert_eq!(told, level, "{path}");
    }
    Ok(())
}

const CHAPTER: &str = "tidewater/branches/ch-05/branch.md";

const FIRST_PART: &str = "tidewater/branches/ch-05/part-1.md";

const SECOND_PART: &str = "tidewater/branches/ch-05/part-2.md";

/// Two parts of a chapter that Iris tells, both on the two devices.
fn two_parts_iris_tells(mac: &Device, phone: &Device) -> Test {
    phone.write(
        "tidewater/roots/characters/iris.md",
        "---\ntype: Character\ntitle: Iris\n---\n",
    )?;
    phone.write(
        CHAPTER,
        "---\ntype: Branch\nx-vivarium-level: chapter\nx-vivarium-order: 1\nx-vivarium-point-of-view: /roots/characters/iris.md\n---\n",
    )?;
    for (path, order) in [(FIRST_PART, 1), (SECOND_PART, 2)] {
        let part = format!(
            "---\ntype: Branch\nx-vivarium-level: part\nx-vivarium-order: {order}\n---\n\nThe tide came in.\n"
        );
        phone.write(path, &part)?;
    }
    phone.catch_up();
    mac.catch_up();
    Ok(())
}

#[test]
pub(super) fn e126_a_part_is_listed_with_its_place_and_who_tells_it() -> Test {
    let (_remote, mac, phone) = pair()?;
    two_parts_iris_tells(&mac, &phone)?;
    assert_eq!(called(&mac, SECOND_PART)?, ["1 (II) · Iris"]);
    phone.change(SECOND_PART, "came in", "went out")?;
    phone.catch_up();
    mac.change(SECOND_PART, "came in", "rose")?;
    mac.catch_up();
    // The question names the part alone, as the board draws it.
    assert_eq!(mac.only_question()?.title.as_deref(), Some("1 (II)"));
    fs::remove_file(mac.root.join(FIRST_PART))?;
    mac.catch_up();
    let gone = called(&mac, FIRST_PART)?;
    assert_eq!(
        gone.first().map(String::as_str),
        Some("1 (I) · Iris"),
        "{gone:?}"
    );
    Ok(())
}

#[test]
pub(super) fn e122_e126_what_waits_says_so_and_each_change_says_what_it_did() -> Test {
    let (_remote, mac, phone) = pair()?;
    mac.write(PART, &BEFORE.replace("\n\nThe lamp stayed off.", ""))?;
    mac.engine
        .record_for_the_copy(&mac.root)
        .ok_or("not recorded")?;
    assert_eq!(newest(&mac)?, (true, Some(SummaryKind::FewerParagraphs)));
    mac.catch_up();
    assert_eq!(newest(&mac)?, (false, Some(SummaryKind::FewerParagraphs)));
    // The other device says the same of its own.
    phone.catch_up();
    phone.write(PART, BEFORE)?;
    phone
        .engine
        .record_for_the_copy(&phone.root)
        .ok_or("not recorded")?;
    assert_eq!(newest(&phone)?, (true, Some(SummaryKind::NewParagraphs)));
    phone.catch_up();
    assert_eq!(newest(&phone)?, (false, Some(SummaryKind::NewParagraphs)));
    Ok(())
}

#[test]
pub(super) fn e123_e126_a_joined_text_says_what_each_device_brought() -> Test {
    let (_remote, mac, phone) = pair()?;
    phone.change(PART, "The lamp stayed off.", "The lamp came on.")?;
    phone.catch_up();
    mac.change(PART, "The tide came in.", "The tide went out.")?;
    mac.catch_up();
    let days = mac.engine.cloud_changes()?;
    let (id, joined) = days
        .iter()
        .flat_map(|day| &day.changes)
        .flat_map(|change| change.files.iter().map(move |file| (&change.id, file)))
        .find(|(_, file)| !file.joined.is_empty())
        .map(|(id, file)| (id.clone(), file.joined.clone()))
        .ok_or("no join listed")?;
    let brought: Vec<_> = joined
        .iter()
        .map(|one| (one.device.as_deref(), one.count))
        .collect();
    assert_eq!(brought, [(Some("iPhone"), 1), (None, 1)]);
    let detail = mac.engine.cloud_change(&id, PART)?;
    let told: Vec<_> = detail
        .joined
        .iter()
        .map(|one| (one.device.as_deref(), one.text.as_str()))
        .collect();
    assert_eq!(
        told,
        [
            (None, "The tide went out."),
            (Some("iPhone"), "The lamp came on."),
        ]
    );
    // The other device says the same, from its side.
    phone.catch_up();
    let there: Vec<_> = phone
        .engine
        .cloud_changes()?
        .into_iter()
        .flat_map(|day| day.changes)
        .flat_map(|change| change.files)
        .flat_map(|file| file.joined)
        .map(|one| (one.device, one.count))
        .collect();
    assert_eq!(there, [(Some("Mac".to_owned()), 1), (None, 1)]);
    Ok(())
}
