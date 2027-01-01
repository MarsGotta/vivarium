//! What waits for the next version.

use super::*;

#[test]
fn a_refused_version_waits_for_another_pause_and_no_less() -> io::Result<()> {
    let mut store = Store::default();
    let part = SavedFile::new(Path::new("/space/part.md"), b"Part".to_vec());
    store.remember(part.clone());
    assert!(store.take(Moment::AfterPause).is_none());

    let other = SavedFile::new(Path::new("/space/other.md"), b"Other".to_vec());
    store.remember(other.clone());
    let (taken, _) = store
        .take(Moment::Now)
        .ok_or_else(|| io::Error::other("nothing was waiting"))?;
    assert_eq!(taken, [other, part]);
    assert!(store.take(Moment::Now).is_none());

    store.retry(&taken);
    assert!(store.take(Moment::AfterPause).is_none());
    assert_eq!(store.take(Moment::Now), Some((taken, true)));
    Ok(())
}
