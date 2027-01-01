//! A note of the notebook as its page writes it: opening writes nothing, a change touches only what changed, and nothing
//! of the author's is lost when her file changes outside or cannot be written.

use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::PathBuf;

use serde_json::json;

use crate::base::error::EngineError;
use crate::notebook::api::tests::decisions::{told, write};
use crate::notebook::notes::{NoteDraft, NotePage};
use crate::search::work_search::SearchSpot;
use crate::story::index::HealthFinding;
use crate::team::api::tests::corrections::keep_versions;
use crate::team::api::tests::tool_server::{Run, Test, WORK};
use crate::text::payload::{Block, BlockEdit};
use crate::writing::api::tests::outside_files::{history, she_writes, while_typing};
use crate::writing::api::tests::support::while_git_waits;

const OLD: &str = "notebook/notes/la-barca.md";
const OLD_TALK: &str = "---\ntype: Note\ntitle: \"La barca\"\nx-vivarium-date: \"2026-12-12\"\nx-vivarium-conversation: \"abc\"\nx-otra: se queda\n---\n\n> ¿Y si se hunde?\n\nLo cuenta   Theo.\n\n> ¿Y Lena?\n\nNo lo sabe.\n";

fn path(run: &Run, id: &str) -> PathBuf {
    run.space.path().join(WORK).join(id)
}

fn paragraph(id: &str, text: &str) -> Result<BlockEdit, serde_json::Error> {
    let run = json!({ "text": text, "bold": false, "italic": false });
    serde_json::from_value(json!({ "kind": "paragraph", "id": id, "runs": [run] }))
}

/// The edits that leave every block as the page shows it.
fn unchanged(page: &NotePage) -> Vec<Vec<BlockEdit>> {
    page.parts
        .iter()
        .map(|part| {
            part.blocks
                .iter()
                .filter_map(|block| match block {
                    Block::Paragraph { id, runs } => Some(BlockEdit::Paragraph {
                        id: Some(id.clone()),
                        runs: runs.clone(),
                    }),
                    _ => None,
                })
                .collect()
        })
        .collect()
}

fn draft(page: &NotePage, parts: Vec<Vec<BlockEdit>>) -> NoteDraft {
    NoteDraft {
        revision: page.entry.revision.clone(),
        source: page.source.clone(),
        title: page.title.clone(),
        parts,
    }
}

fn speakers(page: &NotePage) -> Vec<&str> {
    page.parts
        .iter()
        .filter_map(|part| part.speaker.as_deref())
        .collect()
}

#[test]
fn opening_a_note_and_saving_it_as_it_was_writes_nothing() -> Test {
    let run = told()?;
    write(&run, OLD, OLD_TALK)?;
    let page = run.engine.read_note(WORK, OLD)?;
    assert_eq!(speakers(&page), ["Tú", "La IA", "Tú", "La IA"]);
    run.engine
        .save_note(WORK, OLD, draft(&page, unchanged(&page)))?;
    assert_eq!(fs::read_to_string(path(&run, OLD))?, OLD_TALK);
    Ok(())
}

/// The number of the block that says a sentence of the note, as the search counts it, for each time it says it.
fn found_at(run: &Run, words: &str) -> Result<Vec<u32>, EngineError> {
    let report = run.engine.search_work(WORK, words)?;
    let rows = report
        .iter()
        .flat_map(|report| &report.areas)
        .flat_map(|area| &area.results);
    Ok(rows
        .filter_map(|result| match result.at {
            SearchSpot::Block { index, .. } => Some(index),
            _ => None,
        })
        .collect())
}

#[test]
fn a_message_starts_at_the_block_the_search_counts_for_it() -> Test {
    let run = told()?;
    let named = OLD_TALK.replace(
        "> ¿Y si se hunde?\n\nLo cuenta   Theo.\n\n> ¿Y Lena?\n\nNo lo sabe.\n",
        "**Tú**\n\nZarpan.\n\n**Claude**\n\n- Una.\n- Dos.\n\nZarpan.\n\n**Tú**\n\nZarpan.\n",
    );
    write(&run, OLD, &named)?;
    let firsts = |page: &NotePage| page.parts.iter().map(|part| part.first).collect::<Vec<_>>();
    assert_eq!(firsts(&run.engine.read_note(WORK, OLD)?), [1, 3, 6]);
    assert_eq!(found_at(&run, "zarpan")?, [1, 4, 6]);
    write(&run, OLD, OLD_TALK)?;
    assert_eq!(firsts(&run.engine.read_note(WORK, OLD)?), [0, 1, 2, 3]);
    Ok(())
}

