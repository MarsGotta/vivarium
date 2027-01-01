//! A phone asks about parts and works while the desktop has its own open, or none: the desktop's open part always wins and is told what
//! changed in it, and what a phone's request opened keeps nobody waiting.

use super::*;
use crate::base::locks::lock;
use crate::cloud::event::CloudEvent;
use crate::phone::host::ai::{AiCall, AiReply, LineChoice};
use crate::phone::host::bring_in::{BringInCall, BringInReply};
use crate::team::api::room::Lane;
use crate::team::runs::MonitoredRun;
use crate::text::payload::{Block, BlockEdit, Run};
use crate::writing::event::WritingEvent;
use crate::writing::payload::BranchView;

const SECOND: &str = "branches/part-2.md";
const SECOND_TEXT: &str =
    "---\ntype: Branch\nx-vivarium-level: part\ntitle: Parte (II)\n---\n\nOtra parte.\n";

/// What the desktop is told of a change to its open part, waiting up to `patience`.
pub(super) fn told_of_a_change(side: &Side, patience: Duration) -> bool {
    let until = std::time::Instant::now() + patience;
    loop {
        let left = until.saturating_duration_since(std::time::Instant::now());
        match side._events.recv_timeout(left) {
            Ok(EngineEvent::Writing(WritingEvent::PartChangedOutside(_))) => return true,
            Ok(_) => {}
            Err(_) => return false,
        }
    }
}

/// The desktop as the app leaves it with the part open: the work opened and served, and the part in the editor.
pub(super) fn open_on_the_desktop(world: &World) -> Result<BranchView, Box<dyn Error>> {
    world.mac.engine.open_work("work")?;
    world.mac.engine.serve_work("work");
    Ok(world.mac.engine.open_branch("work", PART)?)
}

fn draft_state(branch: &str) -> AiCall {
    AiCall::DraftState {
        work_id: "work".to_owned(),
        branch_id: branch.to_owned(),
    }
}

/// A sync alone changes the part the desktop has open, and the desktop is told, so its editor shows the new text.
#[tokio::test(flavor = "multi_thread")]
async fn the_desktop_is_told_when_a_sync_changes_its_open_part() -> Test {
    let world = world_synced().await?;
    open_on_the_desktop(&world)?;
    world.type_in_phone(0, "Esto lo escribí en el teléfono.")?;
    world.sync().await?;
    assert!(told_of_a_change(&world.mac, Duration::from_secs(6)));
    Ok(())
}

/// What the desktop was told that came from another device: whose it was and where it is.
fn told_of_what_came(side: &Side) -> Vec<(String, Vec<String>)> {
    let events = side._events.try_iter();
    let came = events.filter_map(|event| match event {
        EngineEvent::Cloud(CloudEvent::Arrived { device, paths }) => Some((device, paths)),
        _ => None,
    });
    came.collect()
}

/// E121. What a phone's sync writes on the Mac is told to its screens as what comes from the copy is: whose it is and where it is, so
/// that the open tree, the notebook and a root read it. Nothing that was the Mac's own is in it, and a sync that brings nothing says
/// nothing.
#[tokio::test(flavor = "multi_thread")]
async fn the_desktop_is_told_what_a_phone_brought() -> Test {
    let world = world_synced().await?;
    fs::write(world.mac.path("work/branches/part-2.md"), SECOND_TEXT)?;
    assert_eq!(told_of_what_came(&world.mac), []);
    world.type_in_phone(0, "Esto lo escribí en el teléfono.")?;
    let note = (
        "work/notebook/notes/tide.md",
        b"---\ntype: Note\n---\n\nLa marea.\n".to_vec(),
    );
    write_all(world.phone.root.path(), &[note])?;
    world.sync().await?;
    let brought = [
        "work/branches/part-1.md".to_owned(),
        "work/notebook/notes/tide.md".to_owned(),
    ];
    let from_the_phone = ("iPhone de prueba".to_owned(), brought.to_vec());
    assert_eq!(told_of_what_came(&world.mac), [from_the_phone]);
    world.sync().await?;
    assert_eq!(told_of_what_came(&world.mac), []);
    Ok(())
}

/// She writes in the phone in the part the desktop has open and asks the Mac's AI about it: the same sync, then a request about the
/// part. The desktop must still be told that its open part changed.
#[tokio::test(flavor = "multi_thread")]
async fn the_desktop_is_told_when_a_phone_changes_its_open_part_and_then_asks_about_it() -> Test {
    const HERS: &str = "Esto lo escribí en el teléfono.";
    let world = world_synced().await?;
    open_on_the_desktop(&world)?;
    world.type_in_phone(0, HERS)?;
    let asked = ask_ai(&world, draft_state(PART), true);
    let (reply, shown) = tokio::join!(asked, read_again_when_told(&world));
    let (reply, shown) = (reply?, shown?);
    assert!(matches!(reply, AiReply::Draft { .. }), "{reply:?}");
    assert!(world.mac.text("work/branches/part-1.md")?.contains(HERS));
    types_on_the_desktop(&world, shown, "Y esto, después, en el Mac.")?;
    let text = world.mac.text("work/branches/part-1.md")?;
    assert!(text.contains(HERS) && text.contains("Y esto, después, en el Mac."));
    Ok(())
}

