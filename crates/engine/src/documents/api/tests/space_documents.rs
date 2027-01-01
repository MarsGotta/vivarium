//! The practice guide opened in the editor: its blocks, saved through the store over the bytes they were read as. What the author
//! did not touch stays byte for byte, and a file another program changed is never overwritten unless the author says so.

use std::error::Error;
use std::fs;
use std::sync::mpsc;

use crate::base::error::EngineError;
use crate::documents::api::space_documents;
use crate::documents::space_documents::SpaceDocument;
use crate::engine::Engine;
use crate::text::payload::{Block, BlockEdit, Run};

type Test = Result<(), Box<dyn Error>>;

fn space() -> Result<(tempfile::TempDir, Engine), Box<dyn Error>> {
    let dir = tempfile::tempdir()?;
    fs::write(
        dir.path().join("vivarium.yml"),
        "vivarium: 1\nkind: author-space\n",
    )?;
    let (events, _inbox) = mpsc::channel();
    let engine = Engine::start(events, || "2026-12-13T12:00:00Z".to_owned())?;
    engine.open_space(dir.path());
    Ok((dir, engine))
}

fn paragraph(id: &str, text: &str) -> BlockEdit {
    BlockEdit::Paragraph {
        id: Some(id.to_owned()),
        runs: vec![Run {
            text: text.to_owned(),
            ..Run::default()
        }],
    }
}

fn file(dir: &tempfile::TempDir, engine: &Engine) -> Result<std::path::PathBuf, Box<dyn Error>> {
    let created = engine.create_space_document(SpaceDocument::PracticeGuide)?;
    assert!(
        created.blocks.is_empty(),
        "only opening hands out the blocks"
    );
    let relative = space_documents::guide_path(engine)?;
    Ok(dir.path().join(relative))
}

#[test]
fn the_guide_opens_as_blocks_and_saves_only_what_changed() -> Test {
    let (dir, engine) = space()?;
    let path = file(&dir, &engine)?;
    let opened = engine.open_space_document(SpaceDocument::PracticeGuide)?;
    assert!(!opened.blocks.is_empty(), "the guide has blocks to edit");
    let before = fs::read_to_string(&path)?;
    let same: Vec<BlockEdit> = opened
        .blocks
        .iter()
        .map(|block| match block {
            Block::Paragraph { id, runs } => BlockEdit::Paragraph {
                id: Some(id.clone()),
                runs: runs.clone(),
            },
            Block::Fixed { id, text, .. } => BlockEdit::Fixed {
                id: id.clone(),
                text: text.clone(),
            },
            Block::Rich { id, node } => BlockEdit::Rich {
                id: Some(id.clone()),
                node: node.clone(),
            },
            other => other.clone().unchanged_edit(),
        })
        .collect();
    engine.save_space_document_edits(
        SpaceDocument::PracticeGuide,
        same,
        &opened.revision,
        false,
    )?;
    assert_eq!(
        fs::read_to_string(&path)?,
        before,
        "saving what was not touched writes no byte"
    );
    Ok(())
}

#[test]
fn a_file_changed_outside_is_kept_unless_the_author_chooses_theirs() -> Test {
    let (dir, engine) = space()?;
    let path = file(&dir, &engine)?;
    let opened = engine.open_space_document(SpaceDocument::PracticeGuide)?;
    let outside = format!("{}\nNota de otro programa.\n", fs::read_to_string(&path)?);
    fs::write(&path, &outside)?;
    let edits = vec![paragraph("b0", "Mi texto.")];
    let refused = engine.save_space_document_edits(
        SpaceDocument::PracticeGuide,
        edits.clone(),
        &opened.revision,
        false,
    );
    assert!(matches!(refused, Err(EngineError::ExternalEditConflict)));
    assert_eq!(
        fs::read_to_string(&path)?,
        outside,
        "nothing is written over the other program's bytes"
    );
    Ok(())
}
