//! The picture, the cover and the gallery of a root, driven through the engine over the Tidewater fixture.

use std::error::Error;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::mpsc;

use crate::base::error::EngineError;
use crate::engine::Engine;
use crate::roots::payload::RootView;
use crate::roots::{self, RootMediaEdit, RootMediaKind};
use crate::store::{self, Directory};

type Test = Result<(), Box<dyn Error>>;

const WORK: &str = "tidewater";
const NORA: &str = "roots/characters/nora-vance.md";
const THEO: &str = "roots/characters/theo.md";
const PNG: &[u8] = b"\x89PNG\r\n\x1a\nfake picture";

fn fixtures() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../fixtures")
}

fn copy(from: &Path, to: &Path) -> Test {
    fs::create_dir_all(to)?;
    for entry in fs::read_dir(from)? {
        let entry = entry?;
        let target = to.join(entry.file_name());
        if entry.file_type()?.is_dir() {
            copy(&entry.path(), &target)?;
        } else {
            fs::copy(entry.path(), target)?;
        }
    }
    Ok(())
}

fn tidewater() -> Result<(tempfile::TempDir, Engine, PathBuf), Box<dyn Error>> {
    let space = tempfile::tempdir()?;
    copy(&fixtures().join("tidewater-space"), space.path())?;
    let work = space.path().join(WORK);
    copy(&fixtures().join("roots"), &work.join("roots"))?;
    fs::write(
        work.join(THEO),
        "---\ntype: Character\ntitle: Theo\nstatus: draft\n---\n\nTheo cerró el cuaderno.\n",
    )?;
    let (events, _inbox) = mpsc::channel();
    let engine = Engine::start(events, || "2026-12-17T10:00:00Z".to_owned())?;
    engine.open_space(space.path());
    engine.open_work(WORK)?;
    engine.serve_work(WORK);
    Ok((space, engine, work))
}

/// Puts the space under git, as an author's space is, so that a deleted root can be kept in a version.
fn keep_versions(space: &Path) -> Test {
    for args in [
        &["init", "-q", "-b", "main"][..],
        &["add", "-A"],
        &[
            "-c",
            "user.name=Test",
            "-c",
            "user.email=t@example.com",
            "commit",
            "-q",
            "-m",
            "First",
        ],
    ] {
        let out = std::process::Command::new("git")
            .args(args)
            .current_dir(space)
            .output()?;
        assert!(out.status.success(), "git {args:?}");
    }
    Ok(())
}

fn edit(engine: &Engine, root: &str, edit: &RootMediaEdit) -> Result<RootView, EngineError> {
    let view = engine.open_root(WORK, root)?;
    engine.edit_root_media(WORK, root, &view.revision, edit)
}

fn bring(engine: &Engine, root: &str, name: &str) -> Result<String, EngineError> {
    engine.import_media(Some(WORK), root, name, PNG)
}

/// The text of a root after its front matter.
fn body(source: &str) -> &str {
    source.rsplit("\n---\n").next().unwrap_or_default()
}

#[test]
fn a_picture_is_set_through_the_header_and_every_other_byte_stays() -> Test {
    let (_space, engine, work) = tidewater()?;
    let before = fs::read_to_string(work.join(NORA))?;
    let file = bring(&engine, NORA, "Retrato.PNG")?;
    let view = edit(
        &engine,
        NORA,
        &RootMediaEdit::SetPicture { file: file.clone() },
    )?;
    assert_eq!(file, "nora-vance.assets/retrato.png");
    assert_eq!(view.summary.picture.as_deref(), Some(file.as_str()));
    let after = fs::read_to_string(work.join(NORA))?;
    assert_ne!(after, before);
    assert!(after.contains("x-vivarium-alias: [Nora] # as printed"));
    assert!(after.contains("unknown: {a: 'yes', b: [1, 2]}"));
    assert!(after.contains("x-other-tool: \"kept exactly\""));
    assert_eq!(
        body(&after),
        body(&before),
        "the author's text is untouched"
    );
    assert_eq!(
        after.replace(&format!("x-vivarium-picture: \"{file}\"\n"), ""),
        before
    );
    assert!(
        work.join("roots/characters/nora-vance.assets/retrato.png")
            .is_file()
    );
    Ok(())
}

