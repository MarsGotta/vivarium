use std::error::Error;
use std::fs;

use super::*;
use crate::base::assistants::Model;
use crate::kit::{self, CommentLabel};
use crate::library::space;
use crate::phone::host::ai::{AiCall, AiContext, AiReply};
use crate::team::api::tests::tool_server::{PART_2, Run, WORK, started};
use crate::team::assistants::Ran;
use crate::team::payload::ReviewStage;
use crate::team::review::{
    LastReading, ReadingDone, ReadingRequest, last_of, marks_of, readings_changed as changed,
};
use crate::tree::api::tests::kits::becomes_verse;

type Test = Result<(), Box<dyn Error>>;

const NARRATIVE: &str = "---\nokf_version: \"0.3\"\ntitle: Tidewater\nx-vivarium-kit: long-form-narrative\nx-vivarium-form: serial\n---\n";

fn narrative() -> Result<Run, Box<dyn Error>> {
    let run = started()?;
    fs::write(run.space.path().join(WORK).join("index.md"), NARRATIVE)?;
    run.engine.open_work(WORK)?;
    run.engine.serve_work(WORK);
    Ok(run)
}

fn line(branch: &str, reading: &str, at: &str, (comments, marks): (u32, &[&str])) -> String {
    serde_json::json!({ "date": &at[..10], "branch": branch, "kind": "reading", "reading": reading,
        "at": at, "comments": comments, "paragraphs": marks })
    .to_string()
        + "\n"
}

fn marks(text: &[&str]) -> Vec<String> {
    text.iter().map(|mark| (*mark).to_owned()).collect()
}

/// E64: the kit gives the readings, with what each one says it looks for and the labels of its comments.
#[test]
fn e64_the_kit_says_which_readings_there_are_and_what_their_comments_are_labelled() -> Test {
    let run = narrative()?;
    let work = run.engine.open_work(WORK)?;
    let named: Vec<_> = work
        .readings
        .iter()
        .map(|reading| {
            (
                reading.label.as_str(),
                reading.chosen,
                reading.labels.clone(),
            )
        })
        .collect();
    assert_eq!(
        named,
        [
            ("Historia", true, vec![CommentLabel::Continuidad]),
            (
                "Escritura",
                true,
                vec![CommentLabel::Oficio, CommentLabel::Gusto, CommentLabel::Voz]
            ),
            ("Corrección", false, vec![CommentLabel::Norma]),
        ]
    );
    // The lens that polishes the voice is asked for only while «Pulir mi voz» is on.
    assert!(!work.readings[1].lenses.contains(&"polish".to_owned()));
    Ok(())
}

#[test]
fn a_reading_asked_of_codex_while_it_is_away_starts_nothing() -> Test {
    let run = narrative()?;
    let request = ReadingRequest {
        readings: vec!["story".to_owned()],
        revision: run.engine.open_branch(WORK, PART_2)?.revision,
        selection: None,
        model: Some(Model::Codex),
    };
    let asked = run
        .engine
        .start_readings(WORK.to_owned(), PART_2.to_owned(), request, false);
    assert!(matches!(asked, Err(EngineError::Invalid(_))), "{asked:?}");
    // Nothing is under way: the next run may start.
    assert!(run.engine.will_have_room().is_ok());
    Ok(())
}

/// Every lens of a kit belongs to exactly one of its readings: none is left that nobody can ask for.
#[test]
fn every_lens_of_every_kit_is_in_one_reading() {
    for data in kit::registry() {
        let grouped: Vec<_> = data
            .readings
            .iter()
            .flat_map(|reading| reading.lenses.iter().map(String::as_str))
            .collect();
        for criterion in &data.review_lenses {
            let id = criterion.lens.id.as_str();
            let times = grouped.iter().filter(|other| **other == id).count();
            assert_eq!(times, 1, "the lens {id} of {}", data.kit.id);
        }
        assert_eq!(grouped.len(), data.review_lenses.len(), "{}", data.kit.id);
    }
}

#[test]
fn a_reading_the_kit_does_not_have_is_refused() -> Test {
    let run = narrative()?;
    let revision = run.engine.open_branch(WORK, PART_2)?.revision;
    let request = ReadingRequest {
        readings: vec!["story".to_owned(), "horoscope".to_owned()],
        revision,
        selection: None,
        model: None,
    };
    let said = format!(
        "{:?}",
        run.engine
            .start_readings(WORK.to_owned(), PART_2.to_owned(), request, true)
    );
    assert!(said.contains("no such reading"), "{said}");
    Ok(())
}

