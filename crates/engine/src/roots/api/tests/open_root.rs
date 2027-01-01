//! The root whose page is open can always be saved, whatever else is written meanwhile: in its own header, from its page or from
//! anywhere else, and in other roots. Over the Tidewater fixture.

use std::error::Error;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::mpsc;
use std::thread;
use std::time::{Duration, Instant};

use vivarium_core::split;

use crate::base::error::EngineError;
use crate::base::locks::lock;
use crate::engine::{Engine, EngineEvent};
use crate::kit::default_root_types;
use crate::roots::RootMediaEdit;
use crate::roots::additions::{AdditionAs, AdditionOutcome, AdditionRequest, AdditionSource};
use crate::roots::api::tests::properties::{
    LETTERS, NORA, PART_2, WORK, tidewater, tidewater_told,
};
use crate::roots::event::RootsEvent;
use crate::roots::payload::{RootContext, RootEdits, RootFieldEdit};
use crate::roots::property_views::PropertyChange;
use crate::store::{Directory, Store};
use crate::story::discoveries::{DiscoveryChange, Stands};
use crate::team::closing::{CloseChange as Proposed, Record};
use crate::team::payload::CloseDecision;
use crate::text::payload::{Block, BlockEdit, Run};

type Test = Result<(), Box<dyn Error>>;
/// Something written in a root while a page is open.
type Change = fn(&Engine, &str) -> Test;

const IRIS: &str = "roots/characters/iris-calloway.md";
const THEO: &str = "roots/characters/theo.md";
const HARBOUR: &str = "roots/places/harbour.md";
const FAIR: &str = "roots/events/la-feria.md";
const TIDE: &str = "roots/events/la-marea.md";
const ROLE: &str = "x-vivarium-role";
const PNG: &[u8] = b"\x89PNG\r\n\x1a\nfake picture";

/// A root's page: the blocks its editor holds, under the names it was given and the ones it gave, the revision they were given at
/// and the one the page was last told.
pub(crate) struct Page<'a> {
    engine: &'a Engine,
    file: PathBuf,
    root: &'a str,
    given: String,
    revision: String,
    blocks: Vec<BlockEdit>,
}

impl<'a> Page<'a> {
    pub(crate) fn open(engine: &'a Engine, root: &'a str) -> Result<Self, EngineError> {
        let view = engine.open_root(WORK, root)?;
        Ok(Self {
            engine,
            file: engine.work(WORK)?.join(root),
            root,
            given: view.given,
            revision: view.revision,
            blocks: view.blocks.into_iter().map(Block::unchanged_edit).collect(),
        })
    }

    fn says(&self) -> Result<String, std::io::Error> {
        fs::read_to_string(&self.file)
    }

    /// The page is told what its file is now.
    fn reads_again(&mut self) -> Result<(), EngineError> {
        let now = self.engine.peek_root(WORK, self.root)?;
        (self.given, self.revision) = (now.given, now.revision);
        Ok(())
    }

    /// She writes a paragraph after the first one, and the pause saves it.
    pub(crate) fn writes(&mut self, words: &str) -> Result<(), EngineError> {
        let typed = BlockEdit::Paragraph {
            id: Some(format!("typed-{}", self.blocks.len())),
            runs: vec![Run {
                text: words.to_owned(),
                ..Run::default()
            }],
        };
        self.blocks.insert(1, typed);
        let changes = RootEdits {
            blocks: Some(self.blocks.clone()),
            given: Some(self.given.clone()),
            ..RootEdits::default()
        };
        let engine = self.engine;
        let saved = engine.save_root(WORK, self.root, &self.revision, changes)?;
        self.given = saved.given;
        self.revision = saved.revision;
        Ok(())
    }

