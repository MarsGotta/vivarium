//! The list of the roots is told what changed in their files, whoever wrote them: the new revision for a row, or that the list says
//! something else. Over the Tidewater fixture.

use std::collections::BTreeMap;
use std::error::Error;
use std::fs;
use std::sync::mpsc;
use std::time::Duration;

use crate::engine::{Engine, EngineEvent};
use crate::roots::RootMediaEdit;
use crate::roots::api::tests::properties::{NORA, WORK, tidewater_told};
use crate::roots::event::RootsEvent;
use crate::roots::payload::{RootContext, RootEdits};

type Test = Result<(), Box<dyn Error>>;
/// Something written in a root, or around it.
type Change = fn(&Engine) -> Test;

const THEO: &str = "roots/characters/theo.md";
const PNG: &[u8] = b"\x89PNG\r\n\x1a\nfake picture";

/// What the list was told since it was last asked.
#[derive(Debug, Default)]
struct Told {
    revised: BTreeMap<String, String>,
    relisted: bool,
}

fn told(inbox: &mpsc::Receiver<EngineEvent>) -> Told {
    let mut told = Told::default();
    for event in inbox.try_iter() {
        match event {
            EngineEvent::Roots(RootsEvent::Revised { work, roots }) if work == WORK => {
                told.revised.extend(roots);
            }
            EngineEvent::Roots(RootsEvent::Relisted { work }) if work == WORK => {
                told.relisted = true;
            }
            _ => {}
        }
    }
    told
}

fn revision(engine: &Engine, root: &str) -> Result<String, Box<dyn Error>> {
    Ok(engine.peek_root(WORK, root)?.revision)
}

/// What leaves the list saying the same of Nora, at another revision.
const REVISING: [(&str, Change); 3] = [
    ("her words", |engine| {
        let changes = RootEdits {
            fields: vec![crate::roots::payload::RootFieldEdit {
                key: "x-vivarium-desire".to_owned(),
                value: "Volver al faro".to_owned(),
            }],
            ..RootEdits::default()
        };
        engine.open_root(WORK, NORA)?;
        engine.save_root(WORK, NORA, &revision(engine, NORA)?, changes)?;
        Ok(())
    }),
    ("her line", |engine| {
        engine.describe_root(WORK, NORA, &revision(engine, NORA)?, "Farera")?;
        Ok(())
    }),
    ("her cover", |engine| {
        let file = engine.import_media(Some(WORK), NORA, "faro.png", PNG)?;
        let cover = RootMediaEdit::SetCover { file };
        engine.edit_root_media(WORK, NORA, &revision(engine, NORA)?, &cover)?;
        Ok(())
    }),
];

/// What changes what the list says.
const RELISTING: [(&str, Change); 7] = [
    ("another root", |engine| {
        engine.create_root(WORK, "Character", "Lena", None)?;
        Ok(())
    }),
    ("another name", |engine| {
        engine.rename_root(WORK, NORA, &revision(engine, NORA)?, "Nora Vega")?;
        Ok(())
    }),
    ("how she goes to the team", |engine| {
        let base = revision(engine, NORA)?;
        engine.set_root_context(WORK, NORA, &base, RootContext::Never)?;
        Ok(())
    }),
    ("her picture", |engine| {
        let file = engine.import_media(Some(WORK), NORA, "retrato.png", PNG)?;
        let picture = RootMediaEdit::SetPicture { file };
        engine.edit_root_media(WORK, NORA, &revision(engine, NORA)?, &picture)?;
        Ok(())
    }),
    ("a group", |engine| {
        engine.create_root_group(WORK, "Character", "Los del puerto")?;
        Ok(())
    }),
    ("another order", |engine| {
        let people = engine.list_roots(WORK)?.roots.into_iter().filter(|root| {
            root.type_id == "Character" && root.group_id.is_none() && !root.malformed
        });
        let mut order: Vec<_> = people.map(|root| (root.id, root.revision)).collect();
        order.reverse();
        engine.reorder_roots(WORK, &order)?;
        Ok(())
    }),
    ("one less", |engine| {
        engine.delete_root(WORK, THEO, &revision(engine, THEO)?)?;
        Ok(())
    }),
];

#[test]
fn a_row_of_the_list_has_its_new_revision_by_the_time_the_call_returns() -> Test {
    let (events, inbox) = mpsc::channel();
    let (_space, engine, _work) = tidewater_told(events)?;
    for (name, change) in REVISING {
        told(&inbox);
        change(&engine)?;
        let news = told(&inbox);
        assert_eq!(
            news.revised.get(NORA),
            Some(&revision(&engine, NORA)?),
            "{name}"
        );
        assert!(!news.relisted, "{name}: the list says the same");
    }
    Ok(())
}

#[test]
fn the_list_is_read_again_only_when_it_says_something_else() -> Test {
    let (events, inbox) = mpsc::channel();
    let (_space, engine, work) = tidewater_told(events)?;
    fs::write(
        work.join(THEO),
        "---\ntype: Character\ntitle: Theo\n---\n\nTheo cerró el cuaderno.\n",
    )?;
    for (name, change) in RELISTING {
        engine.list_roots(WORK)?;
        std::thread::sleep(Duration::from_millis(700));
        told(&inbox);
        change(&engine)?;
        assert!(told(&inbox).relisted, "{name}");
    }
    Ok(())
}

/// Salud takes a name off a root from the window of Ajustes: the list of the main one has heard it when the call answers.
#[test]
fn a_name_taken_off_in_salud_is_told_by_the_time_the_call_returns() -> Test {
    let (events, inbox) = mpsc::channel();
    let (_space, engine, work) = tidewater_told(events)?;
    for (root, title) in [(THEO, "Theo"), ("roots/characters/lena.md", "Lena")] {
        let file =
            format!("---\ntype: Character\ntitle: {title}\nx-vivarium-alias:\n  - Chico\n---\n");
        fs::write(work.join(root), file)?;
    }
    engine.list_roots(WORK)?;
    std::thread::sleep(Duration::from_millis(700));
    told(&inbox);
    engine.resolve_alias(WORK, "Chico", THEO)?;
    assert!(told(&inbox).relisted);
    Ok(())
}

/// Another program, another device and the copy in the cloud write without a call: the engine sees it in the folder.
#[test]
fn what_is_written_without_a_call_is_told_too() -> Test {
    let (events, inbox) = mpsc::channel();
    let (_space, _engine, work) = tidewater_told(events)?;
    let marta = work.join("roots/characters/marta-vela.md");
    fs::write(marta, "---\ntype: Character\ntitle: Marta Vela\n---\n")?;
    let relisted = std::iter::from_fn(|| inbox.recv_timeout(Duration::from_secs(10)).ok())
        .any(|event| matches!(event, EngineEvent::Roots(RootsEvent::Relisted { .. })));
    assert!(relisted);
    Ok(())
}
