//! Where the library says the work is, once brought in.

use super::*;

/// Gives every file of the space its own time, later the further it is in the listing, as a
/// conversion that writes them one after another does.
fn staggered_times(space: &Path) -> Test {
    let mut files = Vec::new();
    let mut pending = vec![space.to_path_buf()];
    while let Some(folder) = pending.pop() {
        for entry in fs::read_dir(&folder)? {
            let path = entry?.path();
            if path.ends_with(".git") {
                continue;
            }
            if path.is_dir() {
                pending.push(path);
            } else {
                files.push(path);
            }
        }
    }
    files.sort();
    for (index, path) in files.iter().enumerate() {
        fs::File::options().write(true).open(path)?.set_modified(
            std::time::UNIX_EPOCH + Duration::from_secs(1_700_000_000 + index as u64),
        )?;
    }
    Ok(())
}

/// The invented work, just brought in.
fn brought_in() -> Result<(tempfile::TempDir, PathBuf, Engine), Box<dyn Error>> {
    let (dir, space, engine) = started()?;
    converted(&engine, &space)?;
    Ok((dir, space, engine))
}

/// The last part still to publish: nothing but writing there leads to it.
fn last_draft(space: &Path, engine: &Engine) -> Result<(String, PathBuf), Box<dyn Error>> {
    let draft = parts(space, engine, false).pop().ok_or("no draft")?;
    assert_ne!(draft.0, AFTER_LAST_PUBLISHED);
    Ok(draft)
}

/// The first part published.
fn first_published(space: &Path, engine: &Engine) -> Result<PathBuf, Box<dyn Error>> {
    let published = parts(space, engine, true).into_iter().next();
    Ok(published.ok_or("nothing published")?.1)
}

/// The author writes a line in a file, that many seconds from now, and no version holds it.
fn written_later(file: &Path, seconds: u64) -> Test {
    add_a_line(file)?;
    changed_later(file, seconds)
}

/// The author writes a line in a file and a version of theirs keeps it.
fn written_in_a_version(space: &Path, file: &Path) -> Test {
    add_a_line(file)?;
    version(space, "Escribir", 0)
}

/// The branch that opening the work offers to pick up.
fn followed(engine: &Engine) -> Result<Follow, Box<dyn Error>> {
    Ok(engine.resume(FOLDER)?.follow.ok_or("nothing to follow")?)
}

/// Adds a line to a part's file.
fn add_a_line(file: &Path) -> Test {
    let mut text = fs::read_to_string(file)?;
    text.push_str("\nUna línea más.\n");
    fs::write(file, text)?;
    Ok(())
}

const AFTER_LAST_PUBLISHED: &str = "branches/ep2-la-tormenta/ch-04-teo/part-1.md";

#[test]
fn the_library_follows_after_the_last_published_part_whatever_times_the_files_have() -> Test {
    let (_dir, space, engine) = brought_in()?;
    staggered_times(&space)?;
    engine.open_work(FOLDER)?;
    assert_eq!(followed(&engine)?.branch_id, AFTER_LAST_PUBLISHED);
    let summary = space::summary(&space.join(FOLDER), &engine.kit).ok_or("no summary")?;
    assert_eq!(
        summary.following.as_deref(),
        Some("2 · La tormenta › 4 · Teo › Parte (I)")
    );
    Ok(())
}

#[test]
fn the_library_follows_the_part_the_authors_own_last_version_saved() -> Test {
    let (_dir, space, engine) = brought_in()?;
    let (id, file) = last_draft(&space, &engine)?;
    written_in_a_version(&space, &file)?;
    staggered_times(&space)?;
    assert_eq!(followed(&engine)?.branch_id, id);
    Ok(())
}

#[test]
fn what_was_written_until_a_cycle_was_closed_is_writing_and_what_the_close_says_of_it_is_not()
-> Test {
    let (_dir, space, engine) = brought_in()?;
    let (id, file) = last_draft(&space, &engine)?;
    add_a_line(&file)?;
    version(&space, "Ciclo cerrado: capítulo 5, parte I", 60)?;
    assert_eq!(followed(&engine)?.branch_id, id, "the close kept it");
    plan(&space.join(FOLDER).join(AFTER_LAST_PUBLISHED), "2027-01-10")?;
    version(&space, "Ciclo cerrado: capítulo 4, parte I", 3600)?;
    assert_eq!(
        followed(&engine)?.branch_id,
        id,
        "a close that wrote nothing in the text"
    );
    Ok(())
}

#[test]
fn the_library_follows_a_part_saved_after_the_bring_in_before_any_version_holds_it() -> Test {
    let (_dir, space, engine) = brought_in()?;
    staggered_times(&space)?;
    let (id, saved) = last_draft(&space, &engine)?;
    written_later(&saved, 30)?;
    assert_eq!(followed(&engine)?.branch_id, id);
    Ok(())
}

#[test]
fn a_published_part_changed_in_a_version_is_not_followed_while_another_is_to_be_published() -> Test
{
    let (_dir, space, engine) = brought_in()?;
    written_in_a_version(&space, &first_published(&space, &engine)?)?;
    assert_eq!(followed(&engine)?.branch_id, AFTER_LAST_PUBLISHED);
    Ok(())
}

