//! A part or a work that changed place or name on one side: it ends once, at its new place, with what each side wrote in it and its
//! notes. When it is not clear which one it is, everything stays and she is told.

use super::lossy::{
    P1, assert_quiet, assert_settled, left, one_left, part, paths, save, says, shown, sides, swap,
};
use super::*;
use crate::comments::{CommentAction, CommentRange};

const ARC: &str = "work/branches/arco/part-1.md";
const A: &str = "00000000-0000-4000-8000-00000000000a";
const B: &str = "00000000-0000-4000-8000-00000000000b";

fn move_file(side: &Side, from: &str, to: &str) -> Test {
    let to = side.path(to);
    fs::create_dir_all(to.parent().ok_or("no folder")?)?;
    Ok(fs::rename(side.path(from), to)?)
}

/// A note on the first words of a part, written in the review and left there.
fn note_in(side: &Side, branch: &str, id: &str, text: &str) -> Test {
    let shown = side.engine.open_branch("work", branch)?;
    let block = shown.blocks.first().ok_or("no paragraph")?.id().to_owned();
    let range = CommentRange {
        block_id: block,
        start: 0,
        end: 3,
    };
    let action = CommentAction::Note {
        id: id.to_owned(),
        ranges: vec![range],
        text: text.to_owned(),
    };
    let (day, now) = ("2026-12-21", "2026-12-21T10:00:00Z");
    side.engine
        .comment_action("work", branch, &shown.revision, action, day, now)?;
    side.engine.close_work();
    Ok(())
}

fn note(side: &Side, id: &str, text: &str) -> Test {
    note_in(side, PART, id, text)
}

/// The notes of a part on both sides.
fn notes(world: &World, path: &str) -> Result<[Vec<String>; 2], Box<dyn Error>> {
    let of = |side: &Side| -> Result<Vec<String>, Box<dyn Error>> {
        let notes = side.engine.part_notes(path)?;
        Ok(notes
            .into_iter()
            .map(|note| note.comment.rationale)
            .collect())
    };
    Ok([of(&world.phone)?, of(&world.mac)?])
}

/// Both sides have the same two notes of a part.
fn assert_both_notes(world: &World, path: &str) -> Test {
    let both = notes(world, path)?;
    assert_eq!((both[0].len(), &both[0]), (2, &both[1]));
    Ok(())
}

/// The first part is at its new place on both sides, once, and nothing waits.
async fn assert_moved(world: &World, to: &str) -> Test {
    world.sync().await?;
    for side in [&world.phone, &world.mac] {
        let there = paths(side)?;
        assert!(there.contains(&to.to_owned()), "{there:?}");
        assert!(!there.contains(&P1.to_owned()), "{there:?}");
    }
    assert!(shown(world)?.is_empty() && left(world)?.is_empty());
    assert_quiet(world).await
}

#[tokio::test(flavor = "multi_thread")]
async fn a_part_moved_on_the_phone_and_edited_on_the_mac_ends_once_with_the_edit_and_its_notes()
-> Test {
    let world = world_synced().await?;
    note(&world.mac, A, "No olvidar la marea.")?;
    note(&world.phone, B, "Ni el faro.")?;
    move_file(&world.phone, P1, ARC)?;
    swap(&world.mac, "la del final.", "del Mac.")?;
    assert_moved(&world, ARC).await?;
    assert!(world.phone.text(ARC)?.contains("Tercera frase, del Mac."));
    assert_both_notes(&world, ARC)?;
    Ok(())
}

#[tokio::test(flavor = "multi_thread")]
async fn a_part_moved_on_the_mac_and_edited_on_the_phone_ends_once_with_the_edit() -> Test {
    let world = world_synced().await?;
    move_file(&world.mac, P1, ARC)?;
    world.type_in_phone(0, "Primera, del móvil.")?;
    world.phone.engine.close_work();
    assert_moved(&world, ARC).await?;
    assert!(world.mac.text(ARC)?.contains("Primera, del móvil."));
    Ok(())
}

#[tokio::test(flavor = "multi_thread")]
async fn a_part_moved_and_edited_on_the_same_side_is_found_by_its_text() -> Test {
    let world = world_synced().await?;
    swap(&world.phone, "la del final.", "la del móvil.")?;
    move_file(&world.phone, P1, ARC)?;
    swap(&world.mac, "con tilde: así.", "del Mac.")?;
    assert_moved(&world, ARC).await?;
    let text = world.mac.text(ARC)?;
    assert!(text.contains("la del móvil.") && text.contains("Primera frase, del Mac."));
    Ok(())
}