/// E64: «ofrece las lecturas… con lo último que eligió».
#[test]
fn e64_the_last_choice_of_readings_is_remembered() -> Test {
    let run = narrative()?;
    assert_eq!(run.engine.reading_choice(None)?, None);
    let chosen = marks(&["copyedit"]);
    run.engine.reading_choice(Some(chosen.clone()))?;
    assert_eq!(run.engine.reading_choice(None)?, Some(chosen));
    // Choosing none is a choice too.
    run.engine.reading_choice(Some(Vec::new()))?;
    assert_eq!(run.engine.reading_choice(None)?, Some(Vec::new()));
    Ok(())
}

#[test]
fn a_part_never_read_has_no_last_reading() -> Test {
    let run = narrative()?;
    run.engine.open_branch(WORK, PART_2)?;
    assert_eq!(run.engine.last_reading(WORK, PART_2)?, None);
    Ok(())
}

/// The marks of the paragraphs of the open part.
fn marks_now(run: &Run) -> Result<Vec<String>, Box<dyn Error>> {
    let state = run.engine.state();
    Ok(marks_of(
        state.open.as_ref().ok_or("nothing open")?.document(),
    ))
}

/// A reading of the whole open part, with two comments, comes to its end.
fn ends(run: &Run, stage: ReviewStage) -> Test {
    let work = Directory::open(&run.space.path().join(WORK))?;
    let journal: RunJournal = Arc::new(|_, _, _| {});
    let read = marks_now(run)?;
    let ended = run
        .engine
        .reading_note((&work, PART_2), "story".to_owned(), read, journal);
    let ran = Ran::chosen(Model::Claude);
    ended(stage, 2, &ran);
    Ok(())
}

/// A reading that ends well is noted with what it read; one that was stopped is not.
#[test]
fn a_whole_reading_that_ends_is_noted_and_the_next_change_is_counted() -> Test {
    let run = narrative()?;
    run.engine.open_branch(WORK, PART_2)?;
    assert!(marks_now(&run)?.len() > 1, "the part has paragraphs");
    ends(&run, ReviewStage::Cancelled)?;
    assert_eq!(run.engine.last_reading(WORK, PART_2)?, None);
    ends(&run, ReviewStage::Done)?;
    let last = noted(&run)?;
    assert_eq!(last.changed, 0);
    let story = ReadingDone {
        id: "story".to_owned(),
        comments: 2,
    };
    assert_eq!(last.readings, [story]);
    a_paragraph_more(&run)?;
    let last = noted(&run)?;
    assert_eq!(last.changed, 1);
    Ok(())
}

/// The phone asks about a part from its file, whether it is open or not.
#[test]
fn a_poem_that_was_read_whole_has_nothing_new_when_its_file_is_asked() -> Test {
    let run = narrative()?;
    becomes_verse(&run.engine, WORK, "part")?;
    let file = run.space.path().join(WORK).join(PART_2);
    let text = fs::read_to_string(&file)?;
    let front = vivarium_core::split(&text).front;
    let poem = "    Nora mira el mar\ny no dice nada.\n";
    fs::write(&file, format!("{front}\n{poem}"))?;
    run.engine.open_branch(WORK, PART_2)?;
    ends(&run, ReviewStage::Done)?;
    let last = run.engine.last_reading_of_file(WORK, PART_2)?;
    assert_eq!(last.ok_or("no reading noted")?.changed, 0);
    Ok(())
}

/// The last reading of the part, which was noted.
fn noted(run: &Run) -> Result<LastReading, Box<dyn Error>> {
    Ok(run
        .engine
        .last_reading(WORK, PART_2)?
        .ok_or("no reading noted")?)
}

/// Writes one more paragraph at the end of the part and opens it again.
fn a_paragraph_more(run: &Run) -> Test {
    let file = run.space.path().join(WORK).join(PART_2);
    let text = fs::read_to_string(&file)?;
    fs::write(&file, format!("{}\n\nUn párrafo nuevo.\n", text.trim_end()))?;
    run.engine.open_branch(WORK, PART_2)?;
    Ok(())
}