#[test]
fn a_published_part_changed_last_is_not_followed_but_the_draft_written_before_it() -> Test {
    let (_dir, space, engine) = brought_in()?;
    let (id, draft) = last_draft(&space, &engine)?;
    written_later(&draft, 30)?;
    written_later(&first_published(&space, &engine)?, 60)?;
    assert_eq!(followed(&engine)?.branch_id, id);
    Ok(())
}

/// An eve still to publish, in the episode that folder holds, as the bring-in would leave it.
fn an_eve_in(space: &Path, episode: &str) -> Result<(String, PathBuf), Box<dyn Error>> {
    let id = format!("branches/{episode}/eve-teo.md");
    let file = space.join(FOLDER).join(&id);
    fs::write(
        &file,
        "---\ntype: Branch\nx-vivarium-level: eve\ntitle: \"Víspera · Teo\"\nstatus: draft\nx-vivarium-order: 0\n---\n\nTeo oyó el motor.\n",
    )?;
    version(space, "La obra traído a Vivarium", 0)?;
    Ok((id, file))
}

#[test]
fn an_eve_the_author_writes_is_where_the_thread_is_picked_up() -> Test {
    let (_dir, space, engine) = brought_in()?;
    let (id, eve) = an_eve_in(&space, "ep3-el-aviso")?;
    assert_eq!(followed(&engine)?.branch_id, AFTER_LAST_PUBLISHED);
    written_later(&eve, 30)?;
    let follow = followed(&engine)?;
    assert_eq!(follow.branch_id, id);
    assert_eq!(follow.reference, "víspera «Teo»");
    Ok(())
}

#[test]
fn an_eve_is_the_next_one_when_all_before_it_is_published_and_when_it_was_left_behind() -> Test {
    for episode in ["ep3-el-aviso", "ep2-la-tormenta"] {
        let (_dir, space, engine) = brought_in()?;
        all_published(&space, &engine)?;
        let (id, _) = an_eve_in(&space, episode)?;
        assert_eq!(followed(&engine)?.branch_id, id);
    }
    Ok(())
}

#[test]
fn what_a_part_says_of_itself_is_not_writing_whether_a_version_holds_it_or_not() -> Test {
    let (_dir, space, engine) = brought_in()?;
    let (written, file) = last_draft(&space, &engine)?;
    written_in_a_version(&space, &file)?;
    plan(&space.join(FOLDER).join(AFTER_LAST_PUBLISHED), "2027-01-10")?;
    assert_eq!(followed(&engine)?.branch_id, written, "in no version");
    version(&space, "Mover la entrega", 3600)?;
    assert_eq!(followed(&engine)?.branch_id, written, "in a version");
    Ok(())
}

#[test]
fn a_copy_brought_from_elsewhere_follows_what_was_written_and_not_the_files_that_arrived() -> Test {
    let (_dir, space, engine) = brought_in()?;
    let (written, file) = last_draft(&space, &engine)?;
    written_in_a_version(&space, &file)?;
    let when = followed(&engine)?.modified_at;
    // The files arrive later, and the one written last is not the last to arrive.
    changed_later(&file, 60)?;
    changed_later(&space.join(FOLDER).join(AFTER_LAST_PUBLISHED), 90)?;
    let follow = followed(&engine)?;
    assert_eq!((follow.branch_id, follow.modified_at), (written, when));
    Ok(())
}

/// How many parts hold the publication keys, each read as published with its day by the one reader.
fn published_parts_read_one_state(
    after: &BTreeMap<String, Vec<u8>>,
    kit: &vivarium_core::Kit,
) -> usize {
    let mut published = 0;
    for (path, bytes) in after {
        let source = String::from_utf8_lossy(bytes);
        let front = vivarium_core::split(&source).front;
        let Some(info) = vivarium_core::read_branch(front, kit) else {
            continue;
        };
        if info.level == "part" && source.contains("x-vivarium-published:") {
            published += 1;
            assert!(
                info.status.is_some_and(vivarium_core::Status::is_published),
                "{path}"
            );
            assert!(info.published_on.is_some(), "{path}");
        }
    }
    published
}

#[test]
fn an_eve_carries_its_own_label_and_every_published_part_reads_one_state() -> Test {
    let (_dir, space, engine) = started()?;
    converted(&engine, &space)?;
    let after = files(&space)?;
    holds(
        &after,
        &format!("{EPISODE_1}/eve-marta.md"),
        &["x-vivarium-label: \"Víspera · Marta\""],
        &[],
    )?;
    let work = engine.open_work(FOLDER)?;
    let eve = work
        .nodes
        .iter()
        .find(|node| node.id.ends_with("eve-marta.md"))
        .ok_or("no eve")?;
    assert_eq!(eve.label, "Víspera · Marta");
    assert!(published_parts_read_one_state(&after, &engine.kit) >= 4);
    let calendar = engine.work_calendar(FOLDER)?;
    assert!(
        calendar
            .entries
            .iter()
            .all(|entry| !entry.label.contains("Parte (0)"))
    );
    assert!(
        calendar
            .entries
            .iter()
            .any(|entry| entry.label.contains("Víspera · Marta"))
    );
    Ok(())
}
