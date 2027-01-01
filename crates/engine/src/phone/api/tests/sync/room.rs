//! The phone holds more than a sync takes at once: her text goes all the same, and nothing is taken for removed.

use super::*;
use crate::phone::rounds::MAX_MATERIALIZED;
use crate::store::layout::MAX_FILE;

/// A recording: five of them are more than one round of a sync takes.
const TAKE: u64 = 1024 * 1024 + 1;

/// A file of `size` bytes that starts as no other does, without writing them all.
fn big_file(path: &Path, mark: u8, size: u64) -> Test {
    fs::create_dir_all(path.parent().ok_or("no folder")?)?;
    let mut file = fs::File::create(path)?;
    std::io::Write::write_all(&mut file, &[mark; 16])?;
    file.set_len(size)?;
    Ok(())
}

/// The manuscript the bring-in's own tests use, with five recordings: each travels, and together they are more than one round takes.
fn folder_with_recordings() -> Result<(tempfile::TempDir, PathBuf), Box<dyn Error>> {
    let outside = tempfile::tempdir()?;
    let source = outside.path().join("tidewater");
    let manuscript = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../fixtures/legacy-tidewater-space/tidewater");
    for (path, bytes) in tree(&manuscript)? {
        write_all(&source, &[(path.as_str(), bytes)])?;
    }
    for n in 0..5_u8 {
        big_file(&source.join(format!("bible/toma-{n}.m4a")), n + 1, TAKE)?;
    }
    Ok((outside, source))
}

/// She brings in from the phone a folder that also holds recordings, and then she writes: her words and the folder reach the Mac.
#[tokio::test(flavor = "multi_thread")]
async fn a_big_folder_brought_in_does_not_keep_her_text_from_the_mac() -> Test {
    const { assert!(5 * TAKE > MAX_MATERIALIZED) };
    let world = world_synced().await?;
    let (_outside, source) = folder_with_recordings()?;
    let phone = &world.phone.engine;
    let copied = phone.copy_in_folder(&source, "iCloud Drive › tidewater", &|_, _| {})?;
    assert!(copied.left.is_empty(), "{:?}", copied.left);
    world.type_in_phone(0, "Lo que escribí después.")?;
    let report = world.sync().await?;
    let mac = world.mac.text("work/branches/part-1.md")?;
    assert!(mac.contains("Lo que escribí después."));
    for n in 0..5_u8 {
        let sent = fs::metadata(world.mac.path(&format!("tidewater/bible/toma-{n}.m4a")))?;
        assert_eq!(sent.len(), TAKE);
    }
    assert!(report.taken > 5, "{report:?}");
    assert_eq!(phone.sync_state()?.files, 0, "nothing is left to send");
    Ok(())
}

/// A text both changed is left for her in the first round; the rounds after it do not forget it.
#[tokio::test(flavor = "multi_thread")]
async fn a_text_that_waits_for_her_choice_still_waits_after_the_other_rounds() -> Test {
    let world = world_synced().await?;
    world.type_in_phone(0, "Primera frase, del teléfono.")?;
    let on_the_mac = TEXT.replace("con tilde: así.", "del Mac.");
    fs::write(world.mac.path("work/branches/part-1.md"), on_the_mac)?;
    for n in 0..5_u8 {
        let file = world.phone.path(&format!("work/media/toma-{n}.m4a"));
        big_file(&file, n + 1, TAKE)?;
    }
    let report = world.sync().await?;
    assert_eq!(report.conflicts, 1, "{report:?}");
    let waiting = world.phone.engine.sync_state()?.conflicts;
    assert_eq!(waiting.len(), 1);
    assert_eq!(waiting[0].path, "work/branches/part-1.md");
    assert!(world.mac.path("work/media/toma-4.m4a").exists());
    Ok(())
}

/// A picture grew on the phone past what travels: it stays there as it is, and the Mac keeps the one it has.
#[tokio::test(flavor = "multi_thread")]
async fn a_file_that_grew_past_what_travels_is_not_taken_for_removed() -> Test {
    let world = world().await?;
    let picture = [("work/media/mapa.png", b"el mapa".to_vec())];
    write_all(world.mac.root.path(), &picture)?;
    world.sync().await?;
    let grown = world.phone.path("work/media/mapa.png");
    big_file(&grown, 9, MAX_FILE + 1)?;
    world.type_in_phone(0, "Y esto sí pasa.")?;
    for _ in 0..2 {
        world.sync().await?;
        assert_eq!(world.mac.read("work/media/mapa.png")?, b"el mapa");
        assert!(fs::metadata(&grown).is_ok_and(|file| file.len() == MAX_FILE + 1));
    }
    let text = world.mac.text("work/branches/part-1.md")?;
    assert!(text.contains("Y esto sí pasa."));
    Ok(())
}
