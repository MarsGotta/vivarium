//! Her notes and what she decides on review cards, kept the same on the phone and its Mac, tried with the sync's own world: the Mac is
//! the engine behind the hub's listener, the phone another engine and the channel's client, both in this process.

use std::error::Error;
use std::sync::{Arc, Mutex};

use crate::base::error::EngineError;
use crate::base::locks::lock;
use crate::language::IgnoreEdit;
use crate::phone::api::rounds::{ConflictView, SyncState};
use crate::phone::api::tests::sync::lossy::{Happens, Plan, lossy, notes as notes_call};
use crate::phone::api::tests::sync::{Side, Test, World, git, world_synced};
use crate::phone::rounds::told::SyncChoice;
use crate::store::decisions::CommentReason;
use crate::text::payload::Block;
use crate::writing::comments::{CommentAction, CommentRange, CommentStatus};

const PART: &str = "branches/part-1.md";
const PATH: &str = "work/branches/part-1.md";
const A: &str = "00000000-0000-4000-8000-00000000000a";
const B: &str = "00000000-0000-4000-8000-00000000000b";
const C: &str = "00000000-0000-4000-8000-00000000000c";

/// Does on one side what the review's card does: a note on the part's first paragraph, or a decision on a card.
fn act(side: &Side, action: CommentAction) -> Test {
    let shown = side.engine.open_branch("work", PART)?;
    side.engine
        .comment_action("work", PART, &shown.revision, action)?;
    Ok(())
}

pub(crate) fn note(side: &Side, id: &str, text: &str) -> Test {
    let shown = side.engine.open_branch("work", PART)?;
    let block = shown.blocks.first().ok_or("no paragraph")?.id().to_owned();
    act(
        side,
        CommentAction::Note {
            id: id.to_owned(),
            ranges: vec![CommentRange {
                block_id: block,
                start: 0,
                end: 7,
            }],
            text: text.to_owned(),
        },
    )
}

fn resolve(side: &Side, id: &str) -> Test {
    act(side, CommentAction::Resolve { id: id.to_owned() })
}

fn reject(side: &Side, id: &str) -> Test {
    act(
        side,
        CommentAction::Reject {
            id: id.to_owned(),
            proposal: None,
            reason: Some(CommentReason::Estilo),
        },
    )
}

fn delete(side: &Side, id: &str) -> Test {
    act(side, CommentAction::Delete { id: id.to_owned() })
}

/// A note of the part as a test compares it: its id, how it stands and what it says.
type Told = (String, CommentStatus, String);
type Read<T> = Result<T, Box<dyn Error>>;

/// The notes of the part on one side, by id.
fn notes(side: &Side) -> Read<Vec<Told>> {
    let mut all: Vec<Told> = side
        .engine
        .part_notes(PATH)?
        .into_iter()
        .map(|note| (note.comment.id, note.comment.status, note.comment.rationale))
        .collect();
    all.sort_by(|left, right| left.0.cmp(&right.0));
    Ok(all)
}

fn told(id: &str, status: CommentStatus, text: &str) -> Told {
    (id.to_owned(), status, text.to_owned())
}

/// Every note of the part is placed on its words by the side's own review, as the desktop places a comment.
fn assert_placed(side: &Side) -> Test {
    let shown = side.engine.open_branch("work", PART)?;
    let cards = side.engine.branch_comments("work", PART, &shown.revision)?;
    let placed: Vec<_> = cards
        .iter()
        .filter(|card| [A, B].contains(&card.comment.id.as_str()))
        .map(|card| (card.comment.quote.as_str(), card.ranges.len()))
        .collect();
    assert_eq!(placed, [("Primera", 1), ("Primera", 1)]);
    Ok(())
}

