//! «Dónde estamos» as a view (round 10, P19): every value it shows is read from the work's files and versions
//! or recognised in its text, on the author's own clock. Each test fixes the moment and the offset from UTC.

use std::error::Error;
use std::fs;
use std::path::Path;
use std::process::Command;
use std::sync::mpsc;

use crate::engine::Engine;
use crate::story::api::where_we_are::{SinceItem, WhereWeAreView};
use crate::story::where_we_are::{BufferState, StopState, StripState};
use crate::text::payload::Block;

type Test = Result<(), Box<dyn Error>>;

/// Tuesday 15 December 2026 at noon in Madrid (11:00 UTC).
const NOON_15: u32 = 1_797_332_400;
const MADRID: i32 = 3600;

fn madrid(_: i64) -> i32 {
    MADRID
}

fn words(count: usize) -> String {
    vec!["palabra"; count].join(" ")
}

fn part(order: u32, status: &str, extra: &str, text: &str) -> String {
    format!(
        "---\ntype: Branch\nx-vivarium-level: part\nstatus: {status}\nx-vivarium-order: {order}\n{extra}---\n\n{text}\n"
    )
}

fn holder(level: &str, order: u32, extra: &str, text: &str) -> String {
    format!(
        "---\ntype: Branch\nx-vivarium-level: {level}\nx-vivarium-order: {order}\n{extra}---\n\n{text}\n"
    )
}

fn out(order: u32, day: &str, planned: Option<&str>, count: usize) -> String {
    let planned = planned.map_or(String::new(), |day| {
        format!("x-vivarium-planned: \"{day}\"\n")
    });
    part(
        order,
        "stable",
        &format!("x-vivarium-published: \"{day}\"\n{planned}"),
        &words(count),
    )
}

/// Three episodes: the first out (9 and 10 December); the second with three parts out (11 and 13), today's
/// part being written and tomorrow's approved; the third, «Pleamar», with one part planned for the 17th.
fn serial() -> Vec<(String, String)> {
    let mut files = vec![
        (
            "ep1/branch.md",
            holder("episode", 1, "", "Empieza el invierno."),
        ),
        ("ep1/ch-01/branch.md", holder("chapter", 1, "", "")),
        (
            "ep1/ch-01/part-1.md",
            out(1, "2026-12-09", Some("2026-12-09"), 2_400),
        ),
        ("ep1/ch-01/part-2.md", out(2, "2026-12-10", None, 2_500)),
        (
            "ep3/branch.md",
            holder("episode", 3, "title: Pleamar\n", ""),
        ),
        ("ep3/ch-03/branch.md", holder("chapter", 1, "", "")),
        ("ep3/ch-03/part-1.md", draft(1, "2026-12-17", "")),
    ];
    files.extend(second_episode());
    files
        .into_iter()
        .map(|(path, source)| (format!("branches/{path}"), source))
        .collect()
}

fn draft(order: u32, planned: &str, text: &str) -> String {
    part(
        order,
        "draft",
        &format!("x-vivarium-planned: \"{planned}\"\n"),
        text,
    )
}

const PLAN: &str = "## Plan\n\n**2 (IV).** La cena se tuerce antes del postre. Luego llueve.\n\n**2 (V).** Vuelven al faro.";

fn second_episode() -> Vec<(&'static str, String)> {
    let pov = "x-vivarium-point-of-view: \"/roots/characters/nora.md\"\n";
    let today = format!("{} contaba las barcas amarradas.", words(119));
    vec![
        ("ep2/branch.md", holder("episode", 2, "", PLAN)),
        ("ep2/ch-02/branch.md", holder("chapter", 1, pov, "")),
        (
            "ep2/ch-02/part-1.md",
            out(1, "2026-12-11", Some("2026-12-12"), 2_600),
        ),
        ("ep2/ch-02/part-2.md", out(2, "2026-12-13", None, 2_550)),
        ("ep2/ch-02/part-3.md", out(3, "2026-12-13", None, 2_450)),
        ("ep2/ch-02/part-4.md", draft(4, "2026-12-15", &today)),
        (
            "ep2/ch-02/part-5.md",
            part(
                5,
                "approved",
                "x-vivarium-planned: \"2026-12-16\"\n",
                &words(30),
            ),
        ),
    ]
}

