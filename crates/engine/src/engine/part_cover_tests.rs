//! The header image of a part, over the Tidewater fixture.

use std::error::Error;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::mpsc;

use super::Engine;
use crate::EngineError;

type Test = Result<(), Box<dyn Error>>;

const WORK: &str = "tidewater";
const PART: &str = "branches/ep3-harvest-festival/ch-05-iris/part-2.md";
const PUBLISHED: &str = "branches/ep3-harvest-festival/ch-05-iris/part-1.md";
const PNG: &[u8] = b"\x89PNG\r\n\x1a\nfake picture";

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
    copy(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("../../fixtures/tidewater-space"),
        space.path(),
    )?;
    let (events, _inbox) = mpsc::channel();
    let engine = Engine::start(events, || "2026-12-18T10:00:00Z".to_owned())?;
    engine.open_space(space.path());
    engine.open_work(WORK)?;
    engine.serve_work(WORK);
    let work = space.path().join(WORK);
    Ok((space, engine, work))
}

#[test]
fn a_part_takes_a_header_image_and_only_its_front_matter_changes() -> Test {
    let (_space, engine, work) = tidewater()?;
    let before = fs::read_to_string(work.join(PART))?;
    let opened = engine.open_branch(WORK, PART)?;
    assert!(opened.cover.is_none());
    let path = engine.import_part_cover(WORK, PART, "Cabecera del faro.JPG", PNG)?;
    assert_eq!(path, "part-2.assets/cabecera-del-faro.jpg");
    assert_eq!(
        fs::read(
            work.join(
                "branches/ep3-harvest-festival/ch-05-iris/part-2.assets/cabecera-del-faro.jpg"
            )
        )?,
        PNG
    );
    let set = engine.set_part_cover(WORK, PART, Some(&path), &opened.revision)?;
    assert_eq!(
        set.cover.as_ref().map(|c| c.path.as_str()),
        Some(path.as_str())
    );
    let after = fs::read_to_string(work.join(PART))?;
    let (old, new) = (
        before.split("\n---\n").collect::<Vec<_>>(),
        after.split("\n---\n").collect::<Vec<_>>(),
    );
    assert_eq!(old.last(), new.last(), "the text is as it was");
    assert!(after.contains("x-vivarium-cover: \"part-2.assets/cabecera-del-faro.jpg\""));
    Ok(())
}

#[test]
fn it_is_described_taken_away_and_the_file_comes_back_as_it_was() -> Test {
    let (_space, engine, work) = tidewater()?;
    let before = fs::read_to_string(work.join(PART))?;
    let opened = engine.open_branch(WORK, PART)?;
    let path = engine.import_part_cover(WORK, PART, "Cabecera del faro.JPG", PNG)?;
    let set = engine.set_part_cover(WORK, PART, Some(&path), &opened.revision)?;
    let said = engine.describe_part_cover(WORK, PART, "El faro al amanecer", &set.revision)?;
    assert_eq!(
        said.cover.and_then(|c| c.alt).as_deref(),
        Some("El faro al amanecer")
    );
    let reopened = engine.open_branch(WORK, PART)?;
    assert_eq!(reopened.cover.map(|c| c.path), Some(path));
    let gone = engine.set_part_cover(WORK, PART, None, &reopened.revision)?;
    assert!(gone.cover.is_none());
    assert_eq!(
        fs::read_to_string(work.join(PART))?,
        before,
        "taking it away gives the file back"
    );
    assert!(
        work.join("branches/ep3-harvest-festival/ch-05-iris/part-2.assets/cabecera-del-faro.jpg")
            .is_file(),
        "the file stays"
    );
    Ok(())
}

#[test]
fn a_published_part_takes_it_too_because_the_text_is_not_touched() -> Test {
    let (_space, engine, work) = tidewater()?;
    let opened = engine.open_branch(WORK, PUBLISHED)?;
    assert!(opened.locked);
    let path = engine.import_part_cover(WORK, PUBLISHED, "a.png", PNG)?;
    let set = engine.set_part_cover(WORK, PUBLISHED, Some(&path), &opened.revision)?;
    assert!(set.cover.is_some());
    assert!(fs::read_to_string(work.join(PUBLISHED))?.contains("x-vivarium-cover"));
    Ok(())
}

