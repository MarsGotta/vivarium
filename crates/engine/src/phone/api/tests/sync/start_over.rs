//! A phone leaves the author space it holds to take another: nothing is taken off the Mac, she is told what is only on the phone, and
//! nothing that was on its way is written in the new space.

use super::*;
use crate::phone::api::rounds::StartedOver;
use crate::phone::host::ai::AiCall;
use crate::text::payload::Block;

const P1: &str = "work/branches/part-1.md";
const HERS: &str = "Lo que solo está en el teléfono.";
const NOTE: &str = "00000000-0000-4000-8000-00000000000a";

/// What a space holds, by path.
type Files = BTreeMap<String, Vec<u8>>;

/// She reads what would be lost and says yes; the app opens the empty space.
fn starts_over(phone: &Side) -> Result<StartedOver, Box<dyn Error>> {
    let stamp = phone.engine.leaving()?.stamp;
    let done = phone.engine.start_over(&stamp)?;
    phone.engine.open_space(phone.root.path());
    Ok(done)
}

/// Everything under a folder but git's own, the hidden files too.
fn whole(root: &Path) -> Result<Vec<String>, Box<dyn Error>> {
    let mut found = Vec::new();
    let mut folders = vec![root.to_path_buf()];
    while let Some(folder) = folders.pop() {
        for entry in fs::read_dir(folder)? {
            let entry = entry?;
            if entry.file_type()?.is_dir() {
                folders.push(entry.path());
            } else {
                let path = entry.path();
                found.push(path.strip_prefix(root)?.to_string_lossy().into_owned());
            }
        }
    }
    found.sort();
    Ok(found)
}

fn mac_on_another_space(world: &World) -> Result<tempfile::TempDir, Box<dyn Error>> {
    let other = tempfile::tempdir()?;
    write_all(
        other.path(),
        &[
            ("vivarium.yml", SPACE.as_bytes().to_vec()),
            ("otra/index.md", INDEX.as_bytes().to_vec()),
            ("otra/branches/part-1.md", TEXT.as_bytes().to_vec()),
        ],
    )?;
    git(other.path(), &["init", "--quiet", "--initial-branch=main"])?;
    git(other.path(), &["add", "-A"])?;
    git(other.path(), &["commit", "--quiet", "-m", "Primera"])?;
    world.mac.engine.open_space(other.path());
    Ok(other)
}

#[tokio::test(flavor = "multi_thread")]
async fn a_phone_that_starts_over_holds_an_empty_space_tied_to_none() -> Test {
    let world = world_synced().await?;
    let leaving = world.phone.engine.leaving()?;
    assert_eq!((leaving.files.len(), leaving.versions), (0, 0));
    assert_eq!(starts_over(&world.phone)?, StartedOver::Done);
    assert_eq!(world.phone.engine.linked_space(), None);
    // It starts its own history again: a repository, and the note that no snapshot is older than it.
    let held: Vec<_> = whole(world.phone.root.path())?
        .into_iter()
        .filter(|path| !path.starts_with(".git/"))
        .collect();
    assert_eq!(held, [".vivarium/phone/before-repository", "vivarium.yml"]);
    Ok(())
}

#[tokio::test(flavor = "multi_thread")]
async fn a_phone_that_starts_over_takes_the_space_the_mac_has_open() -> Test {
    let world = world_synced().await?;
    let (first, id) = (
        tree(world.mac.root.path())?,
        world.phone.engine.linked_space(),
    );
    let other = mac_on_another_space(&world)?;
    assert!(world.sync().await.is_err(), "it holds another one");
    starts_over(&world.phone)?;
    world.sync().await?;
    let taken = tree(world.phone.root.path())?;
    assert_eq!(taken, tree(other.path())?);
    let now = world.phone.engine.linked_space();
    assert!(now.is_some() && now != id, "{now:?}");
    assert_eq!(
        tree(world.mac.root.path())?,
        first,
        "the first one is whole"
    );
    Ok(())
}

/// Syncs, and says what each side holds then.
async fn both_after_a_sync(world: &World) -> Result<[Files; 2], Box<dyn Error>> {
    world.sync().await?;
    Ok([tree(world.mac.root.path())?, tree(world.phone.root.path())?])
}

/// The Mac has the same space open: it comes whole to the phone, and what left the phone is not taken for something she deleted.
#[tokio::test(flavor = "multi_thread")]
async fn starting_over_takes_nothing_off_the_mac() -> Test {
    let world = world_synced().await?;
    world.type_in_phone(0, "Algo que sí pasó.")?;
    let before = both_after_a_sync(&world).await?;
    starts_over(&world.phone)?;
    assert_eq!(both_after_a_sync(&world).await?, before);
    assert_eq!(both_after_a_sync(&world).await?, before);
    Ok(())
}