const WHERE: &str = "---\ntype: State\n---\n\n**Publicado.** Todo el episodio 1.\n\n**12 de diciembre, por la noche.** Una nota más vieja.\n\n**14 de diciembre, por la noche.** Falta decidir si la farera lo sabe.\n\n<!-- una nota escondida -->\n\nUn párrafo sin marca.\n";

const DECISION: &str = "---\ntype: Decision\ntitle: Nora ya no cuenta barcas\nx-vivarium-decided-on: \"2026-12-12\"\nx-vivarium-decided-by: La autora\nx-vivarium-decision: Nora mira el mar.\nx-vivarium-retired-phrases:\n  - contaba las barcas amarradas\nx-vivarium-state: decidida\n---\n\nLas barcas ya no salen.\n";

fn extras() -> Vec<(String, String)> {
    [
        ("index.md", "---\nokf_version: \"0.3\"\ntitle: Mareas\nx-vivarium-kit: long-form-narrative\nx-vivarium-form: serial\n---\n"),
        ("where-we-are.md", WHERE),
        ("outline.md", "# Escaleta\n\nTres episodios.\n"),
        ("roots/characters/nora.md", "---\ntype: Character\ntitle: Nora\n---\n"),
        ("notebook/decisions/nora-ya-no-cuenta-barcas.md", DECISION),
    ]
    .into_iter()
    .map(|(path, source)| (path.to_owned(), source.to_owned()))
    .collect()
}

/// A space whose work `obra` holds `files` (paths from the work's folder), with the practice guide.
fn space_with(files: &[(String, String)]) -> Result<(tempfile::TempDir, Engine), Box<dyn Error>> {
    let space = tempfile::tempdir()?;
    fs::write(
        space.path().join("vivarium.yml"),
        "vivarium: 1\nkind: author-space\n",
    )?;
    let guide = "# Guía\n\n## Ahora\n\nSubtexto en el diálogo.\n";
    for (path, source) in files.iter().chain(&[(
        "../practice/narrative-guide.md".to_owned(),
        guide.to_owned(),
    )]) {
        let target = space.path().join("obra").join(path);
        fs::create_dir_all(target.parent().ok_or("no parent")?)?;
        fs::write(target, source)?;
    }
    let (sender, events) = mpsc::channel();
    std::mem::forget(events);
    let engine = Engine::start(sender, || "2026-12-15T11:00:00Z".to_owned())?;
    engine.open_space(space.path());
    Ok((space, engine))
}

fn serial_space() -> Result<(tempfile::TempDir, Engine), Box<dyn Error>> {
    let mut files = serial();
    files.extend(extras());
    space_with(&files)
}

fn set_time(path: &Path, seconds: u64) -> Test {
    let time = std::time::UNIX_EPOCH + std::time::Duration::from_secs(seconds);
    fs::File::options()
        .write(true)
        .open(path)?
        .set_modified(time)?;
    Ok(())
}

fn view(engine: &Engine, now: u32) -> Result<WhereWeAreView, Box<dyn Error>> {
    Ok(engine.where_we_are_view("obra", now, &madrid)?)
}

fn git(space: &Path, args: &[&str], date: &str) -> Test {
    let out = Command::new("git")
        .args([
            "-c",
            "user.name=Test",
            "-c",
            "user.email=test@example.invalid",
        ])
        .args(args)
        .current_dir(space)
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .env("GIT_AUTHOR_DATE", date)
        .env("GIT_COMMITTER_DATE", date)
        .output()?;
    if !out.status.success() {
        return Err(String::from_utf8_lossy(&out.stderr).into_owned().into());
    }
    Ok(())
}