#[tokio::test(flavor = "multi_thread")]
async fn the_notes_of_a_part_go_with_it_from_either_side() -> Test {
    for phone_moves in [true, false] {
        let world = world_synced().await?;
        note(&world.mac, A, "No olvidar la marea.")?;
        world.sync().await?;
        let (mover, other) = sides(&world, phone_moves);
        move_file(mover, P1, ARC)?;
        note(other, B, "Ni el faro.")?;
        assert_moved(&world, ARC).await?;
        assert_both_notes(&world, ARC)?;
        assert!(notes(&world, P1)?.iter().all(Vec::is_empty));
    }
    Ok(())
}

/// The Mac took to another place a part the phone took out: it stays, there, and so do its notes.
#[tokio::test(flavor = "multi_thread")]
async fn a_part_one_side_took_out_and_the_other_moved_comes_back_with_its_notes() -> Test {
    for (phone_moves, to) in [
        (false, ARC),
        (true, ARC),
        (false, "work/branches/Part-1.md"),
        (true, "work/branches/Part-1.md"),
    ] {
        let world = world_synced().await?;
        let (mover, other) = sides(&world, phone_moves);
        fs::remove_file(other.path(P1))?;
        note(mover, A, "No olvidar la marea.")?;
        move_file(mover, P1, to)?;
        world.sync().await?;
        assert_quiet(&world).await?;
        both_say(&world, to, "Primera frase")?;
        let kept = vec!["No olvidar la marea.".to_owned()];
        assert_eq!(
            notes(&world, to)?,
            [kept.clone(), kept],
            "{to} {phone_moves}"
        );
    }
    Ok(())
}

/// She takes the first part out in Vivarium on one side, and writes in it, and a note, on the other.
async fn taken_out_and_written_in(phone_writes: bool) -> Result<World, Box<dyn Error>> {
    let world = world_synced().await?;
    note(&world.mac, A, "No olvidar la marea.")?;
    world.sync().await?;
    let (writer, other) = sides(&world, phone_writes);
    other.engine.delete_branch("work", PART)?;
    note(writer, B, "Ni el faro.")?;
    swap(writer, "la del final.", "la del faro.")?;
    Ok(world)
}

#[tokio::test(flavor = "multi_thread")]
async fn a_part_taken_out_on_one_side_and_written_in_on_the_other_comes_back_with_its_notes() -> Test
{
    for phone_writes in [true, false] {
        let world = taken_out_and_written_in(phone_writes).await?;
        world.sync().await?;
        assert_quiet(&world).await?;
        both_say(&world, P1, "la del faro.")?;
        assert_both_notes(&world, P1)?;
    }
    Ok(())
}

#[tokio::test(flavor = "multi_thread")]
async fn a_text_that_waits_for_her_still_waits_when_its_part_moves() -> Test {
    let world = world_synced().await?;
    world.type_in_phone(1, "Segunda, del móvil.")?;
    world.phone.engine.close_work();
    swap(&world.mac, "la del medio.", "del Mac.")?;
    assert_eq!(world.sync().await?.conflicts, 1);
    move_file(&world.mac, P1, ARC)?;
    assert_eq!(world.sync().await?.conflicts, 1);
    assert_eq!(shown(&world)?.len(), 1);
    world.choose(ARC, SyncChoice::Mine)?;
    assert_moved(&world, ARC).await?;
    says(&world.mac, ARC, &["Segunda, del móvil."])
}

#[tokio::test(flavor = "multi_thread")]
async fn a_part_each_side_moved_to_another_place_ends_where_the_mac_has_it() -> Test {
    let world = world_synced().await?;
    move_file(&world.phone, P1, ARC)?;
    let macs = "work/branches/final/part-1.md";
    move_file(&world.mac, P1, macs)?;
    swap_at(&world.phone, ARC, "con tilde: así.", "del móvil.")?;
    assert_moved(&world, macs).await?;
    assert!(!paths(&world.mac)?.contains(&ARC.to_owned()));
    assert!(world.mac.text(macs)?.contains("Primera frase, del móvil."));
    Ok(())
}

