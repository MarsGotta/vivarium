//! A part, or a work, she moved on one side and has open on the other: the move waits until she closes it, and meanwhile what she
//! writes in it, on either side, and its notes go on travelling. Nothing ends twice, however much she wrote before closing it.

use super::lossy::{
    P1, assert_quiet, assert_settled, left, one_left, part, paths, save, says, shown, swap,
};
use super::*;
use crate::writing::comments::{CommentAction, CommentRange};

const ARC: &str = "work/branches/arco/part-1.md";

fn move_file(side: &Side, from: &str, to: &str) -> Test {
    let to = side.path(to);
    fs::create_dir_all(to.parent().ok_or("no folder")?)?;
    Ok(fs::rename(side.path(from), to)?)
}

/// Another program writes a part anew.
fn write_anew(side: &Side, path: &str, paragraphs: &str) -> Test {
    Ok(fs::write(side.path(path), part(paragraphs))?)
}

fn body(side: &Side, path: &str) -> Result<String, Box<dyn Error>> {
    let text = side.text(path)?;
    Ok(vivarium_core::split(&text).body.trim().to_owned())
}

/// A note on the first words of a part, which stays open.
fn note(side: &Side, (work, branch): (&str, &str), n: usize) -> Test {
    let shown = side.engine.open_branch(work, branch)?;
    let range = CommentRange {
        block_id: shown.blocks.first().ok_or("no paragraph")?.id().to_owned(),
        start: 0,
        end: 3,
    };
    let action = CommentAction::Note {
        id: format!("00000000-0000-4000-8000-{n:012x}"),
        ranges: vec![range],
        text: format!("Nota {n}"),
    };
    side.engine
        .comment_action(work, branch, &shown.revision, action)?;
    Ok(())
}

fn notes(side: &Side, path: &str) -> Result<usize, Box<dyn Error>> {
    Ok(side.engine.part_notes(path)?.len())
}

/// She has the first part open on the Mac, and moves it to an arc on the phone.
async fn moved_while_open() -> Result<World, Box<dyn Error>> {
    let world = world_synced().await?;
    world.mac.engine.open_branch("work", PART)?;
    move_file(&world.phone, P1, ARC)?;
    world.sync().await?;
    assert_eq!(left(&world)?, [one_left(ARC, "open", true)]);
    assert!(world.mac.path(P1).exists() && !world.mac.path(ARC).exists());
    assert!(world.phone.path(ARC).exists() && !world.phone.path(P1).exists());
    Ok(world)
}

/// The first part is at its new place on both sides, once, and nothing waits.
async fn assert_ends_at(world: &World, to: &str) -> Test {
    world.sync().await?;
    for side in [&world.phone, &world.mac] {
        let there = paths(side)?;
        let parts = there.iter().filter(|path| path.contains("/branches/"));
        assert_eq!(parts.collect::<Vec<_>>(), [to]);
    }
    assert_eq!(in_the_history(world)?, to);
    assert_rests(world).await
}

async fn assert_rests(world: &World) -> Test {
    assert_settled(world)?;
    assert_quiet(world).await
}

#[tokio::test(flavor = "multi_thread")]
async fn while_a_move_waits_what_each_side_writes_goes_to_the_other() -> Test {
    let world = moved_while_open().await?;
    save(&world.mac, 2, "Tercera, del Mac.")?;
    swap_at(&world.phone, ARC, "Primera frase", "Del teléfono")?;
    note(&world.mac, ("work", PART), 1)?;
    note(&world.phone, ("work", "branches/arco/part-1.md"), 2)?;
    world.sync().await?;
    let both = "Del teléfono, con tilde: así.\n\nSegunda frase, la del medio.\n\nTercera, del Mac.";
    assert_each_holds(&world, (ARC, P1), (both, 2))?;
    assert_only_the_move_waits(&world).await?;
    closes_and_ends_at(&world, ARC).await?;
    assert_each_holds(&world, (ARC, ARC), (both, 2))
}