    /// She writes, each change is made in `root` and she goes on writing: her words and the change are in the file. The page is
    /// `told` what its file is after the change, or not.
    fn writes_through(&mut self, root: &str, changes: &[(&str, Change)], told: bool) -> Test {
        self.writes("Se sentó a esperar.")?;
        for (name, change) in changes {
            change(self.engine, root).map_err(|error| format!("{name}: {error}"))?;
            let changed = self.says()?;
            if told {
                self.reads_again()?;
            }
            let words = format!("Después de {name}.");
            self.writes(&words)
                .map_err(|error| format!("after {name}: {error}"))?;
            let saved = self.says()?;
            let (saved, changed) = (split(&saved), split(&changed));
            assert_eq!(saved.front, changed.front, "after {name}");
            let with_hers = changed
                .body
                .replacen("\n\n", &format!("\n\n{words}\n\n"), 1);
            assert_eq!(saved.body, with_hers, "after {name}");
        }
        Ok(())
    }
}

fn revision(engine: &Engine, root: &str) -> Result<String, EngineError> {
    Ok(engine.peek_root(WORK, root)?.revision)
}

/// What writes in a root's header for whoever asks, who is told in the answer the revision its file has.
const ANSWERED: [(&str, Change); 3] = [
    ("its line", |engine, root| {
        engine.describe_root(WORK, root, &revision(engine, root)?, "Farera")?;
        Ok(())
    }),
    ("its picture", |engine, root| {
        let file = engine.import_media(Some(WORK), root, "retrato.png", PNG)?;
        let picture = RootMediaEdit::SetPicture { file };
        engine.edit_root_media(WORK, root, &revision(engine, root)?, &picture)?;
        Ok(())
    }),
    ("its place in the list", |engine, _root| {
        let roots = engine.list_roots(WORK)?.roots;
        let characters = roots.into_iter().filter(|root| root.type_id == "Character");
        let mut order: Vec<_> = characters.map(|root| (root.id, root.revision)).collect();
        order.reverse();
        engine.reorder_roots(WORK, &order)?;
        Ok(())
    }),
];

/// What writes in a root's header from anywhere, and is told to its page: the page, a view in a text, the map and Salud.
const HEADER: [(&str, Change); 8] = [
    ("a property", |engine, root| {
        let add = PropertyChange::Add {
            name: "Miedo".to_owned(),
            holds: "text".to_owned(),
        };
        engine.change_root_property(WORK, root, &revision(engine, root)?, &add)?;
        Ok(())
    }),
    ("a field in a view", |engine, root| {
        role(engine, root, "Cierra el puerto")
    }),
    ("how it goes to the team", |engine, root| {
        let base = revision(engine, root)?;
        engine.set_root_context(WORK, root, &base, RootContext::Never)?;
        Ok(())
    }),
    ("retiring it and bringing it back", |engine, root| {
        engine.deprecate_root(WORK, root, &revision(engine, root)?, None)?;
        engine.reactivate_root(WORK, root, &revision(engine, root)?)?;
        Ok(())
    }),
    ("its name", |engine, root| {
        engine.rename_root(WORK, root, &revision(engine, root)?, "La del puerto")?;
        Ok(())
    }),
    ("a line of the map", |engine, root| {
        engine.add_link(WORK, root, HARBOUR, "vive aquí")?;
        Ok(())
    }),
    ("a property taken out and put back", |engine, root| {
        let base = revision(engine, root)?;
        let removed = engine.remove_root_property(WORK, root, &base, "Miedo")?;
        engine.undo_root_removal(WORK, &removed.undo)?;
        Ok(())
    }),
    ("a name dropped in Salud", |engine, root| {
        let name = if root == NORA { "Nora" } else { "La vigía" };
        engine.drop_alias(WORK, name)?;
        Ok(())
    }),
];

/// Says in a view what a root does.
fn role(engine: &Engine, root: &str, value: &str) -> Test {
    let role = RootFieldEdit {
        key: ROLE.to_owned(),
        value: value.to_owned(),
    };
    engine.set_root_fields(WORK, root, &revision(engine, root)?, vec![role])?;
    Ok(())
}