/// Both sides hold the same notes, and the Mac's history holds what its store wrote.
fn assert_the_same(world: &World, expected: &[Told]) -> Test {
    assert_eq!(notes(&world.mac)?, expected);
    assert_eq!(notes(&world.phone)?, expected);
    let left = git(
        world.mac.root.path(),
        &["status", "--porcelain", "--", "work"],
    )?;
    assert_eq!(left, "", "the Mac recorded it");
    Ok(())
}

/// Another sync takes nothing in and records nothing.
async fn assert_nothing_more(world: &World) -> Test {
    let before = (head(world)?, notes(&world.mac)?);
    let report = world.sync().await?;
    assert_eq!((report.notes, report.recorded), (0, 0));
    assert_eq!((head(world)?, notes(&world.mac)?), before);
    Ok(())
}

fn head(world: &World) -> Read<String> {
    git(world.mac.root.path(), &["rev-parse", "HEAD"])
}

fn waiting(world: &World) -> Read<SyncState> {
    Ok(world.phone.engine.sync_state()?)
}

#[tokio::test(flavor = "multi_thread")]
async fn notes_added_on_each_side_are_on_both_and_a_second_sync_writes_nothing() -> Test {
    let world = world_synced().await?;
    note(&world.phone, A, "Esto lo escribí en el móvil.")?;
    note(&world.mac, B, "Y esto en el Mac.")?;
    assert_eq!(world.sync().await?.notes, 1);
    let open = CommentStatus::Open;
    let both = [
        told(A, open, "Esto lo escribí en el móvil."),
        told(B, open, "Y esto en el Mac."),
    ];
    assert_the_same(&world, &both)?;
    assert_placed(&world.mac)?;
    assert_placed(&world.phone)?;
    assert_nothing_more(&world).await
}

#[tokio::test(flavor = "multi_thread")]
async fn a_note_changed_on_one_side_takes_that_change_and_one_deleted_on_one_side_is_deleted()
-> Test {
    let world = world_synced().await?;
    note(&world.phone, A, "Revisar el ritmo.")?;
    note(&world.phone, B, "Sobra esta frase.")?;
    world.sync().await?;
    resolve(&world.mac, A)?;
    delete(&world.phone, B)?;
    world.sync().await?;
    assert_the_same(
        &world,
        &[told(A, CommentStatus::Resolved, "Revisar el ritmo.")],
    )?;
    assert!(waiting(&world)?.conflicts.is_empty());
    Ok(())
}

/// The notes that wait on the phone: their path, id, and whether each side still has its version.
fn held(world: &World) -> Read<Vec<(String, String, bool, bool)>> {
    let views = waiting(world)?.conflicts;
    let mut held: Vec<_> = views
        .into_iter()
        .filter_map(|view| Some((view.path, view.note?)))
        .map(|(path, note)| (path, note.id, note.mine.is_some(), note.mac.is_some()))
        .collect();
    held.sort_unstable();
    Ok(held)
}

/// A resolved on the phone and rejected on the Mac, B the other way round, C deleted on the phone and resolved on the Mac.
fn decide_differently(world: &World) -> Test {
    resolve(&world.phone, A)?;
    reject(&world.mac, A)?;
    reject(&world.phone, B)?;
    resolve(&world.mac, B)?;
    delete(&world.phone, C)?;
    resolve(&world.mac, C)
}

/// Both sides change the same notes differently: each keeps its own, and the phone holds the Mac's for her.
async fn changed_on_both(world: &World) -> Test {
    for id in [A, B, C] {
        note(&world.phone, id, "Una nota.")?;
    }
    world.sync().await?;
    decide_differently(world)?;
    world.sync().await?;
    let path = PATH.to_owned();
    let expected = [
        (path.clone(), A.to_owned(), true, true),
        (path.clone(), B.to_owned(), true, true),
        (path, C.to_owned(), false, true),
    ];
    assert_eq!(held(world)?, expected);
    Ok(())
}

