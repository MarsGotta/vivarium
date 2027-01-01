//! What a version holds, and what it leaves out.

use super::*;

#[test]
fn a_version_holds_exactly_the_saved_files_with_their_bytes() -> Tested {
    let space = Space::new("saved")?.with_repository()?;
    // A filter of the author's would change the file on its way into a version, as `git add` runs it.
    space.write(".gitattributes", "work/part.md filter=shout\n")?;
    space.run(&["config", "filter.shout.clean", "tr a-z A-Z"])?;
    space.write("work/part.md", "Primera línea.\n")?;
    space.write("work/other.md", "Nunca guardado por el editor.\n")?;

    let id = recorded(record(&space.0, &[space.file("work/part.md")]))?;

    assert_eq!(
        space.history("work/part.md")?,
        [AUTOMATIC],
        "the version holds the file once"
    );
    assert_eq!(
        space.history("work/other.md")?,
        Vec::<String>::new(),
        "a file the store did not save is in the version"
    );
    assert_eq!(
        bytes_of(&space.0, &id, &space.file("work/part.md")),
        Some("Primera línea.\n".as_bytes().to_vec()),
        "the version does not hold the file's exact bytes"
    );
    assert_eq!(
        newest(&space, "work/part.md").map(|version| version.automatic),
        Some(true)
    );
    Ok(())
}

#[test]
fn the_decision_log_is_in_a_version_and_the_cache_is_not() -> Tested {
    let space = Space::new("own")?.with_repository()?;
    space.write("work/.vivarium/index.sqlite", "Cache")?;
    assert_eq!(
        record(&space.0, &[space.file("work/.vivarium/index.sqlite")]),
        Outcome::Nothing
    );
    space.write("work/part.md", "Texto.\n")?;
    space.write("work/.vivarium/decisions.jsonl", "{}\n")?;
    recorded(record(
        &space.0,
        &[
            space.file("work/part.md"),
            space.file("work/.vivarium/decisions.jsonl"),
            space.file("work/.vivarium/index.sqlite"),
        ],
    ))?;

    let held = space.ask(&["show", "--name-only", "--format=", "HEAD"])?;
    let mut held: Vec<&str> = held.lines().filter(|line| !line.is_empty()).collect();
    held.sort_unstable();
    assert_eq!(
        held,
        ["work/.vivarium/decisions.jsonl", "work/part.md"],
        "the version holds the decision log and the part, and not the cache"
    );
    Ok(())
}

#[test]
fn a_file_the_last_version_already_holds_adds_no_version() -> Tested {
    let space = Space::new("unchanged")?.with_repository()?;
    space.write("work/part.md", "Cambiado y deshecho.\n")?;
    recorded(record(&space.0, &[space.file("work/part.md")]))?;

    assert_eq!(
        record(&space.0, &[space.file("work/part.md")]),
        Outcome::Nothing,
        "the same bytes are recorded twice"
    );
    assert_eq!(space.history("work/part.md")?, [AUTOMATIC]);
    Ok(())
}

#[test]
fn a_cache_tracked_in_the_parent_does_not_survive_in_the_new_tree() -> Tested {
    let space = Space::new("tracked-cache")?;
    space.write(".vivarium/index.sqlite", "Cache")?;
    space.write("work/.vivarium/decisions.jsonl", "Decision log")?;
    let space = space.with_repository()?;
    space.write("part.md", "Saved bytes.")?;

    let id = recorded(record(&space.0, &[space.file("part.md")]))?;

    let tree = space.ask(&["ls-tree", "-r", "--name-only", &id])?;
    assert!(!tree.contains(".vivarium/index.sqlite"));
    assert!(tree.contains("work/.vivarium/decisions.jsonl"));
    assert_eq!(fs::read(space.file(".vivarium/index.sqlite"))?, b"Cache");
    assert_git(&space, &["diff", "--cached", "--name-only"], "");
    Ok(())
}

#[test]
fn the_agent_layer_of_the_space_and_of_a_work_is_in_a_version_and_the_cache_is_not() -> Tested {
    let space = Space::new("agent-layer")?.with_repository()?;
    let kept = [
        ".vivarium/agent/identity.md",
        ".vivarium/agent/settings.json",
        "work/.vivarium/agent/work.md",
        "work/.vivarium/agent/memory/ritmo.md",
    ];
    let cache = [".vivarium/index.sqlite", "work/.vivarium/index.sqlite"];
    for name in kept.iter().chain(&cache) {
        space.write(name, "Text.")?;
    }
    let files: Vec<PathBuf> = cache
        .iter()
        .chain(&kept)
        .map(|name| space.file(name))
        .collect();

    let id = recorded(record(&space.0, &files))?;

    let tree = space.ask(&["ls-tree", "-r", "--name-only", &id])?;
    let missing: Vec<&&str> = kept
        .iter()
        .filter(|name| !tree.lines().any(|line| line == **name))
        .collect();
    assert!(missing.is_empty(), "{missing:?} are not in {tree}");
    assert!(!tree.contains("index.sqlite"));
    Ok(())
}

#[test]
fn the_pause_is_never_longer_than_five_minutes() {
    assert!(pause() <= crate::store::versions::PAUSE && !pause().is_zero());
}