const DISCOVERY: (&str, Change) = ("«Descubrimientos»", |engine, _root| {
    let suspects = DiscoveryChange::Stand {
        who: IRIS.to_owned(),
        state: Some(Stands::Suspects),
        part: PART_2.to_owned(),
    };
    engine.change_discovery(WORK, LETTERS, &suspects)?;
    Ok(())
});

const ORDER: (&str, Change) = ("the chronology", |engine, root| {
    engine.arrange_event(WORK, root, &revision(engine, root)?, Some(FAIR))?;
    Ok(())
});

fn two_events(work: &Path) -> Test {
    fs::create_dir_all(work.join("roots/events"))?;
    for (id, name) in [(FAIR, "La feria"), (TIDE, "La marea")] {
        let text = format!("---\ntype: Event\ntitle: {name}\n---\n\nEmpezó de noche.\n");
        fs::write(work.join(id), text)?;
    }
    Ok(())
}

#[test]
fn a_text_goes_on_being_saved_after_its_header_is_changed() -> Test {
    for told in [true, false] {
        let (_space, engine, work) = tidewater()?;
        two_events(&work)?;
        let pages: [(&str, &[(&str, Change)]); 4] = [
            (NORA, &HEADER),
            (NORA, &ANSWERED),
            (LETTERS, &[DISCOVERY]),
            (TIDE, &[ORDER]),
        ];
        for (root, changes) in pages {
            Page::open(&engine, root)?.writes_through(root, changes, told)?;
        }
    }
    Ok(())
}

#[test]
fn a_text_goes_on_being_saved_after_another_root_is_changed() -> Test {
    let (_space, engine, _work) = tidewater()?;
    let mut page = Page::open(&engine, NORA)?;
    page.writes_through(IRIS, &HEADER, false)?;
    page.writes_through(IRIS, &ANSWERED, false)?;
    page.writes_through(HARBOUR, &MADE, false)
}

/// What makes another root, or writes in one of another kind.
const MADE: [(&str, Change); 5] = [
    ("a new root", |engine, _root| {
        engine.create_root(WORK, "Character", "Theo", None)?;
        Ok(())
    }),
    ("a relationship", |engine, _root| {
        engine.create_relation(WORK, IRIS, THEO, "aliados")?;
        Ok(())
    }),
    ("the root of a connection", |engine, _root| {
        let connect = PropertyChange::Connect {
            with: "nora-vance.md".to_owned(),
            label: "se evitan".to_owned(),
            since: None,
        };
        let told = engine.change_root_property(WORK, THEO, &revision(engine, THEO)?, &connect)?;
        engine.create_connection_root(WORK, THEO, &told.revision, "nora-vance.md")?;
        Ok(())
    }),
    ("what was kept and taken back", |engine, root| {
        engine.undo_addition(WORK, &kept(engine, root)?)?;
        Ok(())
    }),
    DISCOVERY,
];

/// Nora's page, with a property of hers just taken out: the file as it was before, and what takes the removal back.
fn taken_out(engine: &Engine) -> Result<(Page<'_>, String, String), Box<dyn Error>> {
    let page = Page::open(engine, NORA)?;
    let add = PropertyChange::Add {
        name: "Miedo".to_owned(),
        holds: "text".to_owned(),
    };
    engine.change_root_property(WORK, NORA, &revision(engine, NORA)?, &add)?;
    let before = page.says()?;
    let removed = engine.remove_root_property(WORK, NORA, &revision(engine, NORA)?, "Miedo")?;
    Ok((page, before, removed.undo))
}

#[test]
fn a_property_taken_out_is_put_back_after_her_text_was_saved() -> Test {
    let (_space, engine, _work) = tidewater()?;
    let (mut page, before, undo) = taken_out(&engine)?;
    page.reads_again()?;
    page.writes("Nadie miraba.")?;
    let written = page.says()?;
    engine.undo_root_removal(WORK, &undo)?;
    let back = page.says()?;
    assert_eq!(split(&back).front, split(&before).front);
    assert_eq!(split(&back).body, split(&written).body);
    assert!(engine.undo_root_removal(WORK, &undo).is_err());
    page.writes("Siguió esperando.")?;
    assert_eq!(split(&page.says()?).front, split(&before).front);
    Ok(())
}