#[test]
fn what_the_picture_shows_goes_and_a_new_picture_forgets_it() -> Test {
    let (_space, engine, _work) = tidewater()?;
    let first = bring(&engine, NORA, "a.png")?;
    let second = bring(&engine, NORA, "b.png")?;
    edit(&engine, NORA, &RootMediaEdit::SetPicture { file: first })?;
    let view = edit(
        &engine,
        NORA,
        &RootMediaEdit::SetPictureAlt {
            alt: "Nora en la ventana".into(),
        },
    )?;
    assert_eq!(
        view.media.picture_alt.as_deref(),
        Some("Nora en la ventana")
    );
    let view = edit(
        &engine,
        NORA,
        &RootMediaEdit::SetPicture {
            file: second.clone(),
        },
    )?;
    assert_eq!(view.summary.picture.as_deref(), Some(second.as_str()));
    assert_eq!(view.media.picture_alt, None);
    Ok(())
}

#[test]
fn taking_the_picture_away_leaves_the_file_in_the_folder() -> Test {
    let (_space, engine, work) = tidewater()?;
    let before = fs::read_to_string(work.join(NORA))?;
    let file = bring(&engine, NORA, "a.png")?;
    edit(&engine, NORA, &RootMediaEdit::SetPicture { file })?;
    let view = edit(&engine, NORA, &RootMediaEdit::ClearPicture)?;
    assert_eq!(view.summary.picture, None);
    assert_eq!(fs::read_to_string(work.join(NORA))?, before);
    assert!(
        work.join("roots/characters/nora-vance.assets/a.png")
            .is_file()
    );
    Ok(())
}

#[test]
fn a_cover_is_a_picture_and_comes_and_goes_alone() -> Test {
    let (_space, engine, _work) = tidewater()?;
    let file = bring(&engine, NORA, "wide.jpg")?;
    let view = edit(
        &engine,
        NORA,
        &RootMediaEdit::SetCover { file: file.clone() },
    )?;
    assert_eq!(view.media.cover.as_deref(), Some(file.as_str()));
    assert_eq!(view.summary.picture, None);
    let view = edit(&engine, NORA, &RootMediaEdit::ClearCover)?;
    assert_eq!(view.media.cover, None);
    let sound = bring(&engine, NORA, "voice.m4a")?;
    let refused = edit(&engine, NORA, &RootMediaEdit::SetCover { file: sound });
    assert!(
        matches!(refused, Err(EngineError::Invalid(_))),
        "{refused:?}"
    );
    Ok(())
}

#[test]
fn only_a_file_of_the_roots_own_folder_can_be_pointed_at() -> Test {
    let (_space, engine, work) = tidewater()?;
    let theirs = bring(&engine, THEO, "theo.png")?;
    let wrong = [
        format!(
            "../theo.assets/{}",
            theirs.rsplit('/').next().unwrap_or_default()
        ),
        "theo.assets/theo.png".to_owned(),
        "nora-vance.assets/../../../nora-vance.md".to_owned(),
        "/etc/passwd.png".to_owned(),
        "nora-vance.assets/.hidden.png".to_owned(),
        "nora-vance.assets/missing.png".to_owned(),
        "nora-vance.md".to_owned(),
    ];
    for file in wrong {
        let before = fs::read_to_string(work.join(NORA))?;
        let refused = edit(
            &engine,
            NORA,
            &RootMediaEdit::SetPicture { file: file.clone() },
        );
        assert!(refused.is_err(), "{file} must be refused");
        assert_eq!(fs::read_to_string(work.join(NORA))?, before);
    }
    Ok(())
}

