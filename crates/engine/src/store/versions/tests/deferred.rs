//! States of the author's repository that a version waits for, or follows.

use super::*;

#[test]
fn a_locked_branch_refuses_the_version_until_it_can_be_moved_again() -> Tested {
    let space = Space::new("locked")?.with_repository()?;
    space.write("work/part.md", "Primero.\n")?;
    let lock = space
        .file(".git")
        .join(format!("refs/heads/{}.lock", space.branch()?));
    fs::write(&lock, "")?;
    let refused = record(&space.0, &[space.file("work/part.md")]);

    assert_eq!(
        refused,
        Outcome::Failed,
        "a version was recorded while the branch was locked"
    );
    assert_eq!(space.history("work/part.md")?, Vec::<String>::new());
    assert!(newest(&space, "work/part.md").is_none());

    fs::remove_file(lock)?;
    recorded(record(&space.0, &[space.file("work/part.md")]))?;
    assert_eq!(space.history("work/part.md")?, [AUTOMATIC]);
    Ok(())
}

#[test]
fn switching_to_a_branch_at_the_same_commit_defers_the_version() -> Tested {
    let space = Space::new("switch")?.with_repository()?;
    let git = Git::new(&space.0);
    let prepared = prepare_draft(&space, &git)?;
    let branch = space.branch()?;
    let parent = space.ask(&["rev-parse", "HEAD"])?;
    space.run(&["switch", "-c", "drafts"])?;
    let index = fs::read(space.file(".git/index"))?;

    // versions-1 and versions-7: only the current branch can receive a recording, so retry.
    let lock = IndexLock::new(&git).ok_or("could not lock the index")?;
    assert_eq!(prepared.finish(&git, lock), Outcome::Failed);

    assert_git(&space, &["rev-parse", "HEAD"], &parent);
    assert_git(&space, &["rev-parse", &branch], &parent);
    assert_eq!(fs::read(space.file(".git/index"))?, index);
    Ok(())
}

#[test]
fn file_and_directory_conflicts_with_the_parent_defer_recording() -> Tested {
    let space = Space::new("parent-conflicts")?;
    space.write("file", "Parent file")?;
    space.write("dir/child.md", "Parent child")?;
    let space = space.with_repository()?;
    let head = space.ask(&["rev-parse", "HEAD"])?;
    let index = fs::read(space.file(".git/index"))?;
    make_conflicting_paths(&space)?;
    for path in ["file/child.md", "dir"] {
        assert_eq!(record(&space.0, &[space.file(path)]), Outcome::Failed);
    }
    assert_git(&space, &["rev-parse", "HEAD"], &head);
    assert_eq!(fs::read(space.file(".git/index"))?, index);
    Ok(())
}

fn make_conflicting_paths(space: &Space) -> Tested {
    fs::rename(space.file("file"), space.file("kept-file"))?;
    fs::rename(space.file("dir"), space.file("kept-dir"))?;
    space.write("file/child.md", "New child")?;
    space.write("dir", "New file")
}

#[test]
fn recording_waits_for_the_authors_git_operation_to_finish() -> Tested {
    let space = Space::new("in-progress")?.with_repository()?;
    let head = space.ask(&["rev-parse", "HEAD"])?;
    let index = fs::read(space.file(".git/index"))?;
    space.write("part.md", "Saved bytes.")?;
    assert_operations_defer_recording(&space, &head)?;
    assert_git(&space, &["rev-parse", "HEAD"], &head);
    assert_eq!(fs::read(space.file(".git/index"))?, index);
    recorded(record(&space.0, &[space.file("part.md")]))?;
    Ok(())
}

fn assert_operations_defer_recording(space: &Space, head: &str) -> Tested {
    let retired = space.file(".operations-finished");
    fs::create_dir(&retired)?;
    for path in [
        "MERGE_HEAD",
        "CHERRY_PICK_HEAD",
        "REVERT_HEAD",
        "BISECT_LOG",
        "rebase-merge/head",
        "rebase-apply/head",
    ] {
        let marker = format!(".git/{path}");
        space.write(&marker, head)?;
        assert_eq!(
            record(&space.0, &[space.file("part.md")]),
            Outcome::Failed,
            "{marker}"
        );
        assert_eq!(fs::read_to_string(space.file(&marker))?, head);
        let name = path.split('/').next().ok_or("missing marker name")?;
        fs::rename(space.file(&format!(".git/{name}")), retired.join(name))?;
    }
    Ok(())
}

