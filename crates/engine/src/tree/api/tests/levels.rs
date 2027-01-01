//! A level put on top of a tree, and taken away (E153).

use std::error::Error;
use std::fs;
use std::sync::mpsc;

use crate::engine::{Engine, EngineEvent};
use crate::kit::payload::NumberingMode;
use crate::kit::species::{SpeciesEdit, SpeciesLevel};
use crate::publishing::publication::PublicationChange;
use crate::store;
use crate::team::review::lenses_of;
use crate::tree::draft::{TreeDetails, TreeDraft, Zeed};
use crate::writing::event::WritingEvent;

type Test = Result<(), Box<dyn Error>>;

const WORK: &str = "pan-de-casa";

fn level(singular: &str, plural: &str) -> SpeciesLevel {
    SpeciesLevel {
        id: String::new(),
        singular: singular.to_owned(),
        plural: plural.to_owned(),
        gender: "masculine".to_owned(),
        numbered: true,
    }
}

fn bread() -> TreeDraft {
    TreeDraft {
        id: "draft".to_owned(),
        details: TreeDetails {
            name: "Pan de casa".to_owned(),
            kit_id: "free".to_owned(),
            form: "together".to_owned(),
            levels: Some(vec![level("Bloque", "Bloques"), level("Tema", "Temas")]),
        },
        zeed: Zeed {
            premise: "Cómo se hace el pan.".to_owned(),
            central_problem: String::new(),
            intention: String::new(),
        },
        turns: Vec::new(),
        authored: Vec::new(),
        roots: Vec::new(),
        saved: None,
    }
}

/// Two blocks of two topics.
fn fill(engine: &Engine) -> Test {
    for _ in 0..2 {
        let block = engine.add_branch(WORK, None, Some("n1"))?.id;
        let first = engine.add_branch(WORK, Some(&block), Some("n2"))?;
        let parent = first.parent.ok_or("the block is a folder")?;
        engine.add_branch(WORK, Some(&parent), Some("n2"))?;
    }
    Ok(())
}

/// A guide divided in blocks and topics, with two blocks of two topics.
fn guide() -> Result<(tempfile::TempDir, Engine), Box<dyn Error>> {
    let space = tempfile::tempdir()?;
    fs::write(
        space.path().join("vivarium.yml"),
        "vivarium: 1\nkind: author-space\n",
    )?;
    let init = std::process::Command::new("git")
        .args(["init", "-q", "-b", "main"])
        .current_dir(space.path())
        .status()?;
    assert!(init.success());
    let (events, _inbox) = mpsc::channel();
    let engine = Engine::start(events, || "2026-12-27T10:00:00Z".to_owned())?;
    engine.open_space(space.path());
    engine.create_tree(&bread())?;
    engine.open_work(WORK)?;
    fill(&engine)?;
    Ok((space, engine))
}

/// The type and the depth of every branch, in the order of the tree.
fn shape(engine: &Engine) -> Result<Vec<(String, u32)>, Box<dyn Error>> {
    let nodes = engine.open_work(WORK)?.nodes;
    Ok(nodes
        .into_iter()
        .map(|node| (node.level.id, node.depth))
        .collect())
}

#[test]
fn e153_taking_a_level_away_leaves_one_list_in_order_and_keeps_the_names() -> Test {
    let (space, engine) = guide()?;
    assert_eq!(shape(&engine)?.len(), 6);
    let view = engine.remove_level(WORK, "n1", "Nombres de los bloques")?;
    assert_eq!(view.levels.len(), 1);
    let after = shape(&engine)?;
    assert_eq!(after.len(), 4, "{after:?}");
    assert!(
        after
            .iter()
            .all(|(id, depth)| id == "n2" && *depth == after[0].1)
    );
    let notes = fs::read_dir(space.path().join(WORK).join("notebook/notes"))?;
    let note = notes.filter_map(Result::ok).next().ok_or("a note")?;
    let text = fs::read_to_string(note.path())?;
    assert!(
        text.contains("## Bloque 1") && text.contains("## Bloque 2"),
        "{text}"
    );
    Ok(())
}