async fn closes_and_ends_at(world: &World, to: &str) -> Test {
    world.mac.engine.close_work();
    assert_ends_at(world, to).await
}

/// The part says `both` and has so many notes at the place each side has it, the phone's first.
fn assert_each_holds(
    world: &World,
    (hers, macs): (&str, &str),
    (both, many): (&str, usize),
) -> Test {
    for (side, path) in [(&world.phone, hers), (&world.mac, macs)] {
        assert_eq!(body(side, path)?, both);
        assert_eq!(notes(side, path)?, many, "{path}");
    }
    Ok(())
}

/// The move is said, nothing else is, and nothing more goes while nobody writes.
async fn assert_only_the_move_waits(world: &World) -> Test {
    assert_eq!(left(world)?, [one_left(ARC, "open", true)]);
    let state = world.phone.engine.sync_state()?;
    assert_eq!((state.files, state.conflicts.len()), (0, 0));
    let report = world.sync().await?;
    assert_eq!((report.taken, report.received, report.notes), (0, 0, 0));
    Ok(())
}

fn swap_at(side: &Side, path: &str, from: &str, to: &str) -> Test {
    let text = side.text(path)?;
    assert!(text.contains(from), "{from:?} not in {text}");
    Ok(fs::write(side.path(path), text.replace(from, to))?)
}

/// She writes both texts almost anew before she closes the part: nothing in them says they are one, and they still are.
#[tokio::test(flavor = "multi_thread")]
async fn a_part_written_anew_on_both_sides_before_it_is_closed_ends_once() -> Test {
    for (synced_first, reopened) in [(false, false), (true, false), (false, true)] {
        let world = moved_while_open().await?;
        written_anew(&world).await?;
        if synced_first {
            world.sync().await?;
        }
        world.mac.engine.close_work();
        if reopened {
            // The Mac moved it when she closed it, and she goes on writing there.
            world
                .mac
                .engine
                .open_branch("work", &ARC["work/".len()..])?;
        }
        assert_ends_at(&world, ARC).await?;
        let both = "La farera duerme.\n\nDos nuevo.\n\nEl puerto arde.\n\nY llueve.";
        assert_eq!(body(&world.mac, ARC)?, both);
    }
    Ok(())
}

async fn written_anew(world: &World) -> Test {
    write_anew(&world.phone, ARC, "Uno nuevo.\n\nDos nuevo.\n\nOtra cosa.")?;
    world.sync().await?;
    let (hers, macs) = (
        "La farera duerme.\n\nDos nuevo.\n\nOtra cosa.",
        "Uno nuevo.\n\nDos nuevo.\n\nEl puerto arde.\n\nY llueve.",
    );
    write_anew(&world.phone, ARC, hers)?;
    write_anew(&world.mac, P1, macs)
}

/// What the versions of the Mac have in the branches of the work.
fn in_the_history(world: &World) -> Result<String, Box<dyn Error>> {
    let args = ["ls-tree", "-r", "--name-only", "HEAD:work/branches"];
    Ok(format!(
        "work/branches/{}",
        git(world.mac.root.path(), &args)?
    ))
}

/// Without waiting for the next sync: a part that no version has at its place would be taken for another program's doing.
#[tokio::test(flavor = "multi_thread")]
async fn a_part_the_mac_moves_when_she_closes_it_is_in_a_version_at_its_new_place() -> Test {
    let world = moved_while_open().await?;
    assert_eq!(in_the_history(&world)?, P1);
    save(&world.mac, 2, "Tercera, del Mac.")?;

    world.mac.engine.close_work();

    assert_eq!(in_the_history(&world)?, ARC);
    let said = git(world.mac.root.path(), &["show", &format!("HEAD:{ARC}")])?;
    assert_eq!(said, world.mac.text(ARC)?.trim());
    assert_ends_at(&world, ARC).await
}