#[test]
fn the_readings_of_the_same_text_are_told_together_and_each_once() {
    let text = ["a", "b"];
    let log = line("one", "story", "2026-12-20T10:00:00Z", (9, &["z"]))
        + &line("one", "story", "2026-12-21T22:08:00Z", (3, &text))
        + "not a line\n"
        + &line("two", "copyedit", "2026-12-21T22:09:00Z", (1, &text))
        + &line("one", "writing", "2026-12-21T22:10:00Z", (0, &text))
        + &line("one", "story", "2026-12-21T22:12:00Z", (1, &text));
    let last = last_of(&log, "one", &marks(&text));
    let done = |id: &str, comments| ReadingDone {
        id: id.to_owned(),
        comments,
    };
    assert_eq!(
        last,
        Some(LastReading {
            at: "2026-12-21T22:12:00Z".to_owned(),
            readings: vec![done("writing", 0), done("story", 1)],
            changed: 0,
        })
    );
}

#[test]
fn a_paragraph_changed_counts_once_and_one_taken_away_counts_too() {
    let read = marks(&["a", "b", "b", "c"]);
    assert_eq!(changed(&read, &marks(&["a", "b", "b", "d"])), 1, "changed");
    assert_eq!(
        changed(&read, &marks(&["a", "b", "c"])),
        1,
        "one of two alike gone"
    );
    assert_eq!(
        changed(&read, &marks(&["b", "b", "c", "a"])),
        1,
        "one moved to the end"
    );
    assert_eq!(changed(&read, &read), 0, "the same text");
    assert_eq!(changed(&[], &[]), 0, "nothing");
    assert_eq!(
        changed(&read, &marks(&["a", "b", "b", "c", "e", "f"])),
        2,
        "added"
    );
}

/// E35 from the phone: the Mac tells how a part's readings stand and when it was last read, without opening it over whatever she has
/// on screen; a reading the kit does not have starts nothing, and «Detener» stops only what the phone asked for.
#[test]
fn e35_a_paired_phone_is_told_how_a_part_stands_and_starts_nothing_the_kit_does_not_have() -> Test {
    let run = narrative()?;
    let hub = tempfile::tempdir()?;
    let id = space::keep_id(run.space.path(), None)?;
    let context = AiContext {
        folder: hub.path(),
        device: "iPhone de prueba",
        space: Some(&id),
    };
    let ask = |call| run.engine.serve_phone_ai(&context, call);
    let reading = || AiCall::Reading {
        work_id: WORK.to_owned(),
        branch_id: PART_2.to_owned(),
    };
    let AiReply::Reading {
        running,
        asked,
        last,
        ..
    } = ask(reading())
    else {
        return Err("not the readings".into());
    };
    assert!(!running && asked.is_empty() && last.is_null());

    a_reading_outside_the_kit_keeps_nothing(&run, &ask)?;

    let stop = AiCall::StopReading {
        work_id: WORK.to_owned(),
        branch_id: PART_2.to_owned(),
    };
    assert_eq!(ask(stop), AiReply::Stopped);
    let outside = AiCall::Reading {
        work_id: WORK.to_owned(),
        branch_id: "../part.md".to_owned(),
    };
    assert!(matches!(ask(outside), AiReply::Refused { .. }));
    Ok(())
}

fn a_reading_outside_the_kit_keeps_nothing(run: &Run, ask: &impl Fn(AiCall) -> AiReply) -> Test {
    let revision = run.engine.open_branch(WORK, PART_2)?.revision;
    let read = AiCall::Read {
        id: "phone-1".to_owned(),
        work_id: WORK.to_owned(),
        branch_id: PART_2.to_owned(),
        request: Box::new(ReadingRequest {
            readings: vec!["horoscope".to_owned()],
            revision,
            selection: None,
            model: None,
        }),
    };
    assert!(matches!(ask(read), AiReply::Refused { .. }));
    let AiReply::Reading { asked, .. } = ask(AiCall::Reading {
        work_id: WORK.to_owned(),
        branch_id: PART_2.to_owned(),
    }) else {
        return Err("not the readings".into());
    };
    assert!(asked.is_empty(), "nothing is kept of what did not start");
    Ok(())
}
