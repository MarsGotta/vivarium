//! The settings of Ajustes that are the Mac's, both halves in this process: her dictionary and the norm rules changed on the Mac once
//! for each request, a change on the phone made at once and kept as one request for the Mac, and what the Mac answers kept on the phone.
//! The models of the tasks are asked over real sockets in the bridge's tests, where the Mac's question about Codex meets no real one.

use std::error::Error;
use std::fs;
use std::path::Path;
use std::sync::mpsc;

use serde_json::{Value, json};

use super::Engine;
use super::phone_ai::QueuedKind;
use crate::language::{SpellingEdit, SpellingSettings};
use crate::mac_ai::{AiCall, AiContext, AiReply};
use crate::payload::NormKind;

type Test = Result<(), Box<dyn Error>>;

fn space() -> Result<tempfile::TempDir, Box<dyn Error>> {
    let root = tempfile::tempdir()?;
    fs::write(
        root.path().join("vivarium.yml"),
        "vivarium: 1\nkind: author-space\n",
    )?;
    Ok(root)
}

fn mac(root: &Path) -> Result<Engine, Box<dyn Error>> {
    let (sender, _events) = mpsc::channel();
    let engine = Engine::start(sender, || "2026-12-21T10:00:00Z".to_owned())?;
    engine.open_space(root);
    Ok(engine)
}

fn phone(root: &Path) -> Result<Engine, Box<dyn Error>> {
    let (sender, _events) = mpsc::channel();
    let engine = Engine::start_on_phone(sender, || "2026-12-21T10:00:00Z".to_owned())?;
    engine.open_space(root);
    Ok(engine)
}

fn add(word: &str) -> SpellingEdit {
    SpellingEdit::Add {
        word: word.to_owned(),
    }
}

fn spelling(id: &str, edits: Vec<SpellingEdit>) -> AiCall {
    AiCall::Spelling {
        id: id.to_owned(),
        edits,
    }
}

fn settings_of(reply: &AiReply) -> Result<SpellingSettings, Box<dyn Error>> {
    match reply {
        AiReply::Spelling { settings } => Ok(serde_json::from_value(settings.clone())?),
        other => Err(format!("not the settings: {other:?}").into()),
    }
}

#[test]
fn the_mac_makes_her_spelling_changes_in_order_once_and_answers_how_they_are() -> Test {
    let root = space()?;
    let hub = tempfile::tempdir()?;
    let engine = mac(root.path())?;
    let id = crate::space::keep_id(root.path(), None)?;
    let context = AiContext {
        folder: hub.path(),
        device: "iPhone de prueba",
        space: Some(&id),
    };
    let edits = vec![
        add("Tidewater"),
        add("faro"),
        SpellingEdit::Remove {
            word: "faro".to_owned(),
        },
        SpellingEdit::NormRule {
            rule: NormKind::Dash,
            enabled: false,
        },
    ];
    let reply = engine.serve_phone_ai(&context, spelling("phone-1", edits.clone()));
    let answered = settings_of(&reply)?;
    assert_eq!(answered.words, ["Tidewater"]);
    assert_eq!(answered.norm_disabled, [NormKind::Dash]);
    assert_eq!(engine.spelling_settings(None)?, answered, "kept on the Mac");
    // She took the word out on the Mac since; the same request, asked again after a lost answer, leaves her choice.
    engine.spelling_settings(Some(SpellingEdit::Remove {
        word: "Tidewater".to_owned(),
    }))?;
    let again = settings_of(&engine.serve_phone_ai(&context, spelling("phone-1", edits)))?;
    assert!(again.words.is_empty(), "{again:?}");
    Ok(())
}