/// The desktop's editor reads the part again when it is told, as the app's does; the phone is answered after that.
async fn read_again_when_told(world: &World) -> Result<BranchView, Box<dyn Error>> {
    for _ in 0..600 {
        if told_of_a_change(&world.mac, Duration::ZERO) {
            return Ok(world.mac.engine.open_branch("work", PART)?);
        }
        tokio::time::sleep(Duration::from_millis(10)).await;
    }
    Err("the desktop was never told that the part it shows changed".into())
}

/// Writes a paragraph over the part as the desktop's editor shows it: saved over the phone's words, not against them.
fn types_on_the_desktop(world: &World, shown: BranchView, words: &str) -> Test {
    let mut edits: Vec<BlockEdit> = shown
        .blocks
        .into_iter()
        .map(Block::unchanged_edit)
        .collect();
    edits[2] = BlockEdit::Paragraph {
        id: Some("b2".to_owned()),
        runs: vec![Run {
            text: words.to_owned(),
            bold: false,
            italic: false,
            ..Default::default()
        }],
    };
    let desk = &world.mac.engine;
    desk.save_branch("work", PART, edits, &shown.revision, false, None)?;
    Ok(())
}

/// The desktop asks her which text to keep, hers unsaved or the one the phone brought, and the phone asks about the part meanwhile.
/// What she typed is written as she sees it: every block she did not touch keeps its own words.
#[tokio::test(flavor = "multi_thread")]
async fn keeping_her_own_text_writes_it_whole_when_a_phone_asked_about_the_part_meanwhile() -> Test
{
    const NOTE: &str = "<!-- la nota de Iris -->";
    let world = world_synced().await?;
    let file = world.mac.path("work/branches/part-1.md");
    fs::write(&file, format!("{TEXT}\n{NOTE}\n"))?;
    let shown = open_on_the_desktop(&world)?;
    let mut hers: Vec<BlockEdit> = shown
        .blocks
        .into_iter()
        .map(Block::unchanged_edit)
        .collect();
    hers[1] = BlockEdit::Paragraph {
        id: Some("b1".to_owned()),
        runs: vec![Run {
            text: "Lo que escribió en el Mac.".to_owned(),
            ..Default::default()
        }],
    };
    let from_the_phone = TEXT.replace("Primera", "Del teléfono.\n\nPrimera");
    fs::write(&file, format!("{from_the_phone}\n{NOTE}\n"))?;
    assert!(told_of_a_change(&world.mac, Duration::from_secs(6)));
    let reply = ask_ai(&world, draft_state(PART), false).await?;
    let desk = &world.mac.engine;
    let theirs = desk.peek_branch("work", PART)?;
    desk.save_branch("work", PART, hers, &theirs.revision, true, None)?;
    let text = world.mac.text("work/branches/part-1.md")?;
    let expected = TEXT.replace("Segunda frase, la del medio.", "Lo que escribió en el Mac.");
    assert_eq!(text, format!("{expected}\n{NOTE}\n"), "{reply:?}");
    assert!(
        matches!(&reply, AiReply::Refused { reason, .. } if reason == "busy"),
        "the phone's request waits for her: {reply:?}"
    );
    Ok(())
}

/// Nobody is at the Mac: it is on the library, with nothing open. The phone asks about one part and then about another.
#[tokio::test(flavor = "multi_thread")]
async fn a_phone_that_asked_about_one_part_can_ask_about_another_while_the_mac_is_on_the_library()
-> Test {
    let world = world_synced().await?;
    write_all(
        world.mac.root.path(),
        &[("work/branches/part-2.md", SECOND_TEXT.as_bytes().to_vec())],
    )?;
    let first = ask_ai(&world, draft_state(PART), false).await?;
    assert!(matches!(first, AiReply::Draft { .. }), "{first:?}");
    let second = ask_ai(&world, draft_state(SECOND), false).await?;
    assert!(
        matches!(second, AiReply::Draft { .. }),
        "nothing is open on the desktop: {second:?}"
    );
    Ok(())
}