#[test]
fn a_property_taken_out_comes_back_under_what_another_program_wrote_in_the_text() -> Test {
    let (_space, engine, _work) = tidewater()?;
    let (page, _, undo) = taken_out(&engine)?;
    fs::write(&page.file, page.says()? + "Lo escribió otro programa.\n")?;
    engine.undo_root_removal(WORK, &undo)?;
    let back = page.says()?;
    assert!(back.contains("Miedo"), "{back}");
    assert!(back.ends_with("Lo escribió otro programa.\n"), "{back}");
    Ok(())
}

/// Another program adds `line` to the file of the page once it no longer says `gone`, and whoever wrote that has let go of
/// the files of the work, which it holds while it keeps the undo.
fn writes_once_gone(engine: &Engine, page: &Page, gone: &str, line: &str) -> Test {
    let deadline = Instant::now() + Duration::from_secs(30);
    // The file is out of its place for a moment while the removal is written.
    while !page.says().is_ok_and(|text| !text.contains(gone)) {
        assert!(Instant::now() < deadline, "{gone} was never taken out");
        thread::sleep(Duration::from_millis(5));
    }
    drop(engine.hold(WORK)?);
    fs::write(&page.file, page.says()? + line)?;
    Ok(())
}

/// Gives Nora the property «Miedo», and says the revision of her file with it.
fn given_fear(engine: &Engine) -> Result<String, Box<dyn Error>> {
    let add = PropertyChange::Add {
        name: "Miedo".to_owned(),
        holds: "text".to_owned(),
    };
    engine.change_root_property(WORK, NORA, &revision(engine, NORA)?, &add)?;
    Ok(revision(engine, NORA)?)
}

#[test]
fn what_another_program_writes_right_after_a_removal_is_not_undone_with_it() -> Test {
    let (_space, engine, _work) = tidewater()?;
    let page = Page::open(&engine, NORA)?;
    let base = given_fear(&engine)?;
    // The removal is written and then waits for the mentions to be read again: the other program writes in between.
    let held = lock(&engine.mention_work);
    let remover = engine.clone();
    let removal = thread::spawn(move || remover.remove_root_property(WORK, NORA, &base, "Miedo"));
    writes_once_gone(&engine, &page, "Miedo", "Lo escribió otro programa.\n")?;
    drop(held);
    let removed = removal.join().map_err(|_| "the removal stopped")??;
    engine.undo_root_removal(WORK, &removed.undo)?;
    let back = page.says()?;
    assert!(back.contains("Miedo"), "{back}");
    assert!(back.ends_with("Lo escribió otro programa.\n"), "{back}");
    Ok(())
}

#[test]
fn a_property_does_not_come_back_over_another_change_of_the_header() -> Test {
    let (_space, engine, _work) = tidewater()?;
    let (_, _, undo) = taken_out(&engine)?;
    engine.describe_root(WORK, NORA, &revision(&engine, NORA)?, "Farera")?;
    let kept = revision(&engine, NORA)?;
    let undone = engine.undo_root_removal(WORK, &undo);
    assert!(matches!(undone, Err(EngineError::ExternalEditConflict)));
    assert_eq!(revision(&engine, NORA)?, kept);
    Ok(())
}

