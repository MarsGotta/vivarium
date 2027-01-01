//! Which author space a phone and its Mac talk about: a Mac that has another one open takes nothing in and takes nothing off the phone,
//! whatever the phone asks, and what waits on the phone goes to its own space when the Mac opens it again.

use super::*;
use crate::base::base64;
use crate::base::locks::lock;
use crate::phone::host::ai::{AiCall, AiReply};
use crate::phone::host::bring_in::{BringInCall, BringInReply};
use crate::phone::link;
use crate::team::api::room::Lane;
use crate::team::chat::Conversation;
use crate::team::runs::MonitoredRun;

const P1: &str = "work/branches/part-1.md";
const HERS: &str = "Lo último que escribí en el tren.";

fn other_space(files: &[(&str, &str)]) -> Result<tempfile::TempDir, Box<dyn Error>> {
    let other = tempfile::tempdir()?;
    let mut all = vec![("vivarium.yml", SPACE.as_bytes().to_vec())];
    all.extend(
        files
            .iter()
            .map(|(path, text)| (*path, text.as_bytes().to_vec())),
    );
    write_all(other.path(), &all)?;
    git(other.path(), &["init", "--quiet", "--initial-branch=main"])?;
    git(other.path(), &["add", "-A"])?;
    git(other.path(), &["commit", "--quiet", "-m", "Primera"])?;
    Ok(other)
}

fn copy_of(root: &Path) -> Result<tempfile::TempDir, Box<dyn Error>> {
    let copy = tempfile::tempdir()?;
    let done = Command::new("cp")
        .arg("-R")
        .arg(format!("{}/.", root.display()))
        .arg(copy.path())
        .status()?;
    if done.success() {
        Ok(copy)
    } else {
        Err("not copied".into())
    }
}

/// The phone as one that paired before spaces had an id.
fn forget_the_id(phone: &Side) -> Test {
    Ok(fs::remove_file(phone.path(".vivarium/phone/space"))?)
}

fn is_other_space<T: std::fmt::Debug>(answer: &Result<T, SyncError>) -> bool {
    matches!(answer, Err(SyncError::Refused(reason)) if reason == "otherSpace")
}

/// Syncs with the Mac on `other`: refused, with every file of both sides as it was and nothing written in the other space.
async fn assert_refused_on(world: &World, other: &Path) -> Test {
    world.mac.engine.open_space(other);
    let (phone, theirs) = (tree(world.phone.root.path())?, tree(other)?);
    let answer = world.sync().await;
    assert!(is_other_space(&answer), "{answer:?}");
    assert_eq!(tree(world.phone.root.path())?, phone);
    assert_eq!(tree(other)?, theirs);
    assert!(
        !other.join(".vivarium").exists(),
        "the Mac wrote in the other space"
    );
    assert_eq!(git(other, &["rev-list", "--count", "HEAD"])?, "1");
    Ok(())
}

#[tokio::test(flavor = "multi_thread")]
async fn a_mac_open_on_another_space_takes_nothing_in_and_takes_nothing_off_the_phone() -> Test {
    let world = world_synced().await?;
    world.type_in_phone(0, HERS)?;
    assert_refused_on(&world, other_space(&[])?.path()).await?;
    let other = other_space(&[("prueba/index.md", INDEX)])?;
    assert_refused_on(&world, other.path()).await?;
    // Another space with a work of the same name.
    let other = other_space(&[("work/index.md", INDEX), (P1, "Otra historia.\n")])?;
    assert_refused_on(&world, other.path()).await
}

#[tokio::test(flavor = "multi_thread")]
async fn what_she_wrote_while_the_mac_had_another_space_open_goes_to_its_own_when_it_is_back()
-> Test {
    let world = world_synced().await?;
    world.type_in_phone(0, HERS)?;
    assert_refused_on(&world, other_space(&[])?.path()).await?;
    assert_eq!(world.phone.engine.sync_state()?.files, 1, "it still waits");
    world.mac.engine.open_space(world.mac.root.path());
    world.sync().await?;
    assert!(world.mac.text(P1)?.contains(HERS));
    assert!(world.phone.text(P1)?.contains(HERS));
    Ok(())
}

