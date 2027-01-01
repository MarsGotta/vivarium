//! Material on a real author space: each kind of thing, what is refused, the canon left byte for byte and
//! where a thing is used.

use std::fs;
use std::path::{Path, PathBuf};

use crate::base::locks;
use crate::material;
use crate::material::api::tests::canon_of;
use crate::material::canon::CanonSearchQuery;
use crate::store::Directory;
use crate::team::api::tests::tool_server::{Run, Test, WORK, started};

fn ready() -> Result<Run, Box<dyn std::error::Error>> {
    let run = started()?;
    run.open_work()?;
    Ok(run)
}

fn at(run: &Run, path: &str) -> PathBuf {
    run.space.path().join(WORK).join(path)
}

fn listed(dir: &Path) -> Vec<String> {
    let mut names: Vec<String> = fs::read_dir(dir)
        .into_iter()
        .flatten()
        .filter_map(Result::ok)
        .map(|entry| entry.file_name().to_string_lossy().into_owned())
        .collect();
    names.sort();
    names
}

const INTERVIEW: &str = "1\n00:00:05,000 --> 00:00:08,000\nNora: ¿Cuándo sube la marea?\n\n2\n00:03:21,000 --> 00:03:25,000\nLena: Antes de cenar.\n";
const PNG: &[u8] = b"\x89PNG\r\n\x1a\nnot really";

#[test]
fn e163_each_kind_of_file_becomes_one_markdown_file_with_its_file_beside_it() -> Test {
    let run = ready()?;
    the_talk_is_previewed(&run)?;
    let talk =
        run.engine
            .add_material_file(WORK, "../../La del faro.srt", INTERVIEW.as_bytes(), None)?;
    let pages = [
        "Mareas de enero.\nSube a las ocho.".to_owned(),
        String::new(),
    ];
    let pdf = run
        .engine
        .add_material_file(WORK, "calendario.pdf", b"%PDF-1.4", Some(&pages))?;
    let picture = run
        .engine
        .add_material_file(WORK, "faro (1).png", PNG, None)?;
    let day = run.engine.today();
    assert_eq!(talk, format!("material/{day}-1.md"));
    assert_eq!(pdf, format!("material/{day}-2.md"));
    assert_eq!(picture, format!("material/{day}-3.md"));
    the_talk_is_written(&run, &talk)?;
    let found = run.engine.canon_document(WORK, &pdf)?.document;
    assert_eq!(
        (found.kind.as_deref(), found.pages),
        (Some("document"), Some(2))
    );
    assert_eq!(
        found.media,
        Some(format!("material/{day}-2.assets/{day}-2.pdf"))
    );
    the_files_are_beside(&run, &pdf, &day)?;
    Ok(())
}

fn the_talk_is_previewed(run: &Run) -> Test {
    let preview = run
        .engine
        .material_preview("../La del faro.srt", INTERVIEW.as_bytes(), None)?;
    assert_eq!(
        (preview.kind.as_str(), preview.minutes, preview.speakers),
        ("interview", Some(4), 2)
    );
    Ok(())
}

fn the_files_are_beside(run: &Run, pdf: &str, day: &str) -> Test {
    assert_eq!(run.engine.material_bytes(WORK, pdf)?, b"%PDF-1.4");
    let picture = at(run, &format!("material/{day}-3.assets/{day}-3.png"));
    assert_eq!(fs::read(picture)?, PNG);
    assert_eq!(run.engine.canon_documents(WORK)?.len(), 3);
    Ok(())
}

fn the_talk_is_written(run: &Run, id: &str) -> Test {
    let written = fs::read_to_string(at(run, id))?;
    assert!(written.contains("title: \"La del faro\""), "{written}");
    assert!(written.contains("[03:21] **Lena**: Antes de cenar. ^l0002"));
    let stem = id.trim_end_matches(".md").trim_start_matches("material/");
    let original = at(run, &format!("material/{stem}.assets/{stem}.srt"));
    assert_eq!(fs::read_to_string(original)?, INTERVIEW);
    Ok(())
}

#[test]
fn a_file_that_cannot_be_read_adds_nothing() -> Test {
    let run = ready()?;
    for (name, bytes, pages) in [
        ("notas.docx", b"PK".as_slice(), None),
        ("foto.png", b"not a picture".as_slice(), None),
        ("roto.pdf", b"x".as_slice(), None),
        ("vacio.txt", b"   \n".as_slice(), None),
        ("bytes.txt", &[0xff, 0xfe, 0x00], None),
    ] {
        assert!(
            run.engine
                .add_material_file(WORK, name, bytes, pages)
                .is_err(),
            "{name}"
        );
    }
    assert!(!at(&run, "material").exists());
    Ok(())
}

