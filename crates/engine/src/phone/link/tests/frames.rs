//! One frame of each kind as it was recorded on the wire: a phone paired with this Mac may be of an earlier build of the same
//! protocol, so not one byte of what travels may change with the code that writes it.

use serde_json::value::to_raw_value;

use super::*;
use crate::phone::host::ai::{AiCall, AiReply};
use crate::phone::host::bring_in::{BringInCall, BringInReply};
use crate::phone::host::{ai as team, bring_in as bringing};
use crate::phone::rounds::{self, Call, Reply};

type Frame = Result<(), Box<dyn std::error::Error>>;

fn step<T: serde::Serialize>(channel: &str, space: Option<&str>, call: &T) -> wire::Request {
    wire::Request::Step(wire::Asked {
        channel: channel.to_owned(),
        space: space.map(str::to_owned),
        call: to_raw_value(call).unwrap_or_default(),
    })
}

fn asked(space: Option<&str>, call: Call) -> wire::Request {
    step(rounds::CHANNEL, space, &call)
}

fn asked_of_the_team(call: AiCall) -> wire::Request {
    step(team::CHANNEL, Some("s1"), &call)
}

fn asked_to_bring_in(call: BringInCall) -> wire::Request {
    step(bringing::CHANNEL, None, &call)
}

fn told<T: serde::Serialize>(channel: &str, reply: &T) -> wire::Response {
    wire::Response::Step(wire::Told {
        channel: channel.to_owned(),
        reply: to_raw_value(reply).unwrap_or_default(),
    })
}

fn said(reply: Reply) -> wire::Response {
    told(rounds::CHANNEL, &reply)
}

fn said_by_the_team(reply: AiReply) -> wire::Response {
    told(team::CHANNEL, &reply)
}

fn said_of_bringing_in(reply: BringInReply) -> wire::Response {
    told(bringing::CHANNEL, &reply)
}

/// The frame reads as what was recorded, and what was recorded is read back as a frame that writes it again.
fn holds<T: serde::Serialize + serde::de::DeserializeOwned>(frame: &T, recorded: &str) -> Frame {
    assert_eq!(serde_json::to_string(frame)?, recorded);
    let read: T = serde_json::from_slice(recorded.as_bytes())?;
    assert_eq!(serde_json::to_string(&read)?, recorded);
    Ok(())
}

#[test]
fn what_a_phone_asks_is_written_byte_for_byte_as_recorded() -> Frame {
    let pair = wire::Request::Link(wire::Knock::Pair {
        token: "t".to_owned(),
        name: "iPhone".to_owned(),
    });
    holds(&pair, r#"{"type":"pair","token":"t","name":"iPhone"}"#)?;
    let hello = wire::Request::Link(wire::Knock::Hello);
    holds(&hello, r#"{"type":"hello"}"#)?;
    holds(
        &asked(None, Call::NoteDigests),
        r#"{"type":"sync","space":null,"call":{"type":"noteDigests"}}"#,
    )?;
    let trash = Call::Trash {
        folder: "tidewater".to_owned(),
    };
    holds(
        &asked(Some("s1"), trash),
        r#"{"type":"sync","space":"s1","call":{"type":"trash","folder":"tidewater"}}"#,
    )?;
    let talks = AiCall::Conversations {
        work_id: "tidewater".to_owned(),
    };
    holds(
        &asked_of_the_team(talks),
        r#"{"type":"ai","space":"s1","call":{"type":"conversations","workId":"tidewater"}}"#,
    )?;
    holds(
        &asked_to_bring_in(BringInCall::Offers),
        r#"{"type":"bringIn","space":null,"call":{"type":"offers"}}"#,
    )
}

#[test]
fn what_a_mac_answers_is_written_byte_for_byte_as_recorded() -> Frame {
    let paired = wire::Response::Link(wire::Notice::Paired {
        name: "Mac".to_owned(),
    });
    holds(&paired, r#"{"type":"paired","name":"Mac"}"#)?;
    let hello = wire::Response::Link(wire::Notice::Hello {
        protocol: 10,
        name: "Mac".to_owned(),
        claude: true,
        codex: false,
        known: true,
        space: None,
    });
    holds(
        &hello,
        r#"{"type":"hello","protocol":10,"name":"Mac","claude":true,"codex":false,"known":true,"space":null}"#,
    )?;
    let refused = wire::Response::Link(wire::Notice::Refused);
    holds(&refused, r#"{"type":"refused"}"#)?;
    holds(
        &said(Reply::refused("busy")),
        r#"{"type":"sync","reply":{"type":"refused","reason":"busy"}}"#,
    )?;
    holds(
        &said_by_the_team(AiReply::refused("busy")),
        r#"{"type":"ai","reply":{"type":"refused","reason":"busy","detail":""}}"#,
    )?;
    holds(
        &said_of_bringing_in(BringInReply::refused("busy")),
        r#"{"type":"bringIn","reply":{"type":"refused","reason":"busy","detail":""}}"#,
    )?;
    holds::<wire::Response>(&wire::Notice::Unknown.into(), r#"{"type":"unknown"}"#)?;
    holds::<wire::Response>(&wire::Notice::Unpaired.into(), r#"{"type":"unpaired"}"#)?;
    holds::<wire::Response>(&wire::Notice::TooBig.into(), r#"{"type":"tooBig"}"#)
}