/// Another Mac, on the space at `root`, that the same phone pairs with.
async fn pair_with_another_mac(
    world: &mut World,
    root: tempfile::TempDir,
) -> Result<(Side, Hub, tempfile::TempDir), Box<dyn Error>> {
    let (events, receiver) = mpsc::channel();
    let engine = Engine::start(events, || "2026-12-22T10:00:00Z".to_owned())?;
    engine.open_space(root.path());
    let folder = tempfile::tempdir()?;
    let hub = open_hub(folder.path(), Arc::new(engine.clone()))?;
    (world.me, world.target) = pair_phone(&hub).await?;
    let side = Side {
        engine,
        root,
        _events: receiver,
    };
    Ok((side, hub, folder))
}

#[tokio::test(flavor = "multi_thread")]
async fn a_phone_with_works_paired_with_a_new_mac_on_an_empty_space_keeps_them() -> Test {
    for knows_the_id in [true, false] {
        let mut world = world_synced().await?;
        if !knows_the_id {
            forget_the_id(&world.phone)?;
        }
        let before = tree(world.phone.root.path())?;
        let (new, _hub, _folder) = pair_with_another_mac(&mut world, other_space(&[])?).await?;
        let answer = world.sync().await;
        assert!(is_other_space(&answer), "{answer:?}");
        assert_eq!(tree(world.phone.root.path())?, before);
        assert_eq!(tree(new.root.path())?.len(), 1);
    }
    Ok(())
}

/// Her own space on the new Mac: the folder was copied there, or came back from its versions without what `.vivarium` held.
#[tokio::test(flavor = "multi_thread")]
async fn a_phone_goes_on_with_its_space_on_a_new_mac() -> Test {
    for from_its_versions in [false, true] {
        let mut world = world_synced().await?;
        let id = world.phone.engine.linked_space();
        let copy = copy_of(world.mac.root.path())?;
        if from_its_versions {
            fs::remove_dir_all(copy.path().join(".vivarium"))?;
        }
        let (new, _hub, _folder) = pair_with_another_mac(&mut world, copy).await?;
        world.type_in_phone(0, HERS)?;
        world.sync().await?;
        assert!(new.text(P1)?.contains(HERS));
        assert_eq!(new.engine.space_id(), id, "the space keeps its one id");
    }
    Ok(())
}

#[tokio::test(flavor = "multi_thread")]
async fn a_phone_paired_before_the_id_learns_it_from_its_own_space_and_from_no_other() -> Test {
    let world = world_synced().await?;
    let id = world.phone.engine.linked_space();
    assert!(id.is_some());
    forget_the_id(&world.phone)?;
    world.type_in_phone(0, HERS)?;
    assert_refused_on(&world, other_space(&[("work/index.md", INDEX)])?.path()).await?;
    assert_eq!(world.phone.engine.linked_space(), None);
    world.mac.engine.open_space(world.mac.root.path());
    world.sync().await?;
    assert!(world.mac.text(P1)?.contains(HERS));
    assert_eq!(world.phone.engine.linked_space(), id);
    Ok(())
}

#[tokio::test(flavor = "multi_thread")]
async fn the_id_is_made_once_is_told_at_hello_and_is_in_none_of_her_files() -> Test {
    let world = world().await?;
    let hello = || link::hello(&world.me, &world.target);
    assert_eq!(hello().await?.space, None, "nobody needed one yet");
    world.sync().await?;
    let id = world.phone.engine.linked_space().ok_or("no id")?;
    assert_eq!(hello().await?.space.as_ref(), Some(&id));
    world.type_in_phone(0, HERS)?;
    world.sync().await?;
    assert_eq!(world.phone.engine.linked_space().as_ref(), Some(&id));
    recorded_nowhere(&world)?;
    nobodys_file_holds(&world, &id)
}

/// Her repository has nothing left to record because of the id, and no version holds it.
fn recorded_nowhere(world: &World) -> Test {
    let (root, id_file) = (world.mac.root.path(), ".vivarium/space/id");
    assert!(world.mac.path(id_file).exists());
    let left = git(root, &["status", "--porcelain", "-uall"])?;
    assert!(!left.contains("space/"), "{left}");
    let recorded = git(root, &["log", "--all", "--name-only", "--format="])?;
    assert!(!recorded.contains(id_file), "{recorded}");
    Ok(())
}

fn nobodys_file_holds(world: &World, id: &str) -> Test {
    for side in [&world.mac, &world.phone] {
        for (path, bytes) in tree(side.root.path())? {
            assert!(
                !String::from_utf8_lossy(&bytes).contains(id),
                "{path} holds the id"
            );
        }
    }
    Ok(())
}