fn swap_at(side: &Side, path: &str, from: &str, to: &str) -> Test {
    Ok(fs::write(
        side.path(path),
        side.text(path)?.replace(from, to),
    )?)
}

#[tokio::test(flavor = "multi_thread")]
async fn when_two_could_be_the_part_that_moved_all_stay_and_she_is_told() -> Test {
    let world = world_synced().await?;
    let copies = two_copies_in_its_place(&world.phone)?;
    swap(&world.mac, "la del final.", "del Mac.")?;
    for _ in 0..2 {
        assert_eq!(world.sync().await?.conflicts, 0);
        let words = ["del Mac.", "la del final.", "la del final."];
        for (path, words) in [P1, copies[0], copies[1]].into_iter().zip(words) {
            both_say(&world, path, words)?;
        }
        assert_eq!(left(&world)?, [one_left(P1, "twice", false)]);
    }
    // Once she takes out the one that is too many, there is nothing to say.
    fs::remove_file(world.phone.path(P1))?;
    assert_taken_out(&world, P1).await
}

async fn assert_taken_out(world: &World, path: &str) -> Test {
    world.sync().await?;
    assert!(!world.mac.path(path).exists());
    assert_settled(world)
}

fn both_say(world: &World, path: &str, words: &str) -> Test {
    says(&world.phone, path, &[words])?;
    says(&world.mac, path, &[words])
}

/// Another app makes two copies of the first part on a side, and takes it out.
fn two_copies_in_its_place(side: &Side) -> Result<[&'static str; 2], Box<dyn Error>> {
    let copies = ["work/branches/copia-a.md", "work/branches/copia-b.md"];
    fs::copy(side.path(P1), side.path(copies[0]))?;
    fs::rename(side.path(P1), side.path(copies[1]))?;
    Ok(copies)
}

/// The names of a folder as they are written.
fn names(side: &Side, folder: &str) -> Result<Vec<String>, Box<dyn Error>> {
    let mut names: Vec<String> = fs::read_dir(side.path(folder))?
        .map(|entry| Ok(entry?.file_name().to_string_lossy().into_owned()))
        .collect::<Result<_, std::io::Error>>()?;
    names.retain(|name| !name.starts_with('.'));
    names.sort_unstable();
    Ok(names)
}

/// Writes a file's name another way: away and back, as Files does it.
fn respell(side: &Side, from: &str, to: &str) -> Test {
    fs::rename(side.path(from), side.path("work/branches/x.md"))?;
    Ok(fs::rename(side.path("work/branches/x.md"), side.path(to))?)
}

/// A world with one more part, which both sides hold.
async fn world_with_part(path: &str, text: &str) -> Result<World, Box<dyn Error>> {
    let world = world_synced().await?;
    fs::write(world.mac.path(path), text)?;
    world.sync().await?;
    Ok(world)
}

/// A part whose name is in another case on one side is the same part: the other side writes its name so too, and nothing is removed.
const KEPT: &str = "La farera sube la escalera con la lámpara apagada.";
const MORE: &str = "Nora cuenta las barcas desde la ventana del mercado y ninguna trae noticias.";

/// The first part goes to its new place with one of its paragraphs, while the other side writes in it.
async fn moved_with_little_of_its_text(phone_moves: bool) -> Result<World, Box<dyn Error>> {
    let world = world_synced().await?;
    let (mover, other) = sides(&world, phone_moves);
    let old = format!("{KEPT}\n\nAbajo el mar rompe contra la puerta vieja del faro.\n");
    fs::write(mover.path(P1), &old)?;
    world.sync().await?;
    fs::write(other.path(P1), old.replace("puerta vieja", "puerta nueva"))?;
    move_file(mover, P1, ARC)?;
    fs::write(mover.path(ARC), format!("{MORE}\n\n{KEPT}\n\n{MORE}\n"))?;
    Ok(world)
}

/// A part that says little of what it did, at another place, is not taken for the one that is gone. What the other side wrote in that one
/// stays with it, and she is told that there are two.
#[tokio::test(flavor = "multi_thread")]
async fn a_part_moved_with_hardly_any_of_its_text_stays_beside_the_edited_one_and_she_is_told()
-> Test {
    for phone_moves in [true, false] {
        let world = moved_with_little_of_its_text(phone_moves).await?;
        for _ in 0..2 {
            assert_eq!(world.sync().await?.conflicts, 0);
            both_say(&world, P1, "puerta nueva")?;
            both_say(&world, ARC, MORE)?;
            assert_eq!(left(&world)?, [one_left(P1, "twice", false)]);
        }
    }
    Ok(())
}

