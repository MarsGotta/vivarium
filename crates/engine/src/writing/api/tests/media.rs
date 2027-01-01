//! Copying media in beside a document and reading it back for the screen, over the Tidewater fixture.

use std::error::Error;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::mpsc;

use crate::base::error::EngineError;
use crate::engine::Engine;
use crate::roots;
use crate::roots::payload::RootFieldEdit;
use crate::store::Directory;
use crate::text::payload::{Block, LeftBlock, MediaBlockKind, WorkBlockKind};

type Test = Result<(), Box<dyn Error>>;

const WORK: &str = "tidewater";
const NORA: &str = "roots/characters/nora-vance.md";
const BRANCH: &str = "branches/ep3-harvest-festival/branch.md";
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
    fs::write(work.join("tone.md"), "---\ntype: Tone\n---\n\nSobrio.\n")?;
    let (events, _inbox) = mpsc::channel();
    let engine = Engine::start(events, || "2026-12-17T10:00:00Z".to_owned())?;
    engine.open_space(space.path());
    engine.open_work(WORK)?;
    engine.serve_work(WORK);
    Ok((space, engine, work))
}

#[test]
fn a_file_is_copied_in_beside_its_owner_under_a_safe_name() -> Test {
    let (_space, engine, work) = tidewater()?;
    let path = engine.import_media(Some(WORK), NORA, "Retrato de Nora (1).JPG", PNG)?;
    assert_eq!(path, "nora-vance.assets/retrato-de-nora-1.jpg");
    assert_eq!(
        fs::read(work.join("roots/characters/nora-vance.assets/retrato-de-nora-1.jpg"))?,
        PNG
    );
    Ok(())
}

#[test]
fn a_name_that_is_taken_gets_a_number_and_nothing_is_replaced() -> Test {
    let (_space, engine, work) = tidewater()?;
    let first = engine.import_media(Some(WORK), NORA, "a.png", b"one")?;
    let second = engine.import_media(Some(WORK), NORA, "A.png", b"two")?;
    let third = engine.import_media(Some(WORK), NORA, "a.png", b"three")?;
    assert_eq!(first, "nora-vance.assets/a.png");
    assert_eq!(second, "nora-vance.assets/a-2.png");
    assert_eq!(third, "nora-vance.assets/a-3.png");
    let folder = work.join("roots/characters/nora-vance.assets");
    assert_eq!(fs::read(folder.join("a.png"))?, b"one");
    assert_eq!(fs::read(folder.join("a-3.png"))?, b"three");
    Ok(())
}

#[test]
fn a_name_that_climbs_out_of_the_folder_stays_in_it() -> Test {
    let (space, engine, work) = tidewater()?;
    let path = engine.import_media(Some(WORK), NORA, "../../../evil.png", PNG)?;
    assert_eq!(path, "nora-vance.assets/evil.png");
    assert!(
        work.join("roots/characters/nora-vance.assets/evil.png")
            .is_file()
    );
    assert!(!space.path().join("evil.png").exists());
    Ok(())
}

#[test]
fn the_owner_decides_what_may_hold_media() -> Test {
    let (_space, engine, _work) = tidewater()?;
    let refuses = |owner: &str| engine.import_media(Some(WORK), owner, "a.png", PNG);
    assert!(matches!(
        refuses("/etc/passwd.md"),
        Err(EngineError::Invalid(_))
    ));
    assert!(matches!(
        refuses("roots/../index.md"),
        Err(EngineError::Invalid(_))
    ));
    assert!(matches!(
        refuses("../other.md"),
        Err(EngineError::Invalid(_))
    ));
    assert!(matches!(
        refuses(".vivarium/notes.md"),
        Err(EngineError::Invalid(_))
    ));
    assert!(matches!(
        refuses("roots/characters/nora-vance.txt"),
        Err(EngineError::Invalid(_))
    ));
    assert!(matches!(
        refuses("roots/characters/missing.md"),
        Err(EngineError::NotFound(_))
    ));
    assert!(matches!(
        refuses("roots/characters"),
        Err(EngineError::Invalid(_))
    ));
    assert!(refuses("tone.md").is_ok());
    Ok(())
}

#[test]
fn a_note_beside_the_branches_and_a_branch_hold_media() -> Test {
    let (_space, engine, work) = tidewater()?;
    fs::write(work.join("branches/notes.md"), "Notes.\n")?;
    let path = engine.import_media(Some(WORK), "branches/notes.md", "map.png", PNG)?;
    assert_eq!(path, "notes.assets/map.png");
    // P20: a branch takes every block too.
    let path = engine.import_media(Some(WORK), BRANCH, "map.png", PNG)?;
    assert_eq!(path, "branch.assets/map.png");
    Ok(())
}