#[test]
fn the_gallery_keeps_its_order_captions_and_files() -> Test {
    let (_space, engine, work) = tidewater()?;
    for (name, caption) in [
        ("casa.png", "La casa"),
        ("voz.m4a", ""),
        ("paseo.mp4", "El paseo"),
    ] {
        let file = bring(&engine, NORA, name)?;
        edit(
            &engine,
            NORA,
            &RootMediaEdit::AddMedia {
                file,
                caption: caption.into(),
            },
        )?;
    }
    let view = edit(
        &engine,
        NORA,
        &RootMediaEdit::CaptionMedia {
            row: 1,
            caption: "Cómo suena".into(),
        },
    )?;
    let kinds: Vec<_> = view.media.items.iter().map(|item| item.kind).collect();
    assert_eq!(
        kinds,
        [
            RootMediaKind::Image,
            RootMediaKind::Audio,
            RootMediaKind::Video
        ]
    );
    let view = edit(&engine, NORA, &RootMediaEdit::MoveMedia { from: 2, to: 0 })?;
    let captions: Vec<_> = view
        .media
        .items
        .iter()
        .map(|item| item.caption.as_str())
        .collect();
    assert_eq!(captions, ["El paseo", "La casa", "Cómo suena"]);
    let view = edit(&engine, NORA, &RootMediaEdit::RemoveMedia { row: 0 })?;
    assert_eq!(view.media.items.len(), 2);
    assert!(
        work.join("roots/characters/nora-vance.assets/paseo.mp4")
            .is_file(),
        "the file stays"
    );
    assert!(edit(&engine, NORA, &RootMediaEdit::RemoveMedia { row: 7 }).is_err());
    Ok(())
}

#[test]
fn an_emptied_gallery_leaves_no_trace_in_the_header() -> Test {
    let (_space, engine, work) = tidewater()?;
    let before = fs::read_to_string(work.join(NORA))?;
    let file = bring(&engine, NORA, "casa.png")?;
    edit(
        &engine,
        NORA,
        &RootMediaEdit::AddMedia {
            file,
            caption: String::new(),
        },
    )?;
    let view = edit(&engine, NORA, &RootMediaEdit::RemoveMedia { row: 0 })?;
    assert!(view.media.items.is_empty());
    assert_eq!(fs::read_to_string(work.join(NORA))?, before);
    Ok(())
}

#[test]
fn a_stale_revision_is_refused_and_nothing_is_written() -> Test {
    let (_space, engine, work) = tidewater()?;
    let file = bring(&engine, NORA, "a.png")?;
    let view = engine.open_root(WORK, NORA)?;
    fs::write(
        work.join(NORA),
        format!(
            "{}\nChanged outside.\n",
            fs::read_to_string(work.join(NORA))?
        ),
    )?;
    let refused = engine.edit_root_media(
        WORK,
        NORA,
        &view.revision,
        &RootMediaEdit::SetPicture { file },
    );
    assert!(
        matches!(refused, Err(EngineError::ExternalEditConflict)),
        "{refused:?}"
    );
    assert!(!fs::read_to_string(work.join(NORA))?.contains("x-vivarium-picture"));
    Ok(())
}

#[test]
fn renaming_a_root_keeps_its_media_where_they_are() -> Test {
    let (_space, engine, work) = tidewater()?;
    let file = bring(&engine, NORA, "a.png")?;
    edit(
        &engine,
        NORA,
        &RootMediaEdit::SetPicture { file: file.clone() },
    )?;
    let view = engine.open_root(WORK, NORA)?;
    let renamed = engine.rename_root(WORK, NORA, &view.revision, "Nora Vance-Ortiz")?;
    assert_eq!(renamed.summary.picture.as_deref(), Some(file.as_str()));
    assert!(
        work.join("roots/characters/nora-vance.assets/a.png")
            .is_file()
    );
    let catalogue = engine.list_roots(WORK)?;
    assert!(
        catalogue
            .groups
            .iter()
            .all(|group| !group.id.ends_with(".assets"))
    );
    Ok(())
}

#[test]
fn a_media_folder_is_not_a_group_of_roots() -> Test {
    let (_space, engine, _work) = tidewater()?;
    bring(&engine, NORA, "a.png")?;
    let catalogue = engine.list_roots(WORK)?;
    assert!(
        catalogue
            .groups
            .iter()
            .all(|group| !group.name.contains("assets"))
    );
    assert!(
        catalogue
            .roots
            .iter()
            .all(|root| !root.id.contains(".assets"))
    );
    Ok(())
}

/// Whether the picture of a root, followed from where the root now is, is a file.
fn reaches(work: &Path, view: &RootView) -> Result<bool, Box<dyn Error>> {
    let picture = view.summary.picture.as_deref().ok_or("the picture")?;
    let folder = Path::new(&view.summary.id).parent().ok_or("the folder")?;
    Ok(work.join(folder).join(picture).is_file())
}

