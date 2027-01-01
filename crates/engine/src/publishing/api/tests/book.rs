//! E154, E156 and E157 · a work that comes out together, driven through the engine.

use std::error::Error;
use std::fs;
use std::path::Path;
use std::process::Command;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc;

use crate::base::test_folder::TestFolder;
use crate::engine::Engine;
use crate::publishing::deliveries::{DeliveryChange, DeliveryMove};
use crate::publishing::payload::{BookChoice, BookWhy};
use crate::publishing::publication::PublicationChange;
use crate::text::payload::Block;
use crate::tree::payload::BranchMove;
use crate::writing::api::tests::support::while_a_pipe_waits;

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
fn novel(name: &str) -> Result<(Engine, TestFolder), Box<dyn Error>> {
    let root = TestFolder::new(&format!("book-{name}"))?;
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
    let engine = engine_on(&root)?;
    Ok((engine, root))
}

/// Where the engine of a test reads its day, inside the folder of the test so that it goes with it.
const CLOCK: &str = ".clock";

/// An engine on the space at `root` with its work open. Its day is 12 December 2026 until [`published_on`] moves it.
fn engine_on(root: &Path) -> Result<Engine, Box<dyn Error>> {
    let (sender, events) = mpsc::channel();
    std::mem::forget(events);
    let clock = root.join(CLOCK);
    let engine = Engine::start(sender, move || {
        fs::read_to_string(&clock).unwrap_or_else(|_| "2026-12-12T12:00:00Z".to_owned())
    })?;
    engine.open_space(root);
    engine.open_work("work")?;
    Ok(engine)
}