#[tokio::test(flavor = "multi_thread")]
async fn a_name_written_in_another_case_goes_to_the_other_side_and_loses_nothing() -> Test {
    name_in_another_case(true).await?;
    name_in_another_case(false).await
}

async fn name_in_another_case(on_the_phone: bool) -> Test {
    let (one, other) = ("work/branches/Marea.md", "work/branches/marea.md");
    let text = part("El capítulo que no se puede perder.");
    let world = world_with_part(one, &text).await?;
    respell(sides(&world, on_the_phone).0, one, other)?;
    let report = world.sync().await?;
    assert_eq!((report.removed, report.conflicts), (0, 0));
    for side in [&world.phone, &world.mac] {
        assert_eq!(side.text(other)?, text);
        assert!(names(side, "work/branches")?.contains(&"marea.md".to_owned()));
    }
    assert_settled(&world)?;
    assert_quiet(&world).await
}

/// The texts of the phone's versions are lost, or damaged when `instead` says what is there now.
fn spoil_the_versions(phone: &Side, instead: Option<&str>) -> Test {
    for version in store::unsent(phone.root.path()) {
        let folder = phone.path(&format!(".vivarium/phone/versions/{}/files", version.id));
        for file in tree(&folder)?.into_keys() {
            fs::remove_file(folder.join(&file))?;
            instead.map_or(Ok(()), |text| fs::write(folder.join(&file), text))?;
        }
    }
    Ok(())
}

/// A version that lost one of its texts, or holds it damaged, travels without it: her text goes on reaching the Mac.
#[tokio::test(flavor = "multi_thread")]
async fn a_version_with_a_text_that_cannot_be_read_does_not_stop_the_sync() -> Test {
    for instead in [None, Some("Otra cosa.")] {
        let world = world_synced().await?;
        save(&world.phone, 0, "Primera, del móvil.")?;
        world.phone.engine.save_named_version("work", PART, "Una")?;
        spoil_the_versions(&world.phone, instead)?;
        save(&world.phone, 2, "Tercera, del móvil.")?;
        world.sync().await?;
        assert_both_paragraphs(&world).await?;
    }
    Ok(())
}

async fn assert_both_paragraphs(world: &World) -> Test {
    both_say(world, P1, "Primera, del móvil.")?;
    both_say(world, P1, "Tercera, del móvil.")?;
    assert_settled(world)?;
    assert_quiet(world).await
}

/// Each side wrote the name of the same part in another case: it ends with one name on both, the Mac's, with what each wrote in it.
#[tokio::test(flavor = "multi_thread")]
async fn a_name_each_side_wrote_in_another_case_ends_one_and_nothing_is_asked() -> Test {
    let first = "work/branches/Marea alta.md";
    let world = world_with_part(first, &part("Uno.\n\nDos.")).await?;
    let (hers, macs) = ("work/branches/marea Alta.md", "work/branches/MAREA ALTA.md");
    respell(&world.phone, first, hers)?;
    respell(&world.mac, first, macs)?;
    each_changes_a_paragraph(&world, hers, macs)?;
    world.sync().await?;
    assert_both_changed(&world, macs)?;
    for side in [&world.phone, &world.mac] {
        let named = names(side, "work/branches")?;
        assert!(named.contains(&"MAREA ALTA.md".to_owned()), "{named:?}");
    }
    assert_quiet(&world).await
}

/// Both sides have what each changed, and she is asked nothing.
fn assert_both_changed(world: &World, path: &str) -> Test {
    for side in [&world.phone, &world.mac] {
        assert_eq!(side.text(path)?, part(BOTH_CHANGED));
    }
    assert_settled(world)
}

/// What a part of two paragraphs says once each side changed one.
const BOTH_CHANGED: &str = "Uno, del teléfono.\n\nDos, del Mac.";

fn each_changes_a_paragraph(world: &World, hers: &str, macs: &str) -> Test {
    swap_at(&world.phone, hers, "Uno.", "Uno, del teléfono.")?;
    swap_at(&world.mac, macs, "Dos.", "Dos, del Mac.")
}

