//! The documents at the root of a work: which ones are listed and open, how one saves, and how the order of its blocks changes
//! without a byte of them changing.

use std::fs;

use crate::team::api::tests::tool_server::Test;
use crate::text::payload::{Block, BlockEdit};
use crate::writing::api::tests::support::{Space, paragraph_edit};

#[test]
fn docs_1_only_the_documents_that_exist_as_files_are_listed() -> Test {
    let space = Space::open("root-documents-listed", false)?;
    let work = space.root.join("work");
    fs::write(work.join("tone.md"), "---\ntype: Tone\n---\n")?;
    fs::write(work.join("outline.md"), "---\ntype: Outline\n---\n")?;
    fs::create_dir(work.join("zeed.md"))?;
    let listed = space.engine.open_work("work")?.documents;
    let ids: Vec<&str> = listed.iter().map(|document| document.id.as_str()).collect();
    assert_eq!(ids, ["tone.md", "outline.md"]);
    Ok(())
}

#[test]
fn docs_3_a_root_document_opens_and_saves_like_a_branch() -> Test {
    let space = Space::open("root-documents-saved", false)?;
    let file = space.root.join("work/tone.md");
    fs::write(&file, "---\ntype: Tone\n---\n\nFrases cortas.\n")?;
    let shown = space.engine.open_branch("work", "tone.md")?;
    assert!(!shown.publishable);
    assert_eq!(
        shown.blocks.len(),
        1,
        "the front matter never enters the editor"
    );
    let edit = paragraph_edit("Frases cortas. Voz de Nora.");
    space
        .engine
        .save_branch("work", "tone.md", vec![edit], &shown.revision, false, None)?;
    assert_eq!(
        fs::read_to_string(file)?,
        "---\ntype: Tone\n---\n\nFrases cortas. Voz de Nora.\n"
    );
    Ok(())
}

#[test]
fn docs_3_only_the_root_documents_open_as_branches() -> Test {
    let space = Space::open("root-documents-only", false)?;
    fs::write(space.root.join("work/notes.md"), "Notas")?;
    assert!(space.engine.open_branch("work", "notes.md").is_err());
    assert!(space.engine.open_branch("work", "../index.md").is_err());
    Ok(())
}

#[test]
fn blocks_1_the_blocks_a_document_saves_in_another_order_keep_every_byte() -> Test {
    let space = Space::open("root-documents-reordered", false)?;
    let file = space.root.join("work/tone.md");
    let original = "---\ntype: Tone\n---\n\nUno *claro*.\n\n<div class=\"x\">\n  html\n</div>\n\n# Título\n\nDos.\n";
    fs::write(&file, original)?;
    let shown = space.engine.open_branch("work", "tone.md")?;
    assert_eq!(shown.blocks.len(), 4);
    // The author drags the last paragraph to the top and the read-only block to the end.
    let mut blocks: Vec<Option<BlockEdit>> = shown
        .blocks
        .into_iter()
        .map(|block| Some(block.unchanged_edit()))
        .collect();
    let order = [3, 0, 2, 1];
    let edits: Vec<BlockEdit> = order.iter().filter_map(|&at| blocks[at].take()).collect();
    let receipt =
        space
            .engine
            .save_branch("work", "tone.md", edits, &shown.revision, false, None)?;
    let saved = fs::read_to_string(&file)?;
    assert_eq!(
        saved,
        "---\ntype: Tone\n---\n\nDos.\n\nUno *claro*.\n\n# Título\n\n<div class=\"x\">\n  html\n</div>\n"
    );
    // Reopened, the part holds the same blocks in the new order, and a move back restores the file.
    let again = space.engine.open_branch("work", "tone.md")?;
    assert_eq!(again.revision, receipt.revision);
    let mut back: Vec<Option<BlockEdit>> = again
        .blocks
        .into_iter()
        .map(|block| Some(block.unchanged_edit()))
        .collect();
    let edits: Vec<BlockEdit> = [1, 3, 2, 0]
        .iter()
        .filter_map(|&at| back[at].take())
        .collect();
    space
        .engine
        .save_branch("work", "tone.md", edits, &again.revision, false, None)?;
    assert_eq!(fs::read_to_string(&file)?, original);
    Ok(())
}

#[test]
fn blocks_2_a_read_only_block_is_copied_or_taken_away_only_when_the_author_asks() -> Test {
    let space = Space::open("root-documents-fixed-explicit", false)?;
    let file = space.root.join("work/tone.md");
    let original =
        "---\ntype: Tone\n---\n\nUno.\n\n<!-- nota -->\n\n[^1]: Fue en noviembre.\n\nDos.\n";
    fs::write(&file, original)?;
    let shown = space.engine.open_branch("work", "tone.md")?;
    let ids: Vec<String> = shown.blocks.iter().map(|b| b.id().to_owned()).collect();
    let all = |blocks: Vec<Block>| -> Vec<BlockEdit> {
        blocks.into_iter().map(|b| b.unchanged_edit()).collect()
    };
    // Leaving the note out of an ordinary save is refused and writes nothing.
    let mut left_out = all(shown.blocks.clone());
    left_out.remove(1);
    assert!(
        space
            .engine
            .save_branch("work", "tone.md", left_out, &shown.revision, false, None)
            .is_err()
    );
    assert_eq!(fs::read_to_string(&file)?, original);
    // Asked for, the copy and the removal are written and nothing else moves.
    let mut asked = all(shown.blocks);
    asked.insert(
        2,
        BlockEdit::NewFixed {
            id: "copia".to_owned(),
            text: "<!-- nota -->".to_owned(),
        },
    );
    asked[3] = BlockEdit::Removed { id: ids[2].clone() };
    let receipt =
        space
            .engine
            .save_branch("work", "tone.md", asked, &shown.revision, false, None)?;
    let saved = fs::read_to_string(&file)?;
    assert_eq!(
        saved,
        "---\ntype: Tone\n---\n\nUno.\n\n<!-- nota -->\n\n<!-- nota -->\n\nDos.\n"
    );
    assert_eq!(
        space.engine.open_branch("work", "tone.md")?.revision,
        receipt.revision
    );
    Ok(())
}
