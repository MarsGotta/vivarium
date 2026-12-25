//! The bridge's header image and HTML and PDF: the engine does what it does for the desktop, over files the app names.

use std::fs;
use std::path::{Path, PathBuf};

use serde_json::Value;
use vivarium_mobile::{Reviewed, Space};

type Tested = Result<(), Box<dyn std::error::Error>>;

const WORK: &str = "mareas";
const PART: &str = "branches/part-1.md";
const TEXT: &str = "---\ntype: Branch\nx-vivarium-level: part\ntitle: Parte (I)\n---\n\nPrimera frase.\n\n***\n\nSegunda frase.\n";
const DATE: &str = "2026-12-15";

struct Opened {
    dir: tempfile::TempDir,
    app: tempfile::TempDir,
    space: Space,
}

impl Opened {
    fn part(&self) -> Result<String, std::io::Error> {
        fs::read_to_string(self.dir.path().join(WORK).join(PART))
    }

    fn revision(&self) -> Result<String, Box<dyn std::error::Error>> {
        Ok(self.space.part_stamp(WORK.into(), PART.into())?.revision)
    }

    fn picture(&self, name: &str, bytes: &[u8]) -> Result<String, std::io::Error> {
        let path = self.app.path().join(name);
        fs::write(&path, bytes)?;
        Ok(path.to_string_lossy().into_owned())
    }

    fn put(&self, name: &str, bytes: &[u8]) -> Result<Reviewed, Box<dyn std::error::Error>> {
        let source = self.picture(name, bytes)?;
        Ok(self.space.put_part_cover(
            WORK.into(),
            PART.into(),
            source,
            name.into(),
            self.revision()?,
        ))
    }

    fn cover(&self) -> Result<Value, Box<dyn std::error::Error>> {
        Ok(serde_json::from_str(
            &self.space.part_cover(WORK.into(), PART.into())?,
        )?)
    }
}

/// An author space with one work of the invented story, its part open in the engine.
fn opened() -> Result<Opened, Box<dyn std::error::Error>> {
    let dir = tempfile::tempdir()?;
    for (relative, text) in [
        ("vivarium.yml", "vivarium: 1\nkind: author-space\n"),
        (
            "mareas/index.md",
            "---\nokf_version: \"0.3\"\ntitle: Mareas\n---\n",
        ),
        ("mareas/branches/part-1.md", TEXT),
    ] {
        let file = dir.path().join(relative);
        fs::create_dir_all(file.parent().ok_or("no folder")?)?;
        fs::write(file, text)?;
    }
    let space = Space::open(dir.path().to_string_lossy().into_owned())?;
    space.open_part(WORK.into(), PART.into())?;
    Ok(Opened {
        dir,
        app: tempfile::tempdir()?,
        space,
    })
}

fn done(reviewed: Reviewed) -> Result<Value, Box<dyn std::error::Error>> {
    match reviewed {
        Reviewed::Done { json } => Ok(serde_json::from_str(&json)?),
        other => Err(format!("{other:?}").into()),
    }
}

fn refused(reviewed: &Reviewed) -> Option<&str> {
    match reviewed {
        Reviewed::Failed { detail } => Some(detail),
        _ => None,
    }
}

#[test]
fn a_picture_is_put_above_the_part_and_its_text_is_left_as_it_was() -> Tested {
    let opened = opened()?;
    done(opened.put("IMG_0001.heic", b"a picture as it came")?)?;
    let cover = opened.cover()?;
    let file = PathBuf::from(cover["file"].as_str().ok_or("no file")?);
    assert_eq!(fs::read(&file)?, b"a picture as it came");
    assert_eq!(cover["cover"]["path"], "part-1.assets/img-0001.heic");
    let body = |text: &str| text.split_once("\n---\n").map(|(_, body)| body.to_owned());
    assert_eq!(body(&opened.part()?), body(TEXT));
    Ok(())
}

/// A file one byte over what a picture may weigh, without writing it all.
fn too_big(opened: &Opened) -> Result<Reviewed, Box<dyn std::error::Error>> {
    let big = opened.picture("enorme.jpg", b"")?;
    let file = fs::File::options().write(true).open(&big)?;
    file.set_len(50 * 1024 * 1024 + 1)?;
    Ok(opened.space.put_part_cover(
        WORK.into(),
        PART.into(),
        big,
        "enorme.jpg".into(),
        opened.revision()?,
    ))
}

