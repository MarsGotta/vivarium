//! The scenes of a text brought in: there a row of dashes changes scene, so the parts made of it have their
//! markers written, for the types that have scenes and no other.

use std::error::Error;
use std::fs;
use std::path::Path;

use vivarium_core::{Document, split};

use crate::bring_in::api::tests::migration_labels::{converted, started, wait_until_done};
use crate::bring_in::api::tests::migration_real::text;
use crate::engine::Engine;

type Test = Result<(), Box<dyn Error>>;

const MANUSCRIPT: &str = "noria/manuscrito/ep1-la-llegada.md";

/// The first words of each scene of the part whose file is `path`, as the engine lists them.
fn scenes_of(engine: &Engine, path: &str) -> Result<Vec<String>, Box<dyn Error>> {
    let (work, branch) = path.split_once('/').ok_or("no work")?;
    let part = engine
        .work_scenes(work)?
        .parts
        .into_iter()
        .find(|part| part.branch_id == branch)
        .ok_or_else(|| format!("{branch} is not listed"))?;
    Ok(part.scenes.into_iter().map(|scene| scene.excerpt).collect())
}

/// The body of a file with every scene marker taken out.
fn prose(file: &str) -> String {
    split(&Document::parse(file.to_owned()).without_scene_markers())
        .body
        .to_owned()
}

/// The path and the file of the branch that holds `words`.
fn branch_with(space: &Path, work: &str, words: &str) -> Result<(String, String), Box<dyn Error>> {
    let files = crate::bring_in::api::tests::migration_real::files(space)?;
    let prefix = format!("{work}/branches/");
    let path = files
        .keys()
        .filter(|path| path.starts_with(&prefix))
        .find(|path| text(&files, path).is_ok_and(|file| file.contains(words)))
        .ok_or_else(|| format!("no branch says «{words}»"))?;
    Ok((path.clone(), text(&files, path)?))
}

/// A part as it was brought in: its file and the first words of its scenes.
struct Part {
    file: String,
    scenes: Vec<String>,
}

/// The novel of the fixture with a part of each of its first two chapters cut into scenes, brought in.
fn novel_with_scenes() -> Result<[Part; 2], Box<dyn Error>> {
    let (_dir, space, engine) = started("labelled-space")?;
    let file = space.join(MANUSCRIPT);
    let written = fs::read_to_string(&file)?
        .replace(
            "El agua estaba quieta.",
            "El agua estaba quieta.\n\n---\n\nNadie remaba.",
        )
        .replace(
            "Barría el muelle.",
            "Barría el muelle.\n\n---\n\nLlegó la noche.",
        );
    fs::write(&file, written)?;
    converted(&engine, &space, "noria")?;
    let part = |words: &str| -> Result<Part, Box<dyn Error>> {
        let (path, file) = branch_with(&space, "noria", words)?;
        let scenes = scenes_of(&engine, &path)?;
        Ok(Part { file, scenes })
    };
    Ok([part("El agua estaba quieta.")?, part("Barría el muelle.")?])
}

#[test]
fn the_parts_cut_from_one_file_come_in_with_their_scenes() -> Test {
    let [first, second] = novel_with_scenes()?;
    assert_eq!(first.scenes, ["El agua estaba quieta.", "Nadie remaba."]);
    assert_eq!(second.scenes, ["Barría el muelle.", "Llegó la noche."]);
    assert!(prose(&first.file).contains("El agua estaba quieta.\n\n---\n\nNadie remaba."));
    assert!(prose(&second.file).contains("Barría el muelle.\n\n---\n\nLlegó la noche."));
    let again = novel_with_scenes()?.map(|part| part.file);
    assert_eq!(again, [first.file, second.file]);
    Ok(())
}

const STORY: &str = "# La barca\n\nLena empujó la barca.\n\n---\n\nSaúl no la vio.\n";
const POEM: &str = "# Marea\n\nLa sal en los dedos.\n\n---\n\nEl nombre en la espuma.\n";

/// The space of the fixture with a row of dashes in a story and in a poem, its loose texts brought in.
fn texts_with_rows() -> Result<(tempfile::TempDir, std::path::PathBuf, Engine), Box<dyn Error>> {
    let (dir, space, engine) = started("labelled-space")?;
    fs::write(space.join("obras/cuentos/la-barca.md"), STORY)?;
    fs::write(space.join("obras/poemas/marea.md"), POEM)?;
    engine.set_space_name("Noria")?;
    assert_eq!(engine.bring_in_space()?, None);
    ["poemas", "cuentos", "prosa-poetica", "una-carta"]
        .iter()
        .try_for_each(|id| wait_until_done(&engine, id))?;
    Ok((dir, space, engine))
}

