//! What belongs to a branch goes with it when it moves, comes back with it, and is never handed to another one.

use std::error::Error;
use std::fs;
use std::path::Path;
use std::process::Command;
use std::sync::mpsc;

use crate::base::test_folder::TestFolder;
use crate::engine::Engine;
use crate::kit::species::SpeciesLevel;
use crate::roots::additions::Log;
use crate::store::Directory;
use crate::tree::payload::BranchMove;

type Test = Result<(), Box<dyn Error>>;

const CHAPTER: &str = "branches/ep1/ch-1/branch.md";
const NOTES: &str = "Iris llega tarde a propósito.\n";

fn file(level: &str, order: u32, text: &str) -> String {
    format!(
        "---\ntype: Branch\nx-vivarium-level: {level}\nstatus: draft\nx-vivarium-order: {order}\n---\n\n{text}\n"
    )
}

/// Two episodes, and in the first a chapter with two parts and the author's notes on it.
fn space(name: &str) -> Result<(Engine, TestFolder), Box<dyn Error>> {
    let root = TestFolder::new(&format!("follows-{name}"))?;
    fs::create_dir_all(root.join("work/branches/ep1/ch-1"))?;
    fs::create_dir_all(root.join("work/branches/ep2"))?;
    let files = [
        (
            "vivarium.yml",
            "vivarium: 1\nkind: author-space\n".to_owned(),
        ),
        (
            "work/index.md",
            "---\nokf_version: \"0.3\"\ntitle: Obra\n---\n".to_owned(),
        ),
        ("work/branches/ep1/branch.md", file("episode", 1, "Plan.")),
        ("work/branches/ep2/branch.md", file("episode", 2, "Plan.")),
        ("work/branches/ep1/ch-1/branch.md", file("chapter", 1, "")),
        ("work/branches/ep1/ch-1/part-1.md", file("part", 1, "Uno.")),
        ("work/branches/ep1/ch-1/part-2.md", file("part", 2, "Dos.")),
        ("work/branches/ep1/ch-1/notes.md", NOTES.to_owned()),
    ];
    for (path, source) in files {
        fs::write(root.join(path), source)?;
    }
    let (sender, events) = mpsc::channel();
    std::mem::forget(events);
    let engine = Engine::start(sender, || "2026-12-31T12:00:00Z".to_owned())?;
    engine.open_space(&root);
    engine.open_work("work")?;
    Ok((engine, root))
}

fn into(engine: &Engine, id: &str, target: &str) -> Result<String, Box<dyn Error>> {
    let action = BranchMove::Into {
        target: target.to_owned(),
    };
    Ok(engine.move_branch("work", id, &action)?.id)
}

fn exists(root: &Path, file: &str) -> bool {
    root.join("work").join(file).exists()
}

#[test]
fn a_moved_chapter_takes_its_archived_texts_and_notes_and_leaves_no_folder() -> Test {
    let (engine, root) = space("move")?;
    engine.archive_branch("work", "branches/ep1/ch-1/part-2.md")?;

    let now = into(&engine, CHAPTER, "branches/ep2/branch.md")?;

    assert_eq!(now, "branches/ep2/ch-1/branch.md");
    assert_eq!(
        fs::read_to_string(root.join("work/branches/ep2/ch-1/notes.md"))?,
        NOTES
    );
    assert!(!exists(&root, "branches/ep1/ch-1"), "the old folder stays");
    let edit = engine.restore_branch("work", "branches/ep2/ch-1/part-2.md")?;
    assert!(
        edit.nodes
            .iter()
            .any(|node| node.id.ends_with("ch-1/part-2.md"))
    );
    let back = into(&engine, &now, "branches/ep1/branch.md")?;
    assert_eq!(back, CHAPTER, "its own name is not taken by what it left");
    Ok(())
}

/// What a move made before it took the archived texts left: one in a folder that has no branch any more, with its comments.
fn left_behind(root: &Path) -> Test {
    fs::remove_file(root.join("work/branches/ep1/ch-1/branch.md"))?;
    for gone in ["part-1.md", "notes.md"] {
        fs::remove_file(root.join("work/branches/ep1/ch-1").join(gone))?;
    }
    let archived = file("part", 2, "Dos.").replace("status: draft", "status: deprecated");
    fs::write(root.join("work/branches/ep1/ch-1/part-2.md"), archived)?;
    fs::create_dir_all(root.join("work/.vivarium/leaves/branches/ep1/ch-1"))?;
    fs::write(
        root.join("work/.vivarium/leaves/branches/ep1/ch-1/part-2.md.json"),
        "{\"comments\":[]}\n",
    )?;
    Ok(())
}

