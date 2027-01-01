//! How many times a command reads each file of a work: once at most. These are the ones that run while the author types.

use std::fs;

use crate::base::reads;
use crate::store::Directory;
use crate::team::api::tests::tool_server::{PART_1, PART_2, Run, Test, WORK, opened};
use crate::tree;
use crate::writing::point_of_view::Narrators;

/// The files read more than once, each with how many times, and how many files were read.
type Read = (Vec<(String, usize)>, usize);

fn reads_of(run: &Run, command: impl FnOnce() -> Test) -> Result<Read, Box<dyn std::error::Error>> {
    let work = fs::canonicalize(run.space.path())?.join(WORK);
    let (done, reads) = reads::under(&work, command);
    done?;
    let files = reads.len();
    let again = reads.into_iter().filter(|(_, times)| *times > 1).collect();
    Ok((again, files))
}

#[test]
fn the_health_asked_again_of_an_unchanged_work_reads_none_of_its_files() -> Test {
    let run = opened()?;
    let (_, files) = reads_of(&run, || {
        run.engine.project_health(WORK)?;
        Ok(())
    })?;
    assert!(files > 4, "the tree was not read: {files}");
    let (again, files) = reads_of(&run, || {
        run.engine.project_health(WORK)?;
        Ok(())
    })?;
    assert_eq!((again, files), (Vec::new(), 0));
    Ok(())
}

#[test]
fn what_is_asked_about_the_scenes_of_a_part_reads_each_file_once() -> Test {
    let run = opened()?;
    fs::write(
        run.space.path().join(WORK).join("index.md"),
        "---\nokf_version: \"0.3\"\ntitle: Tidewater\nx-vivarium-kit: long-form-narrative\n---\n",
    )?;
    let (again, files) = reads_of(&run, || {
        run.engine.story_warnings(WORK, PART_2)?;
        Ok(())
    })?;
    assert_eq!(again, []);
    assert!(files > 4, "the work was not read: {files}");
    let (again, _) = reads_of(&run, || {
        run.engine.scene_suggestions(WORK, PART_2, 0)?;
        Ok(())
    })?;
    assert_eq!(again, []);
    Ok(())
}

#[test]
fn what_the_story_views_show_reads_each_file_once() -> Test {
    let run = opened()?;
    fs::write(
        run.space.path().join(WORK).join("index.md"),
        "---\nokf_version: \"0.3\"\ntitle: Tidewater\nx-vivarium-kit: long-form-narrative\n---\n",
    )?;
    let (again, _) = reads_of(&run, || {
        run.engine.story_functions(WORK)?;
        Ok(())
    })?;
    assert_eq!(again, []);
    let (again, _) = reads_of(&run, || {
        run.engine.story_setups(WORK)?;
        Ok(())
    })?;
    assert_eq!(again, []);
    Ok(())
}

#[test]
fn the_appearances_of_a_root_read_each_branch_once() -> Test {
    let run = opened()?;
    let work = fs::canonicalize(run.space.path())?.join(WORK);
    fs::create_dir_all(work.join("roots/characters"))?;
    let nora = "roots/characters/nora.md";
    fs::write(
        work.join(nora),
        "---\ntype: Character\ntitle: Nora\n---\n\nNora.\n",
    )?;

    let (found, read) = reads::under(&work, || run.engine.root_mentions(WORK, nora, None));

    found?;
    let branches = read
        .iter()
        .filter(|(file, _)| file.starts_with("branches/"));
    let again: Vec<_> = branches.filter(|(_, times)| *times > 1).collect();
    assert!(again.is_empty(), "{again:?}");
    Ok(())
}

#[test]
fn who_knows_asks_for_the_old_notes_and_not_for_the_whole_list_of_who_knows_what() -> Test {
    let run = opened()?;
    let work = run.space.path().join(WORK);
    fs::write(
        work.join("index.md"),
        "---\nokf_version: \"0.3\"\ntitle: Tidewater\nx-vivarium-kit: long-form-narrative\n---\n",
    )?;
    for (file, text) in [
        ("roots/characters/nora.md", "type: Character\ntitle: Nora"),
        (
            "roots/secrets/cartas.md",
            "type: Secret\ntitle: Las cartas\nx-vivarium-known-by:\n  - who: ../characters/nora.md\n  \
             - who: ../characters/iris.md\n  - who: ../characters/nora.md",
        ),
    ] {
        let file = work.join(file);
        fs::create_dir_all(file.parent().ok_or("no folder")?)?;
        fs::write(file, format!("---\n{text}\n---\n"))?;
    }

    let (again, _) = reads_of(&run, || {
        run.engine.who_knows(WORK, None, true)?;
        Ok(())
    })?;

    // Each root is read to be listed and once more for its text.
    let often: Vec<_> = again
        .iter()
        .filter(|(file, times)| file.starts_with("roots/") && *times > 2)
        .collect();
    assert!(often.is_empty(), "{often:?}");
    Ok(())
}

#[test]
fn a_teller_that_many_parts_name_is_read_once() -> Test {
    let run = opened()?;
    let work = run.space.path().join(WORK);
    let nora = work.join("roots/characters/nora.md");
    fs::create_dir_all(nora.parent().ok_or("no folder")?)?;
    fs::write(&nora, "---\ntype: Character\ntitle: Nora\n---\n")?;
    let teller = "---\nx-vivarium-point-of-view: \"/roots/characters/nora.md\"\n";
    for part in [PART_1, PART_2] {
        let source = fs::read_to_string(work.join(part))?;
        fs::write(work.join(part), source.replacen("---\n", teller, 1))?;
    }
    let directory = Directory::open(&work)?;
    let nodes = tree::scan_open(&directory, &run.engine.work_kit(&work));

    let (told, cost) = reads::of(|| Narrators::read(&directory, &nodes));

    let narrated = (0..nodes.len()).filter(|at| told.of(*at).is_some()).count();
    assert_eq!(narrated, 2);
    assert_eq!(cost.reads_of("roots/characters/nora.md"), 1);
    Ok(())
}
