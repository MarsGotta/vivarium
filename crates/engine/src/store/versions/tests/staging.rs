//! What the author staged herself stays as she left it.

use super::*;

#[test]
fn the_authors_index_is_left_as_a_commit_made_with_git_leaves_it() -> Tested {
    let space = Space::new("index")?.with_repository()?;
    space.write("work/part.md", "Otra cosa.\n")?;
    recorded(record(&space.0, &[space.file("work/part.md")]))?;

    let status = ask_in(
        &space.0,
        &["status", "--porcelain", "--untracked-files=all"],
    )?;
    assert_eq!(
        status, "",
        "git status shows the version as a change of its own"
    );
    let left: Vec<String> = fs::read_dir(space.file(".git"))?
        .filter_map(Result::ok)
        .map(|entry| entry.file_name().to_string_lossy().into_owned())
        .filter(|name| name.starts_with("vivarium-index"))
        .collect();
    assert!(
        left.is_empty(),
        "Vivarium's own index is left in the repository"
    );
    Ok(())
}

#[test]
fn what_the_author_staged_stays_staged() -> Tested {
    let space = Space::new("staged")?.with_repository()?;
    space.write("work/part.md", "Su borrador.\n")?;
    space.run(&["add", "work/part.md"])?;
    space.write("work/part.md", "Lo que el editor guardó.\n")?;
    recorded(record(&space.0, &[space.file("work/part.md")]))?;

    let staged = ask_in(&space.0, &["show", ":work/part.md"])?;
    assert_eq!(
        staged, "Su borrador.\n",
        "the author's staged text was replaced in the index"
    );
    assert_eq!(
        ask_in(&space.0, &["show", "HEAD:work/part.md"])?,
        "Lo que el editor guardó.\n"
    );
    Ok(())
}

fn close_part(space: &Space) -> Result<bool, Box<dyn std::error::Error>> {
    let work = Directory::open(&space.file("work"))?;
    crate::store::versions::record_close(
        &space.0,
        &work,
        "Close",
        "part.md",
        "close-1",
        "2026-12-16T10:00:00+01:00",
        &[Path::new("part.md")],
    )
    .ok_or_else(|| "the close was not recorded".into())
}

#[test]
fn finishing_a_close_updates_the_index_of_a_part_nothing_staged() -> Tested {
    let space = space_with_a_close("close-unstaged")?;
    space.write("work/part.md", "What the close saved.\n")?;

    assert!(close_part(&space)?);

    assert_eq!(
        ask_in(&space.0, &["show", ":work/part.md"])?,
        "What the close saved.\n"
    );
    assert_eq!(
        ask_in(&space.0, &["status", "--porcelain", "work/part.md"])?,
        ""
    );
    Ok(())
}

#[test]
fn staged_bytes_at_a_path_git_would_quote_stay_staged() -> Tested {
    let space = Space::new("quoted")?;
    let path = "Novela de Inés/branches/part-2.md";
    space.write(path, "Parent")?;
    let space = space.with_repository()?;
    space.write(path, "Staged by the author")?;
    space.run(&["add", "--", path])?;
    space.write(path, "Saved in Vivarium")?;
    let index = fs::read(space.file(".git/index"))?;

    recorded(record(&space.0, &[space.file(path)]))?;

    assert_eq!(fs::read(space.file(".git/index"))?, index);
    assert_git(
        &space,
        &["show", &format!(":{path}")],
        "Staged by the author",
    );
    assert_git(
        &space,
        &["show", &format!("HEAD:{path}")],
        "Saved in Vivarium",
    );
    Ok(())
}

#[test]
fn recording_defers_flagged_entries_to_keep_them_from_becoming_staged_reversals() -> Tested {
    let space = Space::new("index-flags")?;
    let paths = ["assumed.md", "skipped.md", "normal.md"];
    paths
        .into_iter()
        .try_for_each(|file| space.write(file, "Parent text"))?;
    let space = space.with_repository()?;
    space.run(&["update-index", "--assume-unchanged", "assumed.md"])?;
    space.run(&["update-index", "--skip-worktree", "skipped.md"])?;
    let flags = [
        "ls-files",
        "-v",
        "--stage",
        "--",
        "assumed.md",
        "skipped.md",
    ];
    let before = space.ask(&flags)?;
    paths
        .into_iter()
        .try_for_each(|file| space.write(file, "Saved bytes."))?;

    for path in ["assumed.md", "skipped.md"] {
        assert_eq!(record(&space.0, &[space.file(path)]), Outcome::Failed);
    }
    assert_git(&space, &flags, &before);
    assert_git(&space, &["diff", "--cached", "--name-only"], "");

    assert!(record(&space.0, &[space.file("normal.md")]).is_recorded());
    assert_git(&space, &flags, &before);
    assert_git(&space, &["show", "HEAD:assumed.md"], "Parent text");
    assert_git(&space, &["show", "HEAD:skipped.md"], "Parent text");
    assert_git(&space, &["show", ":normal.md"], "Saved bytes.");
    Ok(())
}

/// versions-git-hardening: the author staging the very bytes that wait for a version leaves them
/// staged as the version holds them, and git sees nothing left to commit.
#[test]
fn the_author_staging_the_bytes_that_wait_leaves_a_clean_index() -> Tested {
    let space = Space::new("staged-same")?.with_repository()?;
    space.write("work/part.md", "Lo que el editor guardó.\n")?;
    space.run(&["add", "work/part.md"])?;

    recorded(record(&space.0, &[space.file("work/part.md")]))?;

    assert_git(&space, &["status", "--porcelain"], "");
    assert_git(
        &space,
        &["show", ":work/part.md"],
        "Lo que el editor guardó.\n",
    );
    Ok(())
}