#[test]
fn today_and_the_last_close_are_days_and_times_of_the_authors_own_zone() -> Test {
    let (space, engine) = serial_space()?;
    git(space.path(), &["init", "-q"], "2026-12-14T23:40:00+01:00")?;
    git(space.path(), &["add", "-A"], "2026-12-14T23:40:00+01:00")?;
    git(
        space.path(),
        &["commit", "-q", "-m", "Ciclo cerrado: capítulo 2, parte III"],
        "2026-12-14T23:40:00+01:00",
    )?;
    let shown = view(&engine, NOON_15)?;
    assert_eq!(
        (shown.today.date.as_str(), shown.today.weekday),
        ("2026-12-15", 2)
    );
    let close = shown.last_close.ok_or("no last close")?;
    assert_eq!(
        (
            close.day.date.as_str(),
            close.day.days_ago,
            close.time.as_str()
        ),
        ("2026-12-14", 1, "23:40")
    );
    // 23:30 UTC on the 15th is already Wednesday the 16th in Madrid, and the close was at 17:40 in New York.
    let late = 1_797_377_400;
    assert_eq!(view(&engine, late)?.today.date, "2026-12-16");
    let new_york = engine.where_we_are_view("obra", late, &|_| -5 * 3600)?;
    assert_eq!(new_york.today.date, "2026-12-15");
    let close = new_york.last_close.ok_or("no last close")?;
    assert_eq!(
        (close.day.date.as_str(), close.time.as_str()),
        ("2026-12-14", "17:40")
    );
    Ok(())
}

#[test]
fn without_a_close_in_the_versions_the_bar_names_no_last_close() -> Test {
    let (_space, engine) = serial_space()?;
    assert_eq!(view(&engine, NOON_15)?.last_close, None);
    Ok(())
}

#[test]
fn today_part_is_the_one_still_written_with_the_earliest_day_and_counts_its_words() -> Test {
    let (space, engine) = serial_space()?;
    for (path, _) in serial() {
        set_time(&space.path().join("obra").join(path), 1_796_000_000)?;
    }
    let today = space.path().join("obra/branches/ep2/ch-02/part-4.md");
    set_time(&today, 1_797_288_600)?; // 14 December at 23:50 in Madrid
    let part = view(&engine, NOON_15)?
        .today_part
        .ok_or("no part for today")?;
    assert_eq!(part.branch_id, "branches/ep2/ch-02/part-4.md");
    assert_eq!(part.name, "2 (IV)");
    assert_eq!(part.point_of_view.as_deref(), Some("Nora"));
    assert_eq!(part.plan_names, ["2 (IV)", "Parte (IV)"]);
    assert!(
        part.plan
            .as_deref()
            .is_some_and(|plan| plan.contains("La cena se tuerce"))
    );
    assert_eq!((part.words, part.usual_words), (123, Some(2_500)));
    let left = part.left_at.ok_or("no time she left it")?;
    assert_eq!((left.day.days_ago, left.time.as_str()), (1, "23:50"));
    Ok(())
}

#[test]
fn without_a_published_part_there_is_no_usual_length_no_week_and_no_forecast() -> Test {
    let mut files: Vec<(String, String)> = serial()
        .into_iter()
        .filter(|(path, _)| {
            !path.contains("ep1")
                && !path.contains("part-1")
                && !path.contains("part-2")
                && !path.contains("part-3")
        })
        .collect();
    files.extend(extras());
    let (_space, engine) = space_with(&files)?;
    let shown = view(&engine, NOON_15)?;
    assert_eq!(
        shown.today_part.ok_or("no part for today")?.usual_words,
        None
    );
    assert_eq!((shown.week, shown.forecast), (None, None));
    let season = shown.season.ok_or("no season")?;
    assert_eq!((season.published, season.total), (0, 2));
    Ok(())
}

