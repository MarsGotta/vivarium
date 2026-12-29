//! E16 on the phone: what a sync brings that she did not do there.

use serde_json::json;

use super::*;
use crate::ai::chat::ChatAction;
use crate::mac_ai::{AiCall, AiReply};
use crate::outside_files::{OutsideKind, OutsideNotice};
use crate::proposed_changes::ChangeCard;

const TALK: &str = "4f9a1c2e-5b7d-4e8a-9c1f-2a3b4c5d6e7f";
const ROOT: &str = "work/roots/characters/nora.md";
const NORA: &str =
    "---\ntype: Character\ntitle: Nora\n---\n\nNora cuenta los barcos desde el muelle.\n";

fn told(world: &World) -> Vec<(String, String, OutsideKind)> {
    let notices: Vec<OutsideNotice> = world.phone.engine.take_arrived();
    notices
        .into_iter()
        .flat_map(|notice| notice.files)
        .map(|file| (file.id, file.name, file.change))
        .collect()
}

#[tokio::test(flavor = "multi_thread")]
async fn e16_the_first_copy_is_not_something_that_changed_outside() -> Test {
    let world = world_synced().await?;
    assert_eq!(told(&world), []);
    Ok(())
}

#[tokio::test(flavor = "multi_thread")]
async fn e16_texts_changed_added_and_removed_on_the_mac_are_told_once() -> Test {
    let world = world_synced().await?;
    write_all(
        world.mac.root.path(),
        &[
            (ROOT, NORA.as_bytes().to_vec()),
            (
                "work/index.md",
                b"---\nokf_version: \"0.3\"\ntitle: Mareas\n---\n\nUna.\n".to_vec(),
            ),
            ("work/branches/.hidden/x.md", b"nothing of hers\n".to_vec()),
            (
                "work/roots/characters/old.md",
                b"---\ntype: Character\nsuperseded_by: nora.md\n---\n".to_vec(),
            ),
        ],
    )?;
    fs::write(
        world.mac.path("work/branches/part-1.md"),
        format!("{TEXT}\nUna frase.\n"),
    )?;
    world.sync().await?;
    let mut said = told(&world);
    said.sort_by(|a, b| a.0.cmp(&b.0));
    assert_eq!(
        said,
        [
            (
                "branches/part-1.md".to_owned(),
                "Parte (I)".to_owned(),
                OutsideKind::Changed
            ),
            (
                "roots/characters/nora.md".to_owned(),
                "Nora".to_owned(),
                OutsideKind::New
            ),
        ]
    );
    assert_eq!(told(&world), [], "taken once");

    fs::remove_file(world.mac.path(ROOT))?;
    world.sync().await?;
    assert_eq!(
        told(&world),
        [(
            "roots/characters/nora.md".to_owned(),
            "Nora".to_owned(),
            OutsideKind::Missing
        )]
    );
    Ok(())
}

#[tokio::test(flavor = "multi_thread")]
async fn e16_what_she_changed_on_the_phone_is_never_listed() -> Test {
    let world = world_synced().await?;
    world.type_in_phone(0, "Esto lo escribí en el teléfono.")?;
    world.sync().await?;
    world.sync().await?;
    assert_eq!(told(&world), []);
    Ok(())
}

#[tokio::test(flavor = "multi_thread")]
async fn e16_what_changed_can_be_seen_and_put_back() -> Test {
    let world = world_synced().await?;
    let before = world.phone.text("work/branches/part-1.md")?;
    fs::write(
        world.mac.path("work/branches/part-1.md"),
        TEXT.replace("la del medio", "la otra"),
    )?;
    world.sync().await?;
    assert_eq!(told(&world).len(), 1);
    let passages = world
        .phone
        .engine
        .arrived_passages("work", "branches/part-1.md")?;
    assert_eq!(passages.len(), 1);
    world
        .phone
        .engine
        .take_back_arrived("work", "branches/part-1.md")?;
    assert_eq!(world.phone.text("work/branches/part-1.md")?, before);
    // It is a change of hers: the next sync takes it to the Mac.
    world.sync().await?;
    assert_eq!(world.mac.text("work/branches/part-1.md")?, before);
    Ok(())
}

/// A card of one change to Nora, in a conversation of the Mac's work.
fn card_on_the_mac(world: &World) -> Result<ChangeCard, Box<dyn Error>> {
    let card = json!({ "id": "c1", "rationale": "", "items": [{
        "change": { "kind": "root", "root": "roots/characters/nora.md",
            "edit": { "kind": "line", "line": "La que vigila el puerto." } },
        "status": "open", "names": {}, "undoable": false,
    }] });
    let conversation = json!({ "version": 1, "id": TALK, "title": "Nora",
        "updatedAt": "2026-12-11T10:00:00Z", "turns": [{ "id": "t1", "branch": null, "quote": null,
            "question": "?", "answer": "Sí.", "model": null, "reading": [], "stage": "done",
            "resetAt": null, "proposals": [], "branchProposals": [], "changes": [card] }] });
    write_all(
        world.mac.root.path(),
        &[
            (ROOT, NORA.as_bytes().to_vec()),
            (
                &format!("work/.vivarium/conversations/{TALK}.json"),
                serde_json::to_vec(&conversation)?,
            ),
        ],
    )?;
    Ok(serde_json::from_value(card)?)
}

#[tokio::test(flavor = "multi_thread")]
async fn e16_a_card_she_rejected_marks_nothing_as_hers() -> Test {
    let world = world_synced().await?;
    let card = card_on_the_mac(&world)?;
    world.mac.engine.open_work("work")?;
    world.mac.engine.serve_work("work");
    world.sync().await?;
    let _ = told(&world);
    let reject = AiCall::Decide {
        work_id: "work".to_owned(),
        conversation_id: TALK.to_owned(),
        proposal_id: card.id,
        action: ChatAction::Reject { reason: None },
    };
    let reply = ask_ai(&world, reject, true).await?;
    assert!(matches!(reply, AiReply::Conversation { .. }), "{reply:?}");
    fs::write(
        world.mac.path(ROOT),
        format!("{NORA}\nUna frase del Mac.\n"),
    )?;
    world.sync().await?;
    let said: Vec<String> = told(&world).into_iter().map(|(id, ..)| id).collect();
    assert!(
        said.contains(&"roots/characters/nora.md".to_owned()),
        "{said:?}"
    );
    Ok(())
}