#[test]
fn a_link_of_this_computer_is_refused_and_nothing_is_added() -> Test {
    let run = ready()?;
    for link in [
        "http://127.0.0.1:80/",
        "file:///etc/hosts",
        "http://localhost/",
    ] {
        assert!(run.engine.add_material_link(WORK, link).is_err(), "{link}");
    }
    assert!(!at(&run, "material").exists());
    Ok(())
}

#[test]
fn an_id_that_leaves_the_material_is_refused() -> Test {
    let run = ready()?;
    for id in [
        "material/../index.md",
        "material/a/b.md",
        "../canon/x.md",
        "material/.x.md",
    ] {
        assert!(run.engine.remove_material(WORK, id).is_err(), "{id}");
        assert!(run.engine.material_usage(WORK, id).is_err(), "{id}");
    }
    Ok(())
}

/// Every Markdown file of the canon with its bytes.
fn canon_bytes(run: &Run) -> std::io::Result<Vec<(String, Vec<u8>)>> {
    listed(&at(run, "canon"))
        .into_iter()
        .filter(|name| name.ends_with(".md"))
        .map(|name| Ok((name.clone(), fs::read(at(run, &format!("canon/{name}")))?)))
        .collect()
}

#[test]
fn the_canon_stays_byte_for_byte_while_material_is_added_used_and_removed() -> Test {
    let run = ready()?;
    canon_of(
        &run.engine,
        WORK,
        "noche.txt",
        "NORA: Te dejé la llave.\nPasan las horas.",
    )?;
    let before = canon_bytes(&run)?;
    let id = run
        .engine
        .add_material_file(WORK, "faro.srt", INTERVIEW.as_bytes(), None)?;
    run.engine
        .confirm_canon_line(WORK, &id, "l0001", Some("Theo"), None)?;
    run.engine.underline_material(WORK, &id, "l0002", true)?;
    run.engine.remove_material(WORK, &id)?;
    assert_eq!(canon_bytes(&run)?, before);
    Ok(())
}

/// A part that quotes the thing and a root that says a fact came from it.
fn quoted_and_sourced(run: &Run, id: &str) -> std::io::Result<(PathBuf, PathBuf)> {
    let quote = format!("\n> Antes de cenar.\n>\n> [faro · 03:21](../{id}#l0002)\n");
    let branch = at(run, "branches/quoted.md");
    fs::create_dir_all(at(run, "branches"))?;
    fs::write(
        &branch,
        format!("---\ntype: Part\ntitle: Uno\n---\n{quote}"),
    )?;
    let root = at(run, "roots/notes.md");
    fs::create_dir_all(at(run, "roots"))?;
    fs::write(
        &root,
        format!("---\ntype: Root\ntitle: Marea\nsources:\n  - resource: ../{id}\n---\nTexto.\n"),
    )?;
    Ok((branch, root))
}

fn leads_somewhere(run: &Run) -> Result<bool, Box<dyn std::error::Error>> {
    let health = serde_json::to_string(&run.engine.project_health(WORK)?)?;
    Ok(!health.contains("linksNowhere"))
}

/// Takes the thing out and finds what used it byte for byte as it was, with nothing for Salud to say.
fn removed_without_a_word_changing(run: &Run, id: &str, users: &[&PathBuf]) -> Test {
    let before = bytes_of(users)?;
    run.engine.remove_material(WORK, id)?;
    assert_eq!(bytes_of(users)?, before);
    let health = serde_json::to_string(&run.engine.project_health(WORK)?)?;
    assert!(
        !health.contains("linksNowhere") && !health.contains("brokenLink"),
        "{health}"
    );
    Ok(())
}

fn bytes_of(files: &[&PathBuf]) -> std::io::Result<Vec<Vec<u8>>> {
    files.iter().map(fs::read).collect()
}

fn used_in_one_quote_and_one_fact(run: &Run, id: &str) -> Test {
    let used = run.engine.material_usage(WORK, id)?;
    let counted: Vec<_> = used
        .iter()
        .map(|place| (place.root, place.quotes, place.facts))
        .collect();
    assert_eq!(counted, vec![(false, 1, 0), (true, 0, 1)]);
    Ok(())
}

