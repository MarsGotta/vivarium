//! Métricas over the Tidewater fixture with a few more parts of its own.

use std::error::Error;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::mpsc;

use crate::engine::Engine;
use crate::story::index::{MetricsBoard, QuestionKind, SharedName};
use crate::story::metrics_aside::AsideChange;

type Test = Result<(), Box<dyn Error>>;

const WORK: &str = "tidewater";
const CHAPTER: &str = "branches/ep3-harvest-festival/ch-05-iris";
const ADA: &str = "roots/characters/ada.md";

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

fn root(work: &Path, id: &str, kind: &str, front: &str) -> Test {
    let file = work.join(id);
    fs::create_dir_all(file.parent().ok_or("a folder")?)?;
    fs::write(file, format!("---\ntype: {kind}\n{front}\n---\n"))?;
    Ok(())
}

fn part(work: &Path, order: usize, body: &str) -> Test {
    fs::write(
        work.join(CHAPTER).join(format!("part-{order}.md")),
        format!(
            "---\ntype: Branch\nx-vivarium-level: part\nx-vivarium-order: {order}\nstatus: draft\n---\n\n{body}\n"
        ),
    )?;
    Ok(())
}

struct Run {
    _space: tempfile::TempDir,
    engine: Engine,
    work: PathBuf,
}

fn cast(work: &Path) -> Test {
    root(work, "roots/characters/nora.md", "Character", "title: Nora")?;
    root(work, ADA, "Character", "title: Ada")?;
    root(work, "roots/characters/theo.md", "Character", "title: Theo")?;
    root(
        work,
        "roots/objects/buoy.md",
        "Object",
        "title: La boya roja",
    )
}

/// Parts 1 to 7: Ada is only in part 2, the buoy too; Nora is in all of them and Theo only in part 7.
fn parts(work: &Path) -> Test {
    part(work, 1, "Nora miró el agua. Nora volvió.")?;
    part(work, 2, "Ada y Nora vieron La boya roja.")?;
    for order in 3..=6 {
        part(work, order, "Nora contaba las barcas, las barcas.")?;
    }
    part(work, 7, "Theo llegó tarde.\n\n***\n\nNora cerró.")
}

fn tidewater(extra: impl Fn(&Path) -> Test) -> Result<Run, Box<dyn Error>> {
    let space = tempfile::tempdir()?;
    let fixtures = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../fixtures");
    copy(&fixtures.join("tidewater-space"), space.path())?;
    let work = space.path().join(WORK);
    cast(&work)?;
    parts(&work)?;
    extra(&work)?;
    open(space, work)
}

fn open(space: tempfile::TempDir, work: PathBuf) -> Result<Run, Box<dyn Error>> {
    let (events, _inbox) = mpsc::channel();
    let engine = Engine::start(events, || "2026-12-20T10:00:00Z".to_owned())?;
    engine.open_space(space.path());
    engine.open_work(WORK)?;
    Ok(Run {
        _space: space,
        engine,
        work,
    })
}

fn board(run: &Run) -> Result<MetricsBoard, Box<dyn Error>> {
    Ok(run.engine.work_metrics(WORK, None)?.board)
}

fn asked(board: &MetricsBoard) -> Vec<(QuestionKind, String)> {
    board
        .questions
        .iter()
        .map(|question| {
            let names: Vec<_> = question
                .roots
                .iter()
                .map(|root| root.name.as_str())
                .collect();
            (question.kind, names.join(" y "))
        })
        .collect()
}

#[test]
fn e72_the_grid_has_the_written_parts_and_the_questions_say_who_is_gone() -> Test {
    let run = tidewater(|work| part(work, 8, ""))?;
    let board = board(&run)?;
    let shorts: Vec<_> = board
        .columns
        .iter()
        .map(|column| column.part.short.as_str())
        .collect();
    assert_eq!(
        shorts,
        ["5 I", "5 II", "5 III", "5 IV", "5 V", "5 VI", "5 VII"],
        "no column for the part with no text"
    );
    assert_eq!(board.unwritten.len(), 1);
    let nora = board
        .rows
        .iter()
        .find(|row| row.name == "Nora")
        .ok_or("Nora")?;
    assert_eq!(nora.counts, [2, 1, 1, 1, 1, 1, 1]);
    assert_eq!(
        asked(&board),
        [
            (QuestionKind::Gone, "Ada".to_owned()),
            (QuestionKind::Once, "La boya roja".to_owned()),
            (QuestionKind::Apart, "Nora y Theo".to_owned()),
            (QuestionKind::Apart, "Ada y Theo".to_owned()),
        ],
        "a break between scenes keeps Theo and Nora apart"
    );
    let ada = &board.questions[0];
    assert_eq!((ada.column, ada.missed), (Some(1), 5));
    Ok(())
}

#[test]
fn e72_a_question_set_aside_returns_only_when_its_fact_changes() -> Test {
    let run = tidewater(|_| Ok(()))?;
    let first = board(&run)?
        .questions
        .into_iter()
        .next()
        .ok_or("a question")?;
    let before = fs::read(run.work.join(ADA))?;
    run.engine.set_metrics_aside(
        WORK,
        AsideChange::Question {
            key: first.key.clone(),
            fact: first.fact.clone(),
        },
    )?;
    let after = board(&run)?;
    assert_eq!(after.set_aside, 1);
    assert!(
        after
            .questions
            .iter()
            .all(|question| question.key != first.key)
    );
    assert_eq!(fs::read(run.work.join(ADA))?, before);
    assert!(run.work.join(".vivarium/metrics-set-aside.json").is_file());

    returns_with_another_fact(&run, &first.key)
}

