//! What she decides in the conversation that starts a tree on the phone reaches the Mac's record, tried with the sync's own world: the
//! Mac is the engine behind the hub's listener, the phone another engine and the channel's client, both in this process.

use std::error::Error;
use std::path::Path;
use std::sync::mpsc;

use crate::engine::Engine;
use crate::phone::api::tests::sync::{Test, World, a_new_tree, git, world_synced};
use crate::phone::host::ai::{AiCall, AiReply};
use crate::phone::link::MacTarget;
use crate::phone::records::TreeRecord;
use crate::store;
use crate::tree::draft::{RootDecision, TreeDetails, TreeDraft};

const LOG: &str = "las-noches-largas/.vivarium/decisions.jsonl";

/// What waits on the phone for the Mac's record: each record with the phone's id for it.
fn waiting(world: &World) -> Result<Vec<(String, TreeRecord)>, Box<dyn Error>> {
    let bytes = store::tree_records(world.phone.root.path());
    if bytes.is_empty() {
        return Ok(Vec::new());
    }
    let items: Vec<serde_json::Value> = serde_json::from_slice(&bytes)?;
    items
        .into_iter()
        .map(|item| {
            let id = item["id"].as_str().ok_or("no id")?.to_owned();
            Ok((id, serde_json::from_value(item["record"].clone())?))
        })
        .collect()
}

/// Where no Mac answers: a port that was free a moment ago.
fn away(world: &World) -> Result<MacTarget, Box<dyn Error>> {
    let free = std::net::TcpListener::bind("127.0.0.1:0")?
        .local_addr()?
        .port();
    Ok(MacTarget {
        port: free,
        ..world.target.clone()
    })
}

/// The decision log the desktop's own `create_tree` writes for the same conversation, on a Mac whose clock reads the phone's.
fn as_the_desktop_writes_it() -> Result<Vec<u8>, Box<dyn Error>> {
    let space = tempfile::tempdir()?;
    std::fs::write(
        space.path().join("vivarium.yml"),
        "vivarium: 1\nkind: author-space\n",
    )?;
    let (events, _events) = mpsc::channel();
    let desktop = Engine::start(events, || "2026-12-21T10:05:00Z".to_owned())?;
    desktop.open_space(space.path());
    desktop.create_tree(&a_new_tree())?;
    Ok(std::fs::read(space.path().join(LOG))?)
}

/// The Mac's log holds the lines the desktop writes, the phone's own say the same, and the Mac's history holds them.
fn assert_the_macs_record_holds_her_decisions(world: &World) -> Test {
    let macs = world.mac.read(LOG)?;
    assert_eq!(
        macs,
        as_the_desktop_writes_it()?,
        "as if she decided on the Mac"
    );
    assert_eq!(
        macs,
        world.phone.read(LOG)?,
        "the same entries as on the phone"
    );
    // The Mac's readers read the log through the work's folder, as the store opens it.
    let work = store::Directory::open(&world.mac.path("las-noches-largas"))?;
    let read = String::from_utf8(work.read(Path::new(".vivarium/decisions.jsonl"))?)?;
    let entries: Vec<serde_json::Value> = read
        .lines()
        .map(serde_json::from_str)
        .collect::<Result<_, _>>()?;
    let told: Vec<(&str, &str, &str)> = entries
        .iter()
        .map(|entry| {
            let field = |key: &str| entry[key].as_str().unwrap_or_default();
            (field("kind"), field("name"), field("type"))
        })
        .collect();
    assert_eq!(
        told,
        [
            ("acceptNewRoot", "La abuela", "Character"),
            ("discardNewRoot", "El faro", "Place")
        ]
    );
    let root = world.mac.root.path();
    assert_eq!(
        git(root, &["show", &format!("HEAD:{LOG}")])?.as_bytes(),
        macs.trim_ascii_end()
    );
    assert_eq!(
        git(root, &["status", "--porcelain", "--", "las-noches-largas"])?,
        ""
    );
    Ok(())
}

#[tokio::test(flavor = "multi_thread")]
async fn a_tree_created_while_the_mac_is_away_has_its_decisions_written_in_the_macs_record_at_the_next_sync()
-> Test {
    let world = world_synced().await?;
    world.phone.engine.create_tree(&a_new_tree())?;
    let unreachable = away(&world)?;
    let missed = world
        .phone
        .engine
        .sync_with_mac(&world.me, &unreachable, "iPhone de prueba", &|_| {})
        .await;
    assert!(missed.is_err(), "no Mac answered");
    assert_eq!(waiting(&world)?.len(), 1, "her decisions wait on the phone");
    assert!(!world.mac.path("las-noches-largas").exists());
    let report = world.sync().await?;
    assert_eq!((report.conflicts, report.recorded), (0, 1));
    assert_the_macs_record_holds_her_decisions(&world)?;
    assert!(waiting(&world)?.is_empty(), "nothing waits any more");
    // The work's hidden files still do not travel as files: only what she decided was carried.
    assert!(!world.mac.path("las-noches-largas/.vivarium/phone").exists());
    Ok(())
}