#[test]
fn a_page_whose_file_another_program_moved_goes_on_being_saved_where_it_is_now() -> Test {
    let (_space, engine, work) = tidewater()?;
    let mut page = Page::open(&engine, NORA)?;
    page.writes("Se sentó a esperar.")?;
    let moved = "roots/characters/nora.md";
    fs::rename(work.join(NORA), work.join(moved))?;
    // What Vivarium leaves where a root was, so that the links to it go on leading to it.
    let left = "---\ntype: \"Character\"\nstatus: deprecated\nsuperseded_by: \"/roots/characters/nora.md\"\n---\n";
    fs::write(work.join(NORA), left)?;
    let now = engine.open_root(WORK, moved)?;
    assert_eq!(now.revision, page.revision);
    (page.root, page.file, page.given) = (moved, work.join(moved), now.given);
    page.writes("Nadie miraba.")?;
    let saved = page.says()?;
    assert_eq!(saved.matches("Se sentó a esperar.").count(), 1, "{saved}");
    assert_eq!(saved.matches("Nadie miraba.").count(), 1, "{saved}");
    assert_eq!(fs::read_to_string(work.join(NORA))?, left);
    Ok(())
}

/// The last the screens were told of the open root since they were last asked: its id and the revision its file was left at.
fn told(inbox: &mpsc::Receiver<EngineEvent>) -> Option<(String, String)> {
    let written = inbox.try_iter().filter_map(|event| match event {
        EngineEvent::Roots(RootsEvent::Written { root, revision, .. }) => Some((root, revision)),
        _ => None,
    });
    written.last()
}

const CLOSE: (&str, Change) = ("a proposal of the close", |engine, root| {
    let work = Directory::open(&engine.work(WORK)?)?;
    let proposed = Proposed {
        path: root.to_owned(),
        quote: "al atardecer".to_owned(),
        replacement: "al alba".to_owned(),
        note: None,
    };
    let types = default_root_types();
    let mut close = Record::read(&work, PART_2)?;
    let id = close.propose(&mut Store::default(), &work, proposed, types)?;
    engine.decide_cycle_close(WORK, PART_2, &id, CloseDecision::Accept { edited: None })?;
    Ok(())
});

const DELETED: (&str, Change) = ("the part it happens in, deleted", |engine, _root| {
    engine.delete_branch(WORK, PART_2)?;
    Ok(())
});

#[test]
fn a_page_is_told_of_what_is_written_in_its_root_from_anywhere_else() -> Test {
    let (events, inbox) = mpsc::channel();
    let (_space, engine, work) = tidewater_told(events)?;
    two_events(&work)?;
    let pages: [(&str, &[(&str, Change)]); 4] = [
        (NORA, &HEADER),
        (HARBOUR, &[CLOSE]),
        (LETTERS, &[DISCOVERY, DELETED]),
        (TIDE, &[ORDER]),
    ];
    for (root, changes) in pages {
        let mut page = Page::open(&engine, root)?;
        page.writes("Se sentó a esperar.")?;
        role(&engine, IRIS, root)?;
        let own = (root.to_owned(), page.revision);
        assert_eq!(told(&inbox), Some(own), "its own words and another root");
        for (name, change) in changes {
            change(&engine, root)?;
            let news = (root.to_owned(), revision(&engine, root)?);
            assert_eq!(told(&inbox), Some(news), "{name}");
        }
    }
    Ok(())
}

/// The file is again as the page saved it, which is not what the page was last told.
#[test]
fn a_page_goes_on_after_what_was_written_in_its_root_is_taken_back() -> Test {
    let (events, inbox) = mpsc::channel();
    let (_space, engine, _work) = tidewater_told(events)?;
    let mut page = Page::open(&engine, NORA)?;
    role(&engine, NORA, "Cierra el puerto")?;
    page.writes("Se sentó a esperar.")?;
    let saved = page.revision.clone();
    role(&engine, NORA, "Vigila el faro")?;
    page.revision = revision(&engine, NORA)?;
    role(&engine, NORA, "Cierra el puerto")?;
    assert_eq!(revision(&engine, NORA)?, saved);
    let news = told(&inbox);
    page.writes("Volvió la luz.")?;
    assert_eq!(news, Some((NORA.to_owned(), saved)));
    Ok(())
}

