//! E16 on the phone: what a sync brings that she did not do there.

use std::sync::Mutex;

use serde_json::json;

use super::*;
use crate::phone::ai::Queued;
use crate::phone::host::ai::{AiCall, AiContext, AiReply};
use crate::team::chat::ChatAction;
use crate::team::drafts::DraftAction;
use crate::team::proposals::ChangeCard;
use crate::writing::outside_files::{OutsideKind, OutsideNotice};

const TALK: &str = "4f9a1c2e-5b7d-4e8a-9c1f-2a3b4c5d6e7f";
const ROOT: &str = "work/roots/characters/nora.md";
const NORA: &str =
    "---\ntype: Character\ntitle: Nora\n---\n\nNora cuenta los barcos desde el muelle.\n";

type Told = (String, String, OutsideKind);

fn one(id: &str, name: &str, change: OutsideKind) -> Told {
    (id.to_owned(), name.to_owned(), change)
}

fn told(world: &World) -> Vec<Told> {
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
            one("branches/part-1.md", "Parte (I)", OutsideKind::Changed),
            one("roots/characters/nora.md", "Nora", OutsideKind::New),
        ]
    );
    assert_eq!(told(&world), [], "taken once");

    fs::remove_file(world.mac.path(ROOT))?;
    world.sync().await?;
    let gone = one("roots/characters/nora.md", "Nora", OutsideKind::Missing);
    assert_eq!(told(&world), [gone]);
    Ok(())
}

#[tokio::test(flavor = "multi_thread")]
async fn e16_a_text_moved_and_written_since_the_last_sync_says_where_it_was() -> Test {
    let world = world_synced().await?;
    let [from, to] =
        ["part-1.md", "two/part-1.md"].map(|file| world.mac.path(&format!("work/branches/{file}")));
    fs::create_dir_all(world.mac.path("work/branches/two"))?;
    fs::write(to, TEXT.replace("la del medio", "la otra"))?;
    fs::remove_file(from)?;
    world.sync().await?;
    let notices = world.phone.engine.take_arrived();
    let files: Vec<_> = notices.iter().flat_map(|notice| &notice.files).collect();
    let [file] = files[..] else {
        return Err(format!("{files:?}").into());
    };
    assert_eq!(file.id, "branches/two/part-1.md");
    assert_eq!(file.was.as_deref(), Some("branches/part-1.md"));
    assert_eq!(file.change, OutsideKind::Changed);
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

/// She asks for a draft of the first part, which the Mac moves before it takes the request.
fn a_draft_waits_and_the_mac_moves_its_part(world: &World) -> Test {
    let engine = &world.phone.engine;
    let shown = engine.open_branch("work", "branches/part-1.md")?;
    let block = shown.blocks.first().ok_or("no paragraph")?.id();
    let action = DraftAction::Request {
        cursor: Some(serde_json::from_value(
            json!({"blockId": block, "offset": 0}),
        )?),
        direction: "Iris sube al faro.".to_owned(),
        model: None,
    };
    let call = AiCall::Draft {
        id: String::new(),
        work_id: "work".to_owned(),
        branch_id: "branches/part-1.md".to_owned(),
        action,
        anchor: None,
    };
    engine.ai_enqueue(call, "branches/part-1.md")?;
    engine.close_work();
    fs::create_dir_all(world.mac.path("work/branches/two"))?;
    fs::rename(
        world.mac.path("work/branches/part-1.md"),
        world.mac.path("work/branches/two/part-1.md"),
    )?;
    Ok(())
}

/// The places a request names: the one the queue is shown by, and the one the Mac is asked about.
fn places(item: &Queued) -> [&str; 2] {
    let asked = match &item.call {
        AiCall::Draft { branch_id, .. } => branch_id,
        _ => "not a draft",
    };
    [&item.branch_id, asked]
}

#[tokio::test(flavor = "multi_thread")]
async fn a_request_that_waits_for_a_part_the_mac_moved_goes_where_the_part_is_now() -> Test {
    let world = world_synced().await?;
    a_draft_waits_and_the_mac_moves_its_part(&world)?;
    world.sync().await?;
    let queue = world.phone.engine.ai_queue()?;
    assert_eq!(places(&queue[0]), ["branches/two/part-1.md"; 2]);
    Ok(())
}

/// A Mac that keeps what its team is asked, and takes it.
struct Asked {
    inner: Engine,
    calls: Arc<Mutex<Vec<AiCall>>>,
}

impl Double for Asked {
    fn serve(&self, context: &SyncContext<'_>, call: Call) -> Reply {
        self.inner.serve(context, call)
    }

    fn serve_ai(&self, _: &AiContext<'_>, call: AiCall) -> AiReply {
        if let Ok(mut calls) = self.calls.lock() {
            calls.push(call);
        }
        AiReply::Started {
            conversation_id: "draft".to_owned(),
            repeated: false,
        }
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn a_move_the_sync_of_a_flush_brings_is_the_place_the_mac_is_asked_about() -> Test {
    let calls = Arc::new(Mutex::new(Vec::new()));
    let kept = Arc::clone(&calls);
    let host = |inner| Arc::new(Asked { inner, calls: kept }) as Arc<dyn Double>;
    let world = world_with(host).await?;
    world.sync().await?;
    a_draft_waits_and_the_mac_moves_its_part(&world)?;
    let phone = &world.phone.engine;
    let flushed = phone.ai_flush(&world.me, &world.target, "iPhone de prueba", &|_| {});
    let flushed = flushed.await?;
    let sent: Vec<&str> = flushed
        .sent
        .iter()
        .map(|one| one.branch_id.as_str())
        .collect();
    assert_eq!(sent, ["branches/two/part-1.md"]);
    let calls = calls.lock().map_err(|_| "no calls")?;
    let asked = calls.iter().find_map(|call| match call {
        AiCall::Draft { branch_id, .. } => Some(branch_id.as_str()),
        _ => None,
    });
    assert_eq!(asked, Some("branches/two/part-1.md"));
    Ok(())
}

fn moved(from: &str, to: &str) -> (String, String) {
    (from.to_owned(), to.to_owned())
}

/// She accepted a draft there, so the part the sync brings is no news to her; where it went still is.
#[tokio::test(flavor = "multi_thread")]
async fn a_move_the_mac_made_for_her_is_still_told_to_what_waits_on_the_phone() -> Test {
    let world = world_synced().await?;
    let accepted = AiCall::Draft {
        id: String::new(),
        work_id: "work".to_owned(),
        branch_id: "branches/two/part-1.md".to_owned(),
        action: DraftAction::Accept {
            id: TALK.to_owned(),
        },
        anchor: None,
    };
    let answer = AiReply::Draft { state: json!({}) };
    world.phone.engine.note_hers(&accepted, &answer);
    let [from, to] = ["work/branches/part-1.md", "work/branches/two/part-1.md"];
    fs::create_dir_all(world.mac.path("work/branches/two"))?;
    fs::rename(world.mac.path(from), world.mac.path(to))?;
    world.sync().await?;
    assert_eq!(told(&world), []);
    assert_eq!(world.phone.engine.take_moved(), [moved(from, to)]);
    assert_eq!(world.phone.engine.take_moved(), [], "taken once");
    Ok(())
}

#[tokio::test(flavor = "multi_thread")]
async fn a_work_whose_folder_has_another_name_is_told_as_one_move() -> Test {
    let world = world_synced().await?;
    fs::rename(world.mac.path("work"), world.mac.path("obra"))?;
    world.sync().await?;
    assert_eq!(world.phone.engine.take_moved(), [moved("work", "obra")]);
    Ok(())
}