#[test]
fn the_season_draws_each_episode_by_shape_and_counts_what_is_out() -> Test {
    let (_space, engine) = serial_space()?;
    let season = view(&engine, NOON_15)?.season.ok_or("no season")?;
    let stops: Vec<(&str, StopState)> = season
        .stops
        .iter()
        .map(|stop| (stop.number.as_str(), stop.state))
        .collect();
    assert_eq!(
        stops,
        [
            ("1", StopState::Published),
            ("2", StopState::Current),
            ("3", StopState::Ahead)
        ]
    );
    assert_eq!(season.current, Some(2));
    assert_eq!((season.published, season.total), (5, 8));
    assert_eq!(season.whole.as_deref(), Some("La temporada"));
    assert_eq!(
        season.level.map(|level| level.noun).as_deref(),
        Some("episodio")
    );
    assert_eq!(season.outline_id.as_deref(), Some("outline.md"));
    Ok(())
}

#[test]
fn the_week_counts_parts_and_days_and_the_pace_gives_the_last_episodes_day() -> Test {
    let (_space, engine) = serial_space()?;
    let shown = view(&engine, NOON_15)?;
    let week = shown.week.ok_or("no week")?;
    assert_eq!((week.parts, week.days), (5, 4));
    // Three parts left at five a week: five days, today the first.
    let forecast = shown.forecast.ok_or("no forecast")?;
    assert_eq!(
        (forecast.name.as_str(), forecast.day.date.as_str()),
        ("Pleamar", "2026-12-19")
    );
    Ok(())
}

#[test]
fn the_plan_says_one_a_day_until_its_last_day_with_tomorrows_part_ready_ahead() -> Test {
    let (_space, engine) = serial_space()?;
    let plan = view(&engine, NOON_15)?.plan.ok_or("no plan")?;
    assert_eq!((plan.parts, plan.per_day), (3, Some(1)));
    assert_eq!(plan.until.map(|day| day.day), Some(17));
    assert_eq!((plan.buffer, plan.buffer_parts), (BufferState::Ahead, 1));
    let strip: Vec<(u32, StripState)> = plan
        .days
        .iter()
        .map(|day| (day.day.day, day.state))
        .collect();
    assert_eq!(
        strip,
        [
            (9, StripState::Published),
            (10, StripState::Published),
            (11, StripState::Published),
            (12, StripState::Quiet),
            (13, StripState::Published),
            (14, StripState::Quiet),
            (15, StripState::Today),
            (16, StripState::Planned),
            (17, StripState::Planned),
        ]
    );
    let parts = |at: usize| -> Vec<(&str, &str, bool)> {
        plan.days[at]
            .parts
            .iter()
            .map(|part| (part.branch_id.as_str(), part.name.as_str(), part.published))
            .collect()
    };
    assert_eq!(
        parts(4),
        [
            ("branches/ep2/ch-02/part-2.md", "2 (II)", true),
            ("branches/ep2/ch-02/part-3.md", "2 (III)", true),
        ]
    );
    assert_eq!(parts(5), []);
    assert_eq!(parts(7), [("branches/ep2/ch-02/part-5.md", "2 (V)", false)]);
    Ok(())
}

#[test]
fn on_time_and_behind_are_read_from_the_days_the_parts_not_out_are_planned_for() -> Test {
    let (space, engine) = serial_space()?;
    let tomorrow = space.path().join("obra/branches/ep2/ch-02/part-5.md");
    fs::write(
        &tomorrow,
        part(5, "draft", "x-vivarium-planned: \"2026-12-16\"\n", ""),
    )?;
    let plan = view(&engine, NOON_15)?.plan.ok_or("no plan")?;
    assert_eq!((plan.buffer, plan.buffer_parts), (BufferState::OnTime, 0));
    // On the 17th, today's part of the 15th and the one of the 16th are not out: two behind, two missed days.
    let plan = view(&engine, NOON_15 + 2 * 86_400)?.plan.ok_or("no plan")?;
    assert_eq!((plan.buffer, plan.buffer_parts), (BufferState::Behind, 2));
    let missed: Vec<u32> = plan
        .days
        .iter()
        .filter(|day| day.state == StripState::Missed)
        .map(|day| day.day.day)
        .collect();
    assert_eq!(missed, [15, 16]);
    Ok(())
}

