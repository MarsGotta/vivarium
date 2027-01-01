//! E83 and E84 from the phone: what the Mac says of the second reading of a part, and what the phone keeps when she approves
//! without it.

use serde_json::Value;

use super::desk::open_on_the_desktop;
use super::*;
use crate::phone::host::ai::{AiCall, AiReply, SecondReadingAsk};
use crate::team::review::{SecondReadingSkip, SecondReadingTrigger};

fn asked(id: &str, ask: SecondReadingAsk) -> AiCall {
    AiCall::SecondReading {
        id: id.to_owned(),
        work_id: "work".to_owned(),
        claude: true,
        codex: true,
        ask,
    }
}

fn read_part() -> SecondReadingAsk {
    SecondReadingAsk::Read {
        branch_id: PART.to_owned(),
    }
}

fn said(reply: AiReply) -> Result<(bool, Value, Value), Box<dyn Error>> {
    match reply {
        AiReply::SecondReading {
            enabled,
            offer,
            run,
        } => Ok((enabled, offer, run)),
        other => Err(format!("not a second reading: {other:?}").into()),
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn e83_the_phone_learns_who_would_read_and_turns_the_reading_off() -> Test {
    let world = world_synced().await?;
    open_on_the_desktop(&world)?;
    let (enabled, offer, run) = said(ask_ai(&world, asked("a", read_part()), true).await?)?;
    assert!(enabled);
    assert_eq!(offer["reader"], "claude");
    assert_eq!(run, Value::Null);
    let off = SecondReadingAsk::Setting {
        enabled: Some(false),
    };
    assert!(!said(ask_ai(&world, asked("b", off), true).await?)?.0);
    let (enabled, _, _) = said(ask_ai(&world, asked("c", read_part()), true).await?)?;
    assert!(!enabled, "what she chose is kept");
    Ok(())
}

#[tokio::test(flavor = "multi_thread")]
async fn e84_approving_without_the_reading_reaches_the_macs_history_once() -> Test {
    let world = world_synced().await?;
    for _ in 0..2 {
        world.phone.engine.phone_unread(
            "work",
            PART,
            SecondReadingSkip::Declined,
            SecondReadingTrigger::Approve,
        );
    }
    world.sync().await?;
    world.sync().await?;
    let log = world.mac.text("work/.vivarium/decisions.jsonl")?;
    let lines: Vec<&str> = log
        .lines()
        .filter(|line| line.contains("secondReading"))
        .collect();
    assert_eq!(lines.len(), 1, "{log}");
    assert!(lines[0].contains("declined"), "{log}");
    Ok(())
}
