//! The Mac's history of what comes from a phone: nothing is written while git cannot record it, and every version arrives with its
//! name.

use super::lossy::{P1, Plan, assert_quiet, assert_settled, at_each, lossy, part, says, swap};
use super::*;

const P2: &str = "work/branches/part-2.md";

/// What keeps the Mac's git from recording: a merge of hers half done, or another git at work.
fn busy(world: &World) -> Result<[(PathBuf, String); 2], Box<dyn Error>> {
    let head = git(world.mac.root.path(), &["rev-parse", "HEAD"])?;
    Ok([
        (world.mac.path(".git/MERGE_HEAD"), format!("{head}\n")),
        (world.mac.path(".git/index.lock"), String::new()),
    ])
}

#[tokio::test(flavor = "multi_thread")]
async fn while_git_is_busy_the_mac_writes_nothing_and_the_phone_keeps_its_versions() -> Test {
    let world = world_synced().await?;
    let mine = edit_and_name_in_phone(&world)?;
    for (file, what) in busy(&world)? {
        assert_refused_as_busy(&world, (&file, &what)).await?;
    }
    world.sync().await?;
    assert_eq!(world.mac.read(P1)?, mine);
    let (lines, log) = listed_versions(&world)?;
    assert!(
        lines.iter().any(|l| l.ends_with("Antes de la fiesta")),
        "{log}"
    );
    assert_quiet(&world).await
}

/// While another git holds `file`, a sync changes nothing on the Mac and every version of the phone still waits to be sent.
async fn assert_refused_as_busy(world: &World, (file, what): (&Path, &str)) -> Test {
    let unsent = world.phone.engine.sync_state()?.snapshots;
    let before = tree(world.mac.root.path())?;
    let held = held_open(file, what)?;
    let refused = world.sync().await;
    assert!(
        matches!(&refused, Err(SyncError::Refused(reason)) if reason == "busy"),
        "{refused:?}"
    );
    assert_eq!(tree(world.mac.root.path())?, before);
    assert_eq!(world.phone.engine.sync_state()?.snapshots, unsent);
    drop(held);
    Ok(fs::remove_file(file)?)
}

/// A file as another git that is working holds it: open and locked.
fn held_open(path: &Path, what: &str) -> Result<fs::File, Box<dyn Error>> {
    fs::write(path, what)?;
    let file = fs::File::open(path)?;
    file.lock()?;
    Ok(file)
}

/// The files the Mac's history has now.
fn named(world: &World) -> Result<String, Box<dyn Error>> {
    git(
        world.mac.root.path(),
        &["ls-tree", "-r", "--name-only", "HEAD"],
    )
}

/// She makes a part on the Mac and keeps a version of it.
fn new_part_with_a_version(world: &World, part: &str) -> Test {
    let text = world.mac.read(P1)?;
    fs::write(world.mac.path(&format!("work/{part}")), text)?;
    let mac = &world.mac.engine;
    mac.open_branch("work", part)?;
    mac.save_named_version("work", part, "La primera")?;
    mac.close_work();
    Ok(())
}

/// A part whose name she wrote in another case between two syncs, after a version of it: the history has it by one name.
#[tokio::test(flavor = "multi_thread")]
async fn the_history_does_not_keep_two_names_of_a_part_that_differ_in_case() -> Test {
    let world = world_synced().await?;
    let [was, now] = ["work/branches/nueva.md", "work/branches/Nueva.md"];
    new_part_with_a_version(&world, "branches/nueva.md")?;
    assert!(named(&world)?.contains(was));
    fs::rename(world.mac.path(was), world.mac.path(now))?;
    world.sync().await?;
    let named = named(&world)?;
    assert!(named.contains(now) && !named.contains(was), "{named}");
    assert_quiet(&world).await
}

#[tokio::test(flavor = "multi_thread")]
async fn a_text_refused_while_git_was_busy_joins_later_with_what_the_mac_wrote_since() -> Test {
    let world = world_synced().await?;
    world.type_in_phone(0, "Primera, del móvil.")?;
    let [_, (lock, what)] = busy(&world)?;
    assert_refused_as_busy(&world, (&lock, &what)).await?;
    world.type_in_phone(0, "Primera, del móvil, otra vez.")?;
    swap(&world.mac, "la del final.", "del Mac.")?;
    assert_eq!(world.sync().await?.conflicts, 0);
    assert_settled(&world)?;
    says(&world.mac, P1, &["otra vez.", "Tercera frase, del Mac."])?;
    assert_quiet(&world).await
}