#[test]
fn since_the_weeks_first_day_lists_what_came_out_was_decided_and_closed_newest_first() -> Test {
    let (_space, engine) = serial_space()?;
    let since = view(&engine, NOON_15)?.since;
    assert_eq!((since.from.day, since.from.weekday), (9, 3));
    let lines: Vec<String> = since.items.iter().map(line).collect();
    assert_eq!(
        lines,
        [
            "13 published 2 (II)+2 (III) pov=Nora opens=- early=-",
            "12 decided Nora ya no cuenta barcas by=La autora",
            "11 published 2 (I) pov=Nora opens=2 early=1",
            "10 published 1 (II) pov=- opens=- early=-",
            "10 completed 1 last=1 (II)",
            "9 published 1 (I) pov=- opens=1 early=0",
        ]
    );
    Ok(())
}

#[test]
fn decisions_of_a_day_that_begin_alike_share_one_line_and_say_what_each_decides() -> Test {
    let (space, engine) = serial_space()?;
    let cut = |own: &str, by: &str| {
        format!(
            "---\ntype: Decision\ntitle: \"Repaso de la cena del faro, porque la cena…\"\nx-vivarium-decided-on: \"2026-12-14\"\nx-vivarium-decided-by: {by}\nx-vivarium-state: decidida\n---\n\nRepaso de la cena del faro, porque la cena quedaba larga. {own}\n"
        )
    };
    let folder = space.path().join("obra/notebook/decisions");
    fs::create_dir_all(&folder)?;
    fs::write(
        folder.join("repaso-1.md"),
        cut("Theo no compra el farol.", "Iris"),
    )?;
    fs::write(
        folder.join("repaso-2.md"),
        cut("Lena no baja al bar.", "Iris"),
    )?;
    let since = view(&engine, NOON_15)?.since;
    assert_eq!(
        line(&since.items[0]),
        "14 decided Repaso de la cena del faro by=Iris | Theo no compra el farol. | Lena no baja al bar."
    );
    assert_eq!(since.items.len(), 7);
    Ok(())
}

fn line(item: &SinceItem) -> String {
    match item {
        SinceItem::Published {
            day,
            names,
            point_of_view,
            opens,
            early,
        } => format!(
            "{} published {} pov={} opens={} early={}",
            day.day,
            names.join("+"),
            point_of_view.as_deref().unwrap_or("-"),
            opens
                .as_ref()
                .and_then(|opening| opening.number.clone())
                .unwrap_or_else(|| "-".to_owned()),
            early.map_or_else(|| "-".to_owned(), |early| early.to_string()),
        ),
        SinceItem::Completed { day, branch, last } => {
            format!(
                "{} completed {} last={last}",
                day.day,
                branch.number.as_deref().unwrap_or("-")
            )
        }
        SinceItem::Decided {
            day,
            title,
            by,
            each,
        } => {
            format!(
                "{} decided {title} by={}{}",
                day.day,
                by.as_deref().unwrap_or("-"),
                each.iter()
                    .map(|said| format!(" | {said}"))
                    .collect::<String>()
            )
        }
    }
}

#[test]
fn a_week_that_crosses_into_january_starts_in_december() -> Test {
    let (_space, engine) = serial_space()?;
    // Saturday 2 January 2027 at noon in Madrid: the week runs from Sunday 27 December.
    let shown = view(&engine, NOON_15 + 18 * 86_400)?;
    assert_eq!((shown.today.month, shown.today.day), (1, 2));
    assert_eq!(
        (
            shown.since.from.month,
            shown.since.from.day,
            shown.since.from.weekday
        ),
        (12, 27, 0)
    );
    assert_eq!(shown.week, None);
    assert!(shown.since.items.is_empty());
    let plan = shown.plan.ok_or("no plan")?;
    assert_eq!(
        plan.days.first().map(|day| (day.day.month, day.day.day)),
        Some((12, 27))
    );
    assert_eq!(
        plan.days.last().map(|day| (day.day.month, day.day.day)),
        Some((1, 2))
    );
    assert_eq!((plan.buffer, plan.buffer_parts), (BufferState::Behind, 3));
    Ok(())
}