/// The answer about the notes was lost: what the Mac took is not a change of hers any more, whatever each side decides next.
#[tokio::test(flavor = "multi_thread")]
async fn a_note_decided_again_after_the_answer_was_lost_is_not_asked_about() -> Test {
    let world = both_resolved_and_never_heard().await?;
    delete(&world.mac, A)?;
    delete(&world.phone, B)?;
    world.sync().await?;
    assert_eq!(waiting(&world)?.conflicts.len(), 0);
    assert_the_same(&world, &[])?;
    assert_nothing_more(&world).await
}

/// She resolved both notes on the phone; the Mac took them, and its answer was lost.
async fn both_resolved_and_never_heard() -> Result<World, Box<dyn Error>> {
    let (world, host) = lossy().await?;
    note(&world.mac, A, "Revisar el ritmo.")?;
    note(&world.mac, B, "Revisar el ritmo.")?;
    world.sync().await?;
    resolve(&world.phone, A)?;
    resolve(&world.phone, B)?;
    host.plans(Plan {
        cut: Some((notes_call, 0, true)),
        ..Plan::default()
    });
    // The texts are through by then: only the notes are left for the next sync.
    world.sync().await?;
    assert!(host.was_cut());
    host.plans(Plan::default());
    Ok(world)
}

#[tokio::test(flavor = "multi_thread")]
async fn a_note_changed_on_both_sides_waits_for_her_and_either_choice_travels_once() -> Test {
    let world = world_synced().await?;
    changed_on_both(&world).await?;
    world.choose_note(PATH, A, SyncChoice::Mine)?;
    world.choose_note(PATH, B, SyncChoice::Mac)?;
    world.choose_note(PATH, C, SyncChoice::Mac)?;
    assert!(held(&world)?.is_empty());
    world.sync().await?;
    // Hers for A, the Mac's for B and C: all three resolved.
    let all = [A, B, C].map(|id| told(id, CommentStatus::Resolved, "Una nota."));
    assert_the_same(&world, &all)?;
    assert_nothing_more(&world).await
}

/// She chooses in the sheet of a note while the phone and its Mac are at those very notes: what comes back knows nothing of her choice
/// and would ask her again. The phone says that it is busy, and her choice counts when it is made after the sync.
#[tokio::test(flavor = "multi_thread")]
async fn a_note_chosen_while_a_sync_runs_waits_for_its_end_and_counts() -> Test {
    let (world, host) = lossy().await?;
    changed_on_both(&world).await?;
    let conflicts = waiting(&world)?.conflicts;
    let of_a = |one: &&ConflictView| one.note.as_ref().is_some_and(|note| note.id == A);
    let stamp = conflicts.iter().find(of_a).ok_or("no sheet")?.stamp.clone();
    let engine = world.phone.engine.clone();
    let choose = move || engine.resolve_note_conflict(PATH, A, SyncChoice::Mine, &stamp);
    let went = Arc::new(Mutex::new(None));
    let (at_once, told) = (choose.clone(), Arc::clone(&went));
    let chooses: Happens = Box::new(move || *lock(&told) = Some(at_once()));
    host.plans(Plan {
        before: Some((notes_call, chooses)),
        ..Plan::default()
    });
    world.sync().await?;
    let went = lock(&went).take();
    assert!(matches!(went, Some(Err(EngineError::Busy))), "{went:?}");
    choose()?;
    let left: Vec<_> = held(&world)?.into_iter().map(|(_, id, ..)| id).collect();
    assert_eq!(left, [B, C]);
    Ok(())
}

/// The lines of the part's decisions on cards, on one side.
fn decided(side: &Side) -> Vec<String> {
    let log = side
        .text("work/.vivarium/decisions.jsonl")
        .unwrap_or_default();
    log.lines()
        .filter(|line| line.contains("Comment"))
        .map(str::to_owned)
        .collect()
}

/// Three notes written on the phone and on the Mac, then decided on the phone: resolved, rejected and removed.
async fn decided_on_the_phone(world: &World) -> Test {
    for (id, text) in [(A, "Una nota."), (B, "Otra nota."), (C, "La tercera.")] {
        note(&world.phone, id, text)?;
    }
    world.sync().await?;
    resolve(&world.phone, A)?;
    reject(&world.phone, B)?;
    delete(&world.phone, C)
}