#[test]
fn an_archived_text_whose_chapter_moved_without_it_comes_back_inside_the_chapter() -> Test {
    let (engine, root) = space("rejoin")?;
    left_behind(&root)?;
    fs::create_dir_all(root.join("work/branches/ep2/ch-1"))?;
    fs::write(
        root.join("work/branches/ep2/ch-1/branch.md"),
        file("chapter", 1, ""),
    )?;
    fs::write(
        root.join("work/.vivarium/branch-locations.json"),
        format!("{{\"{CHAPTER}\":\"branches/ep2/ch-1/branch.md\"}}\n"),
    )?;

    let edit = engine.restore_branch("work", "branches/ep1/ch-1/part-2.md")?;

    let ids: Vec<&str> = edit.nodes.iter().map(|node| node.id.as_str()).collect();
    assert!(ids.contains(&"branches/ep2/ch-1/part-2.md"), "{ids:?}");
    let records = ".vivarium/leaves/branches";
    assert!(exists(&root, &format!("{records}/ep2/ch-1/part-2.md.json")));
    assert!(!exists(&root, "branches/ep1/ch-1"));
    Ok(())
}

#[test]
fn an_archived_text_whose_chapter_is_gone_comes_back_at_the_top_of_the_work() -> Test {
    let (engine, root) = space("orphan")?;
    left_behind(&root)?;

    let edit = engine.restore_branch("work", "branches/ep1/ch-1/part-2.md")?;

    let ids: Vec<&str> = edit.nodes.iter().map(|node| node.id.as_str()).collect();
    assert!(ids.contains(&"branches/part-2.md"), "{ids:?}");
    let text = fs::read_to_string(root.join("work/branches/part-2.md"))?;
    assert!(
        text.contains("status: draft") && text.ends_with("\nDos.\n"),
        "{text}"
    );
    Ok(())
}

const PART: &str = "branches/ep1/ch-1/part-1.md";
const MOVED: &str = "branches/ep2/part-1.md";

/// Writes one of the app's own records of the work.
fn keep(root: &Path, record: &str, holds: &str) -> Test {
    let at = root.join("work/.vivarium").join(record);
    fs::create_dir_all(at.parent().ok_or("no folder")?)?;
    fs::write(at, holds)?;
    Ok(())
}

const OWN: [&str; 5] = [
    "leaves",
    "comment-anchors",
    "comment-decisions",
    "drafts",
    "close",
];