/// More parts without her are not another fact; a new appearance is.
fn returns_with_another_fact(run: &Run, key: &str) -> Test {
    part(&run.work, 8, "Nora esperó.")?;
    assert_eq!(board(run)?.set_aside, 1);
    part(&run.work, 3, "Ada volvió con Nora.")?;
    for order in 9..=11 {
        part(&run.work, order, "Nora esperó.")?;
    }
    let back = board(run)?;
    assert!(back.questions.iter().any(|question| question.key == key));
    Ok(())
}

#[test]
fn e72_under_five_written_parts_nothing_is_asked() -> Test {
    let run = tidewater(|work| {
        for order in 3..=7 {
            part(work, order, "")?;
        }
        Ok(())
    })?;
    let board = board(&run)?;
    assert_eq!(board.columns.len(), 2);
    assert!(board.questions.is_empty());
    Ok(())
}

#[test]
fn a_shared_name_counts_for_neither_until_the_author_says_whose_it_is() -> Test {
    let run = tidewater(|work| {
        root(
            work,
            "roots/characters/clara-reed.md",
            "Character",
            "title: Clara Reed\nx-vivarium-alias: [Clara]",
        )?;
        root(
            work,
            "roots/characters/clara-vega.md",
            "Character",
            "title: Clara Vega\nx-vivarium-alias: [Clara]",
        )?;
        part(work, 7, "Clara llegó tarde.")
    })?;
    let before = board(&run)?;
    let shared = before.shared_names.first().ok_or("a shared name")?;
    assert_eq!(
        (shared.name.as_str(), shared.mentions.len(), shared.people),
        ("Clara", 1, true)
    );
    assert_eq!(shared.mentions[0].sentence, "Clara llegó tarde.");
    assert!(before.rows.iter().all(|row| !row.name.starts_with("Clara")));
    run.engine.set_metrics_aside(
        WORK,
        AsideChange::Name {
            name: shared.key.clone(),
            root: Some("roots/characters/clara-vega.md".to_owned()),
        },
    )?;
    let after = board(&run)?;
    assert!(after.shared_names.is_empty());
    let names: Vec<_> = after
        .rows
        .iter()
        .map(|row| row.name.as_str())
        .filter(|name| name.starts_with("Clara"))
        .collect();
    assert_eq!(names, ["Clara Vega"]);
    Ok(())
}

/// Two names the same two roots share are asked about one by one: whose «Clara» is says nothing of «Clarita».
#[test]
fn two_names_the_same_roots_share_are_asked_about_apart() -> Test {
    let run = tidewater(|work| {
        for (file, title) in [("clara-reed", "Clara Reed"), ("clara-vega", "Clara Vega")] {
            root(
                work,
                &format!("roots/characters/{file}.md"),
                "Character",
                &format!("title: {title}\nx-vivarium-alias: [Clara, Clarita]"),
            )?;
        }
        part(work, 7, "Clara llegó tarde.\n\nClarita no dijo nada.")
    })?;
    let asked = |board: &MetricsBoard| -> Vec<(String, String)> {
        let first = |name: &SharedName| {
            let mention = name.mentions.first();
            mention.map_or_else(String::new, |mention| mention.sentence.clone())
        };
        let shared = board.shared_names.iter();
        shared
            .map(|name| (name.name.clone(), first(name)))
            .collect()
    };
    let clarita = ("Clarita".to_owned(), "Clarita no dijo nada.".to_owned());
    assert_eq!(
        asked(&board(&run)?),
        [
            ("Clara".to_owned(), "Clara llegó tarde.".to_owned()),
            clarita.clone()
        ]
    );
    run.engine.set_metrics_aside(
        WORK,
        AsideChange::Name {
            name: "clara".to_owned(),
            root: Some("roots/characters/clara-vega.md".to_owned()),
        },
    )?;
    assert_eq!(asked(&board(&run)?), [clarita]);
    Ok(())
}

#[test]
fn a_word_not_to_count_and_an_even_pace_on_purpose_are_remembered() -> Test {
    let level = ["Uno dos tres."; 7].join("\n\n");
    let run = tidewater(|work| part(work, 1, &format!("{level}\n\nBarcas y barcas de Nora.")))?;
    let read = |run: &Run| -> Result<_, Box<dyn Error>> {
        let column = board(run)?.columns.into_iter().next().ok_or("a column")?;
        let words: Vec<_> = column.words.iter().map(|used| used.word.clone()).collect();
        Ok((column.level.len(), column.level_kept, words, column.part.id))
    };
    let (stretches, kept, words, id) = read(&run)?;
    assert_eq!((stretches, kept), (1, false));
    assert!(
        words.contains(&"barcas".to_owned()) && !words.contains(&"nora".to_owned()),
        "{words:?}"
    );
    run.engine.set_metrics_aside(
        WORK,
        AsideChange::Word {
            word: "barcas".to_owned(),
            on: true,
        },
    )?;
    run.engine
        .set_metrics_aside(WORK, AsideChange::Level { part: id, on: true })?;
    let (_, kept, words, _) = read(&run)?;
    assert!(kept && !words.contains(&"barcas".to_owned()), "{words:?}");
    Ok(())
}

#[cfg(unix)]
#[test]
fn a_part_that_cannot_be_read_is_said_and_the_rest_is_counted() -> Test {
    let run = tidewater(|work| {
        fs::write(
            work.join(CHAPTER).join("part-7.md"),
            b"---\ntype: Branch\nx-vivarium-level: part\nx-vivarium-order: 7\n---\n\n\xff\xfe",
        )?;
        Ok(())
    })?;
    let board = board(&run)?;
    assert_eq!(board.columns.len(), 6);
    assert_eq!(
        board.unread.len(),
        1,
        "{:?}",
        board
            .unwritten
            .iter()
            .map(|part| &part.id)
            .collect::<Vec<_>>()
    );
    Ok(())
}