/// Asks the Mac to write a record, as the phone's sync does.
async fn send(world: &World, id: &str, record: &TreeRecord) -> Result<AiReply, Box<dyn Error>> {
    let mut session = world.phone.engine.session(&world.me, &world.target).await?;
    let call = AiCall::RecordTree {
        id: id.to_owned(),
        record: record.clone(),
    };
    Ok(session.ai(call).await?)
}

/// Creates the tree on the phone and says what of it waits for the Mac's record.
fn created(world: &World) -> Result<(String, TreeRecord), Box<dyn Error>> {
    world.phone.engine.create_tree(&a_new_tree())?;
    Ok(waiting(world)?.pop().ok_or("nothing waits")?)
}

/// The Mac's decision log for the tree and the version its history is at.
fn mac_record(world: &World) -> Result<(Vec<u8>, String), Box<dyn Error>> {
    Ok((
        world.mac.read(LOG)?,
        git(world.mac.root.path(), &["rev-parse", "HEAD"])?,
    ))
}

/// Asks again what the Mac wrote: with the same id (the answer was lost), and with another one (the Mac wrote the lines and lost its
/// memory of the id before it could keep it: the log tells it).
async fn assert_asked_again_it_writes_nothing(
    world: &World,
    id: &str,
    record: &TreeRecord,
) -> Test {
    for asked in [id, "otro-id"] {
        let reply = send(world, asked, record).await?;
        assert_eq!(reply, AiReply::Recorded { repeated: true }, "{asked}");
    }
    Ok(())
}

#[tokio::test(flavor = "multi_thread")]
async fn a_record_sent_again_a_lost_answer_or_a_second_sync_writes_nothing_twice() -> Test {
    let world = world_synced().await?;
    let (id, record) = created(&world)?;
    assert_eq!(world.sync().await?.recorded, 1);
    let written = mac_record(&world)?;
    assert_asked_again_it_writes_nothing(&world, &id, &record).await?;
    assert_eq!(world.sync().await?.recorded, 0);
    assert_eq!(
        mac_record(&world)?,
        written,
        "written once, and no version since"
    );
    Ok(())
}

/// Whether the Mac refused the record, and why.
async fn refused(world: &World, id: &str, record: &TreeRecord) -> Result<String, Box<dyn Error>> {
    match send(world, id, record).await? {
        AiReply::Refused { reason, .. } => Ok(reason),
        other => Ok(format!("{other:?}")),
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn the_mac_refuses_a_record_for_a_work_it_lacks_or_with_roots_its_kit_does_not_know() -> Test
{
    let world = world_synced().await?;
    let (_, mut record) = created(&world)?;
    // Before the sync the Mac has no such work, and the record waits for it.
    assert_eq!(refused(&world, "uno", &record).await?, "notFound");
    world.sync().await?;
    let written = world.mac.read(LOG)?;
    record.roots[0].idea.type_id = "Spaceship".to_owned();
    assert_eq!(refused(&world, "dos", &record).await?, "invalid");
    record.roots[0].idea.type_id = "Character".to_owned();
    record.date = "2026-12-21\n{\"kind\":\"copy\"}".to_owned();
    assert_eq!(refused(&world, "tres", &record).await?, "invalid");
    assert_eq!(world.mac.read(LOG)?, written);
    Ok(())
}

#[tokio::test(flavor = "multi_thread")]
async fn a_tree_with_no_root_decided_leaves_nothing_waiting_and_the_desktop_keeps_nothing() -> Test
{
    let world = world_synced().await?;
    let mut draft = a_new_tree();
    for card in &mut draft.roots {
        card.decision = RootDecision::Pending;
    }
    world.phone.engine.create_tree(&draft)?;
    assert!(waiting(&world)?.is_empty());
    assert_eq!(world.sync().await?.recorded, 0);
    assert!(!world.mac.path(LOG).exists());
    // The Mac's own creation keeps nothing for a phone.
    world.mac.engine.create_tree(&TreeDraft {
        details: TreeDetails {
            name: "Otra".to_owned(),
            ..draft.details.clone()
        },
        ..a_new_tree()
    })?;
    assert!(store::tree_records(world.mac.root.path()).is_empty());
    Ok(())
}