#[test]
fn a_symlinked_owner_or_folder_is_not_followed() -> Test {
    let (space, engine, work) = tidewater()?;
    let outside = tempfile::tempdir()?;
    fs::write(outside.path().join("x.md"), "x\n")?;
    std::os::unix::fs::symlink(outside.path().join("x.md"), work.join("linked.md"))?;
    assert!(
        engine
            .import_media(Some(WORK), "linked.md", "a.png", PNG)
            .is_err()
    );
    std::os::unix::fs::symlink(
        outside.path(),
        work.join("roots/characters/nora-vance.assets"),
    )?;
    assert!(engine.import_media(Some(WORK), NORA, "a.png", PNG).is_err());
    assert!(!outside.path().join("a.png").exists());
    assert!(space.path().exists());
    Ok(())
}

#[test]
fn files_that_are_not_shown_are_refused_with_the_reason() -> Test {
    let (_space, engine, work) = tidewater()?;
    let import = |name: &str, bytes: &[u8]| engine.import_media(Some(WORK), NORA, name, bytes);
    assert!(matches!(import("a.heic", PNG), Err(EngineError::MediaHeic)));
    assert!(matches!(
        import("a.pdf", PNG),
        Err(EngineError::MediaUnsupported)
    ));
    assert!(matches!(
        import("noextension", PNG),
        Err(EngineError::MediaUnsupported)
    ));
    assert!(matches!(
        import("a.png", b""),
        Err(EngineError::MediaUnsupported)
    ));
    let big = vec![0u8; 50 * 1024 * 1024 + 1];
    assert!(matches!(
        import("a.mp4", &big),
        Err(EngineError::MediaTooBig)
    ));
    assert!(!work.join("roots/characters/nora-vance.assets").exists());
    Ok(())
}

#[test]
fn a_document_of_the_space_holds_media_but_a_file_of_a_work_does_not() -> Test {
    let (space, engine, _work) = tidewater()?;
    fs::create_dir_all(space.path().join("voice"))?;
    fs::write(space.path().join("voice/guide.md"), "Guide.\n")?;
    let path = engine.import_media(None, "voice/guide.md", "a.png", PNG)?;
    assert_eq!(path, "guide.assets/a.png");
    assert!(space.path().join("voice/guide.assets/a.png").is_file());
    assert!(
        engine
            .import_media(None, "tidewater/tone.md", "a.png", PNG)
            .is_err()
    );
    Ok(())
}

#[test]
fn the_screen_is_shown_a_media_file_of_the_space() -> Test {
    let (_space, engine, _work) = tidewater()?;
    let path = engine.import_media(Some(WORK), NORA, "a.png", PNG)?;
    let shown = engine.media_slice(&format!("{WORK}/roots/characters/{path}"), None)?;
    assert_eq!(
        (shown.mime, shown.total, shown.start),
        ("image/png", PNG.len() as u64, 0)
    );
    assert_eq!(shown.bytes, PNG);
    Ok(())
}

/// Pictures in the places a screen must never be shown, and a picture outside the space that links reach.
fn forbidden(space: &Path, work: &Path, outside: &Path) -> Test {
    fs::write(outside.join("secret.png"), PNG)?;
    fs::create_dir_all(space.join(".vivarium/cache"))?;
    fs::write(space.join(".vivarium/cache/thumb.png"), PNG)?;
    fs::create_dir_all(work.join(".git"))?;
    fs::write(work.join(".git/pic.png"), PNG)?;
    std::os::unix::fs::symlink(outside.join("secret.png"), work.join("linked.png"))?;
    std::os::unix::fs::symlink(outside, work.join("linked"))?;
    Ok(())
}

#[test]
fn the_screen_is_shown_nothing_outside_the_media_of_the_space() -> Test {
    let (space, engine, work) = tidewater()?;
    let outside = tempfile::tempdir()?;
    forbidden(space.path(), &work, outside.path())?;
    let secret = outside.path().join("secret.png").display().to_string();
    for path in [
        secret.as_str(),
        "../secret.png",
        "tidewater/../../secret.png",
        ".vivarium/cache/thumb.png",
        "tidewater/.git/pic.png",
        "tidewater/linked.png",
        "tidewater/linked/secret.png",
        "tidewater/index.md",
        "tidewater/missing.png",
        "",
    ] {
        assert!(
            engine.media_slice(path, None).is_err(),
            "{path} must not be shown"
        );
    }
    Ok(())
}

#[test]
fn a_player_asks_for_a_part_of_a_file() -> Test {
    let (_space, engine, _work) = tidewater()?;
    let bytes: Vec<u8> = (0..=99).collect();
    let path = engine.import_media(Some(WORK), NORA, "voice.m4a", &bytes)?;
    let id = format!("{WORK}/roots/characters/{path}");
    let part = engine.media_slice(&id, Some((10, Some(19))))?;
    assert_eq!((part.start, part.total, part.mime), (10, 100, "audio/mp4"));
    assert_eq!(part.bytes, &bytes[10..20]);
    let rest = engine.media_slice(&id, Some((90, None)))?;
    assert_eq!(rest.bytes, &bytes[90..]);
    assert!(engine.media_slice(&id, Some((100, None))).is_err());
    Ok(())
}

