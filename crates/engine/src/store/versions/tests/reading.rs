//! What is read back of the history.

use super::*;

#[test]
fn a_repository_without_commits_has_an_empty_history() -> Tested {
    let space = Space::new("unborn")?;
    space.run(&["init", "-q"])?;
    space.write("part.md", "Current text.")?;

    assert_eq!(list(&space.0, &space.file("part.md")), Some(Vec::new()));
    Ok(())
}

#[test]
fn a_version_is_read_only_by_an_identifier_of_the_repository() {
    let outside = Path::new("/nowhere");
    assert!(bytes_of(outside, "HEAD", Path::new("/nowhere/x")).is_none());
    assert!(bytes_of(outside, "--upload-pack=anything", Path::new("/nowhere/x")).is_none());
    assert!(bytes_of(outside, "HEAD:other", Path::new("/nowhere/x")).is_none());
}

#[test]
fn a_line_of_the_listing_is_a_version() {
    let id = "a".repeat(40);
    assert_eq!(
        version_of(&id, "1796859261", AUTOMATIC),
        Some(Version {
            id: id.clone(),
            at: 1_796_859_261,
            subject: AUTOMATIC.to_owned(),
            automatic: true,
        })
    );
    assert!(version_of(&id, "yesterday", "x").is_none());
    assert!(
        version_of(&id, "1796859261", "Ciclo cerrado: capítulo 5, parte I")
            .is_some_and(|version| !version.automatic)
    );
}

#[test]
fn an_entry_is_read_from_what_git_prints_for_a_staged_file() -> Tested {
    let (path, entry) = index_entries(b"100644 8b7d1f4f 0\twork/part.md\0")
        .next()
        .ok_or("the entry was not read")?;
    assert_eq!(path, b"work/part.md");
    assert_eq!(entry, Entry::new("100644", "8b7d1f4f".to_owned()));
    assert!(index_entries(b"nothing here").next().is_none());
    Ok(())
}

/// A repository whose `part.md` changed twice, that lets a clone leave out the bytes of files, and
/// the version of the first change.
fn origin_of_two_versions() -> Result<(Space, String), Box<dyn std::error::Error>> {
    let origin = Space::new("partial-origin")?.with_repository()?;
    origin.write("part.md", "Primera.")?;
    origin.run(&["add", "part.md"])?;
    commit_all(&origin, "Uno")?;
    let first = origin.ask(&["rev-parse", "HEAD"])?.trim().to_owned();
    origin.write("part.md", "Segunda.")?;
    commit_all(&origin, "Dos")?;
    origin.run(&["config", "uploadpack.allowFilter", "true"])?;
    Ok((origin, first))
}

/// A clone of `origin` that holds the bytes of its newest version only.
fn partial_clone(origin: &Space) -> Result<Space, Box<dyn std::error::Error>> {
    let space = Space::new("partial-clone")?;
    fs::remove_dir(&space.0)?;
    let url = format!("file://{}", origin.0.display());
    let target = space.0.to_string_lossy().into_owned();
    ask_in(
        &origin.0,
        &["clone", "-q", "--filter=blob:none", &url, &target],
    )?;
    Ok(space)
}

/// Whether the space lacks an object, asked without letting git fetch it.
fn lacks(space: &Space, object: &str) -> bool {
    Command::new("git")
        .args(["cat-file", "-e", object])
        .env("GIT_NO_LAZY_FETCH", "1")
        .current_dir(&space.0)
        .status()
        .is_ok_and(|status| !status.success())
}

/// resume-minors: reading the history of a space that is a partial clone never fetches what the
/// clone left out; a version whose bytes are not here is not read.
#[test]
fn reading_history_in_a_partial_clone_never_fetches() -> Tested {
    let (origin, first) = origin_of_two_versions()?;
    let space = partial_clone(&origin)?;
    let missing = format!("{first}:part.md");
    assert!(lacks(&space, &missing), "the clone holds the older bytes");

    assert_eq!(bytes_of(&space.0, &first, &space.file("part.md")), None);
    let listed = list(&space.0, &space.file("part.md")).unwrap_or_default();
    assert!(!listed.is_empty());

    assert!(lacks(&space, &missing), "reading the history fetched");
    Ok(())
}