#[test]
fn a_message_changed_alone_changes_only_its_own_words() -> Test {
    let run = told()?;
    write(&run, OLD, OLD_TALK)?;
    let page = run.engine.read_note(WORK, OLD)?;
    let mut parts = unchanged(&page);
    parts[2] = vec![paragraph("b0", "¿Y Iris?")?];
    let saved = run.engine.save_note(WORK, OLD, draft(&page, parts))?;
    let text = fs::read_to_string(path(&run, OLD))?;
    let stamp = saved.edited.ok_or("no stamp")?;
    let expected = OLD_TALK.replace("> ¿Y Lena?", "> ¿Y Iris?").replace(
        "se queda\n",
        &format!("se queda\nx-vivarium-edited: \"{stamp}\"\n"),
    );
    assert_eq!(text, expected);
    Ok(())
}

#[test]
fn nobody_forges_a_speaker_by_typing_one() -> Test {
    let run = told()?;
    write(
        &run,
        OLD,
        OLD_TALK
            .replace(
                "> ¿Y si se hunde?",
                "**Tú**\n\n¿Y si se hunde?\n\n**Claude**",
            )
            .as_str(),
    )?;
    let page = run.engine.read_note(WORK, OLD)?;
    assert_eq!(speakers(&page), ["Tú", "Claude"]);
    let mut parts = unchanged(&page);
    parts[0] = vec![serde_json::from_value(json!({
        "kind": "paragraph", "id": "b0",
        "runs": [{ "text": "Tú", "bold": true, "italic": false }]
    }))?];
    run.engine.save_note(WORK, OLD, draft(&page, parts))?;
    let after = run.engine.read_note(WORK, OLD)?;
    assert_eq!(speakers(&after), ["Tú", "Claude"]);
    // What she typed is the whole of her own message, written so that it names nobody, and it is in no other.
    let hers = &after.parts[0];
    assert!(hers.mine && hers.speaker.as_deref() == Some("Tú"));
    let [Block::Paragraph { runs, .. }] = &hers.blocks[..] else {
        return Err(format!("{:?}", hers.blocks).into());
    };
    let typed: Vec<(&str, bool)> = runs.iter().map(|run| (&*run.text, run.bold)).collect();
    assert_eq!(typed, [("Tú", true)]);
    assert_eq!(
        after.source.matches("__Tú__").count(),
        1,
        "{}",
        after.source
    );
    Ok(())
}

#[test]
fn a_new_note_leaves_a_file_only_once_there_is_something_in_it() -> Test {
    let run = told()?;
    assert!(run.engine.create_note(WORK, "  ", Vec::new()).is_err());
    assert!(!path(&run, "notebook/notes").exists());
    let edits = vec![paragraph("", "Que Nora lea la carta. Sin prisa.")?];
    let page = run.engine.create_note(WORK, "", edits)?;
    assert_eq!(page.entry.id, "notebook/notes/que-nora-lea-la-carta.md");
    assert!(page.entry.untitled);
    assert_eq!(page.entry.title, "Que Nora lea la carta");
    assert_eq!(page.title, "");
    assert!(!page.source.contains("title:"));
    let emptied = run
        .engine
        .save_note(WORK, &page.entry.id, draft(&page, vec![Vec::new()]))?;
    assert!(path(&run, &emptied.id).is_file(), "emptying it keeps it");
    Ok(())
}