/// The file of the story brought in.
fn story_in(space: &Path) -> Result<String, Box<dyn Error>> {
    Ok(fs::read_to_string(
        space.join("cuentos/branches/la-barca.md"),
    )?)
}

#[test]
fn the_loose_texts_come_in_with_their_scenes_and_a_poem_with_no_marker() -> Test {
    let (_dir, space, engine) = texts_with_rows()?;
    let scenes = scenes_of(&engine, "cuentos/branches/la-barca.md")?;
    assert_eq!(
        scenes,
        ["# La barca Lena empujó la barca.", "Saúl no la vio."]
    );
    let story = story_in(&space)?;
    assert_eq!(prose(&story), STORY);
    let poem = fs::read_to_string(space.join("poemas/branches/marea.md"))?;
    assert!(!poem.contains("<!-- scene:"), "{poem}");
    assert!(poem.ends_with(POEM), "{poem}");
    let (_other, again, _engine) = texts_with_rows()?;
    assert_eq!(story_in(&again)?, story);
    Ok(())
}

/// Scenes the author hid in a comment, with the row that parted them.
const DISCARDED: &str =
    "<!-- Escena descartada:\n\nSaúl la esperaba dentro.\n\n---\n\nNadie debe leer esto.\n-->";

/// What copying the part that holds `words` gives.
fn copied(
    engine: &Engine,
    space: &Path,
    work: &str,
    words: &str,
) -> Result<String, Box<dyn Error>> {
    let (path, _) = branch_with(space, work, words)?;
    let (_, branch) = path.split_once('/').ok_or("no work")?;
    let mut copy = String::new();
    engine.copy_part(work, branch, |plain, _| {
        plain.clone_into(&mut copy);
        Ok(())
    })?;
    Ok(copy)
}

/// A loose story and a manuscript in one file with scenes hidden in a comment, brought in.
fn hidden_scenes_brought() -> Result<(tempfile::TempDir, std::path::PathBuf, Engine), Box<dyn Error>>
{
    let (dir, space, engine) = started("labelled-space")?;
    let story = format!("# La barca\n\nLena empujó la barca.\n\n{DISCARDED}\n\nSaúl no la vio.\n");
    fs::write(space.join("obras/cuentos/la-barca.md"), story)?;
    let file = space.join(MANUSCRIPT);
    let written = fs::read_to_string(&file)?.replace(
        "El agua estaba quieta.",
        &format!("El agua estaba quieta.\n\n{DISCARDED}\n\nNadie remaba."),
    );
    fs::write(&file, written)?;
    converted(&engine, &space, "noria")?;
    engine.set_space_name("Noria")?;
    assert_eq!(engine.bring_in_space()?, None);
    wait_until_done(&engine, "cuentos")?;
    Ok((dir, space, engine))
}

#[test]
fn what_a_comment_hides_in_a_text_brought_in_is_not_copied() -> Test {
    let (_dir, space, engine) = hidden_scenes_brought()?;
    for (work, words, last) in [
        ("noria", "El agua estaba quieta.", "Nadie remaba."),
        ("cuentos", "Lena empujó la barca.", "Saúl no la vio."),
    ] {
        let copy = copied(&engine, &space, work, words)?;
        let shown = [words, last, "debe leer", "esperaba dentro"].map(|said| copy.contains(said));
        assert_eq!(shown, [true, true, false, false], "{copy}");
    }
    Ok(())
}

#[test]
fn a_row_with_nothing_after_it_starts_no_scene() -> Test {
    let (_dir, space, engine) = started("labelled-space")?;
    let file = space.join(MANUSCRIPT);
    let written = fs::read_to_string(&file)?
        .replace("El agua estaba quieta.", "El agua estaba quieta.\n\n---")
        .replace(
            "Saúl la esperaba.",
            "Saúl la esperaba.\n\n---\n\nNadie remaba.",
        );
    fs::write(&file, written)?;
    converted(&engine, &space, "noria")?;
    let (path, first) = branch_with(&space, "noria", "El agua estaba quieta.")?;
    assert_eq!(scenes_of(&engine, &path)?, ["El agua estaba quieta. ---"]);
    assert!(
        first.ends_with("El agua estaba quieta.\n\n---\n\n"),
        "{first}"
    );
    let (path, _) = branch_with(&space, "noria", "Saúl la esperaba.")?;
    assert_eq!(
        scenes_of(&engine, &path)?,
        ["Saúl la esperaba.", "Nadie remaba."]
    );
    Ok(())
}
