//! The lock of the index: who waits for it, and what is done when it cannot be had.

use super::*;

#[test]
fn an_index_that_cannot_be_put_in_place_does_not_fail_a_version_already_in_its_branch() -> Tested {
    let space = Space::new("install-left")?.with_repository()?;
    let git = Git::new(&space.0);
    let prepared = prepare_draft(&space, &git)?;
    let lock = IndexLock::new(&git).ok_or("could not lock the index")?;
    let index = space.file(".git/index");

    let id = prepared.publish(
        &git,
        lock,
        |at| {
            if at == "after" {
                // Something takes the index's place after the version moved the branch.
                let _ = fs::remove_file(&index);
                let _ = fs::create_dir(&index);
            }
        },
        true,
    );

    let id = id.ok_or("the version is reported as failed")?;
    fs::remove_dir(&index)?;
    assert_eq!(space.ask(&["rev-parse", &space.branch()?])?.trim(), id);
    assert!(!space.file(".git/index.lock").exists());
    Ok(())
}

/// A version recorded while the lock the filled index waits under is taken away, so that the index
/// cannot be moved into place; the author had staged a file of her own first.
fn recorded_without_its_lock(space: &Space) -> Result<Option<String>, Box<dyn std::error::Error>> {
    let git = Git::new(&space.0);
    let prepared = prepare_draft(space, &git)?;
    let lock = IndexLock::new(&git).ok_or("could not lock the index")?;
    let lock_file = space.file(".git/index.lock");
    Ok(prepared.publish(
        &git,
        lock,
        |at| {
            if at == "after" {
                let _ = fs::remove_file(&lock_file);
            }
        },
        true,
    ))
}

#[test]
fn an_index_that_cannot_be_put_in_place_is_brought_up_to_the_version_keeping_what_was_staged()
-> Tested {
    let space = Space::new("install-rebuilt")?.with_repository()?;
    space.write("staged.md", "Staged by the author")?;
    space.run(&["add", "staged.md"])?;

    let id = recorded_without_its_lock(&space)?;

    assert!(id.is_some(), "the version is reported as failed");
    // The index agrees with the version, and what the author staged is still staged.
    assert_eq!(
        space.ask(&["diff", "--cached", "--name-only"])?.trim(),
        "staged.md"
    );
    assert_eq!(
        space.ask(&["show", ":staged.md"])?.trim(),
        "Staged by the author"
    );
    assert_eq!(space.ask(&["show", ":part.md"])?.trim(), "Saved bytes.");
    Ok(())
}

#[test]
fn another_process_holding_the_index_lock_defers_recording() -> Tested {
    let space = Space::new("index-lock")?.with_repository()?;
    let head = space.ask(&["rev-parse", "HEAD"])?;
    let index = fs::read(space.file(".git/index"))?;
    space.write("part.md", "Saved bytes.")?;
    space.write(".git/index.lock", "Owned by another process")?;

    assert_eq!(record(&space.0, &[space.file("part.md")]), Outcome::Failed);
    assert_git(&space, &["rev-parse", "HEAD"], &head);
    assert_eq!(fs::read(space.file(".git/index"))?, index);
    assert_eq!(
        fs::read(space.file(".git/index.lock"))?,
        b"Owned by another process"
    );

    fs::remove_file(space.file(".git/index.lock"))?;
    assert!(record(&space.0, &[space.file("part.md")]).is_recorded());
    assert_git(&space, &["diff", "--cached", "--name-only"], "");
    Ok(())
}

/// Runs what the author asks for while another version, kept for 300 ms, holds the lock.
fn asked_meanwhile<T>(
    space: &Space,
    ask: impl FnOnce() -> Option<T>,
) -> Result<bool, Box<dyn std::error::Error>> {
    let lock = space.file(".git/index.lock");
    fs::write(&lock, "Owned by another version")?;
    let other = std::thread::spawn(move || {
        std::thread::sleep(std::time::Duration::from_millis(300));
        fs::remove_file(lock)
    });
    let kept = ask().is_some();
    other.join().map_err(|_| "the other version panicked")??;
    Ok(kept)
}

/// An automatic version gives way to the one being kept; what the author asked for waits for it.
#[test]
fn what_the_author_asks_for_waits_for_the_version_being_kept() -> Tested {
    let space = space_with_a_close("index-lock-waits")?;
    space.write("work/part.md", "Saved bytes.")?;
    let work = Directory::open(&space.file("work"))?;
    let part = Path::new("part.md");
    let (subject, date) = ("Before a change", "2027-01-09T10:00:00Z");
    let files = [(part.to_path_buf(), b"Saved bytes.".to_vec())];
    let saved = [SavedFile::new(
        &space.file("work/part.md"),
        files[0].1.clone(),
    )];
    let root = &space.0;
    assert!(asked_meanwhile(&space, || {
        crate::store::versions::record_with(root, &work, part, subject, date, None)
    })?);
    assert!(asked_meanwhile(&space, || {
        crate::store::versions::record_files(root, &work, &files, (subject, date), None)
    })?);
    assert!(asked_meanwhile(&space, || {
        crate::store::versions::record_close(
            root,
            &work,
            subject,
            "part.md",
            "close-1",
            date,
            &[part],
        )
    })?);
    assert!(asked_meanwhile(&space, || {
        crate::store::versions::record_snapshot(root, subject, "one", date, &["work/"], &saved)
    })?);
    Ok(())
}
