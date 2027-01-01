//! The phone's own lists hold what she asked, decided and has not chosen yet: one this version cannot read is never lost. It is put
//! aside and a new one begins, but for what waits for her choice, which stays where it is.

use std::error::Error;
use std::fs;
use std::path::Path;
use std::sync::mpsc;

use crate::base::trouble_log::heard;
use crate::engine::Engine;
use crate::language::SpellingEdit;
use crate::phone::api::outbox::tree_record;
use crate::phone::host::ai::AiCall;
use crate::phone::notes;
use crate::phone::records::PhoneRecord;
use crate::phone::rounds::told;
use crate::tree::draft::{RootDecision, RootIdea, RootIdeaCard};

type Test = Result<(), Box<dyn Error>>;

/// A list with an entry of a shape this version does not know.
const UNKNOWN: &str = "[{\"later\": 1}]";

fn phone() -> Result<(tempfile::TempDir, Engine), Box<dyn Error>> {
    let root = tempfile::tempdir()?;
    fs::write(
        root.path().join("vivarium.yml"),
        "vivarium: 1\nkind: author-space\n",
    )?;
    fs::create_dir_all(root.path().join(".vivarium/phone"))?;
    let (sender, _events) = mpsc::channel();
    let engine = Engine::start_on_phone(sender, || "2026-12-31T10:00:00Z".to_owned())?;
    engine.open_space(root.path());
    Ok((root, engine))
}

fn kept(root: &Path, name: &str, holds: &str) -> Result<std::path::PathBuf, Box<dyn Error>> {
    let file = root.join(".vivarium/phone").join(name);
    fs::write(&file, holds)?;
    Ok(file)
}

fn refused<T>(made: Result<T, impl std::fmt::Display>, name: &str) -> Test {
    let why = made.err().ok_or("a refusal")?.to_string();
    assert!(why.contains(name), "{why}");
    Ok(())
}

/// What the phone put aside of the list `name`, the `number`th time.
fn aside(root: &Path, name: &str, number: u32) -> Result<String, std::io::Error> {
    let file = format!("{name}.unreadable-{number}");
    fs::read_to_string(root.join(".vivarium/phone").join(file))
}

fn request() -> AiCall {
    AiCall::Spelling {
        id: String::new(),
        edits: vec![SpellingEdit::Add {
            word: "marea".to_owned(),
        }],
    }
}

#[test]
fn a_queue_that_cannot_be_read_is_put_aside_and_a_new_one_begins() -> Test {
    let (root, engine) = phone()?;
    let file = kept(root.path(), "ai-queue.json", UNKNOWN)?;

    assert!(engine.ai_queue()?.is_empty(), "the screen still opens");
    assert_eq!(
        fs::read_to_string(&file)?,
        UNKNOWN,
        "reading writes nothing"
    );
    engine.ai_enqueue(request(), "")?;

    assert_eq!(engine.ai_queue()?.len(), 1);
    assert_eq!(aside(root.path(), "ai-queue.json", 1)?, UNKNOWN);
    assert!(heard().iter().any(|line| line.contains("put-aside")));
    Ok(())
}

#[test]
fn what_is_put_aside_is_never_written_over() -> Test {
    let (root, engine) = phone()?;
    kept(root.path(), "ai-queue.json.unreadable-1", "the first one")?;
    kept(root.path(), "ai-queue.json", UNKNOWN)?;

    engine.ai_dequeue("any", false)?;

    assert_eq!(aside(root.path(), "ai-queue.json", 1)?, "the first one");
    assert_eq!(aside(root.path(), "ai-queue.json", 2)?, UNKNOWN);
    Ok(())
}

