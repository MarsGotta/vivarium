//! A file with no header whose first line comes to be `---` is not read again as if it had one: what stands down
//! to the next `---` would be in the file and on no screen.

use vivarium_core::{Document, Edit, EditError, move_block, remove_block};

const RULED: &str = "Uno.\n\n---\n\nDos.\n\n---\n\nTres.\n";

/// [`RULED`] without its first paragraph.
const LEFT: &str = "\n---\n\nDos.\n\n---\n\nTres.\n";

fn read(document: &Document) -> Vec<&str> {
    let blocks = document.blocks().iter();
    blocks.map(|block| document.text_of(block)).collect()
}

fn opened(document: &Document) -> Vec<Edit> {
    let blocks = document.blocks().iter();
    blocks.map(|block| document.unchanged_edit(block)).collect()
}

/// The file has no header, and shows every block it holds.
fn headless(source: &str) {
    let document = Document::parse(source.to_owned());
    assert_eq!(document.front(), "", "{source:?}");
    assert!(read(&document).contains(&"Dos."), "{source:?}");
}

#[test]
fn what_the_editor_takes_away_above_a_rule_leaves_no_header() -> Result<(), EditError> {
    for (eol, verse) in [("\n", false), ("\r\n", false), ("\n", true)] {
        for bom in ["", "\u{feff}"] {
            let source = format!("{bom}{}", RULED.replace('\n', eol));
            let document = Document::parse_as(source, verse);
            let saved = document.compose(&opened(&document)[1..])?;
            let left = format!("{bom}{}", LEFT.replace('\n', eol));
            assert_eq!(saved.source(), left);
            // The editor goes on with the blocks the save gave it.
            assert_eq!(read(&saved), read(&saved.reread(left.clone())));
            let again = saved.compose(&opened(&saved));
            assert_eq!(again.as_ref().map(Document::source), Ok(left.as_str()));
        }
    }
    Ok(())
}

#[test]
fn a_block_that_leaves_from_above_a_rule_leaves_no_header() {
    let document = Document::parse(RULED.to_owned());
    let first = document.blocks()[0].id.clone();
    let left = document.without_blocks(&[first]).map(|(left, _)| left);
    assert_eq!(left.as_deref(), Ok(LEFT));
    assert_eq!(remove_block(RULED, 0).as_deref(), Some(LEFT));
    let moved = move_block(RULED, 0, 2);
    assert_eq!(
        moved.as_deref(),
        Some("\n---\n\nDos.\n\nUno.\n\n---\n\nTres.\n")
    );
    headless(&moved.unwrap_or_default());
}

#[test]
fn a_scene_joined_above_a_rule_leaves_no_header() {
    let source = format!("* * *\n\n{}", &LEFT[1..]);
    let joined = Document::parse(source).join_scene(1);
    assert_eq!(joined.as_deref(), Ok(LEFT));
}

#[test]
fn a_header_and_a_rule_the_file_already_began_with_are_not_touched() {
    let headed = format!("---\ntype: Branch\n---\n{RULED}");
    let document = Document::parse(headed);
    let saved = document.compose(&opened(&document)[1..]);
    assert_eq!(
        saved.as_ref().map(Document::source),
        Ok("---\ntype: Branch\n---\n---\n\nDos.\n\n---\n\nTres.\n")
    );
    // A rule first in the file, with no other to close it, is no header: the file keeps its bytes.
    let ruled = Document::parse("---\n\nUno.\n".to_owned());
    let saved = ruled.compose(&opened(&ruled));
    assert_eq!(saved.as_ref().map(Document::source), Ok("---\n\nUno.\n"));
}
