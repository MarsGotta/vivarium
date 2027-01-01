//! Material as the screens ask for it: added from a file a picker left, listed, used, found on the device and taken away.

use std::fs;

use vivarium_mobile::Space;

type Tested = Result<(), Box<dyn std::error::Error>>;

const WORK: &str = "mareas";

fn space() -> Result<(tempfile::TempDir, Space), Box<dyn std::error::Error>> {
    let folder = tempfile::tempdir()?;
    for (path, text) in [
        ("vivarium.yml", "vivarium: 1\nkind: author-space\n"),
        (
            "mareas/index.md",
            "---\nokf_version: \"0.3\"\ntitle: Mareas\n---\n",
        ),
        ("mareas/branches/part-1.md", "El faro.\n"),
    ] {
        let file = folder.path().join(path);
        fs::create_dir_all(file.parent().ok_or("no folder")?)?;
        fs::write(file, text)?;
    }
    let root = fs::canonicalize(folder.path())?;
    let opened = Space::open(root.to_string_lossy().into_owned())?;
    Ok((folder, opened))
}

fn listed(space: &Space) -> Result<String, Box<dyn std::error::Error>> {
    Ok(space.canon_documents(WORK.to_owned())?)
}

#[test]
fn e163_a_file_she_picked_is_added_removed_and_brought_back() -> Tested {
    let (folder, space) = space()?;
    let picked = folder.path().join("lena.txt");
    fs::write(&picked, "Lena: La marea subía antes de cenar.\n")?;
    let source = picked.to_string_lossy().into_owned();
    let id = space.add_material_file(WORK.to_owned(), "Lena.txt".to_owned(), source, None)?;
    assert!(id.starts_with("material/"), "{id}");
    assert!(listed(&space)?.contains(&id));
    assert_eq!(space.material_usage(WORK.to_owned(), id.clone())?, "[]");
    space.remove_material(WORK.to_owned(), id.clone())?;
    assert!(!listed(&space)?.contains(&id));
    space.restore_material(WORK.to_owned(), id.clone())?;
    assert!(listed(&space)?.contains(&id));
    Ok(())
}

#[test]
fn e129_only_the_files_that_are_not_here_are_missing_and_nothing_climbs_out() -> Tested {
    let (folder, space) = space()?;
    fs::write(folder.path().join("mareas/branches/faro.mov"), "film")?;
    let links = ["faro.mov", "barca.mov", "../../vivarium.yml", "/etc/hosts"];
    let missing = space.missing_beside(
        WORK.to_owned(),
        "branches/part-1.md".to_owned(),
        links.map(str::to_owned).to_vec(),
    );
    assert_eq!(missing, ["barca.mov"]);
    assert_eq!(
        space.material_file(WORK.to_owned(), "../vivarium.yml".to_owned()),
        None
    );
    Ok(())
}

/// The files the header of a thing may name, and whether each may be shown.
const FILES: [(&str, &[u8], bool); 6] = [
    ("material/plano.pdf", b"%PDF-1.4\n%%EOF", true),
    ("material/faro.png", b"\x89PNG\r\n\x1a\nfake", true),
    (
        "material/page.pdf",
        b"<html><script>1</script></html>",
        false,
    ),
    ("material/drawing.svg", b"<svg onload=\"1\"/>", false),
    ("material/page.html", b"%PDF-1.4 <script>1</script>", false),
    ("material/drawing.png", b"<svg onload=\"1\"/>", false),
];

#[test]
fn e163_only_a_picture_or_a_pdf_by_its_own_bytes_is_given_to_be_shown() -> Tested {
    let (folder, space) = space()?;
    let work = folder.path().join("mareas");
    fs::create_dir_all(work.join("material"))?;
    for (media, bytes, shown) in FILES {
        fs::write(work.join(media), bytes)?;
        let given = space.material_file(WORK.to_owned(), media.to_owned());
        assert_eq!(given.is_some(), shown, "{media}");
    }
    std::os::unix::fs::symlink(
        work.join("material/plano.pdf"),
        work.join("material/link.pdf"),
    )?;
    std::os::unix::fs::symlink(work.join("material"), work.join("linked"))?;
    for media in ["material/link.pdf", "linked/plano.pdf", "../vivarium.yml"] {
        assert_eq!(space.material_file(WORK.to_owned(), media.to_owned()), None);
    }
    Ok(())
}

#[test]
fn e163_only_a_page_of_the_web_is_opened_in_the_browser() -> Tested {
    let (folder, space) = space()?;
    let work = folder.path().join("mareas/material");
    fs::create_dir_all(&work)?;
    for (number, origin, opened) in [
        (1, "https://example.org/mareas", true),
        (2, "javascript:alert(1)", false),
        (3, "file:///etc/hosts", false),
        (4, "http://192.168.1.1/", false),
    ] {
        let id = format!("material/2026-12-04-{number}.md");
        let header = format!(
            "---\ntype: Material\nx-vivarium-kind: web\ntitle: Mareas\nx-vivarium-origin: \"{origin}\"\n---\n\nLa marea. ^l0001\n"
        );
        fs::write(folder.path().join("mareas").join(&id), header)?;
        let address = space.material_address(WORK.to_owned(), id);
        assert_eq!(address.is_ok(), opened, "{origin}");
    }
    Ok(())
}

/// An interview recorded on the device is a material like any other: its lines, who speaks and its sound beside it.
#[test]
fn e166_an_interview_recorded_here_keeps_its_lines_and_its_sound() -> Tested {
    let (folder, space) = space()?;
    let sound = folder.path().join("recording.m4a");
    fs::write(&sound, b"\0\0\0\x1cftypM4A \0\0\0\0")?;
    let lines =
        r#"[{"time":"0:02","text":"La marea subía."},{"time":null,"text":"Nadie la miraba."}]"#;
    let source = sound.to_string_lossy().into_owned();
    let id = space.add_material_recording(
        WORK.to_owned(),
        "Lena".to_owned(),
        lines.to_owned(),
        source,
    )?;
    let written = fs::read_to_string(folder.path().join("mareas").join(&id))?;
    for words in [
        "x-vivarium-kind: interview",
        "Lena",
        "[0:02]",
        "Nadie la miraba.",
    ] {
        assert!(written.contains(words), "{words}: {written}");
    }
    let stem = id.trim_start_matches("material/").trim_end_matches(".md");
    let kept = folder
        .path()
        .join(format!("mareas/material/{stem}.assets/{stem}.m4a"));
    assert_eq!(fs::read(kept)?, fs::read(&sound)?);
    let none = folder.path().join("words.txt");
    fs::write(&none, "no es sonido")?;
    let other = none.to_string_lossy().into_owned();
    let refused =
        space.add_material_recording(WORK.to_owned(), String::new(), "[]".to_owned(), other);
    assert!(refused.is_err());
    Ok(())
}

#[test]
fn a_file_over_the_macs_limit_is_refused_before_it_is_read() -> Tested {
    let (folder, space) = space()?;
    let picked = folder.path().join("marea.pdf");
    // A file of that size with nothing written in it takes no room on the disk.
    fs::File::create(&picked)?.set_len(500 * 1024 * 1024 + 1)?;
    let source = picked.to_string_lossy().into_owned();
    let added = space.add_material_file(WORK.to_owned(), "marea.pdf".to_owned(), source, None);
    let said = added.map_err(|error| error.to_string());
    assert_eq!(
        said,
        Err("the engine could not read: the file is over the limit".to_owned())
    );
    assert_eq!(listed(&space)?, "[]");
    Ok(())
}
