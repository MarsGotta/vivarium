//! Tu voz as the engine keeps it (E77 and owner request P14): traits read from the author's Markdown,
//! changed one at a time, with a version of each, a log, ⌘Z and the passages found in the parts.

use std::error::Error;
use std::fs;
use std::path::PathBuf;
use std::sync::mpsc;

use super::Engine;
use crate::payload::{NewExample, TraitAt, VoiceAction, VoiceKindView, VoiceView};

type Test = Result<(), Box<dyn Error>>;

const KIND: &str = "narrative";
const PART: &str = "---\ntype: Branch\nx-vivarium-level: part\nstatus: stable\nx-vivarium-order: 1\n---\n\nNora dejó el farol en la verja. Iris no dijo nada.\n";
const OLD: &str = "---\ntype: Voice\nx-vivarium-voice: current\n---\n\n# Voz\n\n- Frases cortas en la tensión\n- **Diálogo que esquiva** Nadie responde a la pregunta.\n\nUna nota suelta.\n";

/// A space with one work of one published part and a current voice of two traits.
fn space(name: &str) -> Result<(Engine, PathBuf), Box<dyn Error>> {
    let root = std::env::temp_dir().join(format!("vivarium-voice-{name}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&root);
    fs::create_dir_all(root.join("mareas/branches"))?;
    fs::create_dir_all(root.join("voice/current"))?;
    fs::write(
        root.join("vivarium.yml"),
        "vivarium: 1\nkind: author-space\n",
    )?;
    fs::write(
        root.join("mareas/index.md"),
        "---\nokf_version: \"0.3\"\ntitle: Mareas\n---\n",
    )?;
    fs::write(root.join("mareas/branches/part-1.md"), PART)?;
    fs::write(root.join(format!("voice/current/{KIND}.md")), OLD)?;
    let (sender, events) = mpsc::channel();
    std::mem::forget(events);
    let engine = Engine::start(sender, || "2026-12-24T12:00:00Z".to_owned())?;
    engine.open_space(&root);
    Ok((engine, root))
}

fn kind(view: &VoiceView) -> Result<&VoiceKindView, Box<dyn Error>> {
    view.kinds
        .iter()
        .find(|kind| kind.id == KIND)
        .ok_or_else(|| "no kind".into())
}

fn at(view: &VoiceView, index: usize) -> Result<TraitAt, Box<dyn Error>> {
    Ok(TraitAt {
        index: u32::try_from(index)?,
        stamp: kind(view)?.items[index].stamp.clone(),
    })
}

fn current(root: &std::path::Path) -> std::io::Result<String> {
    fs::read_to_string(root.join(format!("voice/current/{KIND}.md")))
}

#[test]
fn e77_wanting_to_change_a_trait_keeps_it_adds_it_to_the_distance_and_logs_it_with_its_date() -> Test
{
    let (engine, root) = space("e77")?;
    let view = engine.voice()?;
    let view = engine.change_voice(
        KIND,
        VoiceAction::MarkTrait {
            at: at(&view, 1)?,
            change: true,
        },
    )?;

    assert_eq!(
        current(&root)?,
        OLD.replace(
            "- **Diálogo que esquiva** Nadie responde a la pregunta.\n",
            "- **Diálogo que esquiva** Nadie responde a la pregunta.\n\n  *Quiero cambiarlo.*\n"
        )
    );
    assert!(kind(&view)?.items[1].change);
    assert_eq!(view.log[0].date, "2026-12-24");
    assert_eq!(view.log[0].kind, "changed");
    assert_eq!(view.log[0].text, "Diálogo que esquiva");
    Ok(())
}

#[test]
fn a_step_is_undone_only_while_the_files_are_as_it_left_them() -> Test {
    let (engine, root) = space("undo")?;
    let view = engine.voice()?;
    engine.change_voice(KIND, VoiceAction::RemoveTrait { at: at(&view, 0)? })?;
    assert!(!current(&root)?.contains("Frases cortas"));
    engine.undo_voice()?;
    assert_eq!(current(&root)?, OLD);

    removal_over_an_outside_change_stays(&engine, &root)
}

fn removal_over_an_outside_change_stays(engine: &Engine, root: &std::path::Path) -> Test {
    let view = engine.voice()?;
    engine.change_voice(KIND, VoiceAction::RemoveTrait { at: at(&view, 0)? })?;
    let outside = format!("{}\nEscrito fuera.\n", current(root)?);
    fs::write(root.join(format!("voice/current/{KIND}.md")), &outside)?;
    assert!(engine.undo_voice().is_err());
    assert_eq!(current(root)?, outside);
    Ok(())
}

#[test]
fn a_removed_trait_comes_back_from_the_log_as_one_more_entry() -> Test {
    let (engine, root) = space("restore")?;
    let view = engine.voice()?;
    let view = engine.change_voice(KIND, VoiceAction::RemoveTrait { at: at(&view, 1)? })?;
    let lines = view.log.len();
    let id = view.log[0].restore.clone().ok_or("nothing to bring back")?;

    let view = engine.change_voice(KIND, VoiceAction::Restore { id })?;

    assert!(current(&root)?.contains("**Diálogo que esquiva** Nadie responde a la pregunta."));
    assert_eq!(view.log.len(), lines + 1);
    assert_eq!(view.log[0].kind, "restored");
    let history = engine.voice_history(KIND, "Diálogo que esquiva")?;
    assert!(history[0].current);
    Ok(())
}

#[test]
fn a_passage_of_a_part_is_linked_to_it_and_says_when_its_sentence_changed() -> Test {
    let (engine, root) = space("example")?;
    let found = engine.voice_sentences("farol")?;
    assert_eq!(found[0].text, "Nora dejó el farol en la verja.");
    let view = engine.voice()?;
    let view = engine.change_voice(
        KIND,
        VoiceAction::AddExample {
            at: at(&view, 0)?,
            example: NewExample {
                text: found[0].text.clone(),
                work_id: Some(found[0].work_id.clone()),
                branch_id: Some(found[0].branch_id.clone()),
            },
        },
    )?;
    assert!(current(&root)?.contains("](../../mareas/branches/part-1.md)"));
    let example = &kind(&view)?.items[0].examples[0];
    let place = example.at.as_ref().ok_or("no part")?;
    assert!(place.published && place.moved.is_none());
    the_changed_sentence_is_seen(&engine, &root)
}

fn the_changed_sentence_is_seen(engine: &Engine, root: &std::path::Path) -> Test {
    fs::write(
        root.join("mareas/branches/part-1.md"),
        PART.replace("en la verja", "junto a la puerta"),
    )?;
    let view = engine.voice()?;
    let moved = kind(&view)?.items[0].examples[0]
        .at
        .as_ref()
        .and_then(|place| place.moved.as_ref())
        .ok_or("not seen as changed")?;
    assert_eq!(
        moved.sentence.as_deref(),
        Some("Nora dejó el farol junto a la puerta.")
    );
    Ok(())
}

#[test]
fn a_field_that_changed_outside_since_it_was_read_is_not_written_over() -> Test {
    let (engine, root) = space("outside")?;
    let view = engine.voice()?;
    let at = at(&view, 1)?;
    let outside = OLD.replace("Nadie responde a la pregunta.", "Lo que se calla pesa.");
    fs::write(root.join(format!("voice/current/{KIND}.md")), &outside)?;
    let written = engine.change_voice(
        KIND,
        VoiceAction::WriteTrait {
            at,
            when_not: false,
            was: "Nadie responde a la pregunta.".to_owned(),
            edits: Vec::new(),
        },
    );
    assert!(written.is_err());
    assert_eq!(current(&root)?, outside);
    Ok(())
}
