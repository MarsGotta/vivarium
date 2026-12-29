//! E154, E156 and E157 · a work that comes out together, driven through the engine.

use std::error::Error;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::mpsc;

use super::Engine;
use crate::payload::{BookChoice, BookWhy};
use crate::{DeliveryChange, DeliveryMove};

type Test = Result<(), Box<dyn Error>>;

const ONE: &str = "branches/uno.md";
const TWO: &str = "branches/dos.md";
const ROOT: &str = "roots/details/cabo.md";

fn text(order: u32, words: &str) -> String {
    format!(
        "---\ntype: Branch\nx-vivarium-level: part\nstatus: draft\nx-vivarium-order: {order}\n---\n\n{words}\n"
    )
}

/// A novel of two parts, with a draft root that comes from the first.
fn novel(name: &str) -> Result<(Engine, PathBuf), Box<dyn Error>> {
    let root = std::env::temp_dir().join(format!("vivarium-book-{name}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&root);
    for folder in ["work/branches", "work/roots/details", "out"] {
        fs::create_dir_all(root.join(folder))?;
    }
    fs::write(
        root.join("vivarium.yml"),
        "vivarium: 1\nkind: author-space\nname: Iris\n",
    )?;
    fs::write(
        root.join("work/index.md"),
        "---\nokf_version: \"0.3\"\ntitle: Mareas\nx-vivarium-kit: long-form-narrative\nx-vivarium-form: novel\n---\n",
    )?;
    fs::write(root.join("work").join(ONE), text(1, "Nora abre la lonja."))?;
    fs::write(
        root.join("work").join(TWO),
        text(2, "<!-- vivarium: only-me -->\nPreguntar.\n\nTheo llega."),
    )?;
    fs::write(
        root.join("work").join(ROOT),
        "---\ntype: Detail\ntitle: El cabo\nstatus: draft\nsources:\n  - resource: ../../branches/uno.md\n---\n\nUn cabo.\n",
    )?;
    let (sender, events) = mpsc::channel();
    std::mem::forget(events);
    let engine = Engine::start(sender, || "2026-12-12T12:00:00Z".to_owned())?;
    engine.open_space(&root);
    engine.open_work("work")?;
    Ok((engine, root))
}

fn approve(engine: &Engine, id: &str) -> Test {
    engine.change_deliveries(
        "work",
        &[DeliveryMove {
            branch_id: id.to_owned(),
            change: DeliveryChange::Approve,
        }],
    )?;
    Ok(())
}

/// The novel with its first part approved and saved once into `out`.
fn saved_once(name: &str) -> Result<(Engine, PathBuf), Box<dyn Error>> {
    let (engine, root) = novel(name)?;
    approve(&engine, ONE)?;
    engine.choose_outputs_folder("work", &root.join("out"))?;
    engine.save_book("work", &APPROVED)?;
    Ok((engine, root))
}

const APPROVED: BookChoice = BookChoice {
    all: false,
    front: true,
    index: true,
    tables: true,
    sources: false,
};

#[test]
fn e154_what_a_text_establishes_is_firm_once_it_is_approved() -> Test {
    let (engine, root) = novel("firm")?;
    approve(&engine, ONE)?;
    let detail = fs::read_to_string(root.join("work").join(ROOT))?;
    assert!(detail.contains("status: stable"), "{detail}");
    fs::remove_dir_all(root)?;
    Ok(())
}

#[test]
fn e156_only_what_is_approved_goes_out_and_a_file_that_is_hers_is_left() -> Test {
    let (engine, root) = novel("save")?;
    approve(&engine, ONE)?;
    let summary = engine.book_summary("work")?;
    assert_eq!((summary.done, summary.total, summary.written), (1, 2, 2));
    assert_eq!((summary.only_me, summary.installments), (1, false));
    assert_eq!(engine.save_book("work", &APPROVED)?.folder, None);
    engine.choose_outputs_folder("work", &root.join("out"))?;
    fs::write(root.join("out/work.pdf"), "mine")?;
    let receipt = engine.save_book("work", &APPROVED)?;
    assert_eq!(receipt.files, ["work.html"]);
    assert_eq!(
        receipt
            .failed
            .iter()
            .map(|failed| (failed.name.as_str(), failed.why))
            .collect::<Vec<_>>(),
        [("work.pdf", BookWhy::Taken)]
    );
    assert_eq!(fs::read_to_string(root.join("out/work.pdf"))?, "mine");
    fs::remove_dir_all(root)?;
    Ok(())
}

#[test]
fn e156_a_text_approved_with_nothing_written_hides_no_draft_from_the_count() -> Test {
    let (engine, root) = novel("empty")?;
    let path = root.join("work").join(ONE);
    let held = fs::read_to_string(&path)?;
    let front = held.rfind("---\n").ok_or("no front matter")? + 4;
    fs::write(&path, &held[..front])?;
    approve(&engine, ONE)?;
    let summary = engine.book_summary("work")?;
    assert_eq!((summary.done, summary.written, summary.drafts), (1, 1, 1));
    fs::remove_dir_all(root)?;
    Ok(())
}

#[test]
fn e156_only_me_and_drafts_stay_unless_all_that_is_written_is_asked_for() -> Test {
    let (engine, root) = saved_once("choice")?;
    let html = fs::read_to_string(root.join("out/work.html"))?;
    assert!(html.contains("<h1>Mareas</h1>\n<p>Iris</p>") && html.contains("Nora abre"));
    assert!(!html.contains("Theo") && !html.contains("Preguntar"));
    let all = engine.save_book(
        "work",
        &BookChoice {
            all: true,
            ..APPROVED
        },
    )?;
    assert_eq!(all.files, ["work.html", "work.pdf"]);
    let html = fs::read_to_string(root.join("out/work.html"))?;
    assert!(html.contains("Theo") && !html.contains("Preguntar"));
    Ok(())
}

fn quote_in_the_first_text(root: &std::path::Path) -> std::io::Result<()> {
    let path = root.join("work").join(ONE);
    let mut source = fs::read_to_string(&path)?;
    source.push_str(
        "\n\n> La marea no espera.\n>\n> [Cuaderno del faro](../material/2026-01-02-1.md#l0001)\n",
    );
    fs::write(path, source)
}

fn saved_html(root: &std::path::Path) -> std::io::Result<String> {
    fs::read_to_string(root.join("out/work.html"))
}

#[test]
fn e163_where_each_quote_came_from_goes_out_only_when_asked() -> Test {
    let (engine, root) = novel("sources")?;
    quote_in_the_first_text(&root)?;
    engine.choose_outputs_folder("work", &root.join("out"))?;
    let all = BookChoice {
        all: true,
        ..APPROVED
    };
    engine.save_book("work", &all)?;
    assert!(!saved_html(&root)?.contains("Cuaderno del faro"));
    let asked = BookChoice {
        sources: true,
        ..all
    };
    engine.save_book("work", &asked)?;
    let html = saved_html(&root)?;
    assert!(html.contains("La marea no espera.") && html.contains("Cuaderno del faro"));
    assert!(!html.contains("material/2026"));
    assert!(html.contains("De dónde sale cada cita</h"), "{html}");
    fs::remove_dir_all(root)?;
    Ok(())
}

#[test]
fn e157_what_changed_since_it_was_published_is_said() -> Test {
    let (engine, root) = novel("since")?;
    assert_eq!(engine.book_summary("work")?.published_on, None);
    engine.mark_book_published("work", "2026-03-03")?;
    let summary = engine.book_summary("work")?;
    assert_eq!(summary.published_on.as_deref(), Some("2026-03-03"));
    assert!(summary.changed.is_empty());
    fs::write(root.join("work").join(TWO), text(2, "Theo no llega."))?;
    assert_eq!(engine.book_summary("work")?.changed.len(), 1);
    fs::remove_dir_all(root)?;
    Ok(())
}

/// The novel in a space that keeps versions.
fn versioned_novel(name: &str) -> Result<(Engine, PathBuf), Box<dyn Error>> {
    let (engine, root) = novel(name)?;
    for args in [
        &["init", "-q", "-b", "main"][..],
        &["add", "-A"],
        &["commit", "-q", "-m", "Prepared"],
    ] {
        let out = Command::new("git")
            .args(["-c", "user.name=A", "-c", "user.email=a@example.invalid"])
            .args(args)
            .current_dir(&root)
            .output()?;
        assert!(out.status.success(), "git {args:?}");
    }
    Ok((engine, root))
}

/// What the version of a text called `name` holds, read whole.
fn version_of(engine: &Engine, branch: &str, name: &str) -> Result<String, Box<dyn Error>> {
    let subject = format!("Versión con nombre: {name}");
    let found = engine
        .branch_versions("work", branch)?
        .versions
        .into_iter()
        .find(|version| version.subject == subject)
        .ok_or(name.to_owned())?;
    Ok(format!(
        "{:?}",
        engine.version_text("work", branch, &found.id)?.blocks
    ))
}

/// Whether the version of the second text called `name` can be read whole and says `words`.
fn holds(engine: &Engine, name: &str, words: &str) -> Test {
    let read = version_of(engine, TWO, name)?;
    assert!(read.contains(words), "{read}");
    Ok(())
}

fn only_the_first_differs(engine: &Engine) -> Test {
    let changes = engine.book_changes("work")?;
    assert_eq!(changes.len(), 1);
    assert_eq!(changes[0].id, ONE);
    let passages = format!("{:?}", changes[0].passages);
    assert!(
        passages.contains("abre") && passages.contains("cierra"),
        "{passages}"
    );
    Ok(())
}

fn both_publications_can_be_read(engine: &Engine) -> Test {
    holds(engine, "Publicada el 2026-03-03", "Theo llega.")?;
    holds(engine, "Publicada el 2026-03-03 (2)", "Theo no llega.")
}

#[test]
fn e157_two_publications_of_one_day_keep_a_version_each_and_the_last_one_counts() -> Test {
    let (engine, root) = versioned_novel("twice")?;
    let write =
        |branch, order, words| fs::write(root.join("work").join(branch), text(order, words));
    engine.mark_book_published("work", "2026-03-03")?;
    write(TWO, 2, "Theo no llega.")?;
    engine.mark_book_published("work", "2026-03-03")?;
    assert!(engine.book_changes("work")?.is_empty());
    write(ONE, 1, "Nora cierra la lonja.")?;
    only_the_first_differs(&engine)?;
    both_publications_can_be_read(&engine)?;
    fs::remove_dir_all(root)?;
    Ok(())
}

#[test]
fn e157_what_is_published_again_with_other_words_is_noted_in_revisiones() -> Test {
    let (engine, root) = versioned_novel("noted")?;
    engine.mark_book_published("work", "2026-03-03")?;
    fs::write(
        root.join("work").join(ONE),
        text(1, "Nora cierra la lonja."),
    )?;
    let noted = || -> Result<Vec<_>, Box<dyn Error>> {
        let sections = engine.notebook("work")?.sections;
        Ok(sections
            .into_iter()
            .flat_map(|section| section.entries)
            .filter(|entry| entry.kind == "revision")
            .collect())
    };
    assert!(noted()?.is_empty());
    engine.mark_book_published("work", "2026-04-04")?;
    engine.mark_book_published("work", "2026-04-04")?;
    let entries = noted()?;
    assert_eq!(entries.len(), 1, "{entries:?}");
    assert_eq!(entries[0].about.as_deref(), Some(ONE));
    assert_eq!(entries[0].date.as_deref(), Some("2026-04-04"));
    assert_eq!(entries[0].before.as_deref(), Some("Nora abre la lonja."));
    assert_eq!(entries[0].after.as_deref(), Some("Nora cierra la lonja."));
    fs::remove_dir_all(root)?;
    Ok(())
}

/// The first part shows a picture of its own, marked to go out.
fn show_a_picture(root: &Path) -> Test {
    let assets = root.join("work/branches/uno.assets");
    fs::create_dir_all(&assets)?;
    image::RgbImage::from_pixel(12, 8, image::Rgb([40, 90, 60])).save(assets.join("lonja.png"))?;
    fs::write(
        root.join("work").join(ONE),
        text(
            1,
            "Nora abre la lonja.\n\n<!-- vivarium: goes-out -->\n![La lonja](uno.assets/lonja.png)",
        ),
    )?;
    Ok(())
}

fn holds_the_picture(out: &Path) -> Test {
    let html = fs::read_to_string(out.join("work.html"))?;
    assert!(
        html.contains("<img src=\"data:image/jpeg;base64,/9j/"),
        "{html}"
    );
    let pdf = fs::read(out.join("work.pdf"))?;
    assert!(String::from_utf8_lossy(&pdf).contains("/Subtype /Image /Width 12 /Height 8"));
    Ok(())
}

#[test]
fn e156_the_files_of_the_work_hold_the_pictures_its_texts_show() -> Test {
    let (engine, root) = novel("pictures")?;
    show_a_picture(&root)?;
    approve(&engine, ONE)?;
    let summary = engine.book_summary("work")?;
    assert_eq!(
        (summary.pictures, summary.charts, summary.tables),
        (1, 0, 0)
    );
    engine.choose_outputs_folder("work", &root.join("out"))?;
    engine.save_book("work", &APPROVED)?;
    holds_the_picture(&root.join("out"))?;
    fs::remove_dir_all(root)?;
    Ok(())
}

#[test]
fn e157_an_approved_text_of_a_novel_is_not_counted_as_published() -> Test {
    let (engine, root) = novel("counts")?;
    approve(&engine, ONE)?;
    engine.mark_book_published("work", "2026-12-12")?;
    let saved = fs::read_to_string(root.join("work").join(ONE))?;
    assert!(saved.contains("status: approved"), "{saved}");
    fs::remove_dir_all(root)?;
    Ok(())
}

#[test]
fn e156_a_picture_the_files_cannot_take_is_counted() -> Test {
    let (engine, root) = novel("heic")?;
    show_a_picture(&root)?;
    fs::write(
        root.join("work/branches/uno.assets/lonja.png"),
        b"\x00\x00\x00\x18ftypheic",
    )?;
    approve(&engine, ONE)?;
    engine.choose_outputs_folder("work", &root.join("out"))?;
    assert_eq!(engine.save_book("work", &APPROVED)?.pictures_left, 1);
    fs::remove_dir_all(root)?;
    Ok(())
}

#[test]
fn e156_a_saving_that_is_cancelled_writes_no_file() -> Test {
    let (engine, root) = novel("cancel")?;
    approve(&engine, ONE)?;
    engine.choose_outputs_folder("work", &root.join("out"))?;
    let receipt = engine.save_book_unless("work", &APPROVED, &|| true)?;
    assert_eq!((receipt.folder, receipt.files.len()), (None, 0));
    assert_eq!(fs::read_dir(root.join("out"))?.count(), 0);
    fs::remove_dir_all(root)?;
    Ok(())
}