#[test]
fn a_spelling_read_changes_nothing_and_a_change_the_desktop_refuses_is_refused() -> Test {
    let root = space()?;
    let hub = tempfile::tempdir()?;
    let engine = mac(root.path())?;
    let id = crate::space::keep_id(root.path(), None)?;
    let context = AiContext {
        folder: hub.path(),
        device: "iPhone de prueba",
        space: Some(&id),
    };
    let read = settings_of(&engine.serve_phone_ai(&context, spelling("phone-2", Vec::new())))?;
    assert_eq!(read, SpellingSettings::default());
    assert!(!root.path().join(".vivarium/space.json").exists());
    let refused = engine.serve_phone_ai(&context, spelling("phone-3", vec![add("dos palabras")]));
    assert!(
        matches!(&refused, AiReply::Refused { reason, .. } if reason == "invalid"),
        "{refused:?}"
    );
    Ok(())
}

#[test]
fn a_change_on_the_phone_is_kept_at_once_and_waits_for_the_mac_as_one_request() -> Test {
    let root = space()?;
    let engine = phone(root.path())?;
    let kept = engine.change_spelling(add("Nora"))?;
    assert_eq!(
        kept.words,
        ["Nora"],
        "the phone's spelling follows it at once"
    );
    let first = engine.ai_queue()?;
    assert_eq!(first.len(), 1);
    engine.change_spelling(add("Theo"))?;
    let queue = engine.ai_queue()?;
    assert_eq!(queue.len(), 1, "one request holds every change");
    let item = &queue[0];
    assert_eq!(item.kind, QueuedKind::Spelling);
    assert_ne!(
        item.id, first[0].id,
        "a newer request takes the place of the one before"
    );
    let AiCall::Spelling { edits, .. } = &item.call else {
        return Err("not a spelling request".into());
    };
    let words: Vec<Value> = edits
        .iter()
        .map(serde_json::to_value)
        .collect::<Result<_, _>>()?;
    assert_eq!(
        words,
        [
            json!({"kind": "add", "word": "Nora"}),
            json!({"kind": "add", "word": "Theo"})
        ]
    );
    assert!(
        engine.change_spelling(add("dos palabras")).is_err(),
        "the desktop's rule"
    );
    assert_eq!(engine.ai_queue()?.len(), 1);
    Ok(())
}

#[test]
fn the_macs_answer_becomes_the_phones_with_what_still_waits_laid_over_it() -> Test {
    let root = space()?;
    let engine = phone(root.path())?;
    engine.set_voice_polish(true)?;
    engine.change_spelling(add("Theo"))?;
    let theirs = json!({"enabled": true, "words": ["Iris"], "normDisabled": ["quotes"]});
    engine.keep_from_mac(&AiReply::Spelling { settings: theirs });
    let now = engine.spelling_settings(None)?;
    assert_eq!(now.words, ["Iris", "Theo"]);
    assert_eq!(now.norm_disabled, [NormKind::Quotes]);
    assert!(engine.voice()?.polish, "the other settings stay");
    // Once the Mac took it, its answer is the whole of it.
    let queued = engine.ai_queue()?;
    engine.ai_dequeue(&queued[0].id, false)?;
    let theirs = json!({"enabled": false, "words": ["Iris", "Theo"], "normDisabled": []});
    engine.keep_from_mac(&AiReply::Spelling { settings: theirs });
    let now = engine.spelling_settings(None)?;
    assert!(!now.enabled);
    assert!(now.norm_disabled.is_empty());
    Ok(())
}

#[test]
fn the_models_the_mac_said_are_kept_on_the_phone_and_only_there() -> Test {
    let root = space()?;
    let engine = phone(root.path())?;
    assert_eq!(engine.mac_models()?, None);
    let routes =
        json!([{"task": "chat", "chosen": {"model": "opus", "effort": null, "fallback": []}}]);
    engine.keep_from_mac(&AiReply::Models {
        routes: routes.clone(),
    });
    assert_eq!(engine.mac_models()?, Some(routes));
    let other = space()?;
    let desktop = mac(other.path())?;
    desktop.keep_from_mac(&AiReply::Models { routes: json!([]) });
    assert_eq!(desktop.mac_models()?, None);
    assert!(!other.path().join(".vivarium/phone").exists());
    Ok(())
}