/// The one note the work has, as its file reads.
fn the_note(space: &std::path::Path) -> Result<String, Box<dyn Error>> {
    let notes = fs::read_dir(space.join(WORK).join("notebook/notes"))?;
    let note = notes.filter_map(Result::ok).next().ok_or("a note")?;
    Ok(fs::read_to_string(note.path())?)
}

/// Two texts of hers in a branch's folder, one of them in a folder of its own.
fn written_beside(folder: &std::path::Path) -> Test {
    fs::write(folder.join("notes.md"), "Ojo con el horno.\n")?;
    fs::create_dir(folder.join("ideas"))?;
    fs::write(folder.join("ideas/suelta.md"), "Probar con centeno.\n")?;
    Ok(())
}

/// What else she wrote in a branch of the level goes with its folder: the note has it, and taking the change back brings
/// the files back as they were.
#[test]
fn e153_the_note_keeps_every_text_that_goes_with_a_branch_of_the_level() -> Test {
    let (space, engine) = guide()?;
    let block = engine.open_work(WORK)?.nodes[0].id.clone();
    let folder = space.path().join(WORK).join(block);
    let folder = folder.parent().ok_or("the block is a folder")?;
    written_beside(folder)?;
    let before = files(space.path())?;
    let list = shape(&engine)?;
    engine.remove_level(WORK, "n1", "Nombres de los bloques")?;
    let text = the_note(space.path())?;
    let kept = "## Bloque 1\n\nProbar con centeno.\n\nOjo con el horno.\n\n## Bloque 2";
    assert!(text.contains(kept), "{text}");
    engine.undo_level(WORK)?;
    as_it_was(&engine, space.path(), &before, &list)
}

#[test]
fn a_deleted_topic_with_no_name_keeps_the_number_that_says_its_block() -> Test {
    let (_space, engine) = guide()?;
    let second = engine.open_work(WORK)?.nodes.swap_remove(2);
    assert_eq!(second.label, "Tema 1.2");
    engine.delete_branch(WORK, &second.id)?;
    assert_eq!(engine.deleted_files(WORK)?[0].name, "Bloque 1 › Tema 1.2");
    Ok(())
}

#[test]
fn e153_the_level_the_text_is_written_in_stays() -> Test {
    let (_space, engine) = guide()?;
    assert!(engine.remove_level(WORK, "n2", "Nombres").is_err());
    assert_eq!(shape(&engine)?.len(), 6);
    Ok(())
}

#[test]
fn e153_a_level_on_top_takes_everything_inside_one_branch() -> Test {
    let (_space, engine) = guide()?;
    let view = engine.add_level(WORK, &level("Volumen", "Volúmenes"))?;
    assert_eq!(view.levels.len(), 3);
    let top = view.levels[0].id.clone();
    let after = shape(&engine)?;
    assert_eq!(after.len(), 7, "{after:?}");
    assert_eq!(after.iter().filter(|(id, _)| *id == top).count(), 1);
    assert_eq!(after[0].0, top);
    let ids: Vec<&str> = after[1..].iter().map(|(id, _)| id.as_str()).collect();
    assert_eq!(ids, ["n1", "n2", "n2", "n1", "n2", "n2"]);
    assert!(engine.add_level(WORK, &level("Obra", "Obras")).is_err());
    Ok(())
}

#[test]
fn e152_another_species_keeps_the_levels_and_puts_what_it_does_not_ask_aside() -> Test {
    let (space, engine) = guide()?;
    let edit = SpeciesEdit {
        species: Some("long-form-narrative".to_owned()),
        ..SpeciesEdit::default()
    };
    let view = engine.set_species(WORK, &edit)?;
    assert_eq!(view.id, "long-form-narrative");
    let names: Vec<&str> = view
        .levels
        .iter()
        .map(|level| level.singular.as_str())
        .collect();
    assert_eq!(names, ["Bloque", "Tema"]);
    let zeed = fs::read_to_string(space.path().join(WORK).join("zeed.md"))?;
    let aside = zeed
        .split("## Sin clasificar")
        .nth(1)
        .ok_or("a place for them")?;
    assert!(
        aside.contains("### De qué va\n\nCómo se hace el pan."),
        "{zeed}"
    );
    Ok(())
}

