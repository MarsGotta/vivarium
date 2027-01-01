//! Blocks that go from one file to another through the engine on a real author space: both files change
//! together or neither does, each block keeps its bytes, and the move can be taken back.

use std::fs;

use crate::base::error::EngineError;
use crate::team::api::tests::tool_server::{CHAPTER, PART_1, PART_2, Run, Test, WORK, opened};
use crate::text::payload::Block;

const NOTE: &str = "<!-- nota: no olvidar la marea -->";

fn path(run: &Run, part: &str) -> std::path::PathBuf {
    run.space.path().join(WORK).join(part)
}

fn source(run: &Run, part: &str) -> Result<String, Box<dyn std::error::Error>> {
    Ok(fs::read_to_string(path(run, part))?)
}

/// Part 2 with a comment of the author's after its first paragraph, open in the editor: its revision and the
/// id of the comment's block.
fn with_note(run: &Run) -> Result<(String, String), Box<dyn std::error::Error>> {
    let text = source(run, PART_2)?;
    let at = text.find("\n\n—No hace falta").ok_or("no second block")?;
    fs::write(
        path(run, PART_2),
        format!("{}\n\n{NOTE}{}", &text[..at], &text[at..]),
    )?;
    let view = run.engine.open_branch(WORK, PART_2)?;
    let id = view
        .blocks
        .iter()
        .find_map(|block| match block {
            Block::Fixed { id, text, .. } if text == NOTE => Some(id.clone()),
            _ => None,
        })
        .ok_or("the comment is not a block")?;
    Ok((view.revision, id))
}

/// Two neighbours leave together and what follows them stays whole, down to the last byte.
#[test]
fn neighbouring_blocks_move_together_and_the_text_after_them_stays() -> Test {
    let run = opened()?;
    let paragraphs = "Una.\n\nDos, algo más larga.\n\nTres.\n\nCuatro.\n";
    let front = "---\ntype: Branch\n---\n\n";
    fs::write(path(&run, PART_2), format!("{front}{paragraphs}"))?;
    let view = run.engine.open_branch(WORK, PART_2)?;
    let ids: Vec<String> = view.blocks.iter().map(|b| b.id().to_owned()).collect();
    run.engine
        .move_blocks(WORK, PART_2, CHAPTER, &ids[..2], &view.revision)?;
    assert_eq!(source(&run, PART_2)?, format!("{front}Tres.\n\nCuatro.\n"));
    assert!(
        source(&run, CHAPTER)?
            .trim_end()
            .ends_with("Una.\n\nDos, algo más larga.")
    );
    Ok(())
}

#[test]
fn a_comment_moves_to_the_other_part_with_its_bytes_and_both_files_change_together() -> Test {
    let run = opened()?;
    let (revision, note) = with_note(&run)?;
    let (before_1, before_2) = (source(&run, CHAPTER)?, source(&run, PART_2)?);
    run.engine
        .move_blocks(WORK, PART_2, CHAPTER, &[note], &revision)?;
    let (after_1, after_2) = (source(&run, CHAPTER)?, source(&run, PART_2)?);
    assert_eq!(after_2, before_2.replace(&format!("{NOTE}\n\n"), ""));
    assert!(after_1.starts_with(&before_1));
    assert!(after_1.trim_end().ends_with(NOTE), "{after_1}");
    let reopened = run.engine.open_branch(WORK, PART_2)?;
    assert!(
        reopened
            .blocks
            .iter()
            .all(|block| !matches!(block, Block::Fixed { text, .. } if text == NOTE)),
        "the open part shows what the file now holds"
    );
    Ok(())
}

#[test]
fn a_move_over_a_part_that_changed_writes_neither_file() -> Test {
    let run = opened()?;
    let (revision, note) = with_note(&run)?;
    fs::write(
        path(&run, PART_2),
        format!("{}\nfuera\n", source(&run, PART_2)?),
    )?;
    let (before_1, before_2) = (source(&run, CHAPTER)?, source(&run, PART_2)?);
    let refused = run
        .engine
        .move_blocks(WORK, PART_2, CHAPTER, &[note], &revision);
    assert!(matches!(refused, Err(EngineError::ExternalEditConflict)));
    assert_eq!(
        (source(&run, CHAPTER)?, source(&run, PART_2)?),
        (before_1, before_2)
    );
    Ok(())
}

