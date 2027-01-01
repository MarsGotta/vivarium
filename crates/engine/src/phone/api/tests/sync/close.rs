//! «Cerrar ciclo» asked from the phone: the Mac holds what its team prepared, the phone sees it whole, and her decisions and
//! «Terminar» are carried out once each by the Mac's engine and come back by a sync.

use serde_json::Value;

use super::desk::{open_on_the_desktop, told_of_a_change};
use super::*;
use crate::base::locks::lock;
use crate::kit::templates::root_types_of;
use crate::phone::host::ai::{AiCall, AiReply, CloseStep};
use crate::team::closing::{CloseChange as Change, FunctionProposal, Record};
use crate::team::payload::CloseDecision;

const NORA: &str = "work/roots/characters/nora.md";
const NORA_TEXT: &str =
    "---\ntype: Character\ntitle: Nora\n---\n\nNora cuenta los barcos  desde el muelle.\n";
const QUOTE: &str = "Nora cuenta los barcos  desde el muelle.";
const REPLACEMENT: &str = "Nora ya no cuenta los barcos.\n\n<!-- desde la tormenta -->";
const MOVES: &str = "deja de esperar";

/// A Mac whose team prepared the close of the part: a change to a root, and what a character moves, written in the part itself.
async fn prepared() -> Result<World, Box<dyn Error>> {
    let world = world_synced().await?;
    write_all(
        world.mac.root.path(),
        &[(NORA, NORA_TEXT.as_bytes().to_vec())],
    )?;
    let engine = &world.mac.engine;
    let work = store::Directory::open(&world.mac.path("work"))?;
    let types = root_types_of(work.path()).to_vec();
    let change = Change {
        path: "roots/characters/nora.md".to_owned(),
        quote: QUOTE.to_owned(),
        replacement: REPLACEMENT.to_owned(),
        note: None,
    };
    Record::read(&work, PART)?.propose(&mut engine.state().store, &work, change, &types)?;
    let function = engine.close_function(work.path(), PART);
    function(
        &work,
        FunctionProposal {
            character: "Nora".to_owned(),
            arc: None,
            moves: MOVES.to_owned(),
        },
    )?;
    Record::read(&work, PART)?.prepare(&mut engine.state().store)?;
    world.sync().await?;
    Ok(world)
}

fn step(id: &str, step: CloseStep) -> AiCall {
    AiCall::Close {
        id: id.to_owned(),
        work_id: "work".to_owned(),
        branch_id: PART.to_owned(),
        step,
    }
}

fn decide(id: &str, proposal: &Value, choice: CloseDecision) -> AiCall {
    let proposal_id = proposal["id"].as_str().unwrap_or_default().to_owned();
    step(
        id,
        CloseStep::Decide {
            proposal_id,
            choice,
        },
    )
}

/// The close in an answer; anything else fails the test.
fn close_of(reply: AiReply) -> Result<Value, Box<dyn Error>> {
    match reply {
        AiReply::Close { close, .. } => Ok(close),
        other => Err(format!("not a close: {other:?}").into()),
    }
}

async fn ask_close(world: &World, call: AiCall, sync: bool) -> Result<Value, Box<dyn Error>> {
    close_of(ask_ai(world, call, sync).await?)
}

fn closed_versions(world: &World) -> Result<usize, Box<dyn Error>> {
    let log = git(world.mac.root.path(), &["log", "--format=%s"])?;
    Ok(log
        .lines()
        .filter(|line| line.starts_with("Ciclo cerrado"))
        .count())
}

#[tokio::test(flavor = "multi_thread")]
async fn a_close_the_mac_prepared_is_decided_and_finished_from_the_phone_once_each() -> Test {
    let world = prepared().await?;
    let close = ask_close(&world, step("", CloseStep::Read), true).await?;
    assert_eq!(close["prepared"], true);
    let proposals = close["proposals"].as_array().ok_or("no proposals")?.clone();
    assert_eq!(proposals.len(), 2);
    // Each comes with its exact text, spaces and hidden comments included.
    assert_eq!(proposals[0]["quote"], QUOTE);
    assert_eq!(proposals[0]["replacement"], REPLACEMENT);
    let pending = ask_ai(&world, step("t0", CloseStep::Finish), true).await?;
    assert!(matches!(pending, AiReply::Refused { .. }), "{pending:?}");

    let accept = || CloseDecision::Accept { edited: None };
    let first = decide("d1", &proposals[0], accept());
    let after = ask_close(&world, first.clone(), true).await?;
    assert_eq!(after["proposals"][0]["status"], "accepted");
    assert!(world.mac.text(NORA)?.contains(REPLACEMENT));
    asked_again_writes_nothing(&world, first).await?;

    rejects_what_she_moves(&world, &proposals[1]).await?;
    finished_twice_is_one_version(&world).await
}

