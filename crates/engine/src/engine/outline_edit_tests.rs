//! The changes the Escaleta's views make, through the engine on a real author space with invented text (E74): each
//! writes only the lines of what changed, a move renumbers what is not published and its «Deshacer» puts back the bytes.

use std::collections::BTreeMap;
use std::fs;
use std::path::PathBuf;

use super::outline_views_tests::{EP2, EP3, Fallible, OUTLINE, outline_of, serial};
use super::tool_server_tests::{Run, Test, WORK};
use crate::outline_view::{OutlineChange, SchemeStation, ThreadAt};
use crate::payload::BranchMove;

/// Every Markdown file of the work, by its path inside it.
fn files(run: &Run) -> Fallible<BTreeMap<PathBuf, String>> {
    let root = run.space.path().join(WORK);
    let mut found = BTreeMap::new();
    let mut folders = vec![root.clone()];
    while let Some(folder) = folders.pop() {
        for entry in fs::read_dir(folder)? {
            let path = entry?.path();
            if path.ends_with(".vivarium") || path.ends_with(".git") {
                continue;
            }
            if path.is_dir() {
                folders.push(path);
            } else {
                found.insert(
                    path.strip_prefix(&root)?.to_owned(),
                    fs::read_to_string(&path)?,
                );
            }
        }
    }
    Ok(found)
}

fn outline(run: &Run) -> Fallible<String> {
    Ok(fs::read_to_string(
        run.space.path().join(WORK).join("outline.md"),
    )?)
}

fn unit(run: &Run, code: &str) -> Fallible<String> {
    let (view, _) = outline_of(run)?;
    let found = view
        .stations
        .iter()
        .flat_map(|station| &station.units)
        .find(|unit| unit.code == code)
        .ok_or_else(|| format!("no unit {code}"))?;
    Ok(found.id.clone())
}

fn change(run: &Run, change: &OutlineChange) -> Fallible<Option<String>> {
    Ok(run.engine.outline_change(WORK, change)?.id)
}

#[test]
fn e74_a_summary_and_a_narrator_change_one_paragraph_of_the_outline_and_no_prose() -> Test {
    let run = serial()?;
    let before = files(&run)?;
    let branch = unit(&run, "3 (I)")?;
    change(
        &run,
        &OutlineChange::Summary {
            branch: branch.clone(),
            text: "Nora oye el pregón\ndesde el faro.".to_owned(),
        },
    )?;
    change(
        &run,
        &OutlineChange::Narrator {
            branch,
            name: "Iris".to_owned(),
        },
    )?;
    let mut expected = before.clone();
    expected.insert(
        "outline.md".into(),
        OUTLINE.replace(
            "**3 (I).** Nora oye el pregón de La subasta.",
            "**3 (I) (Iris).** Nora oye el pregón desde el faro.",
        ),
    );
    assert_eq!(files(&run)?, expected);
    let (view, _) = outline_of(&run)?;
    let unit = &view.stations[1].units[0];
    assert_eq!(unit.narrator.as_deref(), Some("Iris"));
    Ok(())
}

#[test]
fn e74_a_unit_without_a_line_gets_one_in_its_episode_s_section() -> Test {
    let run = serial()?;
    let branch = unit(&run, "4 (I)")?;
    change(
        &run,
        &OutlineChange::Summary {
            branch,
            text: "Iris abre la carta.".to_owned(),
        },
    )?;
    let written = outline(&run)?;
    assert!(written.starts_with(OUTLINE.trim_end()), "{written}");
    assert!(
        written.ends_with("\n\n## Episodio 3 · La fiesta\n\n**4 (I).** Iris abre la carta.\n"),
        "{written}"
    );
    Ok(())
}

#[test]
fn e74_a_move_renumbers_the_unpublished_and_undo_puts_back_the_bytes() -> Test {
    let run = serial()?;
    let before = files(&run)?;
    let second = unit(&run, "3 (II)")?;
    let first = unit(&run, "3 (I)")?;
    let receipt = run.engine.outline_change(
        WORK,
        &OutlineChange::Move {
            branch: second,
            action: BranchMove::Before { target: first },
        },
    )?;
    let written = outline(&run)?;
    assert!(
        written.contains("**3 (II).** Nora oye el pregón de La subasta."),
        "{written}"
    );
    assert!(
        written.contains("**1 (I).** Nora vuelve al puerto"),
        "published ones keep their number: {written}"
    );
    let token = receipt.undo.ok_or("a move can be undone")?;
    run.engine.outline_undo(WORK, &token)?;
    assert_eq!(files(&run)?, before);
    assert!(run.engine.outline_undo(WORK, &token).is_err());
    Ok(())
}