/// versions-git-hardening: a squash merge waiting for its commit is the author's operation half
/// done, as a merge is: no version is put under it.
#[test]
fn a_squash_merge_waiting_for_its_commit_defers_recording() -> Tested {
    let space = Space::new("squash")?.with_repository()?;
    squash_an_idea(&space)?;
    assert!(space.file(".git/SQUASH_MSG").exists());
    let head = space.ask(&["rev-parse", "HEAD"])?;
    let index = fs::read(space.file(".git/index"))?;
    space.write("part.md", "Saved bytes.")?;

    assert_eq!(record(&space.0, &[space.file("part.md")]), Outcome::Failed);

    assert_git(&space, &["rev-parse", "HEAD"], &head);
    assert_eq!(fs::read(space.file(".git/index"))?, index);
    commit_all(&space, "Squashed")?;
    recorded(record(&space.0, &[space.file("part.md")]))?;
    Ok(())
}

/// Commits a change on a branch of its own, and squash-merges it into the branch the space was on,
/// leaving the merge to be committed.
fn squash_an_idea(space: &Space) -> Tested {
    let main = space.branch()?;
    space.run(&["switch", "-q", "-c", "idea"])?;
    space.write("vivarium.yml", "vivarium: 1\nidea: yes\n")?;
    commit_all(space, "Idea")?;
    space.run(&["switch", "-q", &main])?;
    space.run(&["merge", "--squash", "-q", "idea"])
}

/// versions-git-hardening: in a sparse checkout, a version keeps every file the parent held,
/// those the checkout leaves out included, and their flags in the author's index stay as they were.
#[test]
fn a_sparse_checkout_keeps_the_files_it_leaves_out_and_their_flags() -> Tested {
    sparse_checkout_keeps_what_it_leaves_out("sparse", &[])
}

/// The same with a sparse index, where the folder left out is one entry of the author's index.
#[test]
fn a_sparse_index_keeps_the_files_it_leaves_out_and_their_flags() -> Tested {
    sparse_checkout_keeps_what_it_leaves_out("sparse-index", &["--sparse-index"])
}

fn sparse_checkout_keeps_what_it_leaves_out(name: &str, options: &[&str]) -> Tested {
    let space = Space::new(name)?;
    space.write("work/part.md", "Parent text")?;
    space.write("notes/idea.md", "Left out")?;
    let space = space.with_repository()?;
    space.run(
        &[
            &["sparse-checkout", "set", "--cone"][..],
            options,
            &["work"],
        ]
        .concat(),
    )?;
    assert!(!space.file("notes/idea.md").exists());
    let flags = ["ls-files", "-v", "--", "notes/idea.md"];
    let before = space.ask(&flags)?;
    space.write("work/part.md", "Saved bytes.")?;

    let id = recorded(record(&space.0, &[space.file("work/part.md")]))?;

    assert_git(
        &space,
        &["show", &format!("{id}:notes/idea.md")],
        "Left out",
    );
    assert_git(
        &space,
        &["show", &format!("{id}:work/part.md")],
        "Saved bytes.",
    );
    assert_git(&space, &flags, &before);
    assert_git(&space, &["status", "--porcelain"], "");
    Ok(())
}

#[test]
fn recording_and_recovery_follow_detached_head_without_moving_a_branch() -> Tested {
    let space = Space::new("detached")?;
    space.write("part.md", "Original bytes.")?;
    let space = space.with_repository()?;
    let branch = space.branch()?;
    let parent = space.ask(&["rev-parse", "HEAD"])?;
    space.run(&["switch", "--detach"])?;
    space.write("part.md", "Saved bytes.")?;
    let file = space.file("part.md");
    let draft = recorded(record(&space.0, std::slice::from_ref(&file)))?;
    assert_git(&space, &["rev-parse", "HEAD"], &format!("{draft}\n"));

    recover(
        &space.0,
        SavedFile::new(&file, b"Saved bytes.".to_vec()),
        b"Original bytes.".to_vec(),
    )
    .and_then(crate::store::versions::Recovery::put)
    .map_err(|error| format!("{error:?}"))?;

    assert_git(&space, &["rev-parse", &branch], &parent);
    assert_git(&space, &["rev-parse", "HEAD^"], &format!("{draft}\n"));
    assert_git(&space, &["show", "HEAD:part.md"], "Original bytes.");
    assert_git(&space, &["diff", "--cached", "--name-only"], "");
    assert_eq!(
        fs::read(file).ok().as_deref(),
        Some(b"Original bytes.".as_slice())
    );
    assert!(
        Git::new(&space.0)
            .read(&["symbolic-ref", "-q", "HEAD"], &[])
            .is_none()
    );
    Ok(())
}