/// The readings by name, the templates by title and what the AI is told.
type Read = (Vec<String>, Vec<String>, String);

/// What a run of the AI is told to read for, and what the readings are called.
fn read_for(engine: &Engine) -> Result<Read, Box<dyn Error>> {
    let work = engine.open_work(WORK)?;
    let labels = work.readings.iter().map(|one| one.label.clone()).collect();
    let templates = engine.templates(WORK)?;
    let path = engine.work(WORK)?;
    let criteria = lenses_of(&path);
    let said = criteria
        .iter()
        .map(|one| one.criteria.clone())
        .collect::<Vec<_>>()
        .join("\n");
    let titles = templates.into_iter().map(|one| one.title).collect();
    Ok((labels, titles, said))
}

fn become_species(engine: &Engine, species: &str) -> Test {
    let edit = SpeciesEdit {
        species: Some(species.to_owned()),
        ..SpeciesEdit::default()
    };
    engine.set_species(WORK, &edit)?;
    Ok(())
}

#[test]
fn e165_the_readings_and_what_the_ai_is_told_follow_the_species_both_ways() -> Test {
    let (_space, engine) = guide()?;
    let (labels, templates, free) = read_for(&engine)?;
    assert_eq!(labels, ["Contenido", "Escritura", "Corrección"]);
    assert!(templates.is_empty(), "only «En blanco»: {templates:?}");
    become_species(&engine, "long-form-narrative")?;
    let (labels, templates, told) = read_for(&engine)?;
    assert_eq!(labels, ["Historia", "Escritura", "Corrección"]);
    assert!(templates.len() > 1, "{templates:?}");
    assert_ne!(told, free);
    assert_eq!(shape(&engine)?.len(), 6);
    become_species(&engine, "free")?;
    let (labels, templates, again) = read_for(&engine)?;
    assert_eq!(labels, ["Contenido", "Escritura", "Corrección"]);
    assert!(templates.is_empty(), "only «En blanco»: {templates:?}");
    assert_eq!(again, free);
    Ok(())
}

#[test]
fn e153_numbers_and_the_hyphen_are_what_the_work_says() -> Test {
    let (_space, engine) = guide()?;
    let numbered = |engine: &Engine| -> Result<bool, Box<dyn Error>> {
        let types = engine.open_work(WORK)?.types;
        Ok(types
            .iter()
            .any(|kind| kind.numbering != NumberingMode::None))
    };
    let edit = SpeciesEdit {
        numbers: Some("none".to_owned()),
        dash: Some("dialogue".to_owned()),
        ..SpeciesEdit::default()
    };
    engine.set_species(WORK, &edit)?;
    assert!(!numbered(&engine)?);
    let dash = engine.open_work(WORK)?.insert.map(|words| words.dash);
    assert_eq!(dash, Some(true));
    Ok(())
}

#[test]
fn e154_how_it_comes_out_and_what_goes_out_are_what_the_work_says() -> Test {
    let (_space, engine) = guide()?;
    let work = engine.open_work(WORK)?;
    assert!(!work.installments && !work.text_only);
    let edit = SpeciesEdit {
        released: Some("installments".to_owned()),
        goes_out: Some("text".to_owned()),
        ..SpeciesEdit::default()
    };
    engine.set_species(WORK, &edit)?;
    let work = engine.open_work(WORK)?;
    assert!(work.installments && work.text_only);
    Ok(())
}