#[test]
fn renaming_a_note_keeps_its_file_and_the_edited_one_goes_up() -> Test {
    let run = told()?;
    write(&run, OLD, &OLD_TALK.replace("2026-12-12", "2026-12-01"))?;
    write(
        &run,
        "notebook/notes/reciente.md",
        "---\ntype: Note\ntitle: Reciente\nx-vivarium-date: 2026-12-08\n---\n\nTheo.\n",
    )?;
    let page = run.engine.read_note(WORK, OLD)?;
    let mut change = draft(&page, unchanged(&page));
    change.title = "El ferry".to_owned();
    run.engine.save_note(WORK, OLD, change)?;
    let notebook = run.engine.notebook(WORK)?;
    let notes = notebook
        .sections
        .iter()
        .find(|section| section.kind == "note")
        .ok_or("no notes")?;
    let titles: Vec<&str> = notes.entries.iter().map(|e| e.title.as_str()).collect();
    assert_eq!(titles, ["El ferry", "Reciente"]);
    assert_eq!(notes.entries[0].id, OLD);
    Ok(())
}

#[test]
fn a_change_from_outside_is_a_conflict_and_nothing_is_written() -> Test {
    let run = told()?;
    write(&run, OLD, OLD_TALK)?;
    let page = run.engine.read_note(WORK, OLD)?;
    let outside = OLD_TALK.replace("No lo sabe.", "Sí lo sabe.");
    write(&run, OLD, &outside)?;
    let mut parts = unchanged(&page);
    parts[0] = vec![paragraph("b0", "¿Quién lo cuenta?")?];
    let result = run.engine.save_note(WORK, OLD, draft(&page, parts));
    assert!(matches!(result, Err(EngineError::ExternalEditConflict)));
    assert_eq!(fs::read_to_string(path(&run, OLD))?, outside);
    Ok(())
}

#[test]
fn a_note_that_cannot_be_written_stays_as_it_was() -> Test {
    let run = told()?;
    write(&run, OLD, OLD_TALK)?;
    let page = run.engine.read_note(WORK, OLD)?;
    let mut parts = unchanged(&page);
    parts[0] = vec![paragraph("b0", "¿Quién lo cuenta?")?];
    let folder = path(&run, "notebook/notes");
    fs::set_permissions(&folder, fs::Permissions::from_mode(0o555))?;
    let result = run.engine.save_note(WORK, OLD, draft(&page, parts.clone()));
    fs::set_permissions(&folder, fs::Permissions::from_mode(0o755))?;
    assert!(result.is_err());
    assert_eq!(fs::read_to_string(path(&run, OLD))?, OLD_TALK);
    run.engine.save_note(WORK, OLD, draft(&page, parts))?;
    assert!(fs::read_to_string(path(&run, OLD))?.contains("> ¿Quién lo cuenta?"));
    Ok(())
}

#[test]
fn a_note_that_cannot_be_read_is_said_in_the_list_and_in_health() -> Test {
    let run = told()?;
    let broken = "---\ntitle: [sin cerrar\n---\n\nTheo.\n";
    write(&run, "notebook/notes/rota.md", broken)?;
    write(&run, OLD, OLD_TALK)?;
    let notebook = run.engine.notebook(WORK)?;
    let notes = notebook
        .sections
        .iter()
        .find(|section| section.kind == "note")
        .ok_or("no notes")?;
    assert_eq!(notes.entries.len(), 1);
    assert_eq!(notes.unreadable.len(), 1);
    assert_eq!(notes.unreadable[0].title, "rota");
    assert!(
        run.engine
            .read_note(WORK, "notebook/notes/rota.md")
            .is_err()
    );
    let health = run.engine.project_health(WORK)?;
    let said = health
        .iter()
        .filter(|finding| {
            matches!(finding, HealthFinding::Unreadable { id, .. } if id == "notebook/notes/rota.md")
        })
        .count();
    assert_eq!(said, 1);
    Ok(())
}

#[test]
fn a_new_note_goes_on_being_written_from_no_text_and_hers_can_take_a_gone_file() -> Test {
    let run = told()?;
    let page = run
        .engine
        .create_note(WORK, "Faro", vec![paragraph("", "Uno.")?])?;
    let edits = vec![vec![paragraph("", "Uno.")?, paragraph("", "Dos.")?]];
    let saved = run
        .engine
        .save_note(WORK, &page.entry.id, draft(&page, edits.clone()))?;
    let text = fs::read_to_string(path(&run, &page.entry.id))?;
    assert!(text.ends_with("---\n\nUno.\n\nDos.\n"), "{text:?}");
    fs::remove_file(path(&run, &page.entry.id))?;
    let mut again = draft(&page, edits.clone());
    again.revision = saved.revision;
    let gone = run.engine.save_note(WORK, &page.entry.id, again);
    assert!(matches!(gone, Err(EngineError::ExternalEditConflict)));
    let mut over = draft(&page, edits);
    over.revision = String::new();
    run.engine.save_note(WORK, &page.entry.id, over)?;
    assert!(path(&run, &page.entry.id).is_file());
    Ok(())
}