/// A group of characters the author made, by its id.
fn group_of_characters(engine: &Engine) -> Result<String, Box<dyn Error>> {
    engine.create_root_group(WORK, "Character", "Tripulación")?;
    let catalogue = engine.list_roots(WORK)?;
    let group = catalogue
        .groups
        .iter()
        .find(|group| group.name == "Tripulación");
    Ok(group.ok_or("the group")?.id.clone())
}

/// A root with a picture, a cover and a sound in its gallery, moved into a new group: the moved root and the group's folder.
fn moved_with_media(engine: &Engine) -> Result<(RootView, String), Box<dyn Error>> {
    let file = bring(engine, NORA, "a.png")?;
    edit(engine, NORA, &RootMediaEdit::SetPicture { file })?;
    let cover = bring(engine, NORA, "wide.png")?;
    edit(engine, NORA, &RootMediaEdit::SetCover { file: cover })?;
    let voice = bring(engine, NORA, "voz.m4a")?;
    edit(
        engine,
        NORA,
        &RootMediaEdit::AddMedia {
            file: voice,
            caption: "Voz".into(),
        },
    )?;
    let group = group_of_characters(engine)?;
    let view = engine.open_root(WORK, NORA)?;
    let moved = engine.move_root_to_group(WORK, "Character", NORA, &group, &view.revision)?;
    Ok((moved, group))
}

/// roots-media-8: moving a root carries its media folder with it, leaves nothing behind and keeps every path as it was.
#[test]
fn a_root_that_moves_to_a_group_takes_its_media_folder_with_it() -> Test {
    let (_space, engine, work) = tidewater()?;
    let (moved, group) = moved_with_media(&engine)?;
    assert!(reaches(&work, &moved)?);
    assert_eq!(
        moved.summary.picture.as_deref(),
        Some("nora-vance.assets/a.png"),
        "the paths are as they were"
    );
    let folder = work.join(&group).join("nora-vance.assets");
    let mut held: Vec<_> = fs::read_dir(&folder)?
        .flatten()
        .map(|entry| entry.file_name().to_string_lossy().into_owned())
        .collect();
    held.sort();
    assert_eq!(held, ["a.png", "voz.m4a", "wide.png"]);
    assert!(
        !work.join("roots/characters/nora-vance.assets").exists(),
        "nothing is left behind"
    );
    assert_eq!(moved.media.items.len(), 1);
    assert!(work.join(&group).join(&moved.media.items[0].file).is_file());
    assert!(
        work.join(&group)
            .join(moved.media.cover.as_deref().ok_or("cover")?)
            .is_file()
    );
    Ok(())
}

/// A root with a picture whose move into a new group stops once the root is in its new place, as a crash there would: the group.
fn stopped_move(engine: &Engine) -> Result<String, Box<dyn Error>> {
    let file = bring(engine, NORA, "a.png")?;
    edit(engine, NORA, &RootMediaEdit::SetPicture { file })?;
    let group = group_of_characters(engine)?;
    let view = engine.open_root(WORK, NORA)?;
    store::stop_after_the_root(true);
    let stopped = engine.move_root_to_group(WORK, "Character", NORA, &group, &view.revision);
    store::stop_after_the_root(false);
    assert!(stopped.is_err(), "the move went on past the root");
    Ok(group)
}

/// roots-media-move-crash-window: a move that stops once the root is in its new place, and before its pictures follow, is finished
/// when the work opens again: the pictures go where the root is and nothing stays behind.
#[test]
fn a_move_stopped_between_the_root_and_its_pictures_is_finished_when_the_work_opens() -> Test {
    let (_space, engine, work) = tidewater()?;
    let group = stopped_move(&engine)?;
    let moved_id = format!("{group}/nora-vance.md");
    assert!(
        work.join(&moved_id).is_file(),
        "the root is in its new place"
    );
    let left = work.join("roots/characters/nora-vance.assets/a.png");
    assert!(left.is_file(), "its picture is still in the old folder");

    engine.open_work(WORK)?;

    let moved = engine.open_root(WORK, &moved_id)?;
    assert!(reaches(&work, &moved)?, "the picture followed the root");
    assert_eq!(
        fs::read(work.join(&group).join("nora-vance.assets/a.png"))?,
        PNG
    );
    assert!(
        !work.join("roots/characters/nora-vance.assets").exists(),
        "nothing is left behind"
    );
    Ok(())
}