/// E154: in a work that comes out together an approval keeps its day, and «Dónde estamos» counts it.
#[test]
fn e154_an_approval_of_a_work_that_comes_out_together_is_dated_and_counted() -> Test {
    let (space, engine) = guide()?;
    let text = first_topic(&engine)?;
    let view = engine.open_branch(WORK, &text)?;
    let approved =
        engine.set_branch_state(WORK, &text, &PublicationChange::Approved, &view.revision)?;
    let file = space.path().join(WORK).join(&text);
    let written = fs::read_to_string(&file)?;
    assert!(
        written.contains("x-vivarium-approved: \"2026-12-27\""),
        "{written}"
    );
    counted(&engine)?;
    engine.set_branch_state(WORK, &text, &PublicationChange::Draft, &approved.revision)?;
    assert!(!fs::read_to_string(&file)?.contains("x-vivarium-approved"));
    Ok(())
}

fn first_topic(engine: &Engine) -> Result<String, Box<dyn Error>> {
    let nodes = engine.open_work(WORK)?.nodes;
    let topic = nodes.into_iter().find(|node| node.level.id == "n2");
    Ok(topic.ok_or("the guide has topics")?.id)
}

/// «Dónde estamos» with one topic approved.
fn counted(engine: &Engine) -> Test {
    let where_we_are = engine.where_we_are_view(WORK, 1_798_365_600, &|_| 0)?;
    assert!(where_we_are.together);
    let season = where_we_are.season.ok_or("the guide has a season")?;
    assert_eq!(
        (season.published, season.total, season.stops.len()),
        (1, 4, 2)
    );
    assert_eq!(where_we_are.week.map(|month| month.parts), Some(1));
    assert_eq!(where_we_are.since.items.len(), 1);
    Ok(())
}

/// Every file of the guide, hidden ones of the tree too.
fn files(
    root: &std::path::Path,
) -> Result<std::collections::BTreeMap<String, Vec<u8>>, Box<dyn Error>> {
    let mut found = std::collections::BTreeMap::new();
    let mut folders = vec![root.join(WORK)];
    while let Some(folder) = folders.pop() {
        for entry in fs::read_dir(&folder)? {
            let path = entry?.path();
            let name = path.to_string_lossy().into_owned();
            if path.is_dir() {
                if !name.ends_with(".vivarium") {
                    folders.push(path);
                }
            } else if !name.contains(".reorder") {
                found.insert(name, fs::read(path)?);
            }
        }
    }
    Ok(found)
}

/// The files and the list are the ones there were.
fn as_it_was(
    engine: &Engine,
    root: &std::path::Path,
    before: &std::collections::BTreeMap<String, Vec<u8>>,
    list: &[(String, u32)],
) -> Test {
    assert_eq!(&files(root)?, before);
    assert_eq!(shape(engine)?, list);
    Ok(())
}

#[test]
fn e153_undo_brings_back_the_order_the_names_and_every_byte() -> Test {
    let (space, engine) = guide()?;
    let before = files(space.path())?;
    let list = shape(&engine)?;
    let top = engine.species(WORK)?.levels[0].id.clone();
    engine.remove_level(WORK, &top, "Nombres de los bloques")?;
    assert_ne!(shape(&engine)?, list);
    engine.undo_level(WORK)?;
    as_it_was(&engine, space.path(), &before, &list)
}

#[test]
fn e153_undo_takes_back_a_level_put_on_top() -> Test {
    let (space, engine) = guide()?;
    let before = files(space.path())?;
    let list = shape(&engine)?;
    engine.add_level(WORK, &level("Parte", "Partes"))?;
    engine.undo_level(WORK)?;
    as_it_was(&engine, space.path(), &before, &list)?;
    assert!(engine.undo_level(WORK).is_err(), "one step only");
    Ok(())
}

#[test]
fn e153_undo_is_refused_once_something_was_written() -> Test {
    let (space, engine) = guide()?;
    let top = engine.species(WORK)?.levels[0].id.clone();
    engine.remove_level(WORK, &top, "Nombres de los bloques")?;
    let text = engine.open_work(WORK)?.nodes[0].id.clone();
    let file = space.path().join(WORK).join(&text);
    let written = format!("{}\nMás.\n", fs::read_to_string(&file)?);
    fs::write(&file, &written)?;
    assert!(engine.undo_level(WORK).is_err());
    assert_eq!(fs::read_to_string(&file)?, written);
    Ok(())
}

