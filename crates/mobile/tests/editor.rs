//! The bridge's two pure functions for the phone's editor: the blocks of a part's Markdown and the Markdown the editor's edits compose.
//! They read and write nothing; the text is the caller's. The corpus is the desktop's own round-trip corpus.

use std::fs;
use std::path::{Path, PathBuf};

use serde_json::Value;
use vivarium_mobile::{MobileError, compose_markdown, markdown_blocks};

type Tested = Result<(), Box<dyn std::error::Error>>;

fn markdown_files(dir: &Path, found: &mut Vec<PathBuf>) -> std::io::Result<()> {
    for entry in fs::read_dir(dir)? {
        let path = entry?.path();
        if path.is_dir() {
            markdown_files(&path, found)?;
        } else if path.extension().is_some_and(|extension| extension == "md") {
            found.push(path);
        }
    }
    found.sort();
    Ok(())
}

fn fixtures() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../fixtures")
}

/// What an editor that changed nothing sends: the blocks it was shown, as edits.
fn unchanged(blocks: &str) -> String {
    blocks.to_owned()
}

#[test]
fn it_returns_every_fixture_document_with_the_same_bytes_when_nothing_was_edited() -> Tested {
    let mut files = Vec::new();
    markdown_files(&fixtures(), &mut files)?;
    assert!(files.len() > 100, "found {} files", files.len());
    for file in files {
        let markdown = fs::read(&file)?;
        let blocks = markdown_blocks(markdown.clone(), false)?;
        let composed = compose_markdown(markdown.clone(), false, unchanged(&blocks))?;
        assert_eq!(composed, markdown, "{} changed", file.display());
    }
    Ok(())
}

#[test]
fn it_changes_only_the_edited_paragraph() -> Tested {
    let file = fixtures().join("round-trip-corpus/ep9-round-trip/ch-01-casos/part-1.md");
    let markdown = fs::read(file)?;
    let mut blocks: Value = serde_json::from_str(&markdown_blocks(markdown.clone(), false)?)?;
    let run = blocks
        .pointer_mut("/2/runs/0/text")
        .ok_or("the third block is not a paragraph")?;
    let before = run.as_str().ok_or("not text")?.to_owned();
    *run = Value::String(format!("{before} despacio"));
    let composed = compose_markdown(markdown.clone(), false, blocks.to_string())?;
    let text = String::from_utf8(markdown)?;
    assert_eq!(
        composed,
        text.replace(&before, &format!("{before} despacio"))
            .into_bytes()
    );
    Ok(())
}

#[test]
fn it_refuses_edits_that_are_not_json_of_the_edit_type() {
    let refused = compose_markdown(b"Hola.\n".to_vec(), false, "{".to_owned());
    assert!(matches!(refused, Err(MobileError::Failed { .. })));
}

#[test]
fn it_keeps_a_leading_byte_order_mark_and_refuses_bytes_that_are_not_text() -> Tested {
    let with_mark = b"\xEF\xBB\xBF---\ntype: Branch\n---\n\nHola.\n".to_vec();
    let blocks = markdown_blocks(with_mark.clone(), false)?;
    assert_eq!(
        compose_markdown(with_mark.clone(), false, blocks)?,
        with_mark
    );
    assert!(matches!(
        markdown_blocks(vec![0xFF, 0xFE, 0x00], false),
        Err(MobileError::Failed { .. })
    ));
    Ok(())
}