/// The disk of a Mac and of an iPhone takes a name for the same one whichever way its accents are written, and cannot change one for
/// the other: each side keeps its own, and the text, the notes and the versions go on finding the part.
#[tokio::test(flavor = "multi_thread")]
async fn a_name_whose_accents_each_side_writes_its_own_way_is_one_part() -> Test {
    accents_written_another_way(true).await?;
    accents_written_another_way(false).await
}

async fn accents_written_another_way(on_the_phone: bool) -> Test {
    let (one, other) = (
        "work/branches/cap\u{ed}tulo.md",
        "work/branches/capi\u{301}tulo.md",
    );
    let world = world_with_part(one, &part("Uno.\n\nDos.")).await?;
    let side = sides(&world, on_the_phone).0;
    respell(side, one, other)?;
    assert_quiet_but_for_names(&world).await?;
    each_changes_a_paragraph(&world, one, one)?;
    note_in(side, &other["work/".len()..], A, "No olvidar la marea.")?;
    world.sync().await?;
    assert_both_changed(&world, one)?;
    assert_the_note_is_on_both(&world, one)?;
    assert_the_history_has_two_parts(&world)?;
    assert_quiet_but_for_names(&world).await
}

fn assert_the_note_is_on_both(world: &World, path: &str) -> Test {
    let both = notes(world, path)?;
    assert_eq!(both, [["No olvidar la marea."], ["No olvidar la marea."]]);
    Ok(())
}

fn assert_the_history_has_two_parts(world: &World) -> Test {
    let args = ["ls-tree", "-r", "--name-only", "HEAD:work/branches"];
    let listed = git(world.mac.root.path(), &args)?;
    assert_eq!(listed.lines().count(), 2, "{listed}");
    Ok(())
}

/// Two parts made with the same name, whose accents each side wrote its own way, meet as one.
#[tokio::test(flavor = "multi_thread")]
async fn new_parts_with_one_name_and_accents_written_two_ways_meet_as_one() -> Test {
    let world = world_synced().await?;
    let hers = "work/branches/ep\u{ed}logo.md";
    let text = part("El mismo final.");
    fs::write(world.phone.path(hers), &text)?;
    fs::write(world.mac.path("work/branches/epi\u{301}logo.md"), &text)?;
    assert_quiet_but_for_names(&world).await?;
    swap_at(&world.phone, hers, "El mismo final.", "Otro final.")?;
    world.sync().await?;
    says(&world.mac, hers, &["Otro final."])?;
    assert_settled(&world)?;
    assert_quiet_but_for_names(&world).await
}

/// Nothing is written, asked or said, whatever way each side writes its names.
async fn assert_quiet_but_for_names(world: &World) -> Test {
    world.sync().await?;
    let report = world.sync().await?;
    let done = (report.taken, report.received, report.removed);
    assert_eq!((done, report.conflicts), ((0, 0, 0), 0));
    assert_eq!(world.phone.engine.sync_state()?.files, 0);
    assert_eq!(left(world)?, []);
    Ok(())
}

/// A picture renamed with other case is found by the text that names it on a disk that tells case apart, as an iPhone's does.
#[tokio::test(flavor = "multi_thread")]
async fn a_picture_whose_case_changed_has_on_both_sides_the_name_the_text_says() -> Test {
    let world = world_synced().await?;
    fs::rename(
        world.mac.path("work/media/cover.bin"),
        world.mac.path("work/media/Cover.bin"),
    )?;
    swap(&world.mac, "la del final.", "![](../media/Cover.bin)")?;
    world.sync().await?;
    assert!(world.phone.text(P1)?.contains("Cover.bin"));
    assert_eq!(names(&world.phone, "work/media")?, ["Cover.bin"]);
    assert_quiet(&world).await
}

/// A work whose folder one side renamed, while the other wrote in it.
#[tokio::test(flavor = "multi_thread")]
async fn a_works_folder_renamed_on_one_side_takes_that_name_on_the_other_with_everything_in_it()
-> Test {
    folder_renamed(true).await?;
    folder_renamed(false).await
}