/// The text is open at `at`, with what its file says, so what is written next is saved.
fn open_at(space: &std::path::Path, engine: &Engine, at: &str) -> Test {
    let place = engine.open_place().map(|place| place.1);
    assert_eq!(place.as_deref(), Some(at));
    let held = engine
        .state()
        .open
        .as_ref()
        .map(|open| open.hash().to_owned());
    let file = fs::read(space.join(WORK).join(at))?;
    assert_eq!(held, Some(store::hash(&file)));
    Ok(())
}

#[test]
fn e153_the_text_in_the_editor_goes_under_a_level_put_on_top_and_back_with_undo() -> Test {
    let (space, engine) = guide()?;
    let topic = first_topic(&engine)?;
    written(space.path(), &topic)?;
    engine.open_branch(WORK, &topic)?;
    engine.add_level(WORK, &level("Volumen", "Volúmenes"))?;
    let there = first_topic(&engine)?;
    assert_ne!(there, topic);
    open_at(space.path(), &engine, &there)?;
    engine.undo_level(WORK)?;
    open_at(space.path(), &engine, &topic)
}

#[test]
fn e153_the_text_in_the_editor_goes_up_when_the_level_above_it_is_taken_away() -> Test {
    let (space, engine) = guide()?;
    let topic = first_topic(&engine)?;
    written(space.path(), &topic)?;
    engine.open_branch(WORK, &topic)?;
    engine.remove_level(WORK, "n1", "Nombres de los bloques")?;
    let there = first_topic(&engine)?;
    assert_ne!(there, topic);
    open_at(space.path(), &engine, &there)
}

#[test]
fn e153_an_undo_that_is_refused_can_be_asked_for_again() -> Test {
    let (space, engine) = guide()?;
    engine.remove_level(WORK, "n1", "Nombres de los bloques")?;
    let file = space.path().join(WORK).join(first_topic(&engine)?);
    let left = fs::read(&file)?;
    fs::write(&file, "---\ntype: Branch\n---\n\nDe fuera.\n")?;
    assert!(engine.undo_level(WORK).is_err());
    fs::write(&file, left)?;
    engine.undo_level(WORK)?;
    assert_eq!(shape(&engine)?.len(), 6);
    Ok(())
}

/// An empty space with git, and what the engine says of it.
fn watched() -> Result<(tempfile::TempDir, Engine, mpsc::Receiver<EngineEvent>), Box<dyn Error>> {
    let space = tempfile::tempdir()?;
    fs::write(
        space.path().join("vivarium.yml"),
        "vivarium: 1\nkind: author-space\n",
    )?;
    let init = std::process::Command::new("git")
        .args(["init", "-q", "-b", "main"])
        .current_dir(space.path())
        .status()?;
    assert!(init.success());
    let (events, inbox) = mpsc::channel();
    let engine = Engine::start(events, || "2026-12-27T10:00:00Z".to_owned())?;
    engine.open_space(space.path());
    engine.create_tree(&bread())?;
    engine.open_work(WORK)?;
    fill(&engine)?;
    Ok((space, engine, inbox))
}

#[test]
fn e153_what_a_change_of_levels_moves_is_not_told_as_another_programs() -> Test {
    let (_space, engine, inbox) = watched()?;
    let wait = std::time::Duration::from_millis(2500);
    std::thread::sleep(wait);
    let top = engine.species(WORK)?.levels[0].id.clone();
    engine.remove_level(WORK, &top, "Nombres de los bloques")?;
    engine.open_work(WORK)?;
    std::thread::sleep(wait);
    let told = inbox.try_iter().any(|event| {
        matches!(
            event,
            EngineEvent::Writing(WritingEvent::FilesChangedOutside(_))
        )
    });
    assert!(!told);
    Ok(())
}

/// Writes a line in a topic that had none.
fn written(space: &std::path::Path, id: &str) -> Test {
    let file = space.join(WORK).join(id);
    let source = fs::read_to_string(&file)?;
    fs::write(file, format!("{source}\nSe amasa despacio.\n"))?;
    Ok(())
}