/// A note alone does not change the text, and is hers all the same.
#[tokio::test(flavor = "multi_thread")]
async fn she_is_told_of_a_note_that_is_only_on_the_phone() -> Test {
    let world = world_synced().await?;
    crate::phone::api::tests::notes::note(&world.phone, NOTE, "Ojo con la marea")?;
    assert_eq!(world.phone.engine.leaving()?.files, [P1]);
    world.sync().await?;
    assert!(world.phone.engine.leaving()?.files.is_empty());
    Ok(())
}

fn asks_the_mac(phone: &Engine) -> Test {
    let polish = AiCall::Polish {
        id: String::new(),
        polish: Some(true),
    };
    phone.ai_enqueue(polish, "")?;
    Ok(())
}

#[tokio::test(flavor = "multi_thread")]
async fn she_is_told_what_is_only_on_the_phone() -> Test {
    let world = world_synced().await?;
    world.type_in_phone(0, HERS)?;
    asks_the_mac(&world.phone.engine)?;
    let told = world.phone.engine.leaving()?;
    assert_eq!(told.files, [P1]);
    assert_eq!((told.requests, told.drafts, told.records), (1, 0, 0));
    assert!(told.versions > 0);
    starts_over(&world.phone)?;
    assert!(world.phone.engine.ai_queue()?.is_empty());
    Ok(())
}

/// She writes after she was told: nothing is deleted, and she is told again.
#[tokio::test(flavor = "multi_thread")]
async fn only_what_she_was_told_is_deleted() -> Test {
    let world = world_synced().await?;
    let phone = &world.phone.engine;
    world.type_in_phone(0, HERS)?;
    let told = phone.leaving()?.stamp;
    world.type_in_phone(1, "Y una cosa más.")?;
    assert_eq!(phone.start_over(&told)?, StartedOver::Changed);
    assert!(world.phone.text(P1)?.contains(HERS));
    assert_eq!(phone.linked_space(), world.mac.engine.space_id());
    assert_eq!(starts_over(&world.phone)?, StartedOver::Done);
    Ok(())
}

/// A phone that is talking to its Mac is not emptied under what it is doing.
#[tokio::test(flavor = "multi_thread")]
async fn a_phone_that_is_syncing_keeps_its_space() -> Test {
    let world = world_synced().await?;
    let phone = &world.phone.engine;
    let stamp = phone.leaving()?.stamp;
    let syncing = phone.outbox.syncing.lock().await;
    assert_eq!(phone.start_over(&stamp)?, StartedOver::Busy);
    drop(syncing);
    assert_eq!(phone.linked_space(), world.mac.engine.space_id());
    assert!(world.phone.text(P1)?.contains("Primera frase"));
    Ok(())
}

/// The screens that still hold the old handle write nothing in the new space, whatever answer they were waiting for.
#[tokio::test(flavor = "multi_thread")]
async fn nothing_of_the_old_space_is_written_in_the_new_one() -> Test {
    let world = world_synced().await?;
    let phone = &world.phone.engine;
    let shown = phone.open_branch("work", PART)?;
    let edits: Vec<_> = shown
        .blocks
        .into_iter()
        .map(Block::unchanged_edit)
        .collect();
    let stamp = phone.leaving()?.stamp;
    assert_eq!(phone.start_over(&stamp)?, StartedOver::Done);
    assert!(
        phone
            .save_branch("work", PART, edits, &shown.revision, false, None)
            .is_err()
    );
    assert!(world.sync().await.is_err());
    phone.version(Moment::Now);
    assert_eq!(whole(world.phone.root.path())?, ["vivarium.yml"]);
    Ok(())
}

/// The app was closed after the old space went aside and before it was deleted: it goes when the new one is opened.
#[tokio::test(flavor = "multi_thread")]
async fn what_a_cut_left_aside_is_deleted_when_the_space_is_opened() -> Test {
    let world = world_synced().await?;
    let root = world.phone.root.path().to_path_buf();
    let name = root.file_name().ok_or("no name")?.to_string_lossy();
    let aside = root.with_file_name(format!(".{name}.leaving"));
    store::start_over(&root)?;
    assert!(aside.join(P1).exists());
    world.phone.engine.open_space(&root);
    assert!(!aside.exists());
    world.sync().await?;
    assert_eq!(world.phone.read(P1)?, world.mac.read(P1)?);
    Ok(())
}
