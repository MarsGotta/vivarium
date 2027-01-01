//! A repository that would lead a version out of the space takes none.

use super::*;

#[test]
fn a_space_that_keeps_no_versions_records_none_and_stays_as_it_is() -> Tested {
    let space = Space::new("plain")?;
    space.write("work/part.md", "Texto.\n")?;
    assert!(!keeps(&space.0));

    assert_eq!(
        record(&space.0, &[space.file("work/part.md")]),
        Outcome::Nothing
    );
    assert!(
        !space.file(".git").exists(),
        "a repository was created in a space that keeps none"
    );
    assert_eq!(
        list(&space.0, &space.file("work/part.md")),
        Some(Vec::new())
    );
    Ok(())
}

#[test]
fn git_never_reaches_the_repository_around_the_space() -> Tested {
    let outer = Space::new("outer")?.with_repository()?;
    fs::create_dir_all(outer.file("space"))?;
    let inner = Space(outer.file("space"));
    inner.run(&["init", "-q"])?;
    inner.write("part.md", "Dentro del espacio.\n")?;
    let before = outer.ask(&["rev-parse", "HEAD"])?;

    recorded(record(&inner.0, &[inner.file("part.md")]))?;

    assert_eq!(
        list(&inner.0, &inner.file("part.md"))
            .unwrap_or_default()
            .iter()
            .map(|version| version.subject.as_str())
            .collect::<Vec<_>>(),
        [AUTOMATIC],
        "the version is not in the space's own repository"
    );
    assert_eq!(
        outer.ask(&["rev-parse", "HEAD"])?,
        before,
        "the repository around the space gained a version"
    );
    assert_eq!(outer.history("space/part.md")?, Vec::<String>::new());
    Ok(())
}

#[test]
fn a_git_symlink_or_gitfile_cannot_redirect_a_version_to_the_parent() -> Tested {
    let outer = Space::new("outer-links")?.with_repository()?;
    let inner = Space(outer.file("space"));
    inner.write("part.md", "Inside the space.")?;
    let before = outer.ask(&["rev-parse", "HEAD"])?;
    let index = fs::read(outer.file(".git/index"))?;

    std::os::unix::fs::symlink(outer.file(".git"), inner.file(".git"))?;
    assert_not_a_repository(&inner);
    fs::remove_file(inner.file(".git"))?;
    inner.write(".git", "gitdir: ../.git\n")?;
    assert_not_a_repository(&inner);
    assert_git(&outer, &["rev-parse", "HEAD"], &before);
    assert_eq!(fs::read(outer.file(".git/index"))?, index);
    Ok(())
}

fn assert_not_a_repository(space: &Space) {
    assert!(!keeps(&space.0));
    assert_eq!(record(&space.0, &[space.file("part.md")]), Outcome::Nothing);
}

#[test]
fn redirects_inside_dot_git_disable_versions() -> Tested {
    let space = Space::new("redirects")?.with_repository()?;
    space.write("part.md", "Saved bytes.")?;
    for path in [
        "refs",
        "refs/heads",
        "objects",
        "objects/info",
        "logs",
        "index",
        "HEAD",
    ] {
        assert_link_refuses_versions(&space, path)?;
    }
    for path in [".git/commondir", ".git/objects/info/alternates"] {
        space.write(path, "../elsewhere\n")?;
        assert_not_a_repository(&space);
        fs::remove_file(space.file(path))?;
    }
    assert_git(&space, &["log", "-1", "--format=%s"], "First\n");
    Ok(())
}

fn assert_link_refuses_versions(space: &Space, path: &str) -> Tested {
    let original = space.file(&format!(".git/{path}"));
    let outside = space.file("away");
    fs::rename(&original, &outside)?;
    std::os::unix::fs::symlink(&outside, &original)?;
    assert_not_a_repository(space);
    fs::remove_file(&original)?;
    fs::rename(outside, original)?;
    Ok(())
}

/// versions-git-hardening: the objects folder of `.git` swapped for a link while a version is
/// written, and swapped back before the branch moves, leaves the branch where it was: the store
/// checks that the repository is its own right before the move, and git refuses a branch at a
/// version whose objects are not in it.
#[test]
fn objects_written_through_a_link_swapped_back_do_not_move_the_branch() -> Tested {
    let space = Space::new("objects-swap")?.with_repository()?;
    let git = Git::new(&space.0);
    let head = space.ask(&["rev-parse", "HEAD"])?;
    let kept = swap_objects_for_a_link(&space)?;
    let prepared = prepare_draft(&space, &git)?;
    let objects = space.file(".git/objects");
    fs::remove_file(&objects)?;
    fs::rename(&kept, &objects)?;

    let lock = IndexLock::new(&git).ok_or("could not lock the index")?;
    assert_eq!(prepared.finish(&git, lock), Outcome::Failed);

    assert_git(&space, &["rev-parse", "HEAD"], &head);
    space.run(&["fsck", "--no-progress", "--no-dangling"])?;
    Ok(())
}

/// Puts a link to a copy of the objects folder in its place, and gives where the folder was kept.
fn swap_objects_for_a_link(space: &Space) -> Result<PathBuf, Box<dyn std::error::Error>> {
    let objects = space.file(".git/objects");
    let kept = space.file("kept-objects");
    let away = space.file("away-objects");
    fs::rename(&objects, &kept)?;
    ask_in(&space.0, &["init", "-q", "--bare", "away"])?;
    fs::rename(space.file("away/objects"), &away)?;
    copy_objects(&kept, &away)?;
    std::os::unix::fs::symlink(&away, &objects)?;
    Ok(kept)
}

/// Copies every object of one objects folder into another.
fn copy_objects(from: &Path, to: &Path) -> Tested {
    for entry in fs::read_dir(from)? {
        let entry = entry?;
        let target = to.join(entry.file_name());
        if entry.file_type()?.is_dir() {
            fs::create_dir_all(&target)?;
            copy_objects(&entry.path(), &target)?;
        } else {
            fs::copy(entry.path(), target)?;
        }
    }
    Ok(())
}

#[test]
fn git_objects_shared_with_another_directory_disable_versions() -> Tested {
    let space = Space::new("shared-objects")?.with_repository()?;
    let object = space.ask(&["rev-parse", "HEAD:vivarium.yml"])?;
    let (prefix, rest) = object.trim().split_at(2);
    let linked = space.file("part.md");
    space.write("part.md", "Saved bytes.")?;
    fs::hard_link(
        space.file(&format!(".git/objects/{prefix}/{rest}")),
        space.file("shared"),
    )?;

    assert_eq!(record(&space.0, &[linked]), Outcome::Nothing);
    assert!(!keeps(&space.0));
    Ok(())
}