/// What the sync writes under the open part came from her own Mac, through Vivarium: no version says another program did it.
#[tokio::test(flavor = "multi_thread")]
async fn a_text_the_sync_brought_is_not_listed_as_changed_outside_vivarium() -> Test {
    let world = world_synced().await?;
    world.phone.engine.open_branch("work", PART)?;
    super::lossy::save(&world.mac, 2, "Tercera, escrita en el Mac con Vivarium.")?;
    world.sync().await?;
    // The watcher looks every two seconds.
    let until = std::time::Instant::now() + Duration::from_secs(5);
    while std::time::Instant::now() < until {
        no_version_of_the_phone_says(&world, "fuera de Vivarium")?;
        tokio::time::sleep(Duration::from_millis(100)).await;
    }
    world.sync().await?;
    let log = git(world.mac.root.path(), &["log", "--format=%s"])?;
    assert!(!log.contains("fuera de Vivarium"), "{log}");
    Ok(())
}

fn no_version_of_the_phone_says(world: &World, words: &str) -> Test {
    let kept = world.phone.path(".vivarium/phone/versions");
    for version in fs::read_dir(&kept).into_iter().flatten() {
        let said = fs::read_to_string(version?.path().join("manifest.json"))?;
        assert!(!said.contains(words), "{said}");
    }
    Ok(())
}

#[tokio::test(flavor = "multi_thread")]
async fn crlf_and_a_text_without_a_final_line_end_join_and_stay_as_they_were() -> Test {
    let world = world_synced().await?;
    let path = "work/branches/crlf.md";
    let crlf = "---\r\ntype: Branch\r\n---\r\n\r\nUno.\r\n\r\nDos.\r\n\r\nTres sin salto final";
    let phone = |text: &str| text.replace("Uno.", "Uno del móvil.");
    let mac = |text: &str| text.replace("final", "final, del Mac");
    fs::write(world.mac.path(path), crlf)?;
    world.sync().await?;
    fs::write(world.phone.path(path), phone(crlf))?;
    fs::write(world.mac.path(path), mac(crlf))?;
    assert_eq!(world.sync().await?.conflicts, 0);
    assert_eq!(world.mac.text(path)?, mac(&phone(crlf)));
    assert_quiet(&world).await
}

/// What the Mac's history does not hold as the Mac has it.
fn not_in_the_history(world: &World) -> Result<Vec<String>, Box<dyn Error>> {
    let args = ["status", "--porcelain", "--untracked-files=all"];
    let status = git(world.mac.root.path(), &args)?;
    let shown = status.lines().filter(|line| !line.contains(".vivarium/"));
    Ok(shown.map(str::to_owned).collect())
}

/// The same correction in both places, and a sync.
async fn both_corrected_alike() -> Result<World, Box<dyn Error>> {
    let world = world_synced().await?;
    for side in [&world.phone, &world.mac] {
        swap(side, "la del final.", "la misma en los dos.")?;
    }
    world.sync().await?;
    assert_settled(&world)?;
    Ok(world)
}

/// The two start from it from then on, so it has to be where the next sync looks for it.
#[tokio::test(flavor = "multi_thread")]
async fn a_change_both_sides_made_alike_goes_into_the_history() -> Test {
    let world = both_corrected_alike().await?;
    assert_eq!(not_in_the_history(&world)?, [""; 0]);
    assert_quiet(&world).await
}

#[tokio::test(flavor = "multi_thread")]
async fn what_each_writes_after_a_change_both_made_alike_joins() -> Test {
    let world = both_corrected_alike().await?;
    swap(&world.mac, "la misma en los dos.", "del Mac.")?;
    swap(&world.phone, "con tilde: así.", "del móvil.")?;
    world.sync().await?;
    assert_settled(&world)?;
    says(&world.mac, P1, &["del móvil.", "Tercera frase, del Mac."])
}

/// The phone gave the work another name and took a part out while she wrote in it on the Mac, and the connection dropped anywhere: the
/// Mac gives the folder its new name once she closes the work, and the history has nothing left by the old one.
#[test]
fn a_part_that_stayed_is_not_in_the_history_by_the_works_old_name_after_a_cut() -> Test {
    let points = (0..16).flat_map(|call| [(call, false), (call, true)]);
    at_each(points, |(call, after)| async move {
        let (world, host) = lossy().await?;
        fs::write(world.mac.path(P2), part("Otra."))?;
        world.sync().await?;
        fs::rename(world.phone.path("work"), world.phone.path("obra"))?;
        fs::remove_file(world.phone.path("obra/branches/part-1.md"))?;
        swap(&world.mac, "la del final.", "del Mac.")?;
        world.mac.engine.open_branch("work", "branches/part-2.md")?;
        host.plans(Plan {
            cut: Some((|_| true, call, after)),
            ..Plan::default()
        });
        drop(world.sync().await);
        host.plans(Plan::default());
        world.mac.engine.close_work();
        world.sync().await?;
        assert_eq!(not_in_the_history(&world)?, [""; 0]);
        says(&world.phone, "obra/branches/part-1.md", &["del Mac."])
    })
}