/// Keeps a fact in the text of `root`, and says what takes it back.
fn kept(engine: &Engine, root: &str) -> Result<String, Box<dyn Error>> {
    let words = "La niebla entra con la marea.";
    let asked = AdditionRequest {
        source: AdditionSource {
            document: Some(PART_2.to_owned()),
            words: words.to_owned(),
            block_id: None,
            from_ai: false,
            title: None,
        },
        root_id: root.to_owned(),
        keep: AdditionAs::Field {
            key: "x-vivarium-atmosphere".to_owned(),
        },
        text: words.to_owned(),
        resolution: None,
    };
    match engine.add_to_root(WORK, &asked)? {
        AdditionOutcome::Added { id, .. } => Ok(id),
        _ => Err("nothing was kept".into()),
    }
}

/// Another program's hand, or another text, is hers to weigh (E16): the page asks, and what is in the file stays.
#[test]
fn a_page_is_never_saved_over_what_it_was_not_given() -> Test {
    let changes: [(&str, Change); 3] = [
        ("another program's words", |engine, root| {
            rewrites(engine, root, "al atardecer", "al alba")
        }),
        ("another program's header", |engine, root| {
            rewrites(engine, root, "status: draft", "status: stable")
        }),
        ("a fact kept in its text", |engine, root| {
            kept(engine, root).map(drop)
        }),
    ];
    for (name, change) in changes {
        let (_space, engine, _work) = tidewater()?;
        let mut page = Page::open(&engine, HARBOUR)?;
        change(&engine, HARBOUR)?;
        let left = page.says()?;
        let refused = page.writes("Volvió la luz.");
        let asks = matches!(refused, Err(EngineError::ExternalEditConflict));
        assert!(asks, "{name}: {refused:?}");
        assert_eq!(page.says()?, left, "{name}");
    }
    Ok(())
}

/// She typed while her page was asking for the root again, and the page keeps the text it had: what it never showed is not hers to
/// lose.
#[test]
fn a_page_is_never_saved_over_a_text_it_did_not_take() -> Test {
    for told in [false, true] {
        let (_space, engine, _work) = tidewater()?;
        let mut page = Page::open(&engine, HARBOUR)?;
        kept(&engine, HARBOUR)?;
        engine.open_root(WORK, HARBOUR)?;
        if told {
            page.revision = revision(&engine, HARBOUR)?;
        }
        let left = page.says()?;
        let refused = page.writes("Volvió la luz.");
        assert!(matches!(refused, Err(EngineError::ExternalEditConflict)));
        assert_eq!(page.says()?, left);
    }
    Ok(())
}

/// A value is for the header the page saw: over another one, it could take the place of what was written there meanwhile.
#[test]
fn a_value_is_never_saved_over_a_header_the_page_did_not_see() -> Test {
    let (_space, engine, _work) = tidewater()?;
    let page = Page::open(&engine, NORA)?;
    role(&engine, NORA, "Cierra el puerto")?;
    let left = page.says()?;
    let changes = RootEdits {
        fields: vec![RootFieldEdit {
            key: ROLE.to_owned(),
            value: "Vigila el puerto".to_owned(),
        }],
        ..RootEdits::default()
    };
    let refused = engine.save_root(WORK, NORA, &page.revision, changes);
    assert!(matches!(refused, Err(EngineError::ExternalEditConflict)));
    assert_eq!(page.says()?, left);
    Ok(())
}

fn rewrites(engine: &Engine, root: &str, was: &str, is: &str) -> Test {
    let file = engine.work(WORK)?.join(root);
    let text = fs::read_to_string(&file)?;
    assert!(text.contains(was), "{text}");
    fs::write(file, text.replace(was, is))?;
    Ok(())
}

/// Nothing was written since the page opened, so a revision that is not the file's is not one it was told.
#[test]
fn a_text_over_a_revision_nobody_gave_is_refused() -> Test {
    let (_space, engine, _work) = tidewater()?;
    let mut page = Page::open(&engine, NORA)?;
    page.revision = revision(&engine, IRIS)?;
    let refused = page.writes("Volvió la luz.");
    assert!(matches!(refused, Err(EngineError::ExternalEditConflict)));
    Ok(())
}