/// A stopped move whose pictures cannot follow (their place is taken meanwhile) leaves them where they are and the work opens.
#[test]
fn a_stopped_move_whose_pictures_cannot_follow_leaves_them_where_they_are() -> Test {
    let (_space, engine, work) = tidewater()?;
    let group = stopped_move(&engine)?;
    let taken = work.join(&group).join("nora-vance.assets/other.png");
    fs::create_dir_all(taken.parent().ok_or("the folder")?)?;
    fs::write(&taken, b"other")?;

    engine.open_work(WORK)?;

    assert!(
        work.join("roots/characters/nora-vance.assets/a.png")
            .is_file()
    );
    assert_eq!(fs::read(&taken)?, b"other");
    assert!(!work.join(".vivarium/tmp/root-move.json").exists());
    let other = engine.open_root(WORK, THEO)?;
    let theo = engine.move_root_to_group(WORK, "Character", THEO, &group, &other.revision)?;
    assert_eq!(
        theo.summary.id,
        format!("{group}/theo.md"),
        "the next move is not held back"
    );
    Ok(())
}

/// Every picture file under the work's roots, by its path in the work.
fn pictures_of(work: &Path) -> Result<Vec<String>, Box<dyn Error>> {
    let mut found = Vec::new();
    let mut folders = vec![work.join("roots")];
    while let Some(folder) = folders.pop() {
        for entry in fs::read_dir(&folder)? {
            let path = entry?.path();
            if path.is_dir() {
                folders.push(path);
            } else if path.extension().is_some_and(|ext| ext == "png") {
                found.push(path.strip_prefix(work)?.to_string_lossy().into_owned());
            }
        }
    }
    found.sort();
    Ok(found)
}

/// After a stopped move whose root is then gone, opening the work and moving another root both work, and
/// every picture is where it was.
fn a_later_move_goes_through(engine: &Engine, work: &Path, pictures: &[String]) -> Test {
    engine.open_work(WORK)?;
    assert!(
        !work.join(".vivarium/tmp/root-move.json").exists(),
        "the journal is still there"
    );
    engine.create_root_group(WORK, "Character", "Otra tripulación")?;
    let other = engine.open_root(WORK, THEO)?;
    let groups = engine.list_roots(WORK)?.groups;
    let next = groups
        .iter()
        .find(|one| one.name == "Otra tripulación")
        .ok_or("the group")?;
    let theo = engine.move_root_to_group(WORK, "Character", THEO, &next.id, &other.revision)?;
    assert_eq!(theo.summary.id, format!("{}/theo.md", next.id));
    assert_eq!(pictures_of(work)?, pictures, "a picture moved or went");
    Ok(())
}

/// A move whose pictures were refused, and whose root the author then deleted at its new place, is settled when the work
/// opens: the journal goes, the pictures stay where they are, and the next move is not held back.
#[test]
fn a_stopped_move_whose_root_was_deleted_is_settled_and_keeps_every_picture() -> Test {
    let (space, engine, work) = tidewater()?;
    keep_versions(space.path())?;
    let group = stopped_move(&engine)?;
    let pictures = pictures_of(&work)?;
    let moved = format!("{group}/nora-vance.md");
    let view = engine.open_root(WORK, &moved)?;
    engine.delete_root(WORK, &moved, &view.revision)?;
    assert!(!work.join(&moved).exists());

    a_later_move_goes_through(&engine, &work, &pictures)
}

/// The same when the author took away, in Finder, the whole group the root was moved into.
#[test]
fn a_stopped_move_whose_group_was_taken_away_is_settled_and_keeps_every_picture() -> Test {
    let (_space, engine, work) = tidewater()?;
    let group = stopped_move(&engine)?;
    let pictures = pictures_of(&work)?;
    fs::remove_dir_all(work.join(&group))?;

    a_later_move_goes_through(&engine, &work, &pictures)
}

/// A root with a picture and a group of characters whose folder for its media is already taken by another file.
fn with_taken_folder(engine: &Engine, work: &Path) -> Result<String, Box<dyn Error>> {
    let file = bring(engine, NORA, "a.png")?;
    edit(engine, NORA, &RootMediaEdit::SetPicture { file })?;
    let group = group_of_characters(engine)?;
    fs::create_dir_all(work.join(&group).join("nora-vance.assets"))?;
    fs::write(
        work.join(&group).join("nora-vance.assets/other.png"),
        b"other",
    )?;
    Ok(group)
}

