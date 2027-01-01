//! The changes the Escaleta's views make, through the engine on a real author space with invented text (E74): each
//! writes only the lines of what changed, a move renumbers what is not published and its «Deshacer» puts back the bytes.

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

use crate::documents::api::tests::outline_views::{
    self, EP2, EP3, Fallible, OUTLINE, outline_of, serial,
};
use crate::documents::outline::{OutlineChange, SchemeStation, ThreadAt};
use crate::team::api::tests::tool_server::{Run, Test, WORK};
use crate::text::payload::{Block, BlockEdit, Run as Words};
use crate::tree::payload::BranchMove;

/// A branch is only deleted in a space that keeps versions.
fn keep_versions(run: &Run) -> Test {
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
    Ok(())
}

/// Locks a file as the Finder does, or unlocks it.
fn chflags(flag: &str, file: &Path) -> Test {
    let done = std::process::Command::new("chflags")
        .arg(flag)
        .arg(file)
        .status()?;
    assert!(done.success());
    Ok(())
}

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

/// The change that takes the unit `code` to right before the unit `target`.
fn move_before(run: &Run, code: &str, target: &str) -> Fallible<OutlineChange> {
    Ok(OutlineChange::Move {
        branch: unit(run, code)?,
        action: BranchMove::Before {
            target: unit(run, target)?,
        },
    })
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
    let receipt = run
        .engine
        .outline_change(WORK, &move_before(&run, "3 (II)", "3 (I)")?)?;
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

/// The day answered after a move is taken back with it.
#[test]
fn e74_undo_takes_back_the_move_and_the_day_that_was_answered_for_it() -> Test {
    let run = serial()?;
    let before = files(&run)?;
    let moved = run
        .engine
        .outline_change(WORK, &move_before(&run, "3 (II)", "4 (I)")?)?;
    let answered = run.engine.outline_change(
        WORK,
        &OutlineChange::Day {
            branch: moved.id.ok_or("the moved branch")?,
            day: "1986-10-11".to_owned(),
            after: moved.undo,
        },
    )?;
    let token = answered.undo.ok_or("both can be undone")?;
    run.engine.outline_undo(WORK, &token)?;
    assert_eq!(files(&run)?, before);
    Ok(())
}

/// A move, and then another program writing in the outline: what takes the move back, and the outline as the move left it.
fn moved_then_written_outside(run: &Run) -> Fallible<(String, String)> {
    let receipt = run
        .engine
        .outline_change(WORK, &move_before(run, "3 (II)", "3 (I)")?)?;
    let left = outline(run)?;
    let file = run.space.path().join(WORK).join("outline.md");
    fs::write(file, format!("{left}\nEscrito fuera.\n"))?;
    Ok((receipt.undo.ok_or("a move can be undone")?, left))
}

#[test]
fn e74_undo_writes_nothing_when_a_file_changed_in_between() -> Test {
    let run = serial()?;
    let (token, _) = moved_then_written_outside(&run)?;
    let as_it_is = files(&run)?;
    assert!(run.engine.outline_undo(WORK, &token).is_err());
    assert_eq!(files(&run)?, as_it_is);
    Ok(())
}

#[test]
fn e74_an_undo_that_was_refused_can_be_asked_again() -> Test {
    let run = serial()?;
    let before = files(&run)?;
    let (token, left) = moved_then_written_outside(&run)?;
    assert!(run.engine.outline_undo(WORK, &token).is_err());
    fs::write(run.space.path().join(WORK).join("outline.md"), left)?;
    run.engine.outline_undo(WORK, &token)?;
    assert_eq!(files(&run)?, before);
    Ok(())
}

/// Saves the part as the editor does when she adds a paragraph to it.
fn write_on(run: &Run, branch: &str) -> Test {
    let shown = run.engine.open_branch(WORK, branch)?;
    let more = BlockEdit::Paragraph {
        id: None,
        runs: vec![Words {
            text: "Y Nora sigue contando.".to_owned(),
            ..Words::default()
        }],
    };
    let typed = shown.blocks.into_iter().map(Block::unchanged_edit);
    let edits = typed.chain([more]).collect();
    run.engine
        .save_branch(WORK, branch, edits, &shown.revision, false, None)?;
    Ok(())
}

/// What she wrote in the moved part before answering its day is not of the move: «Deshacer» leaves it where it is.
#[test]
fn e74_undo_writes_nothing_when_she_wrote_before_answering_the_day_of_a_move() -> Test {
    let run = serial()?;
    let moved = run
        .engine
        .outline_change(WORK, &move_before(&run, "3 (II)", "4 (I)")?)?;
    let branch = moved.id.ok_or("the moved branch")?;
    write_on(&run, &branch)?;
    let answered = run.engine.outline_change(
        WORK,
        &OutlineChange::Day {
            branch,
            day: "1986-10-11".to_owned(),
            after: moved.undo,
        },
    )?;
    let as_it_is = files(&run)?;
    let token = answered.undo.ok_or("there is something to undo")?;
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

/// «Solo para mí» is a line of its own above the paragraph: a move that left it behind would publish the paragraph.
#[test]
fn a_moved_unit_takes_the_mark_of_its_line_and_undo_puts_back_the_bytes() -> Test {
    let run = serial()?;
    let marked = OUTLINE.replace(
        "**3 (I).** Nora oye el pregón de La subasta.\n",
        "<!-- vivarium: only-me -->\n**3 (I).** Nora oye el pregón de La subasta.\n\n**3 (II).** Nora cuenta las barcas.\n",
    );
    fs::write(run.space.path().join(WORK).join("outline.md"), &marked)?;
    let before = files(&run)?;
    let down = OutlineChange::Move {
        branch: unit(&run, "3 (I)")?,
        action: BranchMove::Down,
    };
    let receipt = run.engine.outline_change(WORK, &down)?;
    let expected = marked.replace(
        "<!-- vivarium: only-me -->\n**3 (I).** Nora oye el pregón de La subasta.\n\n**3 (II).** Nora cuenta las barcas.\n",
        "**3 (I).** Nora cuenta las barcas.\n\n<!-- vivarium: only-me -->\n**3 (II).** Nora oye el pregón de La subasta.\n",
    );
    assert_eq!(outline(&run)?, expected);
    let token = receipt.undo.ok_or("a move can be undone")?;
    run.engine.outline_undo(WORK, &token)?;
    assert_eq!(files(&run)?, before);
    Ok(())
}

#[test]
fn e74_a_unit_taken_into_another_one_goes_inside_it() -> Test {
    let run = serial()?;
    let moved = unit(&run, "3 (I)")?;
    let target = unit(&run, "3 (II)")?;
    let into = OutlineChange::Move {
        branch: moved,
        action: BranchMove::Into { target },
    };
    let id = change(&run, &into)?.ok_or("the moved branch")?;
    assert_eq!(id, format!("{EP2}/ch-03/part-2/part-1.md"));
    assert!(files(&run)?.contains_key(Path::new(&format!("{EP2}/ch-03/part-2/branch.md"))));
    Ok(())
}

/// The part that took another one inside is a file again, with no folder left that would keep it from taking one later.
#[test]
fn e74_a_drop_inside_that_was_taken_back_can_be_made_again() -> Test {
    let run = serial()?;
    let into = OutlineChange::Move {
        branch: unit(&run, "3 (I)")?,
        action: BranchMove::Into {
            target: unit(&run, "3 (II)")?,
        },
    };
    let receipt = run.engine.outline_change(WORK, &into)?;
    let token = receipt.undo.ok_or("a move can be undone")?;
    run.engine.outline_undo(WORK, &token)?;
    run.engine.outline_change(WORK, &into)?;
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
    let run = outline_views::bare(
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
    keep_versions(&run)?;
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

/// Its heading and the mark over it go with what was said under it: the outline is the one there was before the copy.
#[test]
fn e74_a_copy_that_is_removed_leaves_the_outline_byte_for_byte_as_it_was() -> Test {
    let run = serial()?;
    keep_versions(&run)?;
    let marked = OUTLINE.replace(
        "## Episodio 2 · El pregón\n",
        "<!-- vivarium: only-me -->\n## Episodio 2 · El pregón\n",
    );
    fs::write(run.space.path().join(WORK).join("outline.md"), &marked)?;
    let id = change(
        &run,
        &OutlineChange::Duplicate {
            station: format!("{EP2}/branch.md"),
        },
    )?
    .ok_or("the copy")?;
    change(&run, &OutlineChange::Remove { station: id })?;
    assert_eq!(outline(&run)?, marked);
    Ok(())
}

#[test]
fn e74_a_removed_episode_leaves_the_loose_words_under_the_heading_they_had() -> Test {
    let run = serial()?;
    keep_versions(&run)?;
    let id = change(&run, &OutlineChange::AddStation)?.ok_or("the new episode")?;
    change(
        &run,
        &OutlineChange::Station {
            station: id.clone(),
            name: None,
            summary: Some("La marea baja.".to_owned()),
            day: None,
        },
    )?;
    let written = format!("{}\nMirar las tablas de mareas.\n", outline(&run)?);
    fs::write(run.space.path().join(WORK).join("outline.md"), &written)?;
    change(&run, &OutlineChange::Remove { station: id })?;
    assert_eq!(outline(&run)?, written.replace("La marea baja.\n\n", ""));
    Ok(())
}

#[test]
fn a_copied_episode_keeps_back_what_the_one_it_copies_kept_back() -> Test {
    let run = serial()?;
    let marked = OUTLINE.replace(
        "## Episodio 2 · El pregón\n\n**3 (I).**",
        "<!-- vivarium: only-me -->\n## Episodio 2 · El pregón\n\n<!-- vivarium: only-me -->\n**3 (I).**",
    );
    fs::write(run.space.path().join(WORK).join("outline.md"), &marked)?;
    let kept_back = vivarium_core::Document::parse(marked.clone())
        .publishing_copy()
        .plain;
    change(
        &run,
        &OutlineChange::Duplicate {
            station: format!("{EP2}/branch.md"),
        },
    )?;
    let written = outline(&run)?;
    let added = written
        .strip_prefix(&marked)
        .ok_or("the copy goes at the end")?;
    let out = vivarium_core::Document::parse(written.clone())
        .publishing_copy()
        .plain;
    assert_eq!(out.trim_end(), kept_back.trim_end(), "{added}");
    Ok(())
}

#[test]
fn a_copied_episode_says_what_it_tells_in_the_words_of_the_file() -> Test {
    let run = serial()?;
    let told =
        "La subasta *se anuncia* en [el muelle](https://example.com/muelle) y **nadie**\nlo cree.";
    let written = OUTLINE.replace(
        "## Episodio 2 · El pregón\n\n",
        &format!("## Episodio 2 · El pregón\n\n{told}\n\n"),
    );
    fs::write(run.space.path().join(WORK).join("outline.md"), &written)?;
    change(
        &run,
        &OutlineChange::Duplicate {
            station: format!("{EP2}/branch.md"),
        },
    )?;
    let after = outline(&run)?;
    let added = after
        .strip_prefix(&written)
        .ok_or("the copy goes at the end")?;
    assert!(added.contains(&format!("\n\n{told}\n")), "{added}");
    Ok(())
}

#[test]
fn a_mark_over_what_an_episode_tells_stays_over_it_when_it_is_written_and_copied() -> Test {
    let run = serial()?;
    let marked = OUTLINE.replace(
        "## Episodio 2 · El pregón\n\n",
        "## Episodio 2 · El pregón\n\n<!-- vivarium: only-me -->\nLa subasta se anuncia.\n\n",
    );
    fs::write(run.space.path().join(WORK).join("outline.md"), &marked)?;
    change(
        &run,
        &OutlineChange::Station {
            station: format!("{EP2}/branch.md"),
            name: None,
            summary: Some("La subasta se aplaza.".to_owned()),
            day: None,
        },
    )?;
    let written = marked.replace("se anuncia.", "se aplaza.");
    assert_eq!(outline(&run)?, written);
    change(
        &run,
        &OutlineChange::Duplicate {
            station: format!("{EP2}/branch.md"),
        },
    )?;
    let after = outline(&run)?;
    let added = after
        .strip_prefix(&written)
        .ok_or("the copy goes at the end")?;
    assert!(
        added.contains("<!-- vivarium: only-me -->\nLa subasta se aplaza.\n"),
        "{added}"
    );
    Ok(())
}

#[test]
fn an_episode_written_again_keeps_the_italics_and_links_of_what_it_said() -> Test {
    let run = serial()?;
    let told = "La subasta *se anuncia* en [el muelle](https://example.com/muelle).";
    let written = OUTLINE.replace(
        "## Episodio 2 · El pregón\n\n",
        &format!("## Episodio 2 · *El pregón*\n\n{told}\n\n"),
    );
    fs::write(run.space.path().join(WORK).join("outline.md"), &written)?;
    let said = |name: Option<&str>, summary: Option<&str>| OutlineChange::Station {
        station: format!("{EP2}/branch.md"),
        name: name.map(str::to_owned),
        summary: summary.map(str::to_owned),
        day: None,
    };
    change(
        &run,
        &said(None, Some("La subasta ya se anuncia en el muelle.")),
    )?;
    let longer = written.replace("La subasta *", "La subasta ya *");
    assert_eq!(outline(&run)?, longer);
    change(&run, &said(Some("El pregón mayor"), None))?;
    let renamed = longer.replace("*El pregón*", "*El pregón mayor*");
    assert_eq!(outline(&run)?, renamed);
    let typed = "Con *todo* y [nada](x).";
    change(&run, &said(None, Some(typed)))?;
    assert_eq!(outline_of(&run)?.0.stations[1].summary, typed);
    Ok(())
}

/// Each change that makes, moves, renames or takes away branches and then says so in the outline.
fn changes_of_tree_and_outline(run: &Run) -> Fallible<Vec<OutlineChange>> {
    let station = format!("{EP2}/branch.md");
    let (view, _) = outline_of(run)?;
    Ok(vec![
        move_before(run, "3 (I)", "4 (I)")?,
        OutlineChange::Duplicate {
            station: station.clone(),
        },
        OutlineChange::Scheme {
            stations: vec![SchemeStation {
                name: "La llegada".to_owned(),
                units: vec!["Nora vuelve.".to_owned()],
            }],
        },
        OutlineChange::Station {
            station: station.clone(),
            name: Some("El bando".to_owned()),
            summary: None,
            day: None,
        },
        OutlineChange::AddUnit {
            parent: view.stations[1].groups[0].id.clone(),
            before: Some(unit(run, "3 (I)")?),
        },
        OutlineChange::Remove { station },
    ])
}

#[test]
fn an_outline_that_cannot_be_written_leaves_the_tree_as_it_was() -> Test {
    let run = serial()?;
    keep_versions(&run)?;
    let changes = changes_of_tree_and_outline(&run)?;
    let before = files(&run)?;
    let file = run.space.path().join(WORK).join("outline.md");
    chflags("uchg", &file)?;
    for change in changes {
        let done = run.engine.outline_change(WORK, &change);
        assert!(done.is_err(), "{change:?}");
        assert_eq!(files(&run)?, before, "{change:?}");
    }
    chflags("nouchg", &file)?;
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