#[test]
fn a_locked_destination_refuses_the_move_and_the_source_keeps_its_block() -> Test {
    let run = opened()?;
    let (revision, note) = with_note(&run)?;
    // The fixture's part 1 is published: its text is locked.
    let locked = source(&run, PART_1)?;
    assert!(locked.contains("status: stable"));
    let before_2 = source(&run, PART_2)?;
    let refused = run
        .engine
        .move_blocks(WORK, PART_2, PART_1, &[note], &revision);
    assert!(matches!(refused, Err(EngineError::Locked)));
    assert_eq!(
        (source(&run, PART_1)?, source(&run, PART_2)?),
        (locked, before_2)
    );
    Ok(())
}

#[test]
fn the_move_is_taken_back_and_the_files_are_as_they_were() -> Test {
    let run = opened()?;
    let (revision, note) = with_note(&run)?;
    let (before_1, before_2) = (source(&run, CHAPTER)?, source(&run, PART_2)?);
    run.engine
        .move_blocks(WORK, PART_2, CHAPTER, &[note], &revision)?;
    run.engine.undo_block_move(WORK, PART_2, CHAPTER)?;
    assert_eq!(
        (source(&run, CHAPTER)?, source(&run, PART_2)?),
        (before_1, before_2)
    );
    // The move is let go once it is taken back: there is nothing to take back twice.
    let again = run.engine.undo_block_move(WORK, PART_2, CHAPTER);
    assert!(matches!(again, Err(EngineError::NotFound(_))));
    Ok(())
}

#[test]
fn a_move_is_not_taken_back_over_a_file_that_changed_since() -> Test {
    let run = opened()?;
    let (revision, note) = with_note(&run)?;
    run.engine
        .move_blocks(WORK, PART_2, CHAPTER, &[note], &revision)?;
    let moved = (source(&run, CHAPTER)?, source(&run, PART_2)?);
    fs::write(path(&run, CHAPTER), format!("{}\nfuera\n", moved.0))?;
    let refused = run.engine.undo_block_move(WORK, PART_2, CHAPTER);
    assert!(matches!(refused, Err(EngineError::ExternalEditConflict)));
    assert_eq!(source(&run, PART_2)?, moved.1, "the part keeps the move");
    Ok(())
}

#[test]
fn a_scene_break_a_missing_block_and_a_path_outside_the_work_are_refused() -> Test {
    let run = opened()?;
    let (revision, note) = with_note(&run)?;
    let before = (source(&run, CHAPTER)?, source(&run, PART_2)?);
    for (to, ids) in [
        (CHAPTER, vec!["nope".to_owned()]),
        ("../outside.md", vec![note.clone()]),
        ("/etc/hosts", vec![note.clone()]),
        (PART_2, vec![note.clone()]),
    ] {
        assert!(
            run.engine
                .move_blocks(WORK, PART_2, to, &ids, &revision)
                .is_err(),
            "{to} {ids:?}"
        );
    }
    assert_eq!((source(&run, CHAPTER)?, source(&run, PART_2)?), before);
    Ok(())
}

/// P20: a picture that goes to a part in another folder stays where its file is, and its line still leads to it.
#[test]
fn a_picture_that_moves_to_another_folder_still_leads_to_its_file() -> Test {
    let run = opened()?;
    let front = "---\ntype: Branch\n---\n\n";
    let pictures = "![A](part-2.assets/a.png)\n![B](part-2.assets/b.png)";
    fs::write(path(&run, PART_2), format!("{front}{pictures}\n\nTexto.\n"))?;
    fs::write(path(&run, "tone.md"), "---\ntype: Tone\n---\n\nSobrio.\n")?;
    let view = run.engine.open_branch(WORK, PART_2)?;
    let first = view.blocks[0].id().to_owned();
    run.engine
        .move_blocks(WORK, PART_2, "tone.md", &[first], &view.revision)?;
    let folder = PART_2.rsplit_once('/').ok_or("no folder")?.0;
    assert!(source(&run, "tone.md")?.ends_with(&format!(
        "![A]({folder}/part-2.assets/a.png)\n![B]({folder}/part-2.assets/b.png)\n"
    )));
    Ok(())
}