/// A taken place for the folder is never overwritten: the media then stay where they were and the paths lead back to them.
#[test]
fn a_taken_media_folder_is_not_touched_by_a_move() -> Test {
    let (_space, engine, work) = tidewater()?;
    let group = with_taken_folder(&engine, &work)?;
    let view = engine.open_root(WORK, NORA)?;
    let moved = engine.move_root_to_group(WORK, "Character", NORA, &group, &view.revision)?;
    assert!(reaches(&work, &moved)?);
    assert!(
        work.join("roots/characters/nora-vance.assets/a.png")
            .is_file()
    );
    assert_eq!(
        fs::read(work.join(&group).join("nora-vance.assets/other.png"))?,
        b"other"
    );
    Ok(())
}

#[test]
fn deleting_a_root_leaves_its_media_folder_in_place() -> Test {
    let (space, engine, work) = tidewater()?;
    keep_versions(space.path())?;
    let file = bring(&engine, THEO, "a.png")?;
    edit(&engine, THEO, &RootMediaEdit::SetPicture { file })?;
    let view = engine.open_root(WORK, THEO)?;
    engine.delete_root(WORK, THEO, &view.revision)?;
    assert!(!work.join(THEO).exists());
    assert!(work.join("roots/characters/theo.assets/a.png").is_file());
    Ok(())
}

#[test]
fn the_files_of_a_branch_cannot_be_given_a_picture() -> Test {
    let (_space, engine, _work) = tidewater()?;
    let refused = engine.edit_root_media(
        WORK,
        "branches/ep3-harvest-festival/branch.md",
        "x",
        &RootMediaEdit::ClearPicture,
    );
    assert!(refused.is_err());
    Ok(())
}

/// roots-media-10: what a root says to the team (the file `read_root` returns, as the model reads it) holds its pictures as words
/// where its text begins, and no path to a file.
#[test]
fn the_team_reads_a_roots_pictures_as_words() -> Test {
    let (_space, engine, work) = tidewater()?;
    let file = bring(&engine, NORA, "a.png")?;
    edit(&engine, NORA, &RootMediaEdit::SetPicture { file })?;
    edit(
        &engine,
        NORA,
        &RootMediaEdit::SetPictureAlt {
            alt: "Nora en la ventana".into(),
        },
    )?;
    let voice = bring(&engine, NORA, "voz.m4a")?;
    edit(
        &engine,
        NORA,
        &RootMediaEdit::AddMedia {
            file: voice,
            caption: "Cómo suena cuando miente".into(),
        },
    )?;
    let directory = Directory::open(&work)?;
    let source = roots::agent_root(&directory, NORA).ok_or("the root cannot be read")?;
    let said = roots::for_the_model(&source);
    assert!(said.contains("[imagen: Nora en la ventana]\n[audio: Cómo suena cuando miente]"));
    assert!(
        !said.contains("nora-vance.assets"),
        "no path to a file goes to the team"
    );
    assert!(said.contains("x-vivarium-alias: [Nora] # as printed"));
    assert!(said.ends_with("Miró el agua.\n"));
    Ok(())
}

/// A folder outside the work, with a file in it that must stay as it is.
fn decoy() -> Result<(tempfile::TempDir, PathBuf), Box<dyn Error>> {
    let out = tempfile::tempdir()?;
    let file = out.path().join("secret.png");
    fs::write(&file, b"outside")?;
    Ok((out, file))
}

/// A root with a picture, and a group of characters for it to move to.
fn with_picture_and_group(engine: &Engine) -> Result<String, Box<dyn Error>> {
    let file = bring(engine, NORA, "a.png")?;
    edit(engine, NORA, &RootMediaEdit::SetPicture { file })?;
    group_of_characters(engine)
}

fn move_nora(engine: &Engine, group: &str) -> Result<RootView, Box<dyn Error>> {
    let view = engine.open_root(WORK, NORA)?;
    Ok(engine.move_root_to_group(WORK, "Character", NORA, group, &view.revision)?)
}