#[test]
fn only_a_picture_beside_the_part_is_a_cover_and_the_prose_still_takes_no_media() -> Test {
    let (_space, engine, _work) = tidewater()?;
    for (name, bytes) in [
        ("a.mp3", PNG.to_vec()),
        ("a.heic", PNG.to_vec()),
        ("a.pdf", PNG.to_vec()),
        ("a.png", Vec::new()),
    ] {
        assert!(
            engine.import_part_cover(WORK, PART, name, &bytes).is_err(),
            "{name}"
        );
    }
    assert!(matches!(
        engine.import_part_cover(WORK, PART, "a.png", &vec![0; 50 * 1024 * 1024 + 1]),
        Err(EngineError::MediaTooBig)
    ));
    assert!(matches!(
        engine.import_part_cover(WORK, "branches/nope.md", "a.png", PNG),
        Err(EngineError::NotFound(_))
    ));
    assert!(matches!(
        engine.import_part_cover(WORK, "tone.md", "a.png", PNG),
        Err(EngineError::NotFound(_))
    ));
    // Media inside the part's prose are still refused.
    assert!(matches!(
        engine.import_media(Some(WORK), PART, "a.png", PNG),
        Err(EngineError::MediaInBranch)
    ));
    let opened = engine.open_branch(WORK, PART)?;
    for path in [
        "../x.png",
        "/etc/a.png",
        "part-2.assets/../x.png",
        "other.assets/a.png",
        "part-2.assets/missing.png",
        "part-2.assets/a.mp3",
    ] {
        assert!(
            engine
                .set_part_cover(WORK, PART, Some(path), &opened.revision)
                .is_err(),
            "{path}"
        );
    }
    Ok(())
}

#[test]
fn a_stale_revision_is_refused_and_the_folder_of_pictures_is_no_branch() -> Test {
    let (_space, engine, _work) = tidewater()?;
    let opened = engine.open_branch(WORK, PART)?;
    let path = engine.import_part_cover(WORK, PART, "a.png", PNG)?;
    assert!(matches!(
        engine.set_part_cover(WORK, PART, Some(&path), "stale"),
        Err(EngineError::ExternalEditConflict)
    ));
    let view = engine.open_work(WORK)?;
    assert!(view.nodes.iter().all(|node| !node.id.contains(".assets")));
    assert_eq!(opened.id, PART);
    Ok(())
}

#[test]
fn the_publish_step_knows_the_picture_and_where_its_file_is() -> Test {
    let (space, engine, work) = tidewater()?;
    let opened = engine.open_branch(WORK, PART)?;
    let path = engine.import_part_cover(WORK, PART, "cabecera.png", PNG)?;
    engine.set_part_cover(WORK, PART, Some(&path), &opened.revision)?;
    // The publish step says there is a picture to upload and where it is.
    let info = engine.publish_info(WORK, PART)?;
    assert_eq!(
        info.cover.as_ref().map(|c| c.path.as_str()),
        Some("part-2.assets/cabecera.png")
    );
    let shown = engine.reveal_path(&crate::RevealTarget::PartCover {
        work_id: WORK.into(),
        branch_id: PART.into(),
    })?;
    assert!(shown.ends_with("part-2.assets/cabecera.png"), "{shown:?}");
    drop((space, work));
    Ok(())
}

#[test]
fn the_copied_text_never_holds_the_picture_and_the_outputs_put_it_at_the_top() -> Test {
    let (space, engine, work) = tidewater()?;
    let opened = engine.open_branch(WORK, PART)?;
    let path = engine.import_part_cover(WORK, PART, "cabecera.png", PNG)?;
    let set = engine.set_part_cover(WORK, PART, Some(&path), &opened.revision)?;
    let said = engine.describe_part_cover(WORK, PART, "El faro", &set.revision)?;
    // The copied text holds the prose and nothing of the picture.
    let mut copied = (String::new(), String::new());
    engine.copy_for_publishing(WORK, PART, &said.revision, "2026-12-18", |plain, html| {
        copied = (plain.to_owned(), html.to_owned());
        Ok(())
    })?;
    for text in [&copied.0, &copied.1] {
        assert!(
            !text.contains("cabecera") && !text.contains("assets") && !text.contains("<img"),
            "{text}"
        );
    }
    drop((space, work));
    Ok(())
}

/// The HTML an output run left for the part, after the part's picture was `with` or not.
fn html_of(engine: &Engine, folder: &Path, revision: &str) -> Result<String, Box<dyn Error>> {
    engine.write_outputs(WORK, PART, revision, "2026-12-18")?;
    Ok(fs::read_to_string(
        folder.join("ep3-harvest-festival-ch-05-iris-part-2.html"),
    )?)
}

