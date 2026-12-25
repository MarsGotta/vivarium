//! A paired phone renames, pins, deletes and takes back a conversation of its Mac.

use super::*;
use crate::ai::chat::ConversationChange;
use crate::engine::lock;
use crate::mac_ai::{AiCall, AiReply};

const TALK: &str = "22222222-3333-4444-5555-666666666666";
const SAVED: &str = r#"{"version":1,"id":"22222222-3333-4444-5555-666666666666","title":"El faro","updatedAt":"2026-12-14T20:00:00+01:00","turns":[]}"#;

async fn with_a_talk() -> Result<World, Box<dyn Error>> {
    let world = world_synced().await?;
    let file = format!("work/.vivarium/conversations/{TALK}.json");
    write_all(world.mac.root.path(), &[(&file, SAVED.as_bytes().to_vec())])?;
    Ok(world)
}

fn rename(id: &str, title: &str) -> AiCall {
    AiCall::ChangeConversation {
        work_id: "work".to_owned(),
        conversation_id: id.to_owned(),
        change: ConversationChange::Rename {
            title: title.to_owned(),
        },
    }
}

fn delete() -> AiCall {
    AiCall::DeleteConversation {
        work_id: "work".to_owned(),
        conversation_id: TALK.to_owned(),
    }
}

/// The conversations of a reply, as name and whether each stands on top.
fn talks(reply: &AiReply) -> Vec<(String, bool)> {
    let AiReply::Conversations { items } = reply else {
        return vec![(format!("not the conversations: {reply:?}"), false)];
    };
    items
        .as_array()
        .into_iter()
        .flatten()
        .map(|one| {
            let title = one["title"].as_str().unwrap_or_default().to_owned();
            (title, one["pinned"].as_bool().unwrap_or(false))
        })
        .collect()
}

fn refused(reply: &AiReply, why: &str) -> bool {
    matches!(reply, AiReply::Refused { reason, .. } if reason == why)
}

#[tokio::test(flavor = "multi_thread")]
async fn a_phone_renames_pins_deletes_and_takes_back_a_conversation() -> Test {
    let world = with_a_talk().await?;
    let renamed = ask_ai(&world, rename(TALK, "  La  noche "), false).await?;
    assert_eq!(talks(&renamed), [("La noche".to_owned(), false)]);
    let pin = AiCall::ChangeConversation {
        work_id: "work".to_owned(),
        conversation_id: TALK.to_owned(),
        change: ConversationChange::Pin { pinned: true },
    };
    let pinned = ask_ai(&world, pin, false).await?;
    assert_eq!(talks(&pinned), [("La noche".to_owned(), true)]);
    let deleted = ask_ai(&world, delete(), false).await?;
    assert!(talks(&deleted).is_empty());
    let back = AiCall::RestoreConversation {
        work_id: "work".to_owned(),
        conversation_id: TALK.to_owned(),
    };
    let restored = ask_ai(&world, back, false).await?;
    assert_eq!(talks(&restored), [("La noche".to_owned(), true)]);
    Ok(())
}

/// Her own other work on the Mac is never taken from her: the phone's change waits.
#[tokio::test(flavor = "multi_thread")]
async fn a_change_waits_while_the_desktop_has_another_work_open() -> Test {
    let world = with_a_talk().await?;
    write_all(
        world.mac.root.path(),
        &[("otra/index.md", INDEX.as_bytes().to_vec())],
    )?;
    world.mac.engine.open_work("otra")?;
    world.mac.engine.serve_work("otra");
    let reply = ask_ai(&world, rename(TALK, "Otro nombre"), false).await?;
    assert!(refused(&reply, "busy"), "{reply:?}");
    assert_eq!(
        lock(&world.mac.engine.server).work_id.as_deref(),
        Some("otra")
    );
    Ok(())
}

#[tokio::test(flavor = "multi_thread")]
async fn a_conversation_being_answered_is_not_deleted() -> Test {
    let world = with_a_talk().await?;
    world.mac.engine.open_work("work")?;
    world.mac.engine.serve_work("work");
    lock(&world.mac.engine.server).chat =
        Some(crate::engine::chat::RunningChat::in_progress_for_test(TALK));
    let reply = ask_ai(&world, delete(), false).await?;
    assert!(refused(&reply, "replying"), "{reply:?}");
    let file = format!("work/.vivarium/conversations/{TALK}.json");
    assert!(world.mac.root.path().join(file).exists());
    Ok(())
}

#[tokio::test(flavor = "multi_thread")]
async fn a_wrong_id_and_a_name_that_is_not_one_change_nothing() -> Test {
    let world = with_a_talk().await?;
    for bad in [
        "../index",
        "/etc/hosts",
        "33333333-3333-4444-5555-666666666666",
    ] {
        let reply = ask_ai(&world, rename(bad, "Nombre"), false).await?;
        assert!(matches!(reply, AiReply::Refused { .. }), "{bad}: {reply:?}");
    }
    let long = "a".repeat(200);
    for name in ["  ", long.as_str()] {
        let reply = ask_ai(&world, rename(TALK, name), false).await?;
        assert!(refused(&reply, "invalid"), "{reply:?}");
    }
    let listed = AiCall::Conversations {
        work_id: "work".to_owned(),
    };
    let after = ask_ai(&world, listed, false).await?;
    assert_eq!(talks(&after), [("El faro".to_owned(), false)]);
    Ok(())
}