fn approved(engine: &Engine, id: &str) -> Test {
    let view = engine.open_branch(WORK, id)?;
    engine.set_branch_state(WORK, id, &PublicationChange::Approved, &view.revision)?;
    Ok(())
}

/// Where «Seguir» goes, which is also what «Dónde estamos» has for today.
fn goes_on(engine: &Engine) -> Result<String, Box<dyn Error>> {
    let follow = engine.resume(WORK)?.follow.ok_or("somewhere to go on")?;
    let view = engine.where_we_are_view(WORK, 1_798_365_600, &|_| 0)?;
    let today = view.today_part.ok_or("something for today")?;
    assert_eq!(today.branch_id, follow.branch_id);
    Ok(follow.branch_id)
}

/// E154: the work goes on where she is writing: at the draft, never at an approved text; with no draft, at
/// the first text that is neither approved nor published.
#[test]
fn e154_the_work_goes_on_at_the_draft_and_never_at_what_is_approved() -> Test {
    let (space, engine) = guide()?;
    let topics: Vec<String> = engine
        .open_work(WORK)?
        .nodes
        .into_iter()
        .filter(|node| node.level.id == "n2")
        .map(|node| node.id)
        .collect();
    written(space.path(), &topics[0])?;
    approved(&engine, &topics[0])?;
    written(space.path(), &topics[2])?;
    assert_eq!(
        goes_on(&engine)?,
        topics[2],
        "the draft, not the unwritten one before it"
    );
    approved(&engine, &topics[2])?;
    assert_eq!(
        goes_on(&engine)?,
        topics[3],
        "with no draft, the next one to write"
    );
    Ok(())
}

/// The second block of the guide, or the first topic inside it, with its file locked as the Finder locks one.
fn locked_in_the_second_block(
    space: &std::path::Path,
    engine: &Engine,
) -> Result<std::path::PathBuf, Box<dyn Error>> {
    let nodes = engine.open_work(WORK)?.nodes;
    let block = nodes.iter().filter(|node| node.level.id == "n1").nth(1);
    let file = space.join(WORK).join(&block.ok_or("two blocks")?.id);
    chflags("uchg", &file)?;
    Ok(file)
}

fn chflags(flag: &str, file: &std::path::Path) -> Test {
    let done = std::process::Command::new("chflags")
        .arg(flag)
        .arg(file)
        .status()?;
    assert!(done.success());
    Ok(())
}

#[test]
fn e153_a_change_of_levels_that_cannot_be_finished_leaves_the_tree_as_it_was() -> Test {
    let (space, engine) = guide()?;
    let before = files(space.path())?;
    let list = shape(&engine)?;
    let locked = locked_in_the_second_block(space.path(), &engine)?;
    let added = engine.add_level(WORK, &level("Volumen", "Volúmenes"));
    let removed = engine.remove_level(WORK, "n1", "Nombres de los bloques");
    chflags("nouchg", &locked)?;
    assert!(added.is_err() && removed.is_err());
    as_it_was(&engine, space.path(), &before, &list)?;
    assert!(engine.undo_level(WORK).is_err(), "nothing was changed");
    Ok(())
}

/// A film of the material is no business of a change of levels: it is not read, so one that cannot be is no hindrance.
#[test]
fn e153_a_change_of_levels_reads_no_film_of_the_material() -> Test {
    use std::os::unix::fs::PermissionsExt;
    let (space, engine) = guide()?;
    let folder = space.path().join(WORK).join("material/la-masa.assets");
    fs::create_dir_all(&folder)?;
    let film = folder.join("amasado.mp4");
    fs::write(&film, b"film")?;
    fs::set_permissions(&film, fs::Permissions::from_mode(0o000))?;
    engine.add_level(WORK, &level("Volumen", "Volúmenes"))?;
    engine.undo_level(WORK)?;
    assert_eq!(shape(&engine)?.len(), 6);
    Ok(())
}