/// The same with another work: a request about it waits too, since the phone's own first request left a work open.
#[tokio::test(flavor = "multi_thread")]
async fn a_phone_that_asked_about_one_work_can_ask_about_another_while_the_mac_is_on_the_library()
-> Test {
    let world = world_synced().await?;
    write_all(
        world.mac.root.path(),
        &[
            ("otra/index.md", INDEX.as_bytes().to_vec()),
            ("otra/branches/part-1.md", TEXT.as_bytes().to_vec()),
        ],
    )?;
    let listed = |work: &str| AiCall::Conversations {
        work_id: work.to_owned(),
    };
    let first = ask_ai(&world, listed("work"), false).await?;
    assert!(matches!(first, AiReply::Conversations { .. }), "{first:?}");
    let second = ask_ai(&world, listed("otra"), false).await?;
    assert!(
        matches!(second, AiReply::Conversations { .. }),
        "nothing is open on the desktop: {second:?}"
    );
    Ok(())
}

/// A reply is being written for one work a phone asked about: a question about another does not cut it short.
#[tokio::test(flavor = "multi_thread")]
async fn a_reply_that_is_being_written_is_not_cut_short_by_a_question_about_another_work() -> Test {
    let world = world_synced().await?;
    write_all(
        world.mac.root.path(),
        &[
            ("otra/index.md", INDEX.as_bytes().to_vec()),
            ("otra/branches/part-1.md", TEXT.as_bytes().to_vec()),
        ],
    )?;
    let first = ask_ai(&world, draft_state(PART), false).await?;
    assert!(matches!(first, AiReply::Draft { .. }), "{first:?}");
    let mac = &world.mac.engine;
    lock(&mac.server).runs.keep(
        Lane::Chat("c1".to_owned()),
        MonitoredRun::in_progress_for_test(),
    );
    let other = AiCall::DraftState {
        work_id: "otra".to_owned(),
        branch_id: PART.to_owned(),
    };
    let second = ask_ai(&world, other, false).await?;
    assert!(
        matches!(&second, AiReply::Refused { reason, .. } if reason == "busy"),
        "{second:?}"
    );
    assert_eq!(lock(&mac.server).runs.active_conversation(), Some("c1"));
    Ok(())
}

/// What a phone's request opened is not hers: the desktop's windows are told of no open work, and she opens her own over it.
#[tokio::test(flavor = "multi_thread")]
async fn what_a_phone_opened_is_not_the_desktops_open_work_and_gives_way_to_hers() -> Test {
    let world = world_synced().await?;
    write_all(
        world.mac.root.path(),
        &[("work/branches/part-2.md", SECOND_TEXT.as_bytes().to_vec())],
    )?;
    let desk = &world.mac.engine;
    let first = ask_ai(&world, draft_state(SECOND), false).await?;
    assert!(matches!(first, AiReply::Draft { .. }), "{first:?}");
    assert_eq!(desk.open_work_id(), None);
    let shown = open_on_the_desktop(&world)?;
    assert_eq!(desk.open_work_id().as_deref(), Some("work"));
    let second = ask_ai(&world, draft_state(SECOND), false).await?;
    assert!(
        matches!(&second, AiReply::Refused { reason, .. } if reason == "busy"),
        "{second:?}"
    );
    let same: Vec<BlockEdit> = shown
        .blocks
        .into_iter()
        .map(Block::unchanged_edit)
        .collect();
    desk.save_branch("work", PART, same, &shown.revision, false, None)?;
    Ok(())
}

/// What a phone may ask about a work, with the id it says.
fn calls_about(work: &str) -> Result<Vec<AiCall>, Box<dyn Error>> {
    let named = || work.to_owned();
    let record = |record: serde_json::Value| serde_json::from_value(record);
    let tree = serde_json::json!({"workId": work, "date": "2026-12-21", "roots": []});
    let alias = serde_json::json!({"kind": "keepAlias", "workId": work, "alias": "x"});
    let check = serde_json::json!({"kind": "check", "path": format!("{work}/{PART}"), "date": "2026-12-21", "warnings": 1});
    Ok(vec![
        AiCall::Conversations { work_id: named() },
        AiCall::DraftState {
            work_id: named(),
            branch_id: PART.to_owned(),
        },
        AiCall::Attribution {
            work_id: named(),
            document: "fuera.md".to_owned(),
            seen: 0,
        },
        AiCall::DecideLine {
            work_id: named(),
            document: "fuera.md".to_owned(),
            line: "x".to_owned(),
            action: LineChoice::Dismiss,
        },
        AiCall::RecordTree {
            id: "r1".to_owned(),
            record: serde_json::from_value(tree)?,
        },
        AiCall::Record {
            id: "r2".to_owned(),
            record: record(alias)?,
        },
        AiCall::Record {
            id: "r3".to_owned(),
            record: record(check)?,
        },
    ])
}