async fn finished_twice_is_one_version(world: &World) -> Test {
    for _ in 0..2 {
        ask_close(world, step("t1", CloseStep::Finish), true).await?;
        assert_eq!(closed_versions(world)?, 1);
    }
    Ok(())
}

async fn rejects_what_she_moves(world: &World, proposal: &Value) -> Test {
    let reject = CloseDecision::Reject {
        reason: Some("todavía espera".to_owned()),
    };
    let after = ask_close(world, decide("d2", proposal, reject), true).await?;
    assert_eq!(after["proposals"][1]["status"], "rejected");
    assert!(!world.mac.text("work/branches/part-1.md")?.contains(MOVES));
    Ok(())
}

/// The answer was lost and she had put the root back by hand meanwhile: the same request does not write it again.
async fn asked_again_writes_nothing(world: &World, call: AiCall) -> Test {
    fs::write(world.mac.path(NORA), NORA_TEXT)?;
    let again = ask_close(world, call, false).await?;
    assert_eq!(again["proposals"][0]["status"], "accepted");
    assert_eq!(world.mac.text(NORA)?, NORA_TEXT);
    Ok(())
}

/// What the accepted proposals wrote on the Mac is on the phone after the sync that follows, and the Mac keeps the version.
#[tokio::test(flavor = "multi_thread")]
async fn what_she_accepted_in_a_close_reaches_the_phone_by_the_next_sync() -> Test {
    let world = prepared().await?;
    let close = ask_close(&world, step("", CloseStep::Read), true).await?;
    for (id, at) in [("d1", 0), ("d2", 1)] {
        let accept = CloseDecision::Accept { edited: None };
        let call = decide(id, &close["proposals"][at], accept);
        ask_close(&world, call, true).await?;
    }
    ask_close(&world, step("t1", CloseStep::Finish), true).await?;
    world.sync().await?;
    assert!(world.phone.text(NORA)?.contains(REPLACEMENT));
    let part = world.phone.text("work/branches/part-1.md")?;
    assert!(part.contains(MOVES), "{part}");
    assert_eq!(
        vivarium_core::split(&part).body,
        vivarium_core::split(TEXT).body,
        "her prose is as it was"
    );
    assert_eq!(closed_versions(&world)?, 1, "the Mac keeps the version");
    Ok(())
}

/// The desktop shows the part a decision writes in: its editor is told, so that what she types next goes over the new text.
#[tokio::test(flavor = "multi_thread")]
async fn the_desktop_is_told_when_a_decision_from_the_phone_writes_in_its_open_part() -> Test {
    let world = prepared().await?;
    open_on_the_desktop(&world)?;
    let close = ask_close(&world, step("", CloseStep::Read), false).await?;
    let accept = CloseDecision::Accept { edited: None };
    let call = decide("d1", &close["proposals"][1], accept);
    ask_close(&world, call, false).await?;
    assert!(world.mac.text("work/branches/part-1.md")?.contains(MOVES));
    assert!(told_of_a_change(&world.mac, Duration::from_secs(6)));
    Ok(())
}

/// The desktop is in another part: reading the close and deciding move nothing there, and preparing one waits.
#[tokio::test(flavor = "multi_thread")]
async fn a_close_is_decided_without_moving_the_desktop_from_the_part_it_has_open() -> Test {
    const OTHER: &str = "branches/part-2.md";
    let world = prepared().await?;
    let text = TEXT.replace("Parte (I)", "Parte (II)");
    write_all(
        world.mac.root.path(),
        &[("work/branches/part-2.md", text.into_bytes())],
    )?;
    let desk = &world.mac.engine;
    desk.open_work("work")?;
    desk.serve_work("work");
    desk.open_branch("work", OTHER)?;
    let close = ask_close(&world, step("", CloseStep::Read), true).await?;
    let accept = CloseDecision::Accept { edited: None };
    ask_close(&world, decide("d1", &close["proposals"][0], accept), true).await?;
    let reply = ask_ai(&world, step("p1", CloseStep::Prepare), true).await?;
    assert!(
        matches!(&reply, AiReply::Refused { reason, .. } if reason == "busy"),
        "{reply:?}"
    );
    let open = lock(&desk.state)
        .open
        .as_ref()
        .map(|open| open.branch_id().to_owned());
    assert_eq!(open.as_deref(), Some(OTHER));
    Ok(())
}