async fn folder_renamed(on_the_phone: bool) -> Test {
    let world = world_synced().await?;
    note(&world.mac, A, "No olvidar la marea.")?;
    world.sync().await?;
    let (mover, other) = sides(&world, on_the_phone);
    other.engine.close_work();
    fs::rename(mover.path("work"), mover.path("mareas"))?;
    swap(other, "la del final.", "del otro lado.")?;
    world.sync().await?;
    let now = "mareas/branches/part-1.md";
    assert!(!other.path("work").exists());
    both_say(&world, now, "del otro lado.")?;
    assert_the_note_is_on_both(&world, now)?;
    assert_settled(&world)?;
    assert_quiet(&world).await
}

#[tokio::test(flavor = "multi_thread")]
async fn a_part_open_on_the_mac_is_not_moved_under_it_and_moves_once_she_leaves_it() -> Test {
    let world = world_synced().await?;
    save(&world.mac, 2, "Tercera, del Mac.")?;
    move_file(&world.phone, P1, ARC)?;
    world.sync().await?;
    assert_eq!(left(&world)?, [one_left(ARC, "open", true)]);
    assert!(world.mac.path(P1).exists() && world.phone.path(ARC).exists());
    world.mac.engine.close_work();
    assert_moved(&world, ARC).await?;
    assert!(world.phone.text(ARC)?.contains("Tercera, del Mac."));
    Ok(())
}

/// A folder where names that differ only by case are two, as on an iPhone. None when this disk has no such volume at hand.
fn tells_case_apart(folder: &Path) -> Result<bool, Box<dyn Error>> {
    fs::write(folder.join("Uno"), "")?;
    let two = !folder.join("uno").exists();
    fs::remove_file(folder.join("Uno"))?;
    Ok(two)
}

/// Two works whose folders differ only by case, which an iPhone's disk allows and the Mac's does not: they are never mixed, and she is
/// told which one does not travel. Where the disk does not tell case apart, `sync::listing` covers the rule.
#[tokio::test(flavor = "multi_thread")]
async fn two_works_that_differ_only_by_case_are_never_mixed() -> Test {
    let world = world_synced().await?;
    if !tells_case_apart(world.phone.root.path())? {
        return Ok(());
    }
    write_all(
        world.phone.root.path(),
        &[
            ("Work/index.md", INDEX.as_bytes().to_vec()),
            (
                "Work/branches/part-9.md",
                part("Texto de la otra obra.").into_bytes(),
            ),
        ],
    )?;
    for _ in 0..3 {
        world.sync().await?;
        assert!(!world.mac.path("work/branches/part-9.md").exists());
        assert!(world.phone.path("Work/branches/part-9.md").exists());
        assert_eq!(left(&world)?, [one_left("Work", "sameName", false)]);
    }
    Ok(())
}

/// She takes a part to another place with the Finder, or with Files, where its notes do not follow it, and writes a note in it there
/// before the two meet: the ones it had are still its notes.
#[tokio::test(flavor = "multi_thread")]
async fn a_note_written_after_another_app_moved_the_part_leaves_the_ones_it_had() -> Test {
    for phone_moves in [true, false] {
        let world = world_synced().await?;
        note(&world.mac, A, "No olvidar la marea.")?;
        world.sync().await?;
        let mover = sides(&world, phone_moves).0;
        move_file(mover, P1, ARC)?;
        note_in(mover, &ARC["work/".len()..], B, "Ni el faro.")?;
        assert_moved(&world, ARC).await?;
        assert_both_notes(&world, ARC)?;
        assert!(notes(&world, P1)?.iter().all(Vec::is_empty));
    }
    Ok(())
}

/// The phone took a part to another place while she had it open on the Mac, and before she closed it the Finder took it to a third one:
/// what waited to be moved is not there to move, and its notes are not taken from it.
#[tokio::test(flavor = "multi_thread")]
async fn a_part_each_side_moved_while_it_was_open_on_the_mac_keeps_its_notes() -> Test {
    let world = world_synced().await?;
    note(&world.mac, A, "No olvidar la marea.")?;
    world.mac.engine.open_branch("work", PART)?;
    let hers = "work/branches/del-movil.md";
    move_file(&world.phone, P1, hers)?;
    world.sync().await?;
    assert_eq!(left(&world)?.len(), 1);
    move_file(&world.mac, P1, ARC)?;
    world.mac.engine.close_work();
    assert_eq!(notes(&world, hers)?[1], [""; 0]);
    assert_moved(&world, ARC).await?;
    assert_the_note_is_on_both(&world, ARC)
}