/// What the phone's screens ask of the Mac's team, one of each kind.
fn every_ai_call() -> Result<Vec<AiCall>, Box<dyn Error>> {
    let work = || "work".to_owned();
    let record = serde_json::json!({"kind": "keepAlias", "workId": "work", "alias": "x"});
    Ok(vec![
        AiCall::Conversations { work_id: work() },
        AiCall::DraftState {
            work_id: work(),
            branch_id: PART.to_owned(),
        },
        AiCall::Polish {
            id: "p1".to_owned(),
            polish: Some(true),
        },
        AiCall::Attribution {
            work_id: work(),
            document: "reglas.md".to_owned(),
            seen: 0,
        },
        AiCall::Record {
            id: "r1".to_owned(),
            record: serde_json::from_value(record)?,
        },
    ])
}

/// What a sync asks, one step of each kind.
fn every_sync_call() -> Vec<Call> {
    vec![
        Call::Read {
            path: "vivarium.yml".to_owned(),
            offset: 0,
            base: None,
        },
        Call::NoteDigests,
        Call::Took {
            id: "one".to_owned(),
            base: String::new(),
        },
        Call::Put {
            hash: store::hash(b"x"),
            offset: 0,
            total: 1,
            data: base64::encode(b"x"),
        },
    ]
}

type Answered = Result<String, SyncError>;

fn answered<T: std::fmt::Debug>(reply: T, refused: Option<String>) -> Answered {
    refused.map_or_else(
        || Ok(format!("{reply:?}")),
        |reason| Err(SyncError::Refused(reason)),
    )
}

async fn ask_every_way(world: &World) -> Result<Vec<Answered>, Box<dyn Error>> {
    let mut answers = ask_the_team(world).await?;
    answers.extend(ask_to_sync(world).await?);
    Ok(answers)
}

async fn ask_the_team(world: &World) -> Result<Vec<Answered>, Box<dyn Error>> {
    let mut answers = Vec::new();
    for call in every_ai_call()? {
        let reply = ask_ai(world, call, false).await?;
        let refused = match &reply {
            AiReply::Refused { reason, .. } => Some(reason.clone()),
            _ => None,
        };
        answers.push(answered(reply, refused));
    }
    let (phone, offers) = (&world.phone.engine, BringInCall::Offers);
    let reply = phone
        .ask_mac_bring_in(&world.me, &world.target, "iPhone de prueba", offers, false)
        .await?;
    let refused = match &reply {
        BringInReply::Refused { reason, .. } => Some(reason.clone()),
        _ => None,
    };
    answers.push(answered(reply, refused));
    Ok(answers)
}

async fn ask_to_sync(world: &World) -> Result<Vec<Answered>, Box<dyn Error>> {
    let mut answers = Vec::new();
    let phone = &world.phone.engine;
    let mut session = phone.session(&world.me, &world.target).await?;
    for call in every_sync_call() {
        let reply = session.call(call).await?;
        let refused = match &reply {
            Reply::Refused { reason } => Some(reason.clone()),
            _ => None,
        };
        answers.push(answered(reply, refused));
    }
    Ok(answers)
}

#[tokio::test(flavor = "multi_thread")]
async fn nothing_a_phone_asks_reaches_another_space() -> Test {
    let world = world_synced().await?;
    let other = other_space(&[("work/index.md", INDEX), (P1, TEXT)])?;
    world.mac.engine.open_space(other.path());
    let before = tree(other.path())?;
    for answer in ask_every_way(&world).await? {
        assert!(is_other_space(&answer), "{answer:?}");
    }
    assert_eq!(tree(other.path())?, before);
    assert!(!other.path().join(".vivarium").exists());
    // On its own space none of them is refused for that.
    world.mac.engine.open_space(world.mac.root.path());
    for answer in ask_every_way(&world).await? {
        assert!(!is_other_space(&answer), "{answer:?}");
    }
    Ok(())
}

/// What she asked of the AI while the Mac had another space open waits, and is not turned away.
#[tokio::test(flavor = "multi_thread")]
async fn what_she_asked_waits_until_the_mac_opens_the_space_again() -> Test {
    let world = world_synced().await?;
    let polish = AiCall::Polish {
        id: String::new(),
        polish: Some(true),
    };
    world.phone.engine.ai_enqueue(polish, "")?;
    let other = other_space(&[])?;
    world.mac.engine.open_space(other.path());
    let flush = || {
        let phone = &world.phone.engine;
        phone.ai_flush(&world.me, &world.target, "iPhone de prueba", &|_| {})
    };
    assert!(is_other_space(&flush().await));
    let waiting = world.phone.engine.ai_queue()?;
    assert_eq!(waiting.len(), 1);
    assert_eq!(waiting[0].state, "waiting");
    assert_eq!(waiting[0].reason.as_deref(), Some("otherSpace"));
    world.mac.engine.open_space(world.mac.root.path());
    assert_eq!(flush().await?.sent.len(), 1);
    assert!(world.phone.engine.ai_queue()?.is_empty());
    Ok(())
}