#[test]
fn what_is_no_picture_or_weighs_too_much_leaves_the_one_there_is() -> Tested {
    let opened = opened()?;
    done(opened.put("faro.png", b"png")?)?;
    let before = opened.part()?;
    let words = opened.put("notas.txt", b"words")?;
    assert_eq!(refused(&words), Some("notImage"));
    assert_eq!(refused(&too_big(&opened)?), Some("tooBig"));
    assert_eq!(opened.part()?, before);
    Ok(())
}

#[test]
fn a_change_over_an_older_text_writes_nothing() -> Tested {
    let opened = opened()?;
    let answer = opened
        .space
        .remove_part_cover(WORK.into(), PART.into(), "old".into());
    assert!(matches!(answer, Reviewed::Stale), "{answer:?}");
    Ok(())
}

/// A picture put and then described; what the part tells of it.
fn described(opened: &Opened) -> Result<Value, Box<dyn std::error::Error>> {
    done(opened.put("faro.png", b"png")?)?;
    let words = "Un faro de noche.".into();
    let revision = opened.revision()?;
    done(
        opened
            .space
            .describe_part_cover(WORK.into(), PART.into(), words, revision),
    )?;
    Ok(opened.cover()?["cover"].clone())
}

#[test]
fn a_picture_is_described_taken_away_and_given_back_with_its_words() -> Tested {
    let opened = opened()?;
    let had = described(&opened)?;
    let space = &opened.space;
    done(space.remove_part_cover(WORK.into(), PART.into(), opened.revision()?))?;
    assert_eq!(opened.cover()?["cover"], Value::Null);
    let revision = opened.revision()?;
    done(space.restore_part_cover(WORK.into(), PART.into(), had.to_string(), revision)?)?;
    assert_eq!(opened.cover()?["cover"], had);
    Ok(())
}

#[test]
fn a_picture_deleted_outside_is_told_and_its_name_stays() -> Tested {
    let opened = opened()?;
    done(opened.put("faro.png", b"png")?)?;
    fs::remove_file(
        opened
            .dir
            .path()
            .join("mareas/branches/part-1.assets/faro.png"),
    )?;
    let cover = opened.cover()?;
    assert_eq!(cover["file"], Value::Null);
    assert_eq!(cover["cover"]["path"], "part-1.assets/faro.png");
    Ok(())
}

fn saved(opened: &Opened, folder: Option<&Path>) -> Result<Reviewed, Box<dyn std::error::Error>> {
    Ok(opened.space.save_outputs(
        WORK.into(),
        PART.into(),
        opened.revision()?,
        folder.map(|folder| folder.to_string_lossy().into_owned()),
        DATE.into(),
    ))
}

#[test]
fn html_and_pdf_go_to_the_folder_she_chose_and_again_to_the_same_one() -> Tested {
    let opened = opened()?;
    let folder = tempfile::tempdir()?;
    let first = done(saved(&opened, Some(folder.path()))?)?;
    assert_eq!(first["failed"], serde_json::json!([]));
    assert!(folder.path().join("part-1.html").is_file());
    assert!(folder.path().join("part-1.pdf").is_file());
    let again = done(saved(&opened, None)?)?;
    assert_eq!(again["files"], first["files"]);
    assert!(opened.space.outputs_folder(WORK.into())?.is_some());
    Ok(())
}

#[test]
fn a_file_vivarium_did_not_make_is_left_as_it_is_and_named_as_failed() -> Tested {
    let opened = opened()?;
    let folder = tempfile::tempdir()?;
    fs::write(folder.path().join("part-1.pdf"), "de Nora")?;
    let receipt = done(saved(&opened, Some(folder.path()))?)?;
    assert_eq!(receipt["failed"], serde_json::json!(["pdf"]));
    assert_eq!(
        fs::read_to_string(folder.path().join("part-1.pdf"))?,
        "de Nora"
    );
    Ok(())
}

#[test]
fn the_outputs_never_go_inside_the_work() -> Tested {
    let opened = opened()?;
    let inside = opened.dir.path().join("mareas/branches");
    assert_eq!(refused(&saved(&opened, Some(&inside))?), Some("inside"));
    Ok(())
}