/// Quitting closes it: when Vivarium opens again with the part she had, it is at its new place.
#[tokio::test(flavor = "multi_thread")]
async fn quitting_vivarium_moves_what_waited() -> Test {
    let mut world = moved_while_open().await?;
    world.mac.engine.shutdown();
    assert!(!world.mac.path(P1).exists());
    start_again(&mut world.mac, false)?;
    let hub = world._folder.path().join("again");
    fs::create_dir_all(&hub)?;
    world
        .mac
        .engine
        .open_branch("work", "branches/arco/part-1.md")?;
    world.hub = open_hub(&hub, Arc::new(world.mac.engine.clone()))?;
    (world.me, world.target) = pair_phone(&world.hub).await?;
    assert_ends_at(&world, ARC).await
}

/// Both changed one passage while the move waits: the sheet shows it at the place the phone has it, and her choice is on both.
#[tokio::test(flavor = "multi_thread")]
async fn a_passage_both_changed_while_the_move_waits_is_settled_at_its_new_place() -> Test {
    passage_settled(SyncChoice::Mine, "la del teléfono.").await?;
    passage_settled(SyncChoice::Mac, "la del Mac.").await
}

async fn passage_settled(choice: SyncChoice, kept: &str) -> Test {
    let world = moved_while_open().await?;
    swap_at(&world.phone, ARC, "la del final.", "la del teléfono.")?;
    swap(&world.mac, "la del final.", "la del Mac.")?;
    world.sync().await?;
    world.choose(ARC, choice)?;
    world.sync().await?;
    assert!(shown(&world)?.is_empty());
    says(&world.mac, P1, &[kept])?;
    says(&world.phone, ARC, &[kept])?;
    closes_and_ends_at(&world, ARC).await
}

/// The same for a whole work whose folder she renamed on the phone, with a part of it moved too.
#[tokio::test(flavor = "multi_thread")]
async fn a_work_renamed_on_the_phone_and_open_on_the_mac_goes_on_travelling() -> Test {
    let world = renamed_while_open().await?;
    assert!(left(&world)?.contains(&one_left("mareas", "open", true)));
    each_writes_in_it(&world).await?;
    let both =
        "Del teléfono, con tilde: así.\n\nSegunda frase, la del medio.\n\nTercera frase, del Mac.";
    assert_each_holds(&world, (RENAMED, P1), (both, 1))?;
    says(&world.phone, "mareas/branches/dos.md", &["Con otro final."])?;
    assert_each_holds(&world, LAST, ("Una tercera.", 0))?;
    world.mac.engine.close_work();
    assert!(!world.mac.path("work").exists());
    assert_each_holds(&world, (RENAMED, RENAMED), (both, 1))?;
    world.sync().await?;
    recorded_where_it_went(&world)?;
    assert_rests(&world).await
}

/// The last version of the Mac has the work where she moved it, and nothing of it where it was.
fn recorded_where_it_went(world: &World) -> Test {
    let all = ["ls-tree", "-r", "--name-only", "HEAD"];
    let recorded = git(world.mac.root.path(), &all)?;
    assert!(recorded.contains(RENAMED) && !recorded.contains("work/branches"));
    Ok(())
}

/// Each writes in it where that side has it, and they sync.
async fn each_writes_in_it(world: &World) -> Test {
    swap(&world.mac, "la del final.", "del Mac.")?;
    swap_at(&world.mac, TWO, "Con su final.", "Con otro final.")?;
    swap_at(&world.phone, RENAMED, "Primera frase", "Del teléfono")?;
    write_anew(&world.phone, LAST.0, "Una tercera.")?;
    world.sync().await?;
    Ok(())
}

const TWO: &str = "work/branches/dos.md";
/// A part she makes on the phone while the work waits for its new name, where each side has it.
const LAST: (&str, &str) = ("mareas/branches/tres.md", "work/branches/tres.md");
const RENAMED: &str = "mareas/branches/arco/part-1.md";