/// She started writing on the phone before she had a Mac to pair: her work joins the Mac's space, and nothing of either is taken off.
#[tokio::test(flavor = "multi_thread")]
async fn a_work_begun_on_the_phone_before_any_mac_joins_the_first_one_it_meets() -> Test {
    let world = world().await?;
    write_all(
        world.phone.root.path(),
        &[
            ("faro/index.md", INDEX.as_bytes().to_vec()),
            ("faro/branches/part-1.md", TEXT.as_bytes().to_vec()),
        ],
    )?;
    world.sync().await?;
    for side in [&world.mac, &world.phone] {
        assert!(side.path("faro/branches/part-1.md").exists());
        assert!(side.path(P1).exists());
    }
    Ok(())
}

/// The same, but her work has the name of one of the Mac's that is not the same: the two are not mixed.
#[tokio::test(flavor = "multi_thread")]
async fn a_work_with_the_name_of_another_of_the_macs_is_not_mixed_with_it() -> Test {
    let world = world().await?;
    let mine = "---\ntype: Branch\ntitle: Otra\n---\n\nOtra historia, del teléfono.\n";
    write_all(
        world.phone.root.path(),
        &[
            ("work/index.md", b"---\ntitle: Faro\n---\n".to_vec()),
            (P1, mine.as_bytes().to_vec()),
        ],
    )?;
    let answer = world.sync().await;
    assert!(is_other_space(&answer), "{answer:?}");
    assert_eq!(world.mac.text(P1)?, TEXT);
    assert_eq!(world.phone.text(P1)?, mine);
    Ok(())
}

type Tree = std::collections::BTreeMap<String, Vec<u8>>;

fn both_trees(world: &World) -> Result<(Tree, Tree), Box<dyn Error>> {
    Ok((tree(world.mac.root.path())?, tree(world.phone.root.path())?))
}

/// A copy of the folder is the same space to the phone, and goes on from what both have. The folder it was copied from never had what
/// passed to the copy since, so going back to it takes nothing off the phone: she is told, and the words stay.
#[tokio::test(flavor = "multi_thread")]
async fn a_copy_of_the_folder_goes_on_and_an_older_one_does_not_undo_what_she_wrote() -> Test {
    let world = world_synced().await?;
    let copy = copy_of(world.mac.root.path())?;
    world.mac.engine.open_space(copy.path());
    world.type_in_phone(0, HERS)?;
    world.sync().await?;
    assert!(fs::read_to_string(copy.path().join(P1))?.contains(HERS));
    world.mac.engine.open_space(world.mac.root.path());
    let before = both_trees(&world)?;
    let answer = world.sync().await;
    assert!(
        matches!(&answer, Err(SyncError::Refused(reason)) if reason == "otherCopy"),
        "{answer:?}"
    );
    assert_eq!(both_trees(&world)?, before);
    // The copy that has them goes on as before.
    world.mac.engine.open_space(copy.path());
    world.sync().await?;
    Ok(())
}

fn begin_history_again(root: &Path) -> Test {
    fs::remove_dir_all(root.join(".git"))?;
    git(root, &["init", "--quiet", "--initial-branch=main"])?;
    git(root, &["add", "work", "vivarium.yml"])?;
    git(root, &["commit", "--quiet", "-m", "Otra vez"])?;
    Ok(())
}

/// A history begun again over the same files is no other copy.
#[tokio::test(flavor = "multi_thread")]
async fn a_space_whose_history_was_begun_again_goes_on() -> Test {
    let world = world_synced().await?;
    begin_history_again(world.mac.root.path())?;
    world.type_in_phone(0, HERS)?;
    world.sync().await?;
    assert!(
        world.mac.text(P1)?.contains(HERS)
            || !world.phone.engine.sync_state()?.conflicts.is_empty()
    );
    assert!(world.phone.text(P1)?.contains(HERS));
    Ok(())
}

