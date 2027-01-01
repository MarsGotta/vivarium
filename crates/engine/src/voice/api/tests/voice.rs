//! Tu voz as the engine keeps it (E77 and owner request P14): traits read from the author's Markdown,
//! changed one at a time, with a version of each, a log, ⌘Z and the passages found in the parts.

use std::error::Error;
use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::sync::mpsc;

use crate::base::test_folder::TestFolder;
use crate::engine::Engine;
use crate::kit::payload::Gender;
use crate::text::payload::{BlockEdit, Run};
use crate::voice::payload::{
    NewExample, TraitAt, VoiceAction, VoiceKindView, VoiceSentence, VoiceView,
};

type Test = Result<(), Box<dyn Error>>;

const KIND: &str = "narrative";
const PART: &str = "---\ntype: Branch\nx-vivarium-level: part\nstatus: stable\nx-vivarium-order: 1\n---\n\nNora dejó el farol en la verja. Iris no dijo nada.\n";
const OLD: &str = "---\ntype: Voice\nx-vivarium-voice: current\n---\n\n# Voz\n\n- Frases cortas en la tensión\n- **Diálogo que esquiva** Nadie responde a la pregunta.\n\nUna nota suelta.\n";

/// A space with one work of one published part and a current voice of two traits.
fn space(name: &str) -> Result<(Engine, TestFolder), Box<dyn Error>> {
    let root = TestFolder::new(&format!("voice-{name}"))?;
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

fn current(root: &Path) -> std::io::Result<String> {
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

/// The folder of the voice stops taking new files while its traits go on being written: the log cannot be.
fn voice_folder(root: &Path, mode: u32) -> std::io::Result<()> {
    fs::set_permissions(root.join("voice"), fs::Permissions::from_mode(mode))
}

/// Marks the first trait as one to change while the log cannot be written.
fn mark_unlogged(engine: &Engine, root: &Path) -> Result<VoiceView, Box<dyn Error>> {
    let action = VoiceAction::MarkTrait {
        at: at(&engine.voice()?, 0)?,
        change: true,
    };
    voice_folder(root, 0o555)?;
    let changed = engine.change_voice(KIND, action);
    voice_folder(root, 0o755)?;
    Ok(changed?)
}

#[test]
fn a_trait_that_was_saved_is_said_to_be_saved_when_its_log_line_cannot_be() -> Test {
    let (engine, root) = space("unlogged")?;
    // A first change makes the log, so that only writing it fails afterwards.
    let view = engine.voice()?;
    engine.change_voice(KIND, VoiceAction::RemoveTrait { at: at(&view, 0)? })?;

    let changed = mark_unlogged(&engine, &root)?;

    assert!(kind(&changed)?.items[0].change);
    engine.undo_voice()?;
    assert!(!kind(&engine.voice()?)?.items[0].change);
    Ok(())
}

fn remove_first_trait(engine: &Engine) -> Test {
    let view = engine.voice()?;
    engine.change_voice(KIND, VoiceAction::RemoveTrait { at: at(&view, 0)? })?;
    Ok(())
}

fn undo_unlogged_writes_nothing(engine: &Engine, root: &Path) -> Test {
    let left = current(root)?;
    voice_folder(root, 0o555)?;
    let refused = engine.undo_voice();
    voice_folder(root, 0o755)?;
    assert!(refused.is_err());
    assert_eq!(current(root)?, left);
    Ok(())
}

#[test]
fn an_undo_that_cannot_write_every_file_writes_none_and_can_be_asked_again() -> Test {
    let (engine, root) = space("undo-half")?;
    remove_first_trait(&engine)?;

    undo_unlogged_writes_nothing(&engine, &root)?;
    engine.undo_voice()?;
    assert_eq!(current(&root)?, OLD);
    Ok(())
}

/// Writes what the author declares for the ideal voice as its field does while they type.
fn declare(engine: &Engine, text: &str) -> Test {
    let was = kind(&engine.voice()?)?.declared.clone();
    let edits = vec![BlockEdit::Paragraph {
        id: Some("b1".to_owned()),
        runs: vec![Run {
            text: text.to_owned(),
            ..Run::default()
        }],
    }];
    engine.change_voice(KIND, VoiceAction::Declare { was, edits })?;
    Ok(())
}

const IDEAL: &str =
    "---\ntype: Voice\nx-vivarium-voice: ideal\n---\n\n# Voz ideal\n\nMenos adjetivos.\n";

/// The engine on a second space, the path of its ideal voice, and the folders of both.
struct OtherSpace {
    engine: Engine,
    ideal: PathBuf,
    _folders: [TestFolder; 2],
}

/// A space whose ideal voice says [`IDEAL`], opened after the author typed in that field of another space.
fn after_another_space(name: &str) -> Result<OtherSpace, Box<dyn Error>> {
    let (engine, first) = space(&format!("{name}-before"))?;
    let (_, next) = space(name)?;
    let ideal = next.join(format!("voice/ideal/{KIND}.md"));
    fs::create_dir_all(next.join("voice/ideal"))?;
    fs::write(&ideal, IDEAL)?;
    declare(&engine, "Frases que respiran.")?;
    engine.open_space(&next);
    Ok(OtherSpace {
        engine,
        ideal,
        _folders: [first, next],
    })
}

#[test]
fn what_was_typed_in_another_space_is_not_undone_in_this_one() -> Test {
    let other = after_another_space("undo-nothing")?;
    other.engine.undo_voice()?;
    assert_eq!(fs::read_to_string(&other.ideal)?, IDEAL);
    Ok(())
}

#[test]
fn undoing_what_was_typed_puts_back_what_this_space_said() -> Test {
    let other = after_another_space("undo-typed")?;
    declare(&other.engine, "Menos adjetivos y más verbos.")?;
    other.engine.undo_voice()?;
    assert_eq!(fs::read_to_string(&other.ideal)?, IDEAL);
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
    assert!(place.published == Some(Gender::Feminine) && place.moved.is_none());
    the_changed_sentence_is_seen(&engine, &root)
}

fn the_changed_sentence_is_seen(engine: &Engine, root: &std::path::Path) -> Test {
    let part = root.join("mareas/branches/part-1.md");
    fs::write(&part, PART.replace("en la verja", "junto a la puerta"))?;
    // It is the 13th in UTC and already the 14th for whoever wrote it in Madrid.
    let half_past_midnight = 1_797_204_600;
    let when = std::time::UNIX_EPOCH + std::time::Duration::from_secs(half_past_midnight);
    let written = fs::File::options().write(true).open(&part)?;
    written.set_modified(when)?;
    let view = engine.voice()?;
    let moved = kind(&view)?.items[0].examples[0]
        .at
        .as_ref()
        .and_then(|place| place.moved.as_ref())
        .ok_or("not seen as changed")?;
    assert_eq!(u64::from(moved.at), half_past_midnight);
    assert_eq!(
        moved.sentence.as_deref(),
        Some("Nora dejó el farol junto a la puerta.")
    );
    Ok(())
}

const CHAPTER: &str = "---\ntype: Branch\nx-vivarium-level: chapter\nx-vivarium-order: 8\nx-vivarium-number: 8\n---\n";

/// Adds the sentence to the first trait and tells how its part is then named.
fn linked_from(engine: &Engine, found: &VoiceSentence) -> Result<String, Box<dyn Error>> {
    let view = engine.voice()?;
    let example = NewExample {
        text: found.text.clone(),
        work_id: Some(found.work_id.clone()),
        branch_id: Some(found.branch_id.clone()),
    };
    let added = VoiceAction::AddExample {
        at: at(&view, 0)?,
        example,
    };
    let view = engine.change_voice(KIND, added)?;
    let place = kind(&view)?.items[0].examples[0].at.as_ref();
    Ok(place.ok_or("no part")?.label.clone())
}

#[test]
fn the_screens_name_a_part_as_the_rest_of_the_app_does_and_the_file_keeps_its_long_name() -> Test {
    let (engine, root) = space("names")?;
    fs::create_dir_all(root.join("mareas/branches/ch-08"))?;
    fs::write(root.join("mareas/branches/ch-08/branch.md"), CHAPTER)?;
    let part = PART.replace("el farol en la verja", "la barca en la arena");
    fs::write(root.join("mareas/branches/ch-08/part-1.md"), part)?;

    let found = engine.voice_sentences("barca")?;
    assert_eq!(found[0].label, "8 (I)");
    assert_eq!(linked_from(&engine, &found[0])?, "8 (I)");
    assert!(current(&root)?.contains("[Mareas · Cap. 8 · (I)](../../mareas/"));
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