#[test]
fn e74_undo_writes_nothing_when_a_file_changed_in_between() -> Test {
    let run = serial()?;
    let second = unit(&run, "3 (II)")?;
    let first = unit(&run, "3 (I)")?;
    let receipt = run.engine.outline_change(
        WORK,
        &OutlineChange::Move {
            branch: second,
            action: BranchMove::Before { target: first },
        },
    )?;
    let changed = format!("{}\nEscrito fuera.\n", outline(&run)?);
    fs::write(run.space.path().join(WORK).join("outline.md"), &changed)?;
    let as_it_is = files(&run)?;
    let token = receipt.undo.ok_or("a move can be undone")?;
    assert!(run.engine.outline_undo(WORK, &token).is_err());
    assert_eq!(files(&run)?, as_it_is);
    Ok(())
}

#[test]
fn e74_a_unit_moved_to_another_episode_takes_its_line_with_it() -> Test {
    let run = serial()?;
    let moved = unit(&run, "3 (I)")?;
    let target = unit(&run, "4 (I)")?;
    let id = change(
        &run,
        &OutlineChange::Move {
            branch: moved,
            action: BranchMove::Before { target },
        },
    )?
    .ok_or("the moved branch")?;
    assert!(id.starts_with(EP3), "{id}");
    let written = outline(&run)?;
    assert!(
        written.contains("Nora oye el pregón de La subasta."),
        "{written}"
    );
    assert!(
        written.contains("Una nota que la vista no reconoce."),
        "{written}"
    );
    Ok(())
}

#[test]
fn e74_a_day_is_written_in_the_part_and_nowhere_else() -> Test {
    let run = serial()?;
    let before = files(&run)?;
    let branch = unit(&run, "3 (II)")?;
    change(
        &run,
        &OutlineChange::Day {
            branch: branch.clone(),
            day: "1986-10-21".to_owned(),
            after: None,
        },
    )?;
    let mut expected = before;
    let file = PathBuf::from(&branch);
    let next = expected[&file].replace("7 de octubre", "21 de octubre");
    expected.insert(file, next);
    assert_eq!(files(&run)?, expected);
    Ok(())
}

#[test]
fn e74_an_episode_s_name_and_what_it_tells_are_said_in_its_section() -> Test {
    let run = serial()?;
    change(
        &run,
        &OutlineChange::Station {
            station: format!("{EP2}/branch.md"),
            name: Some("El bando".to_owned()),
            summary: Some("La subasta se anuncia.".to_owned()),
            day: None,
        },
    )?;
    let written = outline(&run)?;
    assert!(
        written.contains("## Episodio 2 · El bando\n\nLa subasta se anuncia.\n\n**3 (I).**"),
        "{written}"
    );
    let (view, _) = outline_of(&run)?;
    assert_eq!(view.stations[1].summary, "La subasta se anuncia.");
    Ok(())
}

#[test]
fn e74_a_new_part_goes_before_the_one_asked_for_and_the_rest_are_renumbered() -> Test {
    let run = serial()?;
    let first = unit(&run, "3 (I)")?;
    let (view, _) = outline_of(&run)?;
    let parent = view.stations[1].groups[0].id.clone();
    change(
        &run,
        &OutlineChange::AddUnit {
            parent,
            before: Some(first),
        },
    )?;
    let written = outline(&run)?;
    assert!(
        written.contains("**3 (II).** Nora oye el pregón de La subasta."),
        "{written}"
    );
    let (view, _) = outline_of(&run)?;
    assert_eq!(view.stations[1].units.len(), 3);
    Ok(())
}

#[test]
fn e74_a_thread_is_kept_in_the_outline_and_drawn_as_it_was_placed() -> Test {
    let run = serial()?;
    change(
        &run,
        &OutlineChange::Thread {
            name: "La marea".to_owned(),
            marks: vec![
                ThreadAt {
                    station: format!("{EP2}/branch.md"),
                    strength: 1,
                },
                ThreadAt {
                    station: format!("{EP3}/branch.md"),
                    strength: 3,
                },
            ],
        },
    )?;
    let written = outline(&run)?;
    assert!(
        written.ends_with(
            "## Hilos\n\n- **La marea.** Episodio 2: asoma · Episodio 3: momento clave.\n"
        ),
        "{written}"
    );
    let (view, _) = outline_of(&run)?;
    let line = view
        .lines
        .iter()
        .position(|line| line.name == "La marea" && line.shown)
        .ok_or("the thread is a line")?;
    let marks: Vec<(u8, bool)> = view
        .stations
        .iter()
        .flat_map(|station| &station.marks)
        .filter(|mark| mark.line as usize == line)
        .map(|mark| (mark.strength, mark.turning))
        .collect();
    assert_eq!(marks, [(1, false), (2, true)]);
    Ok(())
}

