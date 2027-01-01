//! A save, a removal and a move lose nothing another program writes meanwhile.

use super::*;

#[test]
fn root_move_reuses_its_reserved_redirect_after_an_interruption() -> io::Result<()> {
    let temp = tempfile::tempdir()?;
    let work = Directory::open(temp.path())?;
    let from = Path::new("roots/terms/paper.md");
    let to = Path::new("roots/terms/materials/paper.md");
    let original = "---\ntype: Term\n---\n\nPaper.";
    let stub = "---\ntype: Term\nstatus: deprecated\nsuperseded_by: /roots/terms/materials/paper.md\n---\n";
    let mut store = Store::default();
    store.create_inside(&work, from, original.as_bytes(), true)?;
    store.create_inside(&work, to, stub.as_bytes(), true)?;

    let conflict = store.relocate_root(
        &work,
        (from, to),
        &hash(b"outside"),
        (original.into(), stub.into()),
        None,
    );
    assert!(matches!(conflict, Err(WriteError::Changed)));
    assert_eq!(work.read(from)?, original.as_bytes());
    assert_eq!(work.read(to)?, stub.as_bytes());

    store
        .relocate_root(
            &work,
            (from, to),
            &hash(original.as_bytes()),
            (original.into(), stub.into()),
            None,
        )
        .map_err(|error| io::Error::other(format!("{error:?}")))?;
    assert_eq!(work.read(from)?, stub.as_bytes());
    assert_eq!(work.read(to)?, original.as_bytes());
    Ok(())
}

/// Makes the test's own file handle append to what was moved aside, at the moment the store acts.
fn append_when_moved_aside(handle: File, extra: &'static [u8]) {
    let mut handle = Some(handle);
    ASIDE_READ_HOOK.with(|hook| {
        *hook.borrow_mut() = Some(Box::new(move |_aside| {
            if let Some(mut file) = handle.take() {
                // A failed append shows as the file not holding the extra bytes, which the test checks.
                let _ = file.write_all(extra);
            }
        }));
    });
}

fn open_for_append(path: &Path) -> io::Result<File> {
    fs::OpenOptions::new().append(true).open(path)
}

#[test]
fn a_save_does_not_lose_bytes_a_program_appends_to_the_file_it_kept_open() -> io::Result<()> {
    let dir = tempfile::tempdir()?;
    let path = dir.path().join("part-1.md");
    fs::write(&path, "Base text.\n")?;
    append_when_moved_aside(open_for_append(&path)?, b"Appended later.\n");

    let result = write_stamped(CWD, &path, b"The author's text.\n", &hash(b"Base text.\n"));

    assert!(matches!(result, Err(WriteError::Changed)));
    assert_eq!(fs::read_to_string(&path)?, "Base text.\nAppended later.\n");
    assert_eq!(leftovers(dir.path())?, ["part-1.md"]);
    Ok(())
}

#[test]
fn a_save_without_a_writer_still_replaces_the_file_and_leaves_nothing_behind() -> io::Result<()> {
    let dir = tempfile::tempdir()?;
    let path = dir.path().join("part-1.md");
    fs::write(&path, "Base text.\n")?;
    ASIDE_READ_HOOK.with(|hook| *hook.borrow_mut() = None);

    write_stamped(CWD, &path, b"The author's text.\n", &hash(b"Base text.\n"))
        .map_err(|_| io::Error::other("save refused"))?;

    assert_eq!(fs::read_to_string(&path)?, "The author's text.\n");
    assert_eq!(leftovers(dir.path())?, ["part-1.md"]);
    Ok(())
}

#[test]
fn removing_a_file_does_not_lose_bytes_a_program_appends_while_it_is_aside() -> io::Result<()> {
    let dir = tempfile::tempdir()?;
    let path = dir.path().join("part-1.md");
    fs::write(&path, "Base text.\n")?;
    append_when_moved_aside(open_for_append(&path)?, b"Appended later.\n");

    let result = Store::default().remove(&path, &hash(b"Base text.\n"));

    assert!(matches!(result, Err(WriteError::Changed)));
    assert_eq!(fs::read_to_string(&path)?, "Base text.\nAppended later.\n");
    assert_eq!(leftovers(dir.path())?, ["part-1.md"]);
    Ok(())
}