/// The records that name a part, each as it would name `PART`.
const NAMING: [(&str, &str); 5] = [
    (
        "mention-dismissals.json",
        r#"[{"branch":"PART","name":"Nora"}]"#,
    ),
    (
        "publication.json",
        r#"{"day":"2026-12-01","texts":{"PART":"Uno."}}"#,
    ),
    (
        "presence.json",
        r#"{"proposals":[],"dismissed":[{"branch":"PART"}]}"#,
    ),
    ("metrics-set-aside.json", r#"{"level":["PART"]}"#),
    (
        "paragraph-proposals.json",
        r#"{"dismissed":[{"file":"PART"}]}"#,
    ),
];

#[test]
fn a_moved_part_takes_its_records_and_is_named_where_it_is_in_those_that_name_it() -> Test {
    let (engine, root) = space("records")?;
    for folder in OWN {
        keep(&root, &format!("{folder}/{PART}.json"), "{}\n")?;
    }
    for (record, holds) in NAMING {
        keep(&root, record, &holds.replace("PART", PART))?;
    }

    assert_eq!(into(&engine, PART, "branches/ep2/branch.md")?, MOVED);

    for folder in OWN {
        let record = format!(".vivarium/{folder}/{MOVED}.json");
        assert!(exists(&root, &record), "{record}");
    }
    for (record, _) in NAMING {
        let holds = fs::read_to_string(root.join("work/.vivarium").join(record))?;
        let renamed = holds.replace(MOVED, "");
        assert_ne!(renamed, holds, "{record}: {holds}");
        assert!(!renamed.contains(PART), "{record}: {holds}");
    }
    Ok(())
}

#[test]
fn what_was_noted_of_a_part_before_it_moved_is_found_where_it_is_now() -> Test {
    let (engine, root) = space("histories")?;
    keep(
        &root,
        "decisions.jsonl",
        &format!(
            "{{\"kind\":\"reading\",\"branch\":\"{PART}\",\"reading\":\"r\",\"at\":\"2026-12-01\",\"paragraphs\":[]}}\n"
        ),
    )?;
    let addition = format!(
        r#"[{{"id":"a","document":"{PART}","words":"Uno","root":"roots/details/uno.md","field":"","saved":"Uno"}}]"#
    );
    keep(&root, "additions/log.json", &addition)?;

    assert_eq!(into(&engine, PART, "branches/ep2/branch.md")?, MOVED);

    let read = engine.last_reading_of_file("work", MOVED)?;
    assert!(read.is_some(), "its last reading is not there");
    let added = Log::read(&Directory::open(&root.join("work"))?)?;
    assert_eq!(added.entries[0].document.as_deref(), Some(MOVED));
    Ok(())
}

/// Makes the space keep versions, which a deletion asks for.
fn keeps_versions(root: &Path) -> Test {
    for args in [
        &["init", "-q", "-b", "main"][..],
        &["add", "-A"],
        &["commit", "-q", "-m", "Prepared"],
    ] {
        let out = Command::new("git")
            .args(["-c", "user.name=A", "-c", "user.email=a@example.invalid"])
            .args(args)
            .current_dir(root)
            .output()?;
        assert!(out.status.success(), "git {args:?}");
    }
    Ok(())
}

/// What a record of the kind `folder` holds for the branch at `place`.
fn kept(root: &Path, folder: &str, place: &str) -> Result<String, Box<dyn Error>> {
    let at = root.join(format!("work/.vivarium/{folder}/{place}.json"));
    Ok(fs::read_to_string(at)?)
}

fn drafts(root: &Path, place: &str, holds: &str) -> Test {
    keep(root, &format!("drafts/{place}.json"), holds)
}

/// A move of 0.4.0 took the comments of a part and left the rest at the old place: asked again where it went, both places hold some.
#[test]
fn a_part_that_goes_back_to_where_its_old_records_wait_keeps_both() -> Test {
    let (engine, root) = space("both")?;
    let now = into(&engine, PART, "branches/ep2/branch.md")?;
    drafts(&root, PART, "of before\n")?;
    drafts(&root, &now, "of now\n")?;

    let back = into(&engine, &now, CHAPTER)?;

    assert_eq!(back, "branches/ep1/ch-1/part-1-1.md");
    assert_eq!(kept(&root, "drafts", &back)?, "of now\n");
    assert_eq!(kept(&root, "drafts", PART)?, "of before\n");
    Ok(())
}

#[test]
fn a_part_does_not_move_onto_the_record_of_another_nor_take_it_up() -> Test {
    for own in [Some("its own\n"), None] {
        let (engine, root) = space("waits")?;
        drafts(&root, MOVED, "another's\n")?;
        if let Some(own) = own {
            drafts(&root, PART, own)?;
        }

        let now = into(&engine, PART, "branches/ep2/branch.md")?;

        assert_eq!(now, "branches/ep2/part-1-1.md");
        assert_eq!(kept(&root, "drafts", &now).ok().as_deref(), own);
        assert_eq!(kept(&root, "drafts", MOVED)?, "another's\n");
    }
    Ok(())
}

/// The name of the part added to the chapter.
fn added(engine: &Engine) -> Result<String, Box<dyn Error>> {
    Ok(engine.add_branch("work", Some(CHAPTER), Some("part"))?.id)
}

#[test]
fn a_new_part_does_not_take_the_name_of_a_deleted_one() -> Test {
    let (engine, root) = space("reused")?;
    keeps_versions(&root)?;
    engine.delete_branch("work", "branches/ep1/ch-1/part-2.md")?;

    assert_eq!(added(&engine)?, "branches/ep1/ch-1/part-3.md");
    Ok(())
}

/// A part deleted before deletions were remembered: only what was kept of it says that the name was taken.
#[test]
fn a_new_part_does_not_open_with_what_an_earlier_one_left() -> Test {
    let (engine, root) = space("left")?;
    keep(&root, "drafts/branches/ep1/ch-1/part-3.md.json", "{}\n")?;

    assert_eq!(added(&engine)?, "branches/ep1/ch-1/part-4.md");
    Ok(())
}

#[test]
fn a_part_that_goes_back_takes_up_what_it_left_there() -> Test {
    let (engine, root) = space("back")?;
    let now = into(&engine, PART, "branches/ep2/branch.md")?;
    drafts(&root, PART, "left behind\n")?;

    let back = into(&engine, &now, CHAPTER)?;

    assert_eq!(back, PART);
    assert_eq!(kept(&root, "drafts", &back)?, "left behind\n");
    Ok(())
}

/// The record is of a text set aside in the chapter: everything that goes with it counts, not only the parts on the tree.
#[test]
fn a_chapter_takes_another_name_when_a_record_waits_for_one_of_its_files() -> Test {
    let (engine, root) = space("within")?;
    engine.archive_branch("work", "branches/ep1/ch-1/part-2.md")?;
    drafts(&root, "branches/ep1/ch-1/part-2.md", "its own\n")?;
    drafts(&root, "branches/ep2/ch-1/part-2.md", "another's\n")?;

    let now = into(&engine, CHAPTER, "branches/ep2/branch.md")?;

    assert_eq!(now, "branches/ep2/ch-1-1/branch.md");
    let own = kept(&root, "drafts", "branches/ep2/ch-1-1/part-2.md")?;
    assert_eq!(own, "its own\n");
    let left = kept(&root, "drafts", "branches/ep2/ch-1/part-2.md")?;
    assert_eq!(left, "another's\n");
    Ok(())
}

#[test]
fn an_archived_text_comes_back_beside_a_record_that_waits_where_it_would_land() -> Test {
    let (engine, root) = space("return")?;
    left_behind(&root)?;
    drafts(&root, "branches/part-2.md", "another's\n")?;

    let edit = engine.restore_branch("work", "branches/ep1/ch-1/part-2.md")?;

    let ids: Vec<&str> = edit.nodes.iter().map(|node| node.id.as_str()).collect();
    assert!(ids.contains(&"branches/part-2-1.md"), "{ids:?}");
    assert_eq!(kept(&root, "drafts", "branches/part-2.md")?, "another's\n");
    Ok(())
}

#[test]
fn a_text_that_becomes_a_folder_takes_another_name_when_a_record_waits_there() -> Test {
    let (engine, root) = space("folder")?;
    drafts(&root, "branches/ep1/ch-1/part-1/branch.md", "another's\n")?;

    let added = engine.add_branch("work", Some(PART), Some("part"))?;

    let taken = "branches/ep1/ch-1/part-1-1/";
    assert_eq!(added.parent, Some(format!("{taken}branch.md")));
    assert!(added.id.starts_with(taken), "{}", added.id);
    assert!(fs::read_to_string(root.join("work").join(taken).join("branch.md"))?.contains("Uno."));
    Ok(())
}

/// A space with versions, which taking a level away asks for, and one of its two levels taken away.
fn without_chapters(name: &str) -> Result<(Engine, TestFolder), Box<dyn Error>> {
    let (engine, root) = space(name)?;
    keeps_versions(&root)?;
    drafts(&root, PART, "its own\n")?;
    drafts(&root, "branches/ep1/part-1.md", "another's\n")?;
    engine.remove_level("work", "chapter", "Capítulos")?;
    Ok((engine, root))
}

#[test]
fn a_level_is_taken_away_with_an_old_record_in_the_way() -> Test {
    let (_engine, root) = without_chapters("away")?;

    let up = "branches/ep1/part-1-1.md";
    assert_eq!(kept(&root, "drafts", up)?, "its own\n");
    let left = kept(&root, "drafts", "branches/ep1/part-1.md")?;
    assert_eq!(left, "another's\n");
    Ok(())
}

#[test]
fn a_level_is_put_in_with_an_old_record_in_the_way() -> Test {
    let (engine, root) = without_chapters("put")?;
    drafts(&root, "branches/n1-3/branch.md", "a third's\n")?;

    let chapter = SpeciesLevel {
        id: String::new(),
        singular: "Capítulo".to_owned(),
        plural: "Capítulos".to_owned(),
        gender: "masculine".to_owned(),
        numbered: true,
    };
    engine.add_level("work", &chapter)?;

    let left = kept(&root, "drafts", "branches/n1-3/branch.md")?;
    assert_eq!(left, "a third's\n");
    assert!(exists(&root, "branches/n1-3-1/branch.md"));
    Ok(())
}

/// Another device's copy of a group whose part was deleted has no folder for it, and only the part's name is kept as taken.
#[test]
fn a_chapter_takes_another_name_where_a_part_was_deleted() -> Test {
    let (engine, root) = space("deleted")?;
    fs::create_dir_all(root.join("work/branches/ep2/ch-1"))?;
    let other = "work/branches/ep2/ch-1/part-1.md";
    fs::write(root.join(other), file("part", 1, "Otro."))?;
    keeps_versions(&root)?;
    engine.delete_branch("work", "branches/ep2/ch-1/part-1.md")?;
    fs::remove_dir(root.join("work/branches/ep2/ch-1"))?;

    let now = into(&engine, CHAPTER, "branches/ep2/branch.md")?;

    assert_eq!(now, "branches/ep2/ch-1-1/branch.md");
    Ok(())
}