async fn assert_refused(world: &World, call: AiCall) -> Test {
    let shown: String = format!("{call:?}").chars().take(160).collect();
    let reply = ask_ai(world, call, false).await?;
    assert!(
        matches!(reply, AiReply::Refused { .. }),
        "{shown}: {reply:?}"
    );
    Ok(())
}

/// A folder beside the space that looks like a work, linked from the space.
fn linked_from_outside(world: &World) -> Result<tempfile::TempDir, Box<dyn Error>> {
    let outside = tempfile::tempdir()?;
    write_all(
        outside.path(),
        &[
            ("index.md", INDEX.as_bytes().to_vec()),
            ("branches/part-1.md", TEXT.as_bytes().to_vec()),
            ("canon/fuera.md", b"# Fuera\n".to_vec()),
        ],
    )?;
    std::os::unix::fs::symlink(outside.path(), world.mac.path("enlace"))?;
    Ok(outside)
}

/// Ids a phone may send for a work, none of which may reach a file outside the space.
#[tokio::test(flavor = "multi_thread")]
async fn a_work_id_that_leaves_the_space_is_refused_by_the_ai_and_the_bring_in() -> Test {
    let world = world_synced().await?;
    let outside = linked_from_outside(&world)?;
    let absolute = outside.path().to_string_lossy().into_owned();
    let long = "a".repeat(5_000);
    let unsafe_ids = [
        "..", "../work", "/etc", "", ".", ".git", "enlace", "work/..", "work\0", &absolute, &long,
    ];
    for work in unsafe_ids {
        for call in calls_about(work)? {
            assert_refused(&world, call).await?;
        }
        let view = BringInCall::View {
            folder: work.to_owned(),
        };
        let phone = &world.phone.engine;
        let reply = phone
            .ask_mac_bring_in(&world.me, &world.target, "iPhone de prueba", view, false)
            .await?;
        assert!(
            matches!(reply, BringInReply::Refused { .. }),
            "{work:.80}: {reply:?}"
        );
    }
    Ok(())
}

/// The same for a part's.
#[tokio::test(flavor = "multi_thread")]
async fn a_part_id_that_leaves_the_work_is_refused() -> Test {
    let world = world_synced().await?;
    let long = "a".repeat(5_000);
    for branch in [
        "../index.md",
        "/etc/passwd",
        "branches/../../vivarium.yml",
        "branches/../index.md",
        ".vivarium/x.md",
        "branches/part-1.md\0",
        &long,
    ] {
        assert_refused(&world, draft_state(branch)).await?;
    }
    Ok(())
}

/// The desktop goes in and out of the work, one part and the other, until it is told to stop. How many rounds it made.
fn a_busy_desktop(
    engine: Engine,
    stop: &Arc<std::sync::atomic::AtomicBool>,
) -> std::thread::JoinHandle<u32> {
    let halt = Arc::clone(stop);
    std::thread::spawn(move || {
        let mut rounds = 0_u32;
        while !halt.load(std::sync::atomic::Ordering::SeqCst) {
            let _ = engine.open_work("work");
            engine.serve_work("work");
            let part = if rounds.is_multiple_of(2) {
                PART
            } else {
                SECOND
            };
            let _ = engine.open_branch("work", part);
            let _ = engine.cycle_close("work", PART);
            engine.close_work();
            rounds += 1;
        }
        rounds
    })
}

/// Two phones ask and sync while the desktop opens, reads and closes: nobody waits for ever.
#[tokio::test(flavor = "multi_thread", worker_threads = 6)]
async fn two_phones_and_the_desktop_at_once_do_not_lock_each_other() -> Test {
    let world = world_synced().await?;
    write_all(
        world.mac.root.path(),
        &[("work/branches/part-2.md", SECOND_TEXT.as_bytes().to_vec())],
    )?;
    let stop = Arc::new(std::sync::atomic::AtomicBool::new(false));
    let desktop = a_busy_desktop(world.mac.engine.clone(), &stop);
    let work = async {
        for turn in 0..25_u32 {
            let part = if turn.is_multiple_of(3) { SECOND } else { PART };
            let listed = AiCall::Conversations {
                work_id: "work".to_owned(),
            };
            let (one, two, _) = tokio::join!(
                ask_ai(&world, draft_state(part), false),
                ask_ai(&world, listed, false),
                world.sync()
            );
            one?;
            two?;
        }
        Ok::<(), SyncError>(())
    };
    let ended = tokio::time::timeout(Duration::from_secs(90), work).await;
    stop.store(true, std::sync::atomic::Ordering::SeqCst);
    assert!(ended.is_ok(), "somebody waits for ever");
    ended??;
    let rounds = desktop.join().map_err(|_| "the desktop panicked")?;
    assert!(rounds > 0, "the desktop never got its turn");
    Ok(())
}
