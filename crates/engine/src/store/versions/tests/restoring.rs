//! A text put back from a version.

use super::*;

/// The assistants stop when the work changes outside Vivarium while they read it, and what she puts back is no such change.
#[test]
fn a_text_that_is_put_back_is_one_the_store_wrote() -> Tested {
    let space = Space::new("recover-own")?;
    space.write("work/part.md", "Earlier bytes.")?;
    let space = space.with_repository()?;
    space.write("work/part.md", "Current draft.")?;
    let file = space.file("work/part.md");
    let mut store = Store::default();
    let check = store.review_integrity(Directory::open(&space.file("work"))?);
    let stop = CancellationToken::new();
    check.check(&stop)?;

    let draft = SavedFile::new(&file, b"Current draft.".to_vec());
    crate::store::ready_to_recover(&space.0, draft, b"Earlier bytes.".to_vec())
        .and_then(|recovery| store.put_back(recovery))
        .map_err(|error| format!("{error:?}"))?;

    assert!(store.wrote_these(&file, b"Earlier bytes."));
    check.check(&stop)?;
    Ok(())
}

/// versions-git-hardening: a folder that will not take the restored bytes refuses the restoring
/// before any version says they are back; the draft stays on disk and waits for its version.
#[test]
fn a_folder_that_refuses_the_restored_bytes_refuses_before_any_version_claims_them() -> Tested {
    let space = Space::new("recover-write-refused")?;
    space.write("work/part.md", "Earlier bytes.")?;
    let space = space.with_repository()?;
    let head = space.ask(&["rev-parse", "HEAD"])?;
    space.write("work/part.md", "Current draft.")?;
    let file = space.file("work/part.md");
    let draft = SavedFile::new(&file, fs::read(&file)?);

    let result = read_only(&space.file("work"), || {
        recover(&space.0, draft, b"Earlier bytes.".to_vec())
    })?;

    assert!(result.is_err());
    assert_eq!(fs::read(file)?, b"Current draft.");
    assert_git(&space, &["rev-parse", "HEAD"], &head);
    assert_git(&space, &["show", "HEAD:work/part.md"], "Earlier bytes.");
    Ok(())
}

/// What `act` gives while the folder cannot be written in.
fn read_only<T>(folder: &Path, act: impl FnOnce() -> T) -> Result<T, Box<dyn std::error::Error>> {
    let mode = fs::metadata(folder)?.permissions();
    fs::set_permissions(folder, fs::Permissions::from_mode(0o555))?;
    let result = act();
    fs::set_permissions(folder, mode)?;
    Ok(result)
}