#[test]
fn e74_a_pasted_scheme_makes_its_episodes_and_parts() -> Test {
    let run = super::outline_views_tests::bare(
        "---\nokf_version: \"0.3\"\ntitle: Tidewater\nx-vivarium-kit: long-form-narrative\nx-vivarium-form: serial\n---\n",
    )?;
    change(
        &run,
        &OutlineChange::Scheme {
            stations: vec![SchemeStation {
                name: "La llegada".to_owned(),
                units: vec!["Nora vuelve.".to_owned(), "Iris la ve.".to_owned()],
            }],
        },
    )?;
    let (view, _) = outline_of(&run)?;
    assert_eq!(view.stations.len(), 1);
    assert_eq!(view.stations[0].units.len(), 2);
    let written = outline(&run)?;
    assert!(written.contains("## Episodio 1 · La llegada"), "{written}");
    assert!(
        written.contains("Nora vuelve.") && written.contains("Iris la ve."),
        "{written}"
    );
    Ok(())
}

#[test]
fn e74_a_copied_and_a_removed_episode_leave_the_others_as_they_were() -> Test {
    let run = serial()?;
    // A branch is only deleted in a space that keeps versions.
    for args in [
        &["init", "-q"][..],
        &["add", "-A"],
        &["commit", "-q", "-m", "Prepared"],
    ] {
        let done = std::process::Command::new("git")
            .args(["-c", "user.name=Test", "-c", "user.email=test@example.com"])
            .args(args)
            .current_dir(run.space.path())
            .status()?;
        assert!(done.success(), "git {args:?}");
    }
    let id = change(
        &run,
        &OutlineChange::Duplicate {
            station: format!("{EP2}/branch.md"),
        },
    )?
    .ok_or("the copy")?;
    let (view, _) = outline_of(&run)?;
    assert_eq!(view.stations.len(), 4);
    assert_eq!(view.stations[3].units.len(), view.stations[1].units.len());
    change(&run, &OutlineChange::Remove { station: id })?;
    let (view, _) = outline_of(&run)?;
    assert_eq!(view.stations.len(), 3);
    assert!(outline(&run)?.contains("**3 (I).** Nora oye el pregón"));
    Ok(())
}

#[test]
fn e74_a_view_s_explanation_stays_seen_until_it_is_asked_for_again() -> Test {
    let run = serial()?;
    assert!(run.engine.how_tos(None, None)?.is_empty());
    assert_eq!(
        run.engine.how_tos(Some("outline-route"), None)?,
        ["outline-route"]
    );
    assert_eq!(
        run.engine.how_tos(Some("outline-route"), None)?,
        ["outline-route"]
    );
    assert!(run.engine.how_tos(None, Some("outline-route"))?.is_empty());
    assert!(run.engine.how_tos(Some("no/such"), None).is_err());
    Ok(())
}

fn assert_said_in_order(written: &str, first: &str, then: &str) {
    let at = (written.find(first), written.find(then));
    assert!(
        matches!(at, (Some(one), Some(other)) if one < other),
        "{written}"
    );
}

/// Gives the third episode a section and adds a fourth, the two that are not published, and answers the new one.
fn two_unpublished(run: &Run) -> Fallible<String> {
    change(
        run,
        &OutlineChange::Station {
            station: "branches/ep3-la-fiesta/branch.md".to_owned(),
            name: None,
            summary: Some("La fiesta se prepara.".to_owned()),
            day: None,
        },
    )?;
    Ok(change(run, &OutlineChange::AddStation)?.ok_or("the new episode")?)
}

#[test]
fn e74_an_episode_moved_up_takes_its_section_and_undo_puts_back_the_bytes() -> Test {
    let run = serial()?;
    let added = two_unpublished(&run)?;
    let before = files(&run)?;
    let token = run
        .engine
        .outline_change(
            WORK,
            &OutlineChange::Move {
                branch: added,
                action: BranchMove::Up,
            },
        )?
        .undo
        .ok_or("a move can be undone")?;
    let written = outline(&run)?;
    assert_said_in_order(&written, "## Episodio 3", "## Episodio 4 · La fiesta");
    run.engine.outline_undo(WORK, &token)?;
    assert_eq!(files(&run)?, before);
    Ok(())
}