#[test]
fn e163_the_material_says_where_it_is_used_and_leaves_the_quotes_when_it_goes() -> Test {
    let run = ready()?;
    let id = run
        .engine
        .add_material_file(WORK, "faro.srt", INTERVIEW.as_bytes(), None)?;
    let (branch, root) = quoted_and_sourced(&run, &id)?;
    used_in_one_quote_and_one_fact(&run, &id)?;
    assert!(leads_somewhere(&run)?, "a link to a line of the material");
    removed_without_a_word_changing(&run, &id, &[&branch, &root])?;
    assert!(!at(&run, &id).exists());
    run.engine.restore_material(WORK, &id)?;
    assert!(at(&run, &id).exists());
    Ok(())
}

#[test]
fn a_thing_that_goes_or_comes_back_leaves_no_empty_folder_behind() -> Test {
    let run = ready()?;
    let id = run
        .engine
        .add_material_file(WORK, "faro.srt", INTERVIEW.as_bytes(), None)?;
    let assets = id.replace(".md", ".assets");
    let waiting = assets.replace("material/", ".vivarium/removed/");
    run.engine.remove_material(WORK, &id)?;
    assert!(!at(&run, &assets).exists(), "left in the material");
    run.engine.restore_material(WORK, &id)?;
    assert!(at(&run, &assets).is_dir());
    assert!(!at(&run, &waiting).exists(), "left among what was removed");
    Ok(())
}

/// Keeps a web page with no connection: a thing with no file beside it.
fn page_kept(run: &Run) -> Result<String, Box<dyn std::error::Error>> {
    let work = Directory::open(&run.space.path().join(WORK))?;
    let (link, day) = ("https://example.org/faros", run.engine.today());
    let store = &mut run.engine.state().store;
    Ok(material::add_link(store, &work, link, None, &day)?)
}

/// Takes out a web page that a part quotes and a root names as its source. Its id.
fn quoted_and_removed(run: &Run) -> Result<String, Box<dyn std::error::Error>> {
    let id = page_kept(run)?;
    quoted_and_sourced(run, &id)?;
    run.engine.remove_material(WORK, &id)?;
    Ok(id)
}

#[test]
fn what_is_added_after_a_thing_was_taken_out_has_an_id_of_its_own() -> Test {
    let run = ready()?;
    let gone = quoted_and_removed(&run)?;
    let added = page_kept(&run)?;
    assert_ne!(added, gone);
    let used = run.engine.material_usage(WORK, &added)?;
    assert!(used.is_empty(), "the quotes are of what was taken out");
    run.engine.restore_material(WORK, &gone)?;
    used_in_one_quote_and_one_fact(&run, &gone)?;
    run.engine.remove_material(WORK, &added)?;
    assert!(!at(&run, &added).exists());
    Ok(())
}

/// What is taken out waits in the computer where she took it out, and the texts that quote it are in all of them.
#[test]
fn a_thing_taken_out_in_another_computer_keeps_its_id_while_a_text_quotes_it() -> Test {
    let run = ready()?;
    let gone = quoted_and_removed(&run)?;
    fs::remove_dir_all(at(&run, ".vivarium/removed"))?;
    assert_ne!(page_kept(&run)?, gone);
    Ok(())
}

/// Makes what is removed, or the assets folder inside it, a link to a folder outside the work.
fn link_out(run: &Run, linked: &str, stem: &str, outside: &Path) -> std::io::Result<()> {
    let removed = at(run, ".vivarium/removed");
    fs::create_dir_all(at(run, ".vivarium"))?;
    if linked == "removed" {
        return std::os::unix::fs::symlink(outside, removed);
    }
    fs::create_dir_all(&removed)?;
    std::os::unix::fs::symlink(outside, removed.join(format!("{stem}.assets")))
}

#[test]
fn a_linked_folder_for_what_is_removed_never_takes_a_thing_out_of_the_work() -> Test {
    for linked in ["removed", "assets"] {
        let run = ready()?;
        let id = run.engine.add_material_file(WORK, "faro.png", PNG, None)?;
        let stem = id.trim_start_matches("material/").trim_end_matches(".md");
        let outside = tempfile::tempdir()?;
        link_out(&run, linked, stem, outside.path())?;
        assert!(run.engine.remove_material(WORK, &id).is_err(), "{linked}");
        assert!(listed(outside.path()).is_empty(), "{linked}");
        assert!(at(&run, &id).exists(), "{linked}");
        let picture = at(&run, &format!("material/{stem}.assets/{stem}.png"));
        assert_eq!(fs::read(picture)?, PNG, "{linked}");
        // Nothing comes in from outside either.
        fs::write(outside.path().join(format!("{stem}.md")), "outside")?;
        fs::write(outside.path().join(format!("{stem}.png")), "outside")?;
        let _ = run.engine.restore_material(WORK, &id);
        assert_eq!(listed(outside.path()).len(), 2, "{linked}");
        assert_ne!(fs::read_to_string(at(&run, &id))?, "outside");
    }
    Ok(())
}