/// The part open with a picture copied in, named and described «El faro»: the revision its file has now.
fn covered(engine: &Engine) -> Result<String, Box<dyn Error>> {
    let opened = engine.open_branch(WORK, PART)?;
    let path = engine.import_part_cover(WORK, PART, "cabecera.png", PNG)?;
    let set = engine.set_part_cover(WORK, PART, Some(&path), &opened.revision)?;
    Ok(engine
        .describe_part_cover(WORK, PART, "El faro", &set.revision)?
        .revision)
}

#[test]
fn the_outputs_put_the_picture_at_the_top() -> Test {
    let (_space, engine, _work) = tidewater()?;
    let revision = covered(&engine)?;
    let folder = tempfile::tempdir()?;
    engine.choose_outputs_folder(WORK, folder.path())?;
    let html = html_of(&engine, folder.path(), &revision)?;
    let body = html.split("<body>\n").nth(1).unwrap_or_default();
    assert!(
        body.starts_with("<img src=\"data:image/png;base64,"),
        "{body}"
    );
    assert!(
        body.lines()
            .next()
            .unwrap_or_default()
            .contains("alt=\"El faro\"")
    );
    // A part with no picture gives the output it always gave.
    let plain = engine.set_part_cover(WORK, PART, None, &revision)?;
    assert!(!html_of(&engine, folder.path(), &plain.revision)?.contains("<img"));
    Ok(())
}

const CHAPTER: &str = "branches/ep3-harvest-festival/ch-05-iris/branch.md";
const EPISODE: &str = "branches/ep3-harvest-festival/branch.md";

fn assert_cover(engine: &Engine, branch: &str, path: &str) -> Test {
    let cover = engine.open_branch(WORK, branch)?.cover;
    let cover = cover.as_ref().map(|c| (c.path.as_str(), c.alt.as_deref()));
    assert_eq!(cover, Some((path, Some("La plaza"))));
    Ok(())
}

/// The text under the front matter of a branch's file.
fn text_of(source: &str) -> Option<&str> {
    source.split("\n---\n").last()
}

/// The picture is copied in beside the branch, in `branch.assets/`, and the branch is opened with no header image.
fn import_cover(
    engine: &Engine,
    work: &Path,
    branch: &str,
    folder: &str,
) -> Result<String, Box<dyn Error>> {
    assert!(
        engine.open_branch(WORK, branch)?.cover.is_none(),
        "{branch}"
    );
    let path = engine.import_part_cover(WORK, branch, "Cabecera.png", PNG)?;
    assert_eq!(path, "branch.assets/cabecera.png");
    assert_eq!(fs::read(work.join(folder).join(&path))?, PNG);
    Ok(path)
}

/// Takes a header image through its whole life on one branch: set, described, read again and taken away.
fn cover_round(engine: &Engine, work: &Path, branch: &str, folder: &str) -> Test {
    let before = fs::read_to_string(work.join(branch))?;
    let opened = engine.open_branch(WORK, branch)?;
    assert!(
        !opened.level.children.is_empty(),
        "{branch} holds other branches"
    );
    let path = import_cover(engine, work, branch, folder)?;
    let set = engine.set_part_cover(WORK, branch, Some(&path), &opened.revision)?;
    let said = engine.describe_part_cover(WORK, branch, "La plaza", &set.revision)?;
    assert_cover(engine, branch, &path)?;
    let after = fs::read_to_string(work.join(branch))?;
    assert!(after.contains("x-vivarium-cover: \"branch.assets/cabecera.png\""));
    assert_eq!(text_of(&before), text_of(&after), "the text is as it was");
    let gone = engine.set_part_cover(WORK, branch, None, &said.revision)?;
    assert!(gone.cover.is_none());
    assert_eq!(fs::read_to_string(work.join(branch))?, before);
    Ok(())
}

/// Row `part-cover-for-chapters`: a branch that holds parts carries a header image like a part, in its own
/// `branch.md` with its file beside it in `branch.assets/`, and its text is never touched.
#[test]
fn a_chapter_and_an_episode_take_a_header_image_in_their_branch_file() -> Test {
    let (_space, engine, work) = tidewater()?;
    cover_round(
        &engine,
        &work,
        CHAPTER,
        "branches/ep3-harvest-festival/ch-05-iris",
    )?;
    cover_round(&engine, &work, EPISODE, "branches/ep3-harvest-festival")
}
