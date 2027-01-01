//! A note written on both sides between two syncs.

use std::error::Error;

use super::{Test, World, world_synced};
use crate::notebook::notes::{NoteDraft, NotePage};
use crate::text::payload::{Block, BlockEdit, Run};

fn paragraph(text: &str) -> BlockEdit {
    BlockEdit::Paragraph {
        id: None,
        runs: vec![Run {
            text: text.to_owned(),
            ..Default::default()
        }],
    }
}

/// Rewrites one paragraph of the note, the way the open page saves it.
fn write(page: &NotePage, at: usize, text: &str) -> NoteDraft {
    let part = &page.parts[0];
    let mut edits: Vec<BlockEdit> = part
        .blocks
        .iter()
        .cloned()
        .map(Block::unchanged_edit)
        .collect();
    edits[at] = paragraph(text);
    NoteDraft {
        revision: page.entry.revision.clone(),
        source: page.source.clone(),
        title: page.title.clone(),
        parts: vec![edits],
    }
}

/// A note both sides hold, and its path inside the space.
async fn shared_note() -> Result<(World, String, String), Box<dyn Error>> {
    let world = world_synced().await?;
    let first = vec![
        paragraph("Primera."),
        paragraph("Segunda."),
        paragraph("Tercera."),
    ];
    let made = world.mac.engine.create_note("work", "El faro", first)?;
    let file = std::fs::read_dir(world.mac.path("work/notebook/notes"))?
        .next()
        .ok_or("no note")??
        .file_name();
    let (id, path) = (
        made.entry.id,
        format!("work/notebook/notes/{}", file.to_string_lossy()),
    );
    world.sync().await?;
    Ok((world, id, path))
}

#[tokio::test(flavor = "multi_thread")]
async fn a_note_changed_in_the_same_place_on_both_sides_is_left_to_the_author() -> Test {
    let (world, id, path) = shared_note().await?;
    let phone = world.phone.engine.read_note("work", &id)?;
    world
        .phone
        .engine
        .save_note("work", &id, write(&phone, 1, "Del móvil."))?;
    let mac = world.mac.engine.read_note("work", &id)?;
    world
        .mac
        .engine
        .save_note("work", &id, write(&mac, 1, "Del Mac."))?;

    let report = world.sync().await?;

    assert_eq!(report.conflicts, 1);
    assert!(world.phone.text(&path)?.contains("Del móvil."));
    assert!(world.mac.text(&path)?.contains("Del Mac."));
    Ok(())
}

#[tokio::test(flavor = "multi_thread")]
async fn a_note_changed_in_two_places_joins_though_both_stamped_it() -> Test {
    let (world, id, path) = shared_note().await?;
    let phone = world.phone.engine.read_note("work", &id)?;
    world
        .phone
        .engine
        .save_note("work", &id, write(&phone, 0, "Del móvil."))?;
    let mac = world.mac.engine.read_note("work", &id)?;
    world
        .mac
        .engine
        .save_note("work", &id, write(&mac, 2, "Del Mac."))?;

    let report = world.sync().await?;
    world.sync().await?;

    assert_eq!(report.conflicts, 0);
    let joined = world.phone.text(&path)?;
    assert!(joined.contains("Del móvil."), "{joined}");
    assert!(joined.contains("Del Mac."), "{joined}");
    // The later of the two stamps is the Mac's clock or the phone's, five minutes after it.
    assert!(joined.contains("2026-12-21T10:05:00Z"), "{joined}");
    assert_eq!(world.mac.text(&path)?, joined);
    Ok(())
}