/// A link where the media folder would go counts as taken: nothing is moved, and nothing outside the work is touched.
#[test]
fn a_link_as_the_target_media_folder_is_taken_and_never_followed() -> Test {
    let (_space, engine, work) = tidewater()?;
    let group = with_picture_and_group(&engine)?;
    let (out, secret) = decoy()?;
    std::os::unix::fs::symlink(out.path(), work.join(&group).join("nora-vance.assets"))?;
    let moved = move_nora(&engine, &group)?;
    assert!(
        work.join("roots/characters/nora-vance.assets/a.png")
            .is_file(),
        "the files stay where they were"
    );
    assert!(reaches(&work, &moved)?, "and the paths lead back to them");
    assert_eq!(
        (fs::read_dir(out.path())?.count(), fs::read(&secret)?),
        (1, b"outside".to_vec())
    );
    Ok(())
}

/// A link inside the source folder is not a file of the root: it is not moved, and what it points to is not touched.
#[test]
fn a_link_inside_the_media_folder_is_not_moved_or_followed() -> Test {
    let (_space, engine, work) = tidewater()?;
    let group = with_picture_and_group(&engine)?;
    let (_out, secret) = decoy()?;
    let link = work.join("roots/characters/nora-vance.assets/link.png");
    std::os::unix::fs::symlink(&secret, &link)?;
    let moved = move_nora(&engine, &group)?;
    let target = work.join(&group).join("nora-vance.assets");
    assert!(target.join("a.png").is_file() && !target.join("link.png").exists());
    assert!(fs::symlink_metadata(&link)?.file_type().is_symlink());
    assert_eq!(fs::read(&secret)?, b"outside");
    assert!(reaches(&work, &moved)?);
    Ok(())
}

/// What the root's text says about a picture, as the author wrote it: a media line of its body.
const BODY_LINE: &str = "![Retrato](nora-vance.assets/a.png)";

/// A root with a picture and a media line in its text, and a group for it to move to.
fn with_picture_in_the_text(engine: &Engine, work: &Path) -> Result<String, Box<dyn Error>> {
    let group = with_picture_and_group(engine)?;
    let text = fs::read_to_string(work.join(NORA))?;
    fs::write(work.join(NORA), format!("{text}\n{BODY_LINE}\n"))?;
    Ok(group)
}

/// Whether the media line of the moved root's text leads to a file.
fn body_line_reaches(work: &Path, moved: &RootView) -> Result<bool, Box<dyn Error>> {
    let text = fs::read_to_string(work.join(&moved.summary.id))?;
    let line = text
        .lines()
        .find(|line| line.starts_with("![Retrato]("))
        .ok_or("the line")?;
    let path = line.trim_start_matches("![Retrato](").trim_end_matches(')');
    Ok(work
        .join(&moved.summary.id)
        .parent()
        .ok_or("folder")?
        .join(path)
        .is_file())
}

/// engine bug review 2: a media line of the root's text follows its folder when the stem changes.
#[test]
fn a_picture_in_the_text_still_shows_when_the_root_takes_another_stem() -> Test {
    let (_space, engine, work) = tidewater()?;
    let group = with_picture_in_the_text(&engine, &work)?;
    fs::write(
        work.join(&group).join("nora-vance.md"),
        "---\ntype: Character\ntitle: Other\n---\n\nOther.\n",
    )?;
    let moved = move_nora(&engine, &group)?;
    assert!(
        moved.summary.id.ends_with("nora-vance-2.md"),
        "{}",
        moved.summary.id
    );
    assert!(body_line_reaches(&work, &moved)?);
    assert!(reaches(&work, &moved)?);
    Ok(())
}

/// engine bug review 2: and when the folder could not be carried, the line leads back to where the files are.
#[test]
fn a_picture_in_the_text_still_shows_when_the_folder_stays() -> Test {
    let (_space, engine, work) = tidewater()?;
    let group = with_picture_in_the_text(&engine, &work)?;
    fs::create_dir_all(work.join(&group).join("nora-vance.assets"))?;
    fs::write(
        work.join(&group).join("nora-vance.assets/other.png"),
        b"other",
    )?;
    let moved = move_nora(&engine, &group)?;
    assert!(body_line_reaches(&work, &moved)?);
    let text = fs::read_to_string(work.join(&moved.summary.id))?;
    assert!(text.contains("](../nora-vance.assets/a.png)"));
    Ok(())
}
