//! A card answered on the phone.

use super::*;

fn from_the_phone(room: &Room, call: AiCall) -> Result<Conversation, Box<dyn Error>> {
    let root = room.work.parent().ok_or("no space")?;
    let space = space::keep_id(root, None)?;
    let context = AiContext {
        folder: room.work.as_path(),
        device: "iPhone de prueba",
        space: Some(&space),
    };
    match room.engine.serve_phone_ai(&context, call) {
        AiReply::Conversation { conversation } => Ok(serde_json::from_value(conversation)?),
        other => Err(format!("{other:?}").into()),
    }
}

fn accept_on_the_phone(card: &ChangeCard, words: &str) -> AiCall {
    AiCall::Decide {
        work_id: WORK.to_owned(),
        conversation_id: CONVERSATION.to_owned(),
        proposal_id: card.id.clone(),
        action: ChatAction::Apply {
            words: vec![Some(words.to_owned())],
            shown: Box::new(card.clone()),
        },
    }
}

#[tokio::test]
async fn a_phone_accepts_a_card_with_her_words_and_takes_it_back_through_the_mac() -> Test {
    let room = room().await?;
    room.reads(&[NORA]).await?;
    let first = room.read(NORA)?;
    let changes = json!([{ "root": NORA, "action": "add", "name": "Voz", "holds": "text" }]);
    let card = room.card("property", changes).await?;
    let accepted = from_the_phone(&room, accept_on_the_phone(&card, "Timbre"))?;
    assert_eq!(statuses(&accepted), [ChatDecision::Accepted]);
    assert!(room.read(NORA)?.contains("Timbre"));
    let undo = AiCall::Undo {
        work_id: WORK.to_owned(),
        conversation_id: CONVERSATION.to_owned(),
        proposal_id: card.id,
    };
    assert_eq!(
        statuses(&from_the_phone(&room, undo)?),
        [ChatDecision::Open]
    );
    assert_eq!(room.read(NORA)?, first);
    Ok(())
}