/// Records that she published the work on `day`, by moving the clock of the novel at `root` there.
fn published_on(engine: &Engine, root: &Path, day: &str) -> Test {
    fs::write(root.join(CLOCK), format!("{day}T12:00:00Z"))?;
    engine.mark_book_published("work")?;
    Ok(())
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
fn saved_once(name: &str) -> Result<(Engine, TestFolder), Box<dyn Error>> {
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
fn e154_taking_back_an_approval_of_entregas_makes_its_facts_drafts_again() -> Test {
    let (engine, root) = novel("take-back")?;
    let held = fs::read_to_string(root.join("work").join(ROOT))?;

    let undo = engine.change_deliveries(
        "work",
        &[DeliveryMove {
            branch_id: ONE.to_owned(),
            change: DeliveryChange::Approve,
        }],
    )?;

    assert!(fs::read_to_string(root.join("work").join(ROOT))?.contains("status: stable"));
    engine.take_back("work", undo.undo.as_deref().unwrap_or_default())?;
    assert_eq!(fs::read_to_string(root.join("work").join(ROOT))?, held);
    Ok(())
}

/// Writing the files takes as long as the disk does: a save is taken meanwhile.
#[test]
fn a_save_is_taken_while_the_book_is_being_written() -> Test {
    let (engine, root) = novel("meanwhile")?;
    approve(&engine, ONE)?;
    engine.choose_outputs_folder("work", &root.join("out"))?;
    // A pipe by the name of the HTML: what is there is read before it is replaced.
    let view = engine.open_branch("work", TWO)?;
    let (exporting, saving) = (engine.clone(), engine.clone());
    let (receipt, saved) = while_a_pipe_waits(
        &root.join("out/work.html"),
        move || exporting.save_book("work", &APPROVED),
        move || {
            let edits = view.blocks.into_iter().map(Block::unchanged_edit).collect();
            saving.save_branch("work", TWO, edits, &view.revision, false, None)
        },
    )?;

    saved?;
    let receipt = receipt?;
    assert_eq!(receipt.files, ["work.pdf"]);
    assert_eq!(receipt.failed.len(), 1);
    Ok(())
}

#[test]
fn e154_what_a_text_establishes_is_firm_once_it_is_approved() -> Test {
    let (engine, root) = novel("firm")?;
    approve(&engine, ONE)?;
    let detail = fs::read_to_string(root.join("work").join(ROOT))?;
    assert!(detail.contains("status: stable"), "{detail}");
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
    Ok(())
}

#[test]
fn e157_what_changed_since_it_was_published_is_said() -> Test {
    let (engine, root) = novel("since")?;
    assert_eq!(engine.book_summary("work")?.published_on, None);
    published_on(&engine, &root, "2026-03-03")?;
    let summary = engine.book_summary("work")?;
    assert_eq!(summary.published_on.as_deref(), Some("2026-03-03"));
    assert!(summary.changed.is_empty());
    fs::write(root.join("work").join(TWO), text(2, "Theo no llega."))?;
    assert_eq!(engine.book_summary("work")?.changed.len(), 1);
    Ok(())
}

#[test]
fn e154_giving_a_text_its_day_approves_it_and_keeps_the_day_it_was_approved() -> Test {
    let (engine, root) = novel("scheduled")?;
    let view = engine.open_branch("work", ONE)?;
    let day = |day: &str| PublicationChange::Scheduled {
        day: day.to_owned(),
    };

    let first = engine.set_branch_state("work", ONE, &day("2027-01-05"), &view.revision)?;
    fs::write(root.join(CLOCK), "2026-12-20T12:00:00Z")?;
    engine.set_branch_state("work", ONE, &day("2027-01-09"), &first.revision)?;

    let part = fs::read_to_string(root.join("work").join(ONE))?;
    assert!(
        part.contains("x-vivarium-approved: \"2026-12-12\""),
        "{part}"
    );
    assert!(fs::read_to_string(root.join("work").join(ROOT))?.contains("status: stable"));
    Ok(())
}

/// Writes the record an earlier version of the app left: the mark of each text, taken over what it wrote then.
fn recorded_before(root: &Path, work: &str, id: &str, mark: &str) -> Test {
    fs::create_dir_all(root.join(work).join(".vivarium"))?;
    fs::write(
        root.join(work).join(".vivarium/publication.json"),
        format!(r#"{{"day": "2026-03-03", "texts": {{"{id}": "{mark}"}}}}"#),
    )?;
    Ok(())
}

/// The mark 0.4.0 wrote for «Nora abre la lonja.»: the publications already recorded stay as they were.
#[test]
fn a_mark_written_by_an_earlier_version_still_says_the_text_is_unchanged() -> Test {
    let (engine, root) = novel("old-mark")?;
    let mark = "cc1cef8e5a9094dd4b6240b6824b95226faa92d6ce8570dbdf6e06932a753d68";
    recorded_before(&root, "work", ONE, mark)?;

    let unchanged = engine.book_summary("work")?;
    fs::write(
        root.join("work").join(ONE),
        text(1, "Nora cierra la lonja."),
    )?;
    let changed = engine.book_summary("work")?;

    assert_eq!(unchanged.published_on.as_deref(), Some("2026-03-03"));
    assert_eq!((unchanged.changed.len(), changed.changed.len()), (0, 1));
    Ok(())
}

/// Before a poem went out line by line its mark was taken over the prose reading of it.
#[test]
fn a_poem_marked_as_published_by_an_earlier_version_is_not_said_to_have_changed() -> Test {
    let (engine, root) = novel("old-poem")?;
    let poem = |lines: &str| {
        format!("---\ntype: Branch\nx-vivarium-level: poema\nstatus: draft\n---\n\n{lines}\n")
    };
    fs::write(
        root.join("work/index.md"),
        "---\nokf_version: \"0.3\"\ntitle: Orillas\nx-vivarium-kit: poetry\nx-vivarium-form: collection\n---\n",
    )?;
    fs::remove_file(root.join("work").join(TWO))?;
    fs::write(
        root.join("work").join(ONE),
        poem("El agua vuelve\n    a la arena."),
    )?;
    // What 0.4.0 wrote for it: the mark of its two lines read as one paragraph of prose.
    let mark = "f296af3b4781d8c96b300eeec1d236182d6aff1e0e6bcb0d84653beb4bf8ec63";
    recorded_before(&root, "work", ONE, mark)?;

    let unchanged = engine.book_summary("work")?;
    fs::write(
        root.join("work").join(ONE),
        poem("El agua vuelve\n    a la orilla."),
    )?;
    let changed = engine.book_summary("work")?;

    assert_eq!((unchanged.changed.len(), changed.changed.len()), (0, 1));
    Ok(())
}

/// A book of one poem of `lines`, marked as published here.
fn marked_poem(name: &str, lines: &str) -> Result<(Engine, TestFolder), Box<dyn Error>> {
    let (engine, root) = novel(name)?;
    fs::write(
        root.join("work/index.md"),
        "---\nokf_version: \"0.3\"\ntitle: Orillas\nx-vivarium-kit: poetry\nx-vivarium-form: collection\n---\n",
    )?;
    fs::remove_file(root.join("work").join(TWO))?;
    write_poem(&root, lines)?;
    engine.mark_book_published("work")?;
    Ok((engine, root))
}

fn write_poem(root: &Path, lines: &str) -> Test {
    let front = "---\ntype: Branch\nx-vivarium-level: poema\nstatus: draft\n---\n";
    fs::write(root.join("work").join(ONE), format!("{front}\n{lines}\n"))?;
    Ok(())
}

#[test]
fn a_poem_changed_since_it_was_marked_is_told_as_changed() -> Test {
    const POEM: &str = "El agua vuelve\na la arena.";
    // Read as prose, an indented first line is already a block of its own.
    const INDENTED: &str = "    Entra la barca\nsin nadie\na la arena.";
    let changes = [
        ("word", POEM, "El agua vuelve\na la orilla."),
        ("joined", POEM, "El agua vuelve a la arena."),
        ("indented", POEM, "El agua vuelve\n    a la arena."),
        ("split", POEM, "El agua vuelve\n\na la arena."),
        ("first line in", POEM, "  El agua vuelve\na la arena."),
        (
            "second line in by one",
            POEM,
            "El agua vuelve\n a la arena.",
        ),
        (
            "split after an indented line",
            INDENTED,
            "    Entra la barca\n\nsin nadie\na la arena.",
        ),
    ];
    let mut unseen = Vec::new();
    for (name, marked, now) in changes {
        let (engine, root) = marked_poem(&format!("poem-{name}"), marked)?;
        assert!(engine.book_changes("work")?.is_empty(), "{name}");
        write_poem(&root, now)?;
        if engine.book_changes("work")?.is_empty() {
            unseen.push(name);
        }
    }
    assert_eq!(unseen, Vec::<&str>::new());
    Ok(())
}

/// The novel in a space that keeps versions.
fn versioned_novel(name: &str) -> Result<(Engine, TestFolder), Box<dyn Error>> {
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

/// The version kept of a text and the mark recorded of it are taken over the same words, even when another
/// text is saved while the publication is being marked.
#[test]
fn a_text_saved_while_the_publication_is_marked_is_told_with_what_changed_in_it() -> Test {
    let (engine, root) = versioned_novel("while-marked")?;
    drop(engine);
    let record = root.join("work/.vivarium/publication.json");
    let second = root.join("work").join(TWO);
    let (sender, events) = mpsc::channel();
    std::mem::forget(events);
    // The day is asked for again between the record and the versions: the save arrives then.
    let saved = AtomicBool::new(false);
    let engine = Engine::start(sender, move || {
        if record.exists() && !saved.swap(true, Ordering::SeqCst) {
            let _ = fs::write(&second, text(2, "Theo no llega."));
        }
        "2026-03-03T12:00:00Z".to_owned()
    })?;
    engine.open_space(&root);
    engine.open_work("work")?;

    engine.mark_book_published("work")?;

    let changes = engine.book_changes("work")?;
    assert_eq!(changes.len(), 1);
    let passages = format!("{:?}", changes[0].passages);
    assert!(passages.contains("Theo no llega"), "{passages}");
    Ok(())
}

#[test]
fn e157_two_publications_of_one_day_keep_a_version_each_and_the_last_one_counts() -> Test {
    let (engine, root) = versioned_novel("twice")?;
    let write =
        |branch, order, words| fs::write(root.join("work").join(branch), text(order, words));
    published_on(&engine, &root, "2026-03-03")?;
    write(TWO, 2, "Theo no llega.")?;
    published_on(&engine, &root, "2026-03-03")?;
    assert!(engine.book_changes("work")?.is_empty());
    write(ONE, 1, "Nora cierra la lonja.")?;
    only_the_first_differs(&engine)?;
    both_publications_can_be_read(&engine)?;
    Ok(())
}

#[test]
fn e157_what_is_published_again_with_other_words_is_noted_in_revisiones() -> Test {
    let (engine, root) = versioned_novel("noted")?;
    published_on(&engine, &root, "2026-03-03")?;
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
    published_on(&engine, &root, "2026-04-04")?;
    published_on(&engine, &root, "2026-04-04")?;
    let entries = noted()?;
    assert_eq!(entries.len(), 1, "{entries:?}");
    assert_eq!(entries[0].about.as_deref(), Some(ONE));
    assert_eq!(entries[0].date.as_deref(), Some("2026-04-04"));
    assert_eq!(entries[0].before.as_deref(), Some("Nora abre la lonja."));
    assert_eq!(entries[0].after.as_deref(), Some("Nora cierra la lonja."));
    Ok(())
}

#[test]
fn a_text_that_moved_since_it_was_published_still_says_what_is_different() -> Test {
    let (engine, root) = versioned_novel("moved")?;
    published_on(&engine, &root, "2026-03-03")?;
    let chapter = engine.add_branch("work", None, Some("chapter"))?.id;
    let into = BranchMove::Into { target: chapter };
    let now = engine.move_branch("work", ONE, &into)?.id;
    fs::write(
        root.join("work").join(&now),
        text(1, "Nora cierra la lonja."),
    )?;

    let changes = engine.book_changes("work")?;

    assert_eq!(changes.len(), 1, "it is not listed as changed");
    assert_eq!(changes[0].id, now);
    let passages = format!("{:?}", changes[0].passages);
    assert!(passages.contains("abre"), "{passages}");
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
    Ok(())
}

#[test]
fn e157_an_approved_text_of_a_novel_is_not_counted_as_published() -> Test {
    let (engine, root) = novel("counts")?;
    approve(&engine, ONE)?;
    published_on(&engine, &root, "2026-12-12")?;
    let saved = fs::read_to_string(root.join("work").join(ONE))?;
    assert!(saved.contains("status: approved"), "{saved}");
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
    Ok(())
}

/// Half written by another program, or of a newer version: the record of what was published is never taken for none.
#[test]
fn a_publication_record_that_cannot_be_read_is_not_written_over() -> Test {
    let (engine, root) = novel("record-unread")?;
    let record = root.join("work/.vivarium/publication.json");
    fs::create_dir_all(root.join("work/.vivarium"))?;
    fs::write(&record, "{\"day\":")?;

    let refused = engine.mark_book_published("work");

    let said = refused.map_err(|error| error.to_string()).err();
    assert!(said.is_some_and(|said| said.contains("publication.json")));
    assert_eq!(fs::read_to_string(&record)?, "{\"day\":");
    let summary = engine.book_summary("work")?;
    assert_eq!(summary.published_on, None);
    assert!(summary.record_unread, "it is not told as never published");
    Ok(())
}
