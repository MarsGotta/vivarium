//! A change of hers on the phone that moves the file of a text: what waits on the device for it goes with it.

use std::error::Error;
use std::fs;
use std::path::Path;
use std::sync::mpsc;

use crate::documents::outline::OutlineChange;
use crate::engine::Engine;
use crate::phone::host::ai::AiCall;
use crate::tree::payload::BranchMove;

type Test = Result<(), Box<dyn Error>>;

const PART: &str = "branches/part-1.md";
const FOLDER: &str = "branches/part-1/branch.md";

/// A phone with a work of one part, and a request of hers about it that waits for the Mac.
fn phone_with_a_request() -> Result<(tempfile::TempDir, Engine), Box<dyn Error>> {
    let root = tempfile::tempdir()?;
    for (relative, text) in [
        ("vivarium.yml", "vivarium: 1\nkind: author-space\n"),
        (
            "work/index.md",
            "---\nokf_version: \"0.3\"\ntitle: Mareas\n---\n",
        ),
        (
            "work/branches/part-1.md",
            "---\ntype: Branch\nx-vivarium-level: part\n---\n\nPrimera frase.\n",
        ),
    ] {
        let file = root.path().join(relative);
        fs::create_dir_all(file.parent().ok_or("no folder")?)?;
        fs::write(file, text)?;
    }
    let (sender, _events) = mpsc::channel();
    let engine = Engine::start_on_phone(sender, || "2026-12-31T10:00:00Z".to_owned())?;
    engine.open_space(root.path());
    let call = AiCall::Conversations {
        work_id: "work".to_owned(),
    };
    engine.ai_enqueue(call, PART)?;
    Ok((root, engine))
}

/// The screens are told where the file went, and the request waits about it there.
fn assert_followed(engine: &Engine, from: &str, to: &str) -> Test {
    let moved = engine.take_moved();
    let told = (format!("work/{from}"), format!("work/{to}"));
    assert!(moved.contains(&told), "{moved:?}");
    assert_eq!(engine.ai_queue()?[0].branch_id, to);
    Ok(())
}

#[test]
fn a_branch_added_inside_a_text_takes_what_waits_for_it() -> Test {
    let (_root, engine) = phone_with_a_request()?;
    let seen = engine.arrivals();

    engine.add_branch("work", Some(PART), None)?;

    assert_followed(&engine, PART, FOLDER)?;
    assert_ne!(engine.arrivals(), seen);
    Ok(())
}

#[test]
fn a_part_moved_into_another_takes_what_waits_for_it() -> Test {
    let (root, engine) = phone_with_a_request()?;
    fs::write(
        root.path().join("work/branches/part-2.md"),
        "---\ntype: Branch\nx-vivarium-level: part\n---\n\nSegunda.\n",
    )?;

    let into = BranchMove::Into {
        target: "branches/part-2.md".to_owned(),
    };
    let moved = engine.move_branch("work", PART, &into)?;

    assert_followed(&engine, PART, &moved.id)
}

/// Two episodes with a part each, and the request about the first episode's.
fn with_two_episodes(root: &Path, engine: &Engine) -> Test {
    for (relative, level) in [
        ("uno/branch.md", "episode"),
        ("uno/part-1.md", "part"),
        ("dos/branch.md", "episode"),
        ("dos/part-2.md", "part"),
    ] {
        let file = root.join("work/branches").join(relative);
        fs::create_dir_all(file.parent().ok_or("no folder")?)?;
        fs::write(
            file,
            format!("---\ntype: Branch\nx-vivarium-level: {level}\n---\n"),
        )?;
    }
    engine.ai_dequeue(&engine.ai_queue()?[0].id, false)?;
    let call = AiCall::Conversations {
        work_id: "work".to_owned(),
    };
    engine.ai_enqueue(call, "branches/uno/part-1.md")?;
    Ok(())
}

#[test]
fn a_move_in_the_outline_takes_what_waits_and_so_does_taking_it_back() -> Test {
    let (root, engine) = phone_with_a_request()?;
    with_two_episodes(root.path(), &engine)?;

    let change = OutlineChange::Move {
        branch: "branches/uno/part-1.md".to_owned(),
        action: BranchMove::Before {
            target: "branches/dos/part-2.md".to_owned(),
        },
    };
    let receipt = engine.outline_change("work", &change)?;
    let now = receipt.id.ok_or("no branch")?;
    assert_followed(&engine, "branches/uno/part-1.md", &now)?;

    engine.outline_undo("work", &receipt.undo.ok_or("nothing to take back")?)?;
    assert_followed(&engine, &now, "branches/uno/part-1.md")
}

#[test]
fn a_part_added_in_the_outline_inside_a_text_takes_what_waits_for_it() -> Test {
    let (root, engine) = phone_with_a_request()?;
    let file = root.path().join("work/branches/part-1.md");
    let text = fs::read_to_string(&file)?.replace("level: part", "level: episode");
    fs::write(file, text)?;

    let change = OutlineChange::AddUnit {
        parent: PART.to_owned(),
        before: None,
    };
    engine.outline_change("work", &change)?;

    assert_followed(&engine, PART, FOLDER)
}
