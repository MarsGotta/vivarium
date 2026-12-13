//! Opening a Markdown file and saving it with no edit leaves every byte as it was, on every file of
//! the repository's fixtures and, when `VIVARIUM_PROSE_DIR` names a folder of real prose, on every
//! `.md` file under it. Each block is also read and written again from the model alone, and must
//! read back as the same block.

use std::fs;
use std::path::{Path, PathBuf};

use vivarium_core::{BlockKind, Document, Edit, RichNode, RichText, Run};

fn markdown_files(dir: &Path, out: &mut Vec<PathBuf>) {
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        let name = entry.file_name();
        if name == ".git" || name == "node_modules" || name == "target" {
            continue;
        }
        if path.is_dir() {
            markdown_files(&path, out);
        } else if path.extension().is_some_and(|ext| ext == "md") {
            out.push(path);
        }
    }
}

/// The files that do not read back as they were, and what the rich blocks of the rest came to.
fn check(files: &[PathBuf]) -> (Vec<String>, usize) {
    let mut broken = Vec::new();
    let mut rich = 0;
    for path in files {
        let Ok(bytes) = fs::read(path) else {
            continue;
        };
        let Ok(source) = String::from_utf8(bytes) else {
            continue;
        };
        let doc = Document::parse(source.clone());
        rich += doc
            .blocks()
            .iter()
            .filter(|block| block.kind == BlockKind::Rich)
            .count();
        let edits: Vec<_> = doc
            .blocks()
            .iter()
            .map(|block| doc.unchanged_edit(block))
            .collect();
        match doc.compose(&edits) {
            Ok(back) if back.source() == source => {}
            other => broken.push(format!(
                "{}: {:?}",
                path.display(),
                other.map(|_| "changed")
            )),
        }
    }
    (broken, rich)
}

#[test]
fn no_edit_leaves_every_byte_of_the_fixtures_as_it_was() {
    let mut files = Vec::new();
    markdown_files(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("../../fixtures"),
        &mut files,
    );
    let (broken, _) = check(&files);
    assert_eq!(broken, Vec::<String>::new());
}

#[test]
fn no_edit_leaves_every_byte_of_real_prose_as_it_was() {
    let Some(dir) = std::env::var_os("VIVARIUM_PROSE_DIR") else {
        return;
    };
    let mut files = Vec::new();
    markdown_files(Path::new(&dir), &mut files);
    let (broken, rich) = check(&files);
    println!("{} files, {rich} rich blocks", files.len());
    assert_eq!(broken, Vec::<String>::new());
}

/// Types an "x" at the end of the first text the block holds. Whether there was one.
fn type_x(node: &mut RichNode) -> bool {
    match node {
        RichNode::Paragraph(text) => append(text),
        RichNode::Heading { text, .. } => append(text),
        RichNode::List(list) => list
            .items
            .first_mut()
            .is_some_and(|item| item.content.first_mut().is_some_and(type_x)),
        RichNode::Quote { content, .. } => content.first_mut().is_some_and(type_x),
        RichNode::Table(table) => table.header.first_mut().is_some_and(append),
        RichNode::Code { text, .. } => {
            text.push('x');
            true
        }
    }
}

fn append(text: &mut RichText) -> bool {
    match text.runs.last_mut() {
        Some(run) if run.code => text.runs.push(Run::plain("x")),
        Some(run) => run.text.push('x'),
        None => text.runs.push(Run::plain("x")),
    }
    true
}

/// How many rich blocks of the files were edited, each with only its own bytes changed.
fn edit_each_block(files: &[PathBuf]) -> (Vec<String>, usize) {
    let mut broken = Vec::new();
    let mut edited = 0;
    for path in files {
        let Ok(source) = fs::read_to_string(path) else {
            continue;
        };
        let doc = Document::parse(source.clone());
        for block in doc.blocks().iter().filter(|b| b.kind == BlockKind::Rich) {
            let edits: Vec<Edit> = doc
                .blocks()
                .iter()
                .map(|other| match doc.unchanged_edit(other) {
                    Edit::Rich { id, mut node } if other.id == block.id => {
                        type_x(&mut node);
                        Edit::Rich { id, node }
                    }
                    edit => edit,
                })
                .collect();
            let (start, len) = (doc.start_of(block), doc.text_of(block).len());
            match doc.compose(&edits) {
                Ok(next) => {
                    let next = next.source();
                    let grown = next.len() + len;
                    let same = next.starts_with(&source[..start])
                        && grown >= source.len()
                        && next.ends_with(&source[start + len..]);
                    if !same {
                        broken.push(format!("{}: {}", path.display(), block.id));
                    }
                    edited += 1;
                }
                Err(error) => broken.push(format!("{}: {} {error}", path.display(), block.id)),
            }
        }
    }
    (broken, edited)
}

#[test]
fn editing_one_rich_block_of_the_fixtures_changes_only_that_block() {
    let mut files = Vec::new();
    markdown_files(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("../../fixtures"),
        &mut files,
    );
    let (broken, _) = edit_each_block(&files);
    assert_eq!(broken, Vec::<String>::new());
}

#[test]
fn editing_one_rich_block_of_real_prose_changes_only_that_block() {
    let Some(dir) = std::env::var_os("VIVARIUM_PROSE_DIR") else {
        return;
    };
    let mut files = Vec::new();
    markdown_files(Path::new(&dir), &mut files);
    let (broken, edited) = edit_each_block(&files);
    println!("{edited} rich blocks edited");
    assert_eq!(broken, Vec::<String>::new());
}