#[test]
fn records_that_cannot_be_read_are_put_aside_when_more_happens() -> Test {
    let (root, engine) = phone()?;
    kept(root.path(), "records.json", UNKNOWN)?;
    kept(root.path(), "tree-records.json", UNKNOWN)?;
    let card = RootIdeaCard {
        idea: RootIdea {
            type_id: "Character".to_owned(),
            name: "Nora".to_owned(),
            description: "Vuelve a la casa.".to_owned(),
            by: None,
        },
        decision: RootDecision::Accepted,
    };

    engine.keep_record(PhoneRecord::KeepAlias {
        work_id: "tidewater".to_owned(),
        alias: "Nora".to_owned(),
    });
    tree_record::keep_tree_record(root.path(), "tidewater", "2026-12-31", &[card]);

    for name in ["records.json", "tree-records.json"] {
        assert_eq!(aside(root.path(), name, 1)?, UNKNOWN);
        let now = fs::read_to_string(root.path().join(".vivarium/phone").join(name))?;
        assert!(now.contains("tidewater"), "{now}");
    }
    Ok(())
}

#[test]
fn what_both_agreed_of_the_notes_begins_again_when_it_cannot_be_read() -> Test {
    let (root, _engine) = phone()?;
    let bases = kept(root.path(), "notes-base.json", "{")?;
    notes::notes_go_by(root.path(), "w", "v");
    assert_eq!(fs::read_to_string(&bases)?, "{", "nothing of it moves");

    notes::agree_on(root.path(), "w/part.md", "n1", None)?;

    assert_eq!(aside(root.path(), "notes-base.json", 1)?, "{");
    assert!(fs::read_to_string(&bases)?.contains("w/part.md"));
    Ok(())
}

#[test]
fn new_trees_left_for_later_that_cannot_be_read_are_put_aside() -> Test {
    let (root, engine) = phone()?;
    let file = kept(root.path(), "new-trees.json", UNKNOWN)?;
    assert!(engine.new_tree_options()?.drafts.is_empty());
    assert_eq!(
        fs::read_to_string(&file)?,
        UNKNOWN,
        "reading writes nothing"
    );

    engine.discard_tree_draft("any")?;

    assert_eq!(aside(root.path(), "new-trees.json", 1)?, UNKNOWN);
    Ok(())
}

#[test]
fn a_list_of_what_waits_for_her_choice_that_cannot_be_read_is_said() -> Test {
    let (root, engine) = phone()?;
    assert!(!engine.sync_state()?.choices_unread);
    for name in ["conflicts.json", "note-conflicts.json"] {
        let file = kept(root.path(), name, UNKNOWN)?;
        assert!(engine.sync_state()?.choices_unread, "{name}");
        assert_eq!(fs::read_to_string(&file)?, UNKNOWN);
        fs::remove_file(&file)?;
    }
    Ok(())
}

#[test]
fn what_waits_for_her_choice_is_never_written_over() -> Test {
    let (root, _engine) = phone()?;
    let texts = kept(root.path(), "conflicts.json", UNKNOWN)?;

    refused(told::take_held(root.path(), "w/part.md"), "conflicts.json")?;

    assert_eq!(fs::read_to_string(&texts)?, UNKNOWN);
    Ok(())
}

#[test]
fn where_copies_came_from_that_cannot_be_read_is_put_aside_by_the_next_copy() -> Test {
    let (root, engine) = phone()?;
    let file = kept(root.path(), "brought.json", UNKNOWN)?;
    let outside = tempfile::tempdir()?;
    let picked = outside.path().join("mareas");
    fs::create_dir_all(picked.join("manuscript"))?;
    fs::write(
        picked.join("manuscript/parte-1.md"),
        "Nora abre la lonja.\n",
    )?;

    let copied = engine.copy_in_folder(&picked, "iCloud Drive › mareas", &|_, _| {})?;

    assert_eq!(copied.copied, 1);
    assert_eq!(aside(root.path(), "brought.json", 1)?, UNKNOWN);
    assert!(fs::read_to_string(&file)?.contains("iCloud Drive › mareas"));
    assert_eq!(engine.brought_from()?.len(), 1);
    Ok(())
}