#[test]
fn nothing_is_shown_when_no_space_is_open() -> Test {
    let (events, _inbox) = mpsc::channel();
    let engine = Engine::start(events, || "2026-12-17T10:00:00Z".to_owned())?;
    assert!(matches!(
        engine.media_slice("a/b.png", None),
        Err(EngineError::NotASpace)
    ));
    assert!(matches!(
        engine.import_media(None, "a.md", "a.png", PNG),
        Err(EngineError::NotASpace)
    ));
    Ok(())
}

fn root_with_media(work: &Path) -> Test {
    fs::write(
        work.join("roots/characters/nora-vance.md"),
        "---\ntype: Character\ntitle: Nora Vance\nstatus: draft\nx-vivarium-alias: []\n---\n\nNora.\n\n![Nora en la ventana](nora-vance.assets/portrait.jpg)\n\n[Su voz](nora-vance.assets/voz.m4a)\n",
    )?;
    Ok(())
}

#[test]
fn a_root_shows_its_media_lines_as_media_blocks_and_saves_them_byte_for_byte() -> Test {
    use crate::roots::payload::RootEdits;
    use crate::text::payload::BlockEdit;
    let (_space, engine, work) = tidewater()?;
    root_with_media(&work)?;
    let opened = engine.open_root(WORK, NORA)?;
    let kinds: Vec<_> = opened
        .blocks
        .iter()
        .map(|block| match block {
            Block::Media {
                file_kind,
                text,
                path,
                ..
            } => Some((*file_kind, text.clone(), path.clone())),
            _ => None,
        })
        .collect();
    assert_eq!(
        kinds[1],
        Some((
            MediaBlockKind::Image,
            "Nora en la ventana".into(),
            "nora-vance.assets/portrait.jpg".into()
        ))
    );
    assert_eq!(kinds[2].as_ref().map(|k| k.0), Some(MediaBlockKind::Audio));
    let before = fs::read(work.join(NORA))?;
    let same: Vec<BlockEdit> = opened
        .blocks
        .into_iter()
        .map(Block::unchanged_edit)
        .collect();
    let edits = RootEdits {
        blocks: Some(same),
        ..crate::roots::payload::RootEdits::default()
    };
    engine.save_root(WORK, NORA, &opened.revision, edits)?;
    assert_eq!(fs::read(work.join(NORA))?, before);
    Ok(())
}

#[test]
fn a_caption_edit_changes_only_its_line_and_a_new_block_is_added() -> Test {
    use crate::roots::payload::RootEdits;
    use crate::text::payload::BlockEdit;
    let (_space, engine, work) = tidewater()?;
    root_with_media(&work)?;
    let opened = engine.open_root(WORK, NORA)?;
    let mut edits: Vec<BlockEdit> = opened
        .blocks
        .into_iter()
        .map(|block| match block {
            Block::Media {
                id,
                file_kind: MediaBlockKind::Image,
                path,
                ..
            } => crate::text::payload::BlockEdit::Media {
                id,
                file_kind: MediaBlockKind::Image,
                text: "De espaldas".into(),
                path,
            },
            other => other.unchanged_edit(),
        })
        .collect();
    edits.push(crate::text::payload::BlockEdit::Media {
        id: "new".into(),
        file_kind: MediaBlockKind::Video,
        text: "Rodaje".into(),
        path: "nora-vance.assets/rodaje.mov".into(),
    });
    let changes = RootEdits {
        blocks: Some(edits),
        ..crate::roots::payload::RootEdits::default()
    };
    engine.save_root(WORK, NORA, &opened.revision, changes)?;
    let text = fs::read_to_string(work.join(NORA))?;
    assert!(text.contains("![De espaldas](nora-vance.assets/portrait.jpg)\n"));
    assert!(
        text.ends_with(
            "[Su voz](nora-vance.assets/voz.m4a)\n\n[Rodaje](nora-vance.assets/rodaje.mov)\n"
        ),
        "{text}"
    );
    Ok(())
}