/// She opens another space on the Mac while a phone is being answered: the answer ends on the space it began on, and the next request
/// finds the other one.
#[tokio::test(flavor = "multi_thread")]
async fn opening_another_space_waits_for_the_answer_a_phone_is_being_given() -> Test {
    let world = world_synced().await?;
    let other = other_space(&[])?;
    let id = world.phone.engine.linked_space();
    let answering = world
        .mac
        .engine
        .about_this_space(id.as_deref())
        .map_err(str::to_owned)?;
    let (engine, to) = (world.mac.engine.clone(), other.path().to_path_buf());
    let opening = std::thread::spawn(move || engine.open_space(&to));
    std::thread::sleep(Duration::from_millis(400));
    assert!(!opening.is_finished(), "the space was changed under it");
    assert!(world.mac.engine.space_id() == id);
    drop(answering);
    opening.join().map_err(|_| "it panicked")?;
    assert!(is_other_space(&world.sync().await));
    Ok(())
}

/// A phone that follows a run waits for its news without keeping her from opening another space.
#[tokio::test(flavor = "multi_thread")]
async fn a_phone_that_waits_for_news_does_not_keep_her_from_opening_another_space() -> Test {
    let world = world_synced().await?;
    let thinking = serde_json::json!({
        "version": 1, "id": "c1", "title": "", "updatedAt": "2026-12-21T10:00:00Z",
        "turns": [{
            "id": "t1", "question": "¿Y si llueve?", "quote": null, "model": null, "reading": [], "answer": "", "stage": "thinking",
            "resetAt": null, "proposals": [], "branchProposals": [], "selection": null,
            "branch": {"id": PART, "label": "Parte (I)"},
        }],
    });
    let mac = &world.mac.engine;
    mac.open_work("work")?;
    mac.serve_work("work");
    lock(&mac.server).runs.keep(
        Lane::Chat("c1".to_owned()),
        MonitoredRun::in_progress_for_test(),
    );
    mac.phone_ai.publish(&serde_json::from_value(thinking)?);
    let watch = AiCall::Watch {
        work_id: "work".to_owned(),
        conversation_id: "c1".to_owned(),
        seen: 1,
    };
    let engine = world.mac.engine.clone();
    let other = other_space(&[])?;
    let to = other.path().to_path_buf();
    let opening = async {
        tokio::time::sleep(Duration::from_millis(500)).await;
        tokio::task::spawn_blocking(move || {
            let started = std::time::Instant::now();
            engine.open_space(&to);
            started.elapsed()
        })
        .await
    };
    let (answer, took) = tokio::join!(ask_ai(&world, watch, false), opening);
    assert!(took? < Duration::from_secs(2));
    assert!(
        matches!(&answer, Ok(AiReply::Refused { reason, .. }) if reason == "otherSpace"),
        "{answer:?}"
    );
    Ok(())
}

/// A reply under way reaches the phones as it grows, from its turn alone.
#[tokio::test(flavor = "multi_thread")]
async fn a_phone_that_follows_a_reply_is_told_what_its_turn_says_now() -> Test {
    let world = world_synced().await?;
    let mac = &world.mac.engine;
    mac.open_work("work")?;
    mac.serve_work("work");
    lock(&mac.server).runs.keep(
        Lane::Chat("c1".to_owned()),
        MonitoredRun::in_progress_for_test(),
    );
    let mut conversation: Conversation = serde_json::from_value(serde_json::json!({
        "version": 1, "id": "c1", "title": "", "updatedAt": "2026-12-21T10:00:00Z",
        "turns": [{
            "id": "t1", "question": "¿Y si llueve?", "quote": null, "model": null, "reading": [], "answer": "", "stage": "thinking",
            "resetAt": null, "proposals": [], "branchProposals": [], "selection": null,
            "branch": {"id": PART, "label": "Parte (I)"},
        }],
    }))?;
    mac.phone_ai.publish(&conversation);
    let mut turn = conversation.turns.remove(0);
    turn.answer = "Nora cierra la ventana.".to_owned();
    mac.phone_ai.writing("c1", &turn);
    let watch = AiCall::Watch {
        work_id: "work".to_owned(),
        conversation_id: "c1".to_owned(),
        seen: 1,
    };
    let answer = ask_ai(&world, watch, false).await?;
    assert!(
        matches!(&answer, AiReply::Progress { version: 2, done: false, conversation }
            if conversation.to_string().contains("Nora cierra la ventana.")),
        "{answer:?}"
    );
    Ok(())
}
