//! A sync that needs several rounds, each one a sync of its own: what she moved ends once whichever round its text goes in, and a
//! sync cut between two of them, or refused because the Mac has another space open by then, goes on without losing a word.

use super::lossy::{
    Lossy, P1, Plan, assert_quiet, assert_settled, at_each, left, lossy, one_left, part, paths,
    says, swap, syncs,
};
use super::*;

/// A recording: five of them are more than one round of a sync takes.
const TAKE: usize = 1024 * 1024 + 1;

fn recording(side: &Side, path: &str, mark: u8) -> Test {
    let file = side.path(path);
    fs::create_dir_all(file.parent().ok_or("no folder")?)?;
    let mut bytes = vec![0; TAKE];
    bytes[..16].fill(mark);
    Ok(fs::write(file, bytes)?)
}

fn move_file(side: &Side, from: &str, to: &str) -> Test {
    let to = side.path(to);
    fs::create_dir_all(to.parent().ok_or("no folder")?)?;
    Ok(fs::rename(side.path(from), to)?)
}

/// A world whose both sides hold a recording and a second part.
async fn with_a_recording() -> Result<(World, Arc<Lossy>), Box<dyn Error>> {
    let (world, host) = lossy().await?;
    recording(&world.phone, "work/media/toma-0.m4a", 9)?;
    let two = part("La segunda parte, tal como estaba.");
    fs::write(world.phone.path("work/branches/dos.md"), two)?;
    world.sync().await?;
    Ok((world, host))
}

/// More than one round: she moves a part and a recording, takes another part out, writes, and records four more takes.
fn a_day_on_the_phone(world: &World) -> Test {
    let phone = &world.phone;
    move_file(phone, P1, "work/branches/arco/part-1.md")?;
    move_file(phone, "work/media/toma-0.m4a", "work/media/tomas/cero.m4a")?;
    fs::remove_file(phone.path("work/branches/dos.md"))?;
    fs::write(
        phone.path("work/branches/tres.md"),
        part("La tercera, del teléfono."),
    )?;
    for n in 1..5_u8 {
        recording(phone, &format!("work/media/toma-{n}.m4a"), n)?;
    }
    swap(&world.mac, "la del final.", "del Mac.")
}

async fn assert_the_day_is_on_both(world: &World) -> Test {
    let expected = [
        "vivarium.yml",
        "work/branches/arco/part-1.md",
        "work/branches/tres.md",
        "work/index.md",
        "work/media/cover.bin",
        "work/media/toma-1.m4a",
        "work/media/toma-2.m4a",
        "work/media/toma-3.m4a",
        "work/media/toma-4.m4a",
        "work/media/tomas/cero.m4a",
    ];
    assert_eq!(paths(&world.mac)?, expected);
    assert_eq!(paths(&world.phone)?, expected);
    says(&world.mac, "work/branches/arco/part-1.md", &["del Mac."])?;
    assert_settled(world)?;
    assert_quiet(world).await
}

#[tokio::test(flavor = "multi_thread")]
async fn what_moved_ends_once_whichever_round_it_goes_in() -> Test {
    let (world, _host) = with_a_recording().await?;
    a_day_on_the_phone(&world)?;
    world.sync().await?;
    assert_the_day_is_on_both(&world).await
}

/// The folder of a work whose recordings alone need more than one round.
#[tokio::test(flavor = "multi_thread")]
async fn a_work_renamed_on_the_phone_with_more_than_a_round_in_it_ends_once() -> Test {
    let world = with_more_than_a_round().await?;
    fs::rename(world.phone.path("work"), world.phone.path("mareas"))?;
    swap(&world.mac, "la del final.", "del Mac.")?;
    world.sync().await?;
    assert_renamed(&world, "del Mac.")?;
    assert_settled(&world)?;
    assert_quiet(&world).await
}

/// The phone holds four recordings the Mac has not.
async fn with_more_than_a_round() -> Result<World, Box<dyn Error>> {
    let (world, _host) = with_a_recording().await?;
    for n in 1..5_u8 {
        recording(&world.phone, &format!("work/media/toma-{n}.m4a"), n)?;
    }
    Ok(world)
}

/// The work is under its new name on both sides, once, with every file and what the other side wrote.
fn assert_renamed(world: &World, words: &str) -> Test {
    for side in [&world.phone, &world.mac] {
        assert!(!side.path("work").exists());
        assert_eq!(paths(side)?.len(), 10);
        says(side, "mareas/branches/part-1.md", &[words])?;
    }
    Ok(())
}

/// The Mac renamed it meanwhile: the rounds after the first go to the new folder.
#[tokio::test(flavor = "multi_thread")]
async fn a_work_renamed_on_the_mac_takes_what_the_other_rounds_bring() -> Test {
    let world = with_more_than_a_round().await?;
    swap(&world.phone, "la del final.", "del teléfono.")?;
    fs::rename(world.mac.path("work"), world.mac.path("mareas"))?;
    world.sync().await?;
    assert_renamed(&world, "del teléfono.")?;
    assert_quiet(&world).await
}