#[test]
fn a_document_and_a_branch_show_media_and_the_copy_for_publishing_leaves_it_out() -> Test {
    use crate::text::payload::BlockEdit;
    let (_space, engine, work) = tidewater()?;
    fs::write(
        work.join("tone.md"),
        "---\ntype: Tone\n---\n\nSobrio.\n\n![Mapa](tone.assets/map.png)\n",
    )?;
    let view = engine.open_branch(WORK, "tone.md")?;
    assert!(matches!(view.blocks.last(), Some(Block::Media { .. })));
    let part = engine.open_branch(WORK, "branches/ep3-harvest-festival/ch-05-iris/part-2.md")?;
    let mut edits: Vec<BlockEdit> = part.blocks.into_iter().map(Block::unchanged_edit).collect();
    edits.push(crate::text::payload::BlockEdit::Media {
        id: "new".into(),
        file_kind: MediaBlockKind::Image,
        text: "x".into(),
        path: "x.assets/x.png".into(),
    });
    let id = "branches/ep3-harvest-festival/ch-05-iris/part-2.md";
    let saved = engine.save_branch(WORK, id, edits, &part.revision, false, None)?;
    assert!(fs::read_to_string(work.join(id))?.ends_with("\n\n![x](x.assets/x.png)\n"));
    let shown = engine.open_branch(WORK, id)?;
    assert!(matches!(shown.blocks.last(), Some(Block::Media { .. })));
    let mut copied = String::new();
    let receipt = engine.copy_for_publishing(WORK, id, &saved.revision, |plain, _| {
        copied = plain.to_owned();
        Ok(())
    })?;
    assert!(!copied.contains("x.png"));
    assert_eq!(
        receipt.left,
        [LeftBlock {
            kind: WorkBlockKind::Image,
            count: 1
        }]
    );
    Ok(())
}

#[test]
fn a_file_of_any_format_is_attached_beside_its_owner_and_weighed_from_there() -> Test {
    let (_space, engine, work) = tidewater()?;
    let path = engine.import_attachment(Some(WORK), NORA, "Plano del muelle.PDF", b"%PDF-1.7")?;
    assert_eq!(path, "nora-vance.assets/plano-del-muelle.pdf");
    let file = work.join("roots/characters/nora-vance.assets/plano-del-muelle.pdf");
    assert_eq!(fs::read(file)?, b"%PDF-1.7");
    assert_eq!(engine.attachment_size(Some(WORK), NORA, &path)?, 8);
    Ok(())
}

#[test]
fn an_attachment_is_not_a_document_and_only_files_of_its_folder_are_weighed() -> Test {
    let (_space, engine, _work) = tidewater()?;
    assert!(
        engine
            .import_attachment(Some(WORK), NORA, "otra.md", b"# x")
            .is_err()
    );
    assert!(
        engine
            .import_attachment(Some(WORK), NORA, "nada.zip", b"")
            .is_err()
    );
    for link in [
        "nora-vance.md",
        "nora-vance.assets/../nora-vance.md",
        "nora-vance.assets/.hidden",
        "iris-calloway.assets/a.pdf",
        "/etc/hosts",
    ] {
        assert!(
            engine.attachment_size(Some(WORK), NORA, link).is_err(),
            "{link}"
        );
    }
    Ok(())
}

#[test]
fn a_root_read_for_a_view_stays_closed_and_a_field_changed_there_keeps_every_other_byte() -> Test {
    let (_space, engine, work) = tidewater()?;
    let before = fs::read_to_string(work.join(NORA))?;
    let seen = engine.peek_root(WORK, NORA)?;
    let value = seen
        .fields
        .iter()
        .find(|value| value.editable && !value.field.structured && !value.values.is_empty())
        .ok_or("no scalar field")?;
    let (key, old) = (value.field.key.clone(), value.values[0].clone());
    let edit = || RootFieldEdit {
        key: key.clone(),
        value: "Otra cosa".to_owned(),
    };
    engine.set_root_fields(WORK, NORA, &seen.revision, vec![edit()])?;
    let after = fs::read_to_string(work.join(NORA))?;
    assert_eq!(after, before.replacen(&old, "Otra cosa", 1));
    assert!(
        engine
            .set_root_fields(WORK, NORA, &seen.revision, vec![edit()])
            .is_err()
    );
    Ok(())
}

#[test]
fn a_markdown_file_in_a_folder_of_files_is_no_root() -> Test {
    let (_space, engine, work) = tidewater()?;
    let folder = work.join("roots/characters/nora-vance.assets");
    fs::create_dir_all(&folder)?;
    fs::write(
        folder.join("notas.md"),
        "---\ntype: Character\n---\n\nNo.\n",
    )?;
    let listed = engine.list_roots(WORK)?;
    assert!(listed.roots.iter().all(|root| !root.id.contains(".assets")));
    // Nor is it one for the team, listed or asked for by its path.
    let directory = Directory::open(&work)?;
    let sources = roots::root_sources(&directory);
    assert!(sources.iter().any(|root| root.id == NORA));
    assert!(sources.iter().all(|root| !root.id.contains(".assets")));
    let inside = "roots/characters/nora-vance.assets/notas.md";
    assert!(roots::agent_root(&directory, inside).is_none());
    Ok(())
}