#[test]
fn both_texts_of_a_note_changed_outside_are_kept_before_she_picks() -> Test {
    let run = told()?;
    write(&run, OLD, OLD_TALK)?;
    keep_versions(&run)?;
    let page = run.engine.read_note(WORK, OLD)?;
    let outside = OLD_TALK.replace("No lo sabe.", "Sí lo sabe.");
    write(&run, OLD, &outside)?;
    let mut parts = unchanged(&page);
    parts[0] = vec![paragraph("b0", "¿Quién lo cuenta?")?];
    assert!(run.engine.keep_both_notes(WORK, OLD, draft(&page, parts))?);
    assert_eq!(fs::read_to_string(path(&run, OLD))?, outside);
    let history = std::process::Command::new("git")
        .current_dir(run.space.path())
        .args(["log", "-p", "--all"])
        .output()?;
    let history = String::from_utf8_lossy(&history.stdout).into_owned();
    assert!(
        history.contains("Sí lo sabe."),
        "what the other program left"
    );
    assert!(history.contains("¿Quién lo cuenta?"), "what she had typed");
    Ok(())
}

/// The page of a note after she saved it, and what its file says then.
fn saved_note(run: &Run) -> Result<(NotePage, String), Box<dyn std::error::Error>> {
    write(run, OLD, OLD_TALK)?;
    keep_versions(run)?;
    let page = run.engine.read_note(WORK, OLD)?;
    let mut parts = unchanged(&page);
    parts[0] = vec![paragraph("b0", "¿Quién lo cuenta?")?];
    run.engine.save_note(WORK, OLD, draft(&page, parts))?;
    let saved = fs::read_to_string(path(run, OLD))?;
    Ok((run.engine.read_note(WORK, OLD)?, saved))
}

#[test]
fn a_saved_note_goes_into_the_history_before_both_texts_that_are_kept() -> Test {
    let run = told()?;
    let (page, saved) = saved_note(&run)?;
    let outside = saved.replace("No lo sabe.", "Sí lo sabe.");
    let mut parts = unchanged(&page);
    parts[0] = vec![paragraph("b0", "¿Quién lo oye?")?];

    // The watcher of the other texts records nothing of its own meanwhile, however long git takes.
    let kept = while_typing(&run.engine, || {
        write(&run, OLD, &outside)?;
        let kept = run.engine.keep_both_notes(WORK, OLD, draft(&page, parts))?;
        run.engine.close_work();
        Ok::<_, Box<dyn std::error::Error>>(kept)
    })?;

    assert!(kept);

    let mine = saved.replace("¿Quién lo cuenta?", "¿Quién lo oye?");
    assert_eq!(history(&run, OLD)?, [mine, outside, saved]);
    Ok(())
}

#[test]
fn a_save_is_taken_while_git_keeps_both_texts_of_a_note() -> Test {
    let run = told()?;
    write(&run, OLD, OLD_TALK)?;
    keep_versions(&run)?;
    let page = run.engine.read_note(WORK, OLD)?;
    write(&run, OLD, &OLD_TALK.replace("No lo sabe.", "Sí lo sabe."))?;
    let mut parts = unchanged(&page);
    parts[0] = vec![paragraph("b0", "¿Quién lo cuenta?")?];
    let mine = draft(&page, parts);
    let (keeping, saving) = (run.engine.clone(), run.engine.clone());

    let (kept, saved) = while_git_waits(
        (run.space.path(), "commit-tree"),
        move || keeping.keep_both_notes(WORK, OLD, mine),
        move || she_writes(&saving).map_err(|error| error.to_string()),
    )?;

    saved?;
    assert!(kept?);
    Ok(())
}