#[tokio::test(flavor = "multi_thread")]
async fn what_she_decides_on_cards_on_the_phone_reaches_the_macs_record_once_with_its_outcome()
-> Test {
    let world = world_synced().await?;
    decided_on_the_phone(&world).await?;
    assert_eq!(world.sync().await?.recorded, 3);
    let phone = decided(&world.phone);
    assert_eq!(phone.len(), 3);
    assert_eq!(
        decided(&world.mac),
        phone,
        "the same lines, in the same order"
    );
    let outcomes = world.mac.text("work/.vivarium/agent/outcomes.jsonl")?;
    assert!(
        outcomes.contains(B) && outcomes.contains("\"rejected\""),
        "{outcomes}"
    );
    assert_nothing_more(&world).await?;
    assert_eq!(decided(&world.mac), phone, "written once");
    Ok(())
}

/// What the phone did besides its cards: a norm check, a name left alone and an alias kept.
fn kept_on_the_phone(world: &World) -> Test {
    let engine = &world.phone.engine;
    engine.open_branch("work", PART)?;
    engine.check_norm("work", PART)?;
    let word = "Ximena".to_owned();
    engine.ignore_spelling("work", IgnoreEdit::Name { word })?;
    engine.keep_alias("work", "La Vieja")?;
    Ok(())
}

#[tokio::test(flavor = "multi_thread")]
async fn a_norm_check_a_name_left_alone_and_a_kept_alias_reach_the_mac() -> Test {
    let world = world_synced().await?;
    kept_on_the_phone(&world)?;
    assert_eq!(world.sync().await?.recorded, 3);
    let log = world.mac.text("work/.vivarium/decisions.jsonl")?;
    assert!(log.contains("\"kind\":\"check\""), "{log}");
    let ignored = world.mac.text("work/.vivarium/spelling-ignored.json")?;
    let aliases = world.mac.text("work/.vivarium/kept-aliases.json")?;
    assert!(
        ignored.contains("Ximena") && aliases.contains("vieja"),
        "{ignored} {aliases}"
    );
    assert_nothing_more(&world).await?;
    assert_eq!(world.mac.text("work/.vivarium/decisions.jsonl")?, log);
    Ok(())
}

/// What one side's engine holds of a paragraph of the part, saved as the author's typing would.
fn type_in(side: &Side, paragraph: usize, text: &str) -> Test {
    use crate::text::payload::{BlockEdit, Run};
    let shown = side.engine.open_branch("work", PART)?;
    let mut edits: Vec<BlockEdit> = shown
        .blocks
        .into_iter()
        .map(Block::unchanged_edit)
        .collect();
    edits[paragraph] = crate::text::payload::BlockEdit::Paragraph {
        id: Some(format!("b{paragraph}")),
        runs: vec![Run {
            text: text.to_owned(),
            ..Default::default()
        }],
    };
    side.engine
        .save_branch("work", PART, edits, &shown.revision, false, None)?;
    Ok(())
}

#[tokio::test(flavor = "multi_thread")]
async fn a_note_on_text_the_other_side_changed_is_placed_by_the_desktops_own_rules() -> Test {
    let world = world_synced().await?;
    note(&world.phone, A, "Esto lo escribí en el móvil.")?;
    type_in(&world.mac, 2, "Tercera frase, cambiada en el Mac.")?;
    world.sync().await?;
    let shown = world.mac.engine.open_branch("work", PART)?;
    let cards = world
        .mac
        .engine
        .branch_comments("work", PART, &shown.revision)?;
    let card = cards
        .iter()
        .find(|card| card.comment.id == A)
        .ok_or("no note")?;
    assert_eq!(
        card.ranges.len(),
        1,
        "placed on «Primera», though the text changed"
    );
    Ok(())
}
