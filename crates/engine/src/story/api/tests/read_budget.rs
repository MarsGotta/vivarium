//! What the commands that run while the author types may read of a work, in one table. The work has many parts, so a
//! command that takes to reading all of them once more goes well over its row, and one file more does not.

use std::fs;
use std::path::Path;

use crate::base::assistants::Connected;
use crate::base::error::EngineError;
use crate::base::reads;
use crate::engine::Engine;
use crate::roots::api::tests::properties::{NORA, PART_2, WORK, tidewater};
use crate::story::presence::PresenceScope;
use crate::voice::payload::VoiceAction;

type Test = Result<(), Box<dyn std::error::Error>>;
type Run = fn(&Engine) -> Test;

const CHAPTER: &str = "branches/ep3-harvest-festival/ch-05-iris";
/// A part nobody has open.
const OTHER: &str = "branches/ep3-harvest-festival/ch-05-iris/part-30.md";

struct Row {
    name: &'static str,
    /// Whether the open part was saved since the command last ran.
    saved: bool,
    /// The most times it may read a part nobody has open.
    of_a_part: usize,
    /// The most reads of files of the work in all.
    in_all: usize,
    run: Run,
}

/// A command run after the open part was saved.
const fn after_a_save(name: &'static str, of_a_part: usize, in_all: usize, run: Run) -> Row {
    Row {
        name,
        saved: true,
        of_a_part,
        in_all,
        run,
    }
}

/// A command run again with nothing changed.
const fn unchanged(name: &'static str, of_a_part: usize, in_all: usize, run: Run) -> Row {
    Row {
        name,
        saved: false,
        of_a_part,
        in_all,
        run,
    }
}

fn done<T>(answer: Result<T, EngineError>) -> Test {
    answer?;
    Ok(())
}

fn comments(engine: &Engine) -> Test {
    let revision = engine.open_branch(WORK, PART_2)?.revision;
    done(engine.branch_comments(WORK, PART_2, &revision))
}

fn review_panel(engine: &Engine) -> Test {
    let branch = PART_2.to_owned();
    done(engine.presence_preview(WORK, &PresenceScope::Part { branch }))
}

fn relation_check(engine: &Engine) -> Test {
    let root = "roots/relationships/nora-iris.md".to_owned();
    done(engine.presence_preview(WORK, &PresenceScope::Relation { root }))
}

fn voice_pause(engine: &Engine) -> Test {
    let added = VoiceAction::AddTrait {
        name: "Frases cortas".to_owned(),
        how: Vec::new(),
        when_not: Vec::new(),
    };
    done(engine.change_voice("narrative", added))
}

const TYPED: &[Row] = &[
    unchanged("health", 0, 0, |e| done(e.project_health(WORK))),
    after_a_save("health", 2, 98, |e| done(e.project_health(WORK))),
    after_a_save("functions", 1, 55, |e| done(e.story_functions(WORK))),
    after_a_save("setups", 1, 54, |e| done(e.story_setups(WORK))),
    after_a_save("metrics", 3, 140, |e| done(e.work_metrics(WORK, None))),
    after_a_save("discoveries", 1, 68, |e| done(e.discoveries(WORK))),
    after_a_save("comments", 1, 75, comments),
    after_a_save("approved changes", 0, 5, |e| {
        done(e.approved_changes(WORK, PART_2))
    }),
    after_a_save("norm", 0, 5, |e| done(e.check_norm(WORK, PART_2))),
    after_a_save("last reading", 0, 5, |e| done(e.last_reading(WORK, PART_2))),
    after_a_save("second reading", 0, 8, |e| {
        done(e.second_reading_state(WORK, PART_2, Connected::default()))
    }),
    unchanged("a pause in the voice", 0, 0, voice_pause),
    after_a_save("the voice, looked at whole", 1, 74, |e| done(e.voice())),
    after_a_save("root properties", 0, 8, |e| {
        done(e.root_properties(WORK, NORA))
    }),
    after_a_save("root page", 0, 15, |e| done(e.root_page(WORK, NORA))),
    after_a_save("root mentions", 1, 48, |e| {
        done(e.root_mentions(WORK, NORA, None))
    }),
    after_a_save("review panel", 1, 64, review_panel),
    after_a_save("relation check", 1, 78, relation_check),
    after_a_save("chronology by months", 0, 20, |e| {
        done(e.root_moments(WORK))
    }),
    after_a_save("first mentions", 2, 85, |e| done(e.first_mentions(WORK))),
];

fn more_parts(work: &Path) -> Test {
    for number in 3..33 {
        let part = format!(
            "---\ntype: Branch\nx-vivarium-level: part\nx-vivarium-order: {number}\n---\n\nNora contó {number} barcas.\n"
        );
        fs::write(work.join(format!("{CHAPTER}/part-{number}.md")), part)?;
    }
    Ok(())
}

/// What the row's command reads once it has run before: of the other part, and in all.
fn cost(
    engine: &Engine,
    work: &Path,
    row: &Row,
) -> Result<(usize, usize), Box<dyn std::error::Error>> {
    (row.run)(engine)?;
    if row.saved {
        let text = fs::read_to_string(work.join(PART_2))?;
        fs::write(work.join(PART_2), text + "\nOtra barca.\n")?;
    }
    let (done, read) = reads::under(work, || (row.run)(engine));
    done?;
    let of_a_part = read.iter().filter(|(file, _)| file == OTHER);
    let of_a_part = of_a_part.map(|(_, times)| times).sum();
    Ok((of_a_part, read.iter().map(|(_, times)| times).sum()))
}

#[test]
fn what_runs_while_she_types_reads_no_more_than_its_row_allows() -> Test {
    let (_space, engine, work) = tidewater()?;
    let work = work.canonicalize()?;
    more_parts(&work)?;
    let mut over = Vec::new();
    for row in TYPED {
        let (of_a_part, in_all) = cost(&engine, &work, row)?;
        if of_a_part > row.of_a_part || in_all > row.in_all {
            over.push((row.name, row.saved, of_a_part, in_all));
        }
    }
    assert!(over.is_empty(), "read a part, and in all: {over:?}");
    Ok(())
}