#[test]
fn the_pending_rows_come_from_the_decisions_the_threads_and_the_practice_guide() -> Test {
    let (_space, engine) = serial_space()?;
    let pending = view(&engine, NOON_15)?.pending;
    let decisions = pending.decisions.ok_or("no pending decision")?;
    assert_eq!(decisions.count, 1);
    assert_eq!(decisions.place.id, "branches/ep2/ch-02/part-4.md");
    assert_eq!(decisions.place.hits.len(), 1);
    assert_eq!(decisions.decided.map(|day| day.day), Some(12));
    assert_eq!(pending.practice.as_deref(), Some("Subtexto en el diálogo."));
    assert_eq!(pending.threads, None);
    Ok(())
}

#[test]
fn the_open_threads_count_and_name_the_one_planted_last() -> Test {
    let mut files = serial();
    files.extend(extras());
    files.push((
        "roots/threads/carta.md".to_owned(),
        "---\ntype: Thread\ntitle: La carta\nx-vivarium-state: abierto\n---\n".to_owned(),
    ));
    files.push((
        "roots/threads/faro.md".to_owned(),
        "---\ntype: Thread\ntitle: El faro\nx-vivarium-state: abierto\n---\n".to_owned(),
    ));
    let mention = |path: &str, order: u32, day: &str, name: &str| {
        (
            format!("branches/{path}"),
            out(order, day, None, 10).replace("palabra palabra", &format!("palabra {name}")),
        )
    };
    files.push(mention("ep1/ch-01/part-1.md", 1, "2026-12-09", "La carta"));
    files.push(mention("ep2/ch-02/part-1.md", 1, "2026-12-11", "El faro"));
    let (_space, engine) = space_with(&files)?;
    let threads = view(&engine, NOON_15)?
        .pending
        .threads
        .ok_or("no open thread")?;
    assert_eq!((threads.count, threads.name.as_str()), (2, "El faro"));
    assert_eq!(threads.planted_in.as_deref(), Some("2 (I)"));
    Ok(())
}

#[test]
fn the_newest_dated_paragraph_is_the_close_note_and_the_rest_are_notes() -> Test {
    let (_space, engine) = serial_space()?;
    let shown = view(&engine, NOON_15)?;
    let note = shown.note.ok_or("no note")?;
    assert_eq!(
        (note.text.as_str(), note.day.days_ago),
        ("Falta decidir si la farera lo sabe.", 1)
    );
    let notes: Vec<String> = shown
        .notes
        .iter()
        .map(|block| match block {
            Block::Paragraph { runs, .. } => runs.iter().map(|run| run.text.as_str()).collect(),
            other => format!("{other:?}"),
        })
        .collect();
    assert_eq!(
        notes,
        [
            "Publicado. Todo el episodio 1.",
            "12 de diciembre, por la noche. Una nota más vieja.",
            "Un párrafo sin marca.",
        ]
    );
    Ok(())
}

#[test]
fn the_notes_carry_the_ids_the_editor_holds_when_the_document_is_open() -> Test {
    let (_space, engine) = serial_space()?;
    let opened = engine.open_branch("obra", "where-we-are.md")?;
    let shown = view(&engine, NOON_15)?;
    let note = shown.note.ok_or("no note")?;
    let ids: Vec<&str> = shown
        .notes
        .iter()
        .map(Block::id)
        .chain([note.block_id.as_str()])
        .collect();
    let open: Vec<&str> = opened.blocks.iter().map(Block::id).collect();
    assert!(
        ids.len() > 1 && ids.iter().all(|id| open.contains(id)),
        "{ids:?} not in {open:?}"
    );
    Ok(())
}