/// She has the work open on the Mac, and on the phone she moves its first part and gives its folder another name.
async fn renamed_while_open() -> Result<World, Box<dyn Error>> {
    let world = world_synced().await?;
    write_anew(&world.mac, TWO, "Otra parte.\n\nCon su final.")?;
    note(&world.mac, ("work", PART), 1)?;
    world.sync().await?;
    world.mac.engine.open_branch("work", PART)?;
    move_file(&world.phone, P1, ARC)?;
    fs::rename(world.phone.path("work"), world.phone.path("mareas"))?;
    world.sync().await?;
    assert!(world.mac.path(P1).exists() && world.phone.path(RENAMED).exists());
    Ok(world)
}

/// She takes the part back to where it was before the Mac could move it: there is nothing to do.
#[tokio::test(flavor = "multi_thread")]
async fn a_part_she_takes_back_before_the_mac_moves_it_stays() -> Test {
    let world = moved_while_open().await?;
    fs::rename(world.phone.path(ARC), world.phone.path(P1))?;
    swap(&world.phone, "la del final.", "del teléfono.")?;
    world.sync().await?;
    assert_eq!(left(&world)?, []);
    world.mac.engine.close_work();
    assert_ends_at(&world, P1).await?;
    assert!(world.mac.text(P1)?.contains("del teléfono."));
    Ok(())
}

/// The phone is the side that waits: she types there in a part the Mac moved.
#[tokio::test(flavor = "multi_thread")]
async fn a_part_the_mac_moved_while_she_types_on_the_phone_ends_once() -> Test {
    let world = world_synced().await?;
    world.phone.engine.open_branch("work", PART)?;
    world.phone.engine.still_typing();
    move_file(&world.mac, P1, ARC)?;
    world.sync().await?;
    assert_eq!(left(&world)?, [one_left(P1, "typing", false)]);
    almost_anew_on_both(&world).await?;
    world.phone.engine.close_work();
    assert_ends_at(&world, ARC).await?;
    let both = "Nadie sube.\n\nEl puerto arde.\n\nY llueve.";
    assert_eq!(body(&world.phone, ARC)?, both);
    Ok(())
}

/// Both sides rewrite her part while the phone still counts her as typing, whatever the sync before this one took: the engine
/// stops counting after half a minute of the real clock, and would move the part before she had written at its old place.
async fn almost_anew_on_both(world: &World) -> Test {
    let second = "Segunda frase, la del medio.";
    write_anew(&world.phone, P1, &format!("La farera duerme.\n\n{second}"))?;
    world.phone.engine.still_typing();
    world.sync().await?;
    let macs = "La farera duerme.\n\nEl puerto arde.\n\nY llueve.";
    write_anew(&world.mac, ARC, macs)?;
    write_anew(&world.phone, P1, &format!("Nadie sube.\n\n{second}"))
}

/// A sync cut at any call, or an app closed before any of its writes, while a move waits.
#[test]
fn a_move_that_waits_survives_a_cut_at_any_call() -> Test {
    super::lossy::at_each(0..8_usize, |nth| async move {
        let (world, host) = super::lossy::lossy().await?;
        world.mac.engine.open_branch("work", PART)?;
        move_file(&world.phone, P1, ARC)?;
        swap(&world.mac, "la del final.", "del Mac.")?;
        for after in [false, true] {
            host.plans(super::lossy::Plan {
                cut: Some((|_| true, nth, after)),
                ..Default::default()
            });
            let _ = world.sync().await;
            host.plans(super::lossy::Plan::default());
        }
        swap_at(&world.phone, ARC, "Primera frase", "Del teléfono")?;
        world.sync().await?;
        world.mac.engine.close_work();
        assert_ends_at(&world, ARC).await?;
        let both = "Del teléfono, con tilde: así.\n\nSegunda frase, la del medio.\n\nTercera frase, del Mac.";
        assert_eq!(body(&world.mac, ARC)?, both);
        Ok(())
    })
}