#[test]
fn e163_the_search_the_assistants_read_reaches_what_material_says() -> Test {
    let run = ready()?;
    let id = run
        .engine
        .add_material_file(WORK, "faro.srt", INTERVIEW.as_bytes(), None)?;
    let query = CanonSearchQuery {
        speaker: "Lena".to_owned(),
        ..CanonSearchQuery::default()
    };
    let found = run.engine.canon_search(WORK, &query)?;
    let hits: Vec<_> = found.hits.iter().map(|hit| hit.document.clone()).collect();
    assert_eq!(hits, vec![id]);
    Ok(())
}

#[test]
fn e163_pictures_added_together_are_one_thing_with_all_of_them() -> Test {
    let run = ready()?;
    let png = b"\x89PNG rest".to_vec();
    let files = vec![
        ("uno.png".to_owned(), png.clone()),
        ("dos.jpg".to_owned(), b"\xff\xd8\xff rest".to_vec()),
    ];
    let id = run
        .engine
        .add_material_pictures(WORK, "Faro de noche", &files)?;
    let view = run.engine.canon_document(WORK, &id)?;
    assert_eq!(view.document.title, "Faro de noche");
    assert_eq!(view.document.pictures.len(), 2);
    for picture in &view.document.pictures {
        assert!(at(&run, picture).is_file(), "{picture}");
    }
    run.engine.remove_material(WORK, &id)?;
    assert!(view.document.pictures.iter().all(|p| !at(&run, p).exists()));
    run.engine.restore_material(WORK, &id)?;
    assert_eq!(
        run.engine
            .canon_document(WORK, &id)?
            .document
            .pictures
            .len(),
        2
    );
    let broken = vec![
        ("uno.png".to_owned(), png),
        ("x.png".to_owned(), b"no".to_vec()),
    ];
    let before = run.engine.canon_documents(WORK)?.len();
    assert!(
        run.engine
            .add_material_pictures(WORK, "Mal", &broken)
            .is_err()
    );
    assert_eq!(run.engine.canon_documents(WORK)?.len(), before);
    Ok(())
}

fn asked(
    run: &Run,
    name: &str,
    arguments: serde_json::Value,
) -> Result<(bool, String), Box<dyn std::error::Error>> {
    let vivarium = locks::lock(&run.engine.server)
        .vivarium
        .clone()
        .ok_or("no serving work")?;
    let answer = vivarium.try_tool(name, arguments.as_object().cloned().unwrap_or_default());
    let said = serde_json::to_string(&answer.content)?;
    Ok((answer.is_error == Some(true), said))
}

#[test]
fn e163_the_assistants_read_material_as_text_within_the_canon_limits_and_nothing_kept_from_them()
-> Test {
    let run = ready()?;
    let long: String = (1..200)
        .map(|at| format!("Marea número {at}.\n\n"))
        .collect();
    let notes = run
        .engine
        .add_material_file(WORK, "notas.txt", long.as_bytes(), None)?;
    let kept = run
        .engine
        .add_material_file(WORK, "faro.srt", INTERVIEW.as_bytes(), None)?;
    let file = at(&run, &kept);
    let text = fs::read_to_string(&file)?;
    fs::write(
        &file,
        text.replacen("type:", "x-vivarium-context: never\ntype:", 1),
    )?;

    the_assistants_read_within_limits(&run, &notes, &kept)?;
    nothing_kept_is_read(&run, &kept)
}

fn the_assistants_read_within_limits(run: &Run, notes: &str, kept: &str) -> Test {
    let (failed, read) = asked(run, "read_canon", serde_json::json!({ "document": notes }))?;
    assert!(!failed, "{read}");
    assert!(read.contains("l0120") && !read.contains("l0121"), "{read}");
    assert!(!read.contains(".assets") && !read.contains("vivarium-media"));
    let (_, found) = asked(run, "search_canon", serde_json::json!({ "words": "marea" }))?;
    assert!(
        found.contains("l0040") && !found.contains("l0041"),
        "{found}"
    );
    assert!(!found.contains(kept), "{found}");
    Ok(())
}

fn nothing_kept_is_read(run: &Run, kept: &str) -> Test {
    let (_, listed) = asked(run, "read_canon", serde_json::json!({}))?;
    assert!(!listed.contains(kept), "{listed}");
    let (failed, refused) = asked(run, "read_canon", serde_json::json!({ "document": kept }))?;
    assert!(failed && !refused.contains("cenar"), "{refused}");
    Ok(())
}