/// How many times the phone says what it brings in that day: twice in each of its two rounds, before its files go and after.
const BEGINS: usize = 4;

#[test]
fn a_sync_cut_between_two_rounds_goes_on() -> Test {
    let points = (0..BEGINS).flat_map(|nth| [(nth, false), (nth, true)]);
    at_each(points, |(nth, after)| async move {
        let (world, host) = with_a_recording().await?;
        a_day_on_the_phone(&world)?;
        host.plans(Plan {
            cut: Some((syncs, nth, after)),
            ..Plan::default()
        });
        drop(world.sync().await);
        assert!(host.was_cut());
        host.plans(Plan::default());
        // She goes on writing before the next one.
        let new = "work/branches/tres.md";
        let text = world
            .phone
            .text(new)?
            .replace("La tercera", "La número tres");
        fs::write(world.phone.path(new), text)?;
        world.sync().await?;
        assert_eq!(world.mac.text(new)?, world.phone.text(new)?);
        assert_the_day_is_on_both(&world).await
    })
}

/// She opens another space on the Mac when some rounds have gone: nothing goes to it, and the rest waits for its own.
#[test]
fn a_mac_that_opens_another_space_between_two_rounds_gets_the_rest_when_it_is_back() -> Test {
    at_each(0..BEGINS, |nth| async move {
        let (world, host) = with_a_recording().await?;
        a_day_on_the_phone(&world)?;
        let other = tempfile::tempdir()?;
        write_all(other.path(), &[("vivarium.yml", SPACE.as_bytes().to_vec())])?;
        let before = tree(other.path())?;
        let (engine, to) = (world.mac.engine.clone(), other.path().to_path_buf());
        host.plans(Plan {
            at: Some((syncs, nth, Box::new(move || engine.open_space(&to)))),
            ..Plan::default()
        });
        let refused = world.sync().await;
        host.plans(Plan::default());
        assert!(
            matches!(&refused, Err(SyncError::Refused(reason)) if reason == "otherSpace"),
            "{refused:?}"
        );
        assert_eq!(tree(other.path())?, before);
        assert!(!other.path().join(".vivarium").exists());
        world.mac.engine.open_space(world.mac.root.path());
        world.sync().await?;
        assert_the_day_is_on_both(&world).await
    })
}

/// The first sync of a phone that met no Mac, cut before it heard which space it is.
#[test]
fn a_first_sync_cut_before_the_phone_hears_which_space_it_is_goes_on() -> Test {
    let points = (0..6_usize).flat_map(|nth| [(nth, false), (nth, true)]);
    at_each(points, |(nth, after)| async move {
        let (world, host) = super::lossy::not_met().await?;
        let mine = "cuaderno/branches/uno.md";
        let files = [
            ("cuaderno/index.md", INDEX.as_bytes().to_vec()),
            (mine, part("Lo que empecé en el tren.").into_bytes()),
        ];
        write_all(world.phone.root.path(), &files)?;
        host.plans(Plan {
            cut: Some((|_| true, nth, after)),
            ..Plan::default()
        });
        drop(world.sync().await);
        host.plans(Plan::default());
        swap_in(&world.phone, mine, "en el tren", "en el barco")?;
        world.sync().await?;
        assert!(world.mac.text(mine)?.contains("en el barco"));
        assert_eq!(paths(&world.phone)?.len(), 6);
        assert_settled(&world)?;
        assert_quiet(&world).await
    })
}

fn swap_in(side: &Side, path: &str, from: &str, to: &str) -> Test {
    let text = side.text(path)?;
    assert!(text.contains(from), "{from:?} not in {text}");
    Ok(fs::write(side.path(path), text.replace(from, to))?)
}

/// What stays on one side is said after a sync of several rounds as after one of one.
#[tokio::test(flavor = "multi_thread")]
async fn what_did_not_travel_in_the_first_round_is_still_said_after_the_last() -> Test {
    let (world, _host) = with_a_recording().await?;
    world.mac.engine.open_branch("work", PART)?;
    a_day_on_the_phone(&world)?;
    world.sync().await?;
    let arc = "work/branches/arco/part-1.md";
    assert_eq!(left(&world)?, [one_left(arc, "open", true)]);
    assert!(world.mac.path("work/media/toma-4.m4a").exists());
    world.mac.engine.close_work();
    world.sync().await?;
    assert_the_day_is_on_both(&world).await
}

#[tokio::test(flavor = "multi_thread")]
async fn what_the_author_made_of_a_work_reaches_the_phone() -> Test {
    let (world, _host) = lossy().await?;
    let own = [
        ("work/.vivarium/types.json", b"{\"types\":[]}".to_vec()),
        ("work/.vivarium/map-pins.json", b"{\"pins\":{}}".to_vec()),
        ("work/.vivarium/index.sqlite", b"a cache".to_vec()),
    ];
    write_all(world.mac.root.path(), &own)?;
    world.sync().await?;
    for (path, bytes) in &own[..2] {
        assert_eq!(&fs::read(world.phone.path(path))?, bytes, "{path}");
    }
    assert!(!world.phone.path("work/.vivarium/index.sqlite").exists());
    Ok(())
}
