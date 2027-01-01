//! How the runs the author starts begin, make way for one another and end, whichever they are: one at a time, and none left behind.
//! No model is asked anything.

use std::error::Error;
use std::fs;
use std::path::Path;
use std::sync::mpsc;
use std::time::{Duration, Instant, SystemTime};

use rmcp::model::JsonObject;

use crate::base::assistants::{Connected, Model};
use crate::base::error::{EngineError, ErrorCode};
use crate::base::locks::lock;
use crate::bring_in::api::tests::migration_part_labels::{FOLDER, prepared};
use crate::engine::Engine;
use crate::library::space;
use crate::material::api::tests::canon_of;
use crate::notebook::api::tests::decisions::{DECISION, told};
use crate::phone::host::ai::{AiCall, AiContext, AiReply};
use crate::phone::host::bring_in::{BringInCall, BringInReply};
use crate::roots::api::tests::relation_scenes::tidewater;
use crate::story::index::HealthFinding;
use crate::story::presence::PresenceScope;
use crate::team::api::room::Lane;
use crate::team::api::service::WorkServer;
use crate::team::api::tests::codex_runs::{Fake, on_codex};
use crate::team::api::tests::tool_server::{
    PART_1, PART_2, Run, Test, WORK, opened, started, text,
};
use crate::team::assistants::Task;
use crate::team::chat::{ChatRequest, ChatStage};
use crate::team::drafts::DraftAction;
use crate::team::payload::{CloseDecision, DiscussionRequest, ReviewStage};
use crate::team::proposals::ViewDocument;
use crate::team::review::{ReadingRequest, SecondReadingRequest, SecondReadingTrigger};
use crate::team::runs::MonitoredRun;

fn question() -> ChatRequest {
    ChatRequest::Send {
        conversation_id: None,
        branch_id: Some(PART_2.to_owned()),
        text: "¿Qué sabe Nora?".to_owned(),
        selection: None,
        model: None,
        model_name: None,
        panel: None,
        screen: None,
        prepare: None,
    }
}

fn second_reading(run: &Run) -> Result<(), EngineError> {
    let request = SecondReadingRequest {
        trigger: SecondReadingTrigger::Approve,
        model: Some(Model::Claude),
    };
    run.engine
        .start_second_reading(
            WORK,
            PART_2,
            request,
            Connected {
                claude: true,
                codex: true,
            },
        )
        .map(drop)
}

fn readings(run: &Run) -> Result<(), EngineError> {
    let request = ReadingRequest {
        readings: run
            .engine
            .work_readings(&run.space.path().join(WORK))
            .into_iter()
            .map(|reading| reading.id)
            .collect(),
        revision: String::new(),
        selection: None,
        model: None,
    };
    run.engine
        .start_readings(WORK.to_owned(), PART_2.to_owned(), request, true)
}

fn discussion(run: &Run) -> Result<(), EngineError> {
    let request = DiscussionRequest {
        revision: String::new(),
        id: "c1".to_owned(),
        text: Some("¿Por qué?".to_owned()),
    };
    run.engine
        .discuss_comment(WORK.to_owned(), PART_2.to_owned(), request)
}

fn root_fill(engine: &Engine) -> Result<(), EngineError> {
    tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()?
        .block_on(engine.fill_root(WORK, "Character", "Nora"))
        .map(drop)
}

/// Asks for each of the runs she can start, in turn.
fn every_run(run: &Run) -> Vec<(&'static str, Result<(), EngineError>)> {
    let engine = &run.engine;
    let part = PresenceScope::Part {
        branch: PART_2.to_owned(),
    };
    let view = ViewDocument::Work {
        work_id: WORK.to_owned(),
        id: "where-we-are.md".to_owned(),
    };
    let draft = DraftAction::Request {
        cursor: None,
        direction: String::new(),
        model: None,
    };
    vec![
        (
            "a question",
            engine.start_chat(WORK.to_owned(), question()).map(drop),
        ),
        (
            "a draft",
            engine.draft_action(WORK, PART_2, draft).map(drop),
        ),
        ("the readings", readings(run)),
        ("the second reading", second_reading(run)),
        ("a comment's thread", discussion(run)),
        (
            "who speaks",
            engine.attribute_canon(WORK, "canon.md").map(drop),
        ),
        ("who is there", engine.check_presence(WORK, &part).map(drop)),
        (
            "the marks of a view",
            engine.run_view_marks(&view).map(drop),
        ),
        ("the close", engine.run_cycle_close(WORK, PART_2).map(drop)),
        (
            "a decision",
            engine
                .run_propagation(WORK, "notebook/decisions/a.md")
                .map(drop),
        ),
        ("a folder", engine.run_migration_proposal("notes").map(drop)),
        ("a root", root_fill(engine)),
    ]
}

fn assert_busy(answers: Vec<(&'static str, Result<(), EngineError>)>) {
    for (what, answer) in answers {
        let code = answer.as_ref().err().map(|error| error.to_api().code);
        assert_eq!(code, Some(ErrorCode::Busy), "{what}: {answer:?}");
    }
}

#[test]
fn a_run_she_starts_while_another_is_active_is_answered_with_the_code_of_busy() -> Test {
    let run = opened()?;
    let _fake = Fake::new(&run.engine)?;
    run.engine.open_branch(WORK, PART_2)?;
    lock(&run.engine.server)
        .runs
        .keep(Lane::Presence, MonitoredRun::in_progress_for_test());
    assert_busy(every_run(&run));
    Ok(())
}

#[test]
fn what_waits_for_a_run_or_a_conversion_to_end_is_answered_with_the_code_of_busy_too() -> Test {
    let run = opened()?;
    let engine = &run.engine;
    lock(&engine.server)
        .runs
        .keep(Lane::Close, MonitoredRun::in_progress_for_test());
    lock(&engine.migrating).insert("notes".to_owned());
    let no = || CloseDecision::Reject { reason: None };
    assert_busy(vec![
        (
            "a proposal of the close",
            engine.decide_cycle_close(WORK, PART_2, "a", no()),
        ),
        (
            "the end of the close",
            engine.finish_cycle_close(WORK, PART_2),
        ),
        (
            "a place that tells the old version",
            engine.decide_propagation(WORK, "notebook/decisions/a.md", "a", no()),
        ),
        (
            "a folder being converted",
            engine.undo_migration("notes").map(drop),
        ),
    ]);
    lock(&engine.server).runs.keep(
        Lane::Chat("c1".to_owned()),
        MonitoredRun::in_progress_for_test(),
    );
    assert_busy(vec![(
        "a conversation being answered",
        engine.delete_conversation(WORK, "c1"),
    )]);
    Ok(())
}

/// What an error tells the log is prose: only its kind says that something has to end first.
#[test]
fn a_paired_phone_is_told_busy_by_the_kind_of_refusal_and_never_by_its_words() {
    let prose = "another editorial run is already active and still running";
    assert_eq!(EngineError::Busy.phone_word(), "busy");
    assert_eq!(
        EngineError::Invalid(prose.to_owned()).phone_word(),
        "invalid"
    );
    assert_eq!(
        EngineError::NotFound(prose.to_owned()).phone_word(),
        "notFound"
    );
}

const OTHER: &str = "otra";

fn another_work(space: &Path) -> Test {
    let folder = space.join(OTHER);
    fs::create_dir_all(&folder)?;
    fs::write(
        folder.join("index.md"),
        "---\nokf_version: \"0.3\"\ntitle: Otra\n---\n",
    )?;
    Ok(())
}

/// She opens another work of the space.
fn open_another_work(run: &Run) -> Test {
    another_work(run.space.path())?;
    run.engine.open_work(OTHER)?;
    run.engine.serve_work(OTHER);
    Ok(())
}

/// Her phone, as the Mac keeps what it asked for.
struct Phone {
    kept: tempfile::TempDir,
    space: String,
}

impl Phone {
    fn of(space: &Path) -> Result<Self, Box<dyn Error>> {
        Ok(Self {
            kept: tempfile::tempdir()?,
            space: space::keep_id(space, None)?,
        })
    }

    fn context(&self) -> AiContext<'_> {
        AiContext {
            folder: self.kept.path(),
            device: "iPhone de prueba",
            space: Some(&self.space),
        }
    }
}

/// What the Mac answers keeps the request in the phone's queue, to be sent again.
fn assert_it_waits(reply: &AiReply) {
    assert!(
        matches!(reply, AiReply::Refused { reason, .. } if reason == "busy"),
        "{reply:?}"
    );
}

#[test]
fn what_her_phone_asks_while_vivarium_quits_waits_for_the_next_time() -> Test {
    let run = started()?;
    let _fake = Fake::new(&run.engine)?;
    run.engine.shutdown();
    let asked = AiCall::Send {
        id: "s1".to_owned(),
        work_id: WORK.to_owned(),
        request: question(),
    };
    let phone = Phone::of(run.space.path())?;
    assert_it_waits(&run.engine.serve_phone_ai(&phone.context(), asked));
    Ok(())
}

/// The Mac had opened the work for what her phone asked, and she closes it there just before the run starts.
#[test]
fn what_her_phone_asks_of_a_work_she_closes_meanwhile_waits() -> Test {
    let run = started()?;
    run.engine.close_work();
    let closed = run.engine.start_attribution(WORK, "canon.md");
    let closed = closed.err().ok_or("it started")?;
    assert_it_waits(&run.engine.refusal_here(&closed, WORK, None));
    Ok(())
}

/// What she starts comes first on the phone too, in the work her phone has served and in another one.
#[test]
fn what_she_starts_on_the_phone_does_not_wait_for_a_preference_run() -> Test {
    let run = started()?;
    another_work(run.space.path())?;
    for work in [WORK, WORK, OTHER] {
        run.engine
            .serving(work, None, true)
            .map_err(|reply| format!("{work}: {reply:?}"))?;
        lock(&run.engine.server)
            .runs
            .keep(Lane::Lessons, MonitoredRun::in_progress_for_test());
    }
    Ok(())
}

#[test]
fn a_folder_she_brings_in_from_the_phone_does_not_wait_for_a_preference_run() -> Test {
    let (_folder, space) = prepared(&[])?;
    let (events, _inbox) = mpsc::channel();
    let engine = Engine::start(events, || "2026-12-24T10:00:00+01:00".to_owned())?;
    engine.open_space(&space);
    let _fake = Fake::new(&engine)?;
    lock(&engine.server)
        .runs
        .keep(Lane::Lessons, MonitoredRun::in_progress_for_test());
    let phone = Phone::of(&space)?;
    let propose = BringInCall::Propose {
        id: "p1".to_owned(),
        folder: FOLDER.to_owned(),
    };
    let reply = engine.serve_phone_bring_in(&phone.context(), propose);
    assert!(
        matches!(reply, BringInReply::Started { repeated: false }),
        "{reply:?}"
    );
    eventually("the preference made way", || {
        lock(&engine.server).runs.of(&Lane::Lessons).is_none()
    })
}

/// Where a run of one kind is kept.
type Place = fn(&mut WorkServer, MonitoredRun);

/// The runs there can be on a work.
const ON_A_WORK: [(&str, Place); 8] = [
    ("a review", |server, run| {
        server.runs.keep(Lane::Review, run)
    }),
    ("the close", |server, run| {
        server.runs.keep(Lane::Close, run)
    }),
    ("who speaks", |server, run| {
        server.runs.keep(Lane::Canon, run)
    }),
    ("who is there", |server, run| {
        server.runs.keep(Lane::Presence, run)
    }),
    ("a preference", |server, run| {
        server.runs.keep(Lane::Lessons, run)
    }),
    ("the marks of a view", |server, run| {
        server.runs.keep(Lane::ViewMarks, run);
    }),
    ("a reply", |server, run| {
        server.runs.keep(Lane::Chat("c1".to_owned()), run);
    }),
    ("a draft", |server, run| {
        server.runs.keep(Lane::Draft(PART_2.to_owned()), run);
    }),
];

#[test]
fn opening_another_work_ends_whatever_ran_on_the_one_before() -> Test {
    for (what, place) in ON_A_WORK {
        let run = opened()?;
        place(
            &mut lock(&run.engine.server),
            MonitoredRun::in_progress_for_test(),
        );
        open_another_work(&run)?;
        let going_on = lock(&run.engine.server).runs.active();
        assert!(!going_on, "{what} goes on over the work she left");
    }
    Ok(())
}

#[test]
fn a_folder_being_brought_in_is_of_the_space_and_goes_on_when_she_opens_a_work() -> Test {
    let run = started()?;
    lock(&run.engine.server)
        .runs
        .keep(Lane::Migration, MonitoredRun::in_progress_for_test());
    open_another_work(&run)?;
    assert!(lock(&run.engine.server).runs.active());
    Ok(())
}

/// What ends a run that is still at work: where the run is kept, and what she does.
type Ends = (&'static str, Place, fn(&Engine));

const ENDS: [Ends; 10] = [
    (
        "stopping a review",
        |server, run| server.runs.keep(Lane::Review, run),
        Engine::cancel_review,
    ),
    (
        "stopping the close",
        |server, run| server.runs.keep(Lane::Close, run),
        Engine::stop_close,
    ),
    (
        "stopping the check of who is there",
        |server, run| server.runs.keep(Lane::Presence, run),
        Engine::stop_presence,
    ),
    (
        "stopping the marks of a view",
        |server, run| server.runs.keep(Lane::ViewMarks, run),
        Engine::stop_view_marks,
    ),
    (
        "stopping a reply",
        |server, run| server.runs.keep(Lane::Chat("c1".to_owned()), run),
        |engine| engine.stop_chat(WORK, "c1"),
    ),
    (
        "stopping a draft",
        |server, run| server.runs.keep(Lane::Draft(PART_2.to_owned()), run),
        |engine| drop(engine.draft_action(WORK, PART_2, DraftAction::Stop)),
    ),
    (
        "starting a run while a preference is worked out",
        |server, run| server.runs.keep(Lane::Lessons, run),
        |engine| drop(engine.room_for_a_run()),
    ),
    (
        "leaving the work",
        |server, run| server.runs.keep(Lane::Close, run),
        Engine::close_work,
    ),
    (
        "opening a work",
        |server, run| server.runs.keep(Lane::Canon, run),
        |engine| {
            drop(engine.open_work(WORK));
            engine.serve_work(WORK);
        },
    ),
    (
        "opening another space",
        |server, run| server.runs.keep(Lane::Migration, run),
        |engine| engine.open_space(Path::new("/none")),
    ),
];

/// A run whose end takes as long as the test lets it, as looking at a long work again does; what tells that it was told to stop, and
/// what lets it end once it is dropped.
fn slow_to_end() -> (MonitoredRun, mpsc::Receiver<()>, mpsc::Sender<()>) {
    let (tell, told) = mpsc::channel();
    let (allow, allowed) = mpsc::channel();
    let run = MonitoredRun::for_test(move |stop| {
        while !stop.is_cancelled() {
            std::thread::sleep(Duration::from_millis(1));
        }
        let _ = tell.send(());
        let _ = allowed.recv_timeout(Duration::from_secs(60));
    });
    (run, told, allow)
}

#[test]
fn what_needs_the_work_goes_on_while_a_run_that_was_stopped_ends() -> Test {
    for (what, place, ends) in ENDS {
        let run = opened()?;
        let engine = &run.engine;
        let (slow, told, allow) = slow_to_end();
        place(&mut lock(&engine.server), slow);
        std::thread::scope(|scope| -> Test {
            let ending = scope.spawn(|| ends(engine));
            told.recv_timeout(Duration::from_secs(30))?;
            let (answer, answered) = mpsc::channel();
            scope.spawn(move || answer.send(engine.open_work_id()));
            let answered = answered.recv_timeout(Duration::from_secs(5)).is_ok();
            let waited = !ending.is_finished();
            drop(allow);
            assert!(answered, "{what} keeps everything else waiting");
            assert!(waited, "{what} is over only when the run has ended");
            Ok(())
        })?;
    }
    Ok(())
}

#[test]
fn a_run_she_starts_right_after_stopping_another_waits_for_its_end_and_is_not_stopped_with_it()
-> Test {
    let run = opened()?;
    let engine = &run.engine;
    let (slow, told, allow) = slow_to_end();
    lock(&engine.server).runs.keep(Lane::Presence, slow);
    std::thread::scope(|scope| -> Test {
        let stopping = scope.spawn(|| engine.stop_presence());
        told.recv_timeout(Duration::from_secs(30))?;
        let next = scope.spawn(|| -> Result<(), EngineError> {
            engine
                .room_for_a_run()?
                .runs
                .keep(Lane::Presence, MonitoredRun::in_progress_for_test());
            Ok(())
        });
        std::thread::sleep(Duration::from_millis(200));
        assert!(!next.is_finished(), "two runs never meet");
        drop(allow);
        next.join().map_err(|_| "the start panicked")??;
        stopping.join().map_err(|_| "the stop panicked")?;
        assert!(lock(&engine.server).runs.active());
        Ok(())
    })
}

#[test]
fn a_run_whose_thread_died_keeps_no_other_waiting() -> Test {
    let run = opened()?;
    lock(&run.engine.server).runs.keep(
        Lane::Presence,
        MonitoredRun::for_test(|_| {
            std::panic::resume_unwind(Box::new("it died"));
        }),
    );
    eventually("nothing is at work", || {
        !lock(&run.engine.server).runs.active()
    })?;
    drop(run.engine.room_for_a_run()?);
    Ok(())
}

/// What gives the work other words while it is open.
type Words = fn(&Run) -> Test;

#[test]
fn a_run_reads_the_work_in_the_words_it_has_when_the_run_starts() -> Test {
    let renames: [(&str, Words); 2] = [
        ("she renamed a level", |run| run.call_parts("Entrega")),
        ("another program did, or her phone", |run| {
            let species = "---\ntype: Species\nx-vivarium-levels:\n  - { id: part, singular: Entrega, plural: Entregas, gender: feminine, numbered: true }\n---\n";
            fs::write(run.space.path().join(WORK).join("species.md"), species)?;
            Ok(())
        }),
    ];
    for (what, rename) in renames {
        let run = opened()?;
        rename(&run)?;
        let tools = run.tools().ok_or("no tools")?;
        let parts = text(&tools.try_tool("list_branches", JsonObject::new()));
        assert!(parts.contains("Entrega (II)"), "{what}: {parts}");
    }
    Ok(())
}

/// The health of the work asks what each root is: a boat that answers to the surname of a person is no person.
#[test]
fn a_run_takes_the_roots_of_her_own_templates_for_what_they_are() -> Test {
    let (space, engine) = tidewater("Nora miraba el mar.\n", "Iris también.\n")?;
    let boat = engine.create_template(WORK, "Barca", None)?;
    fs::write(
        space.path().join(WORK).join("roots/objects/barca.md"),
        format!("---\ntype: {boat}\ntitle: La Marea\nx-vivarium-alias: [Vance]\n---\n"),
    )?;
    // The app reads the work again after a change to its templates.
    engine.open_work(WORK)?;
    let health = engine.project_health(WORK)?;
    assert!(
        health
            .iter()
            .any(|one| matches!(one, HealthFinding::AliasInName { .. })),
        "the app tells her"
    );
    let server = engine.room_for_a_run()?;
    let tools = server.tools(WORK)?;
    let told = text(&tools.try_tool("read_marks", JsonObject::new()));
    assert!(
        told.contains("La Marea"),
        "what an assistant is told: {told}"
    );
    Ok(())
}

/// What she published before, brought to the work. The id of its document.
fn published(engine: &Engine) -> Result<String, Box<dyn Error>> {
    let page = "<html><body><h1>Uno</h1><p>La marea subía.</p></body></html>";
    canon_of(engine, WORK, "noche.html", page)
}

/// Gives `task` to a program that, once it has begun, waits to be let go.
fn held(engine: &Engine, task: Task) -> Result<Fake, Box<dyn Error>> {
    on_codex(engine, &[task])?;
    let fake = Fake::new(engine)?;
    fake.set("call", "hold")?;
    Ok(fake)
}

/// The Mac's window is in the library while it does what a phone asked for, and she opens another work there.
#[test]
fn a_phone_hears_that_its_run_was_stopped_when_she_opens_another_work_on_the_mac() -> Test {
    let run = started()?;
    let fake = held(&run.engine, Task::Migration)?;
    let document = published(&run.engine)?;
    let phone = Phone::of(run.space.path())?;
    let work_id = WORK.to_owned();
    let started = run.engine.serve_phone_ai(
        &phone.context(),
        AiCall::Attribute {
            id: "a1".to_owned(),
            work_id: work_id.clone(),
            document: document.clone(),
        },
    );
    assert!(
        matches!(started, AiReply::Attribution { running: true, .. }),
        "{started:?}"
    );
    eventually("the run is under way", || fake.read("held").is_ok())?;
    open_another_work(&run)?;
    let follow = AiCall::Attribution {
        work_id,
        document,
        seen: 1,
    };
    let told = run.engine.serve_phone_ai(&phone.context(), follow);
    let AiReply::Attribution { running, stage, .. } = &told else {
        return Err(format!("{told:?}").into());
    };
    assert!(!running, "it goes on");
    assert_eq!(stage, &Some(serde_json::json!("cancelled")));
    Ok(())
}

fn eventually(what: &str, mut happens: impl FnMut() -> bool) -> Test {
    let until = Instant::now() + Duration::from_secs(60);
    while !happens() {
        if Instant::now() > until {
            return Err(what.into());
        }
        std::thread::sleep(Duration::from_millis(5));
    }
    Ok(())
}

/// A `claude` with a session, which answers every question of a conversation and waits for the next.
const ANSWERS: &str = r#"#!/bin/sh
if [ "$1" = --version ]; then echo '9.9.9 (Claude Code)'; exit 0; fi
if [ "$1" = auth ]; then echo '{"loggedIn":true,"authMethod":"claude.ai"}'; exit 0; fi
echo '{"type":"system","subtype":"init","model":"fake","mcp_servers":[{"name":"vivarium","status":"connected"}],"tools":["mcp__vivarium__read_branch"],"plugins":[]}'
while IFS= read -r line; do
  echo '{"type":"assistant","message":{"content":[{"type":"text","text":"La marea."}]}}'
  echo '{"type":"result","subtype":"success","is_error":false,"result":"La marea."}'
done
"#;

/// Where she goes from the work.
type Goes = fn(&Run) -> Test;

#[test]
fn opening_another_space_or_work_ends_the_conversations_that_wait_in_the_one_before() -> Test {
    let elsewhere: [(&str, Goes); 2] = [
        ("another work", open_another_work),
        ("another space", |run| {
            run.engine.open_space(tempfile::tempdir()?.path());
            Ok(())
        }),
    ];
    for (where_to, open) in elsewhere {
        let run = opened()?;
        run.engine.open_branch(WORK, PART_2)?;
        let fake = Fake::new(&run.engine)?;
        fake.set("claude", ANSWERS)?;
        run.engine.start_chat(WORK.to_owned(), question())?;
        eventually("she is answered", || {
            !lock(&run.engine.server).runs.active()
        })?;
        assert_eq!(
            run.engine.programs.live_chats().len(),
            1,
            "it waits for more"
        );
        open(&run)?;
        assert_eq!(run.engine.programs.live_chats(), [], "{where_to}");
    }
    Ok(())
}

/// A file that takes a moment to read whole, and no room on the disk: a run is still taking its first look at the folder when it is
/// stopped.
fn slow_to_look_at(folder: &Path) -> Test {
    fs::create_dir_all(folder.join("material"))?;
    Ok(fs::File::create(folder.join("material/film.mov"))?.set_len(1 << 30)?)
}

/// Ends the runs under way, as leaving the work does, and says whether there was any.
fn end_runs(engine: &Engine) -> bool {
    let mut server = lock(&engine.server);
    let runs = [
        server.runs.take(&Lane::Close),
        server.runs.take(&Lane::Migration),
        server.runs.take(&Lane::Canon),
        server.runs.take(&Lane::Presence),
        server.runs.take(&Lane::ViewMarks),
    ];
    drop(server);
    runs.iter().any(Option::is_some)
}

/// Asks for a run and ends it once `under_way` says so. How the run says it ended.
fn ended_once(
    engine: &Engine,
    under_way: impl Fn() -> bool,
    ask: impl FnOnce(&Engine) -> Result<ReviewStage, EngineError> + Send,
) -> Result<ReviewStage, Box<dyn Error>> {
    let until = Instant::now() + Duration::from_secs(60);
    std::thread::scope(|scope| {
        let asked = scope.spawn(|| ask(engine));
        while !(asked.is_finished() || under_way() && end_runs(engine)) {
            if Instant::now() > until {
                return Err("the run was never under way".into());
            }
            std::thread::sleep(Duration::from_millis(1));
        }
        Ok(asked.join().map_err(|_| "the run panicked")??)
    })
}

/// A run she can stop from here on, or that ends because she leaves the work, on a work it takes a moment to look at.
fn assert_stopped_at_the_first_look(
    what: &str,
    (engine, folder): (&Engine, &Path),
    ask: impl FnOnce(&Engine) -> Result<ReviewStage, EngineError> + Send,
) -> Test {
    slow_to_look_at(folder)?;
    let ended = ended_once(engine, || true, ask)?;
    assert_eq!(ended, ReviewStage::Cancelled, "{what}");
    Ok(())
}

#[test]
fn a_run_stopped_while_it_looks_at_the_work_for_the_first_time_says_it_was_stopped() -> Test {
    let run = told()?;
    let work = run.space.path().join(WORK);
    let there = (&run.engine, work.as_path());
    let canon = "<html><body><h1>Uno</h1><p>La marea subía.</p></body></html>";
    let canon = canon_of(&run.engine, WORK, "noche.html", canon)?;
    let view = ViewDocument::Work {
        work_id: WORK.to_owned(),
        id: "where-we-are.md".to_owned(),
    };
    assert_stopped_at_the_first_look("who speaks", there, |engine| {
        engine.attribute_canon(WORK, &canon)
    })?;
    assert_stopped_at_the_first_look("the marks of a view", there, |engine| {
        engine.run_view_marks(&view).map(|outcome| outcome.stage)
    })?;
    assert_stopped_at_the_first_look("a decision", there, |engine| {
        engine.run_propagation(WORK, DECISION)
    })?;
    run.engine.open_branch(WORK, PART_1)?;
    assert_stopped_at_the_first_look("the close", there, |engine| {
        engine.run_cycle_close(WORK, PART_1)
    })
}

#[test]
fn a_check_of_who_is_there_stopped_at_its_first_look_was_stopped_too() -> Test {
    let (space, engine) = tidewater("Nora Vance abrió la puerta.\n", "Iris Calloway miró.\n")?;
    let part = PresenceScope::Part {
        branch: PART_2.to_owned(),
    };
    let work = space.path().join(WORK);
    assert_stopped_at_the_first_look("who is there", (&engine, &work), |engine| {
        engine.check_presence(WORK, &part)
    })
}

#[test]
fn a_folder_whose_run_is_stopped_at_its_first_look_was_stopped_too() -> Test {
    let (_folder, space) = prepared(&[])?;
    let (events, _inbox) = std::sync::mpsc::channel();
    let engine = Engine::start(events, || "2026-12-24T10:00:00+01:00".to_owned())?;
    engine.open_space(&space);
    assert_stopped_at_the_first_look("a folder", (&engine, &space.join(FOLDER)), |engine| {
        engine.run_migration_proposal(FOLDER)
    })
}

/// A program that says nothing of itself when it is asked who it is.
const SLOW: &str = "#!/bin/sh\n: > \"${0%/*}/asked\"\nexec /bin/sleep 60\n";

#[test]
fn a_run_stopped_before_its_program_answers_says_it_was_stopped() -> Test {
    let run = told()?;
    let fake = Fake::new(&run.engine)?;
    fake.set("claude", SLOW)?;
    let asked = || fake.read("asked").is_ok();
    let ended = ended_once(&run.engine, asked, |engine| {
        engine.run_propagation(WORK, DECISION)
    })?;
    assert_eq!(ended, ReviewStage::Cancelled);
    Ok(())
}

#[test]
fn a_reply_stopped_before_its_program_answers_says_it_was_stopped() -> Test {
    for program in ["claude", "codex"] {
        let run = opened()?;
        run.engine.open_branch(WORK, PART_2)?;
        let fake = Fake::new(&run.engine)?;
        fake.set(program, SLOW)?;
        run.engine
            .choose_agent_model(Task::Chat, Some(program.to_owned()), None, true)?;
        let id = run.engine.start_chat(WORK.to_owned(), question())?;
        eventually("the program is asked", || fake.read("asked").is_ok())?;
        run.engine.stop_chat(WORK, &id);
        let told = &run.engine.conversations(WORK)?[0];
        assert_eq!(told.turns[0].stage, ChatStage::Stopped, "{program}");
    }
    Ok(())
}

/// A work with a picture in its material.
fn with_a_picture() -> Result<(tempfile::TempDir, Engine), Box<dyn Error>> {
    let (space, engine) = tidewater("Nora Vance abrió la puerta.\n", "Iris Calloway miró.\n")?;
    let material = space.path().join(WORK).join("material");
    fs::create_dir_all(material.join("photo.assets"))?;
    fs::write(material.join("photo.md"), "Faro\n")?;
    fs::write(material.join("photo.assets/photo.jpg"), "a picture")?;
    Ok((space, engine))
}

#[test]
fn what_she_takes_out_of_the_material_and_back_does_not_end_the_run_that_reads() -> Test {
    let (_space, engine) = with_a_picture()?;
    let fake = held(&engine, Task::Presence)?;
    let part = PresenceScope::Part {
        branch: PART_2.to_owned(),
    };
    let ended = std::thread::scope(|scope| -> Result<_, Box<dyn Error>> {
        let asked = scope.spawn(|| engine.check_presence(WORK, &part));
        eventually("the run is under way", || fake.read("held").is_ok())?;
        for change in [Engine::remove_material, Engine::restore_material] {
            change(&engine, WORK, "material/photo.md")?;
            // Longer than it takes to look at the work again.
            std::thread::sleep(Duration::from_millis(600));
        }
        fake.set("go", "")?;
        Ok(asked.join().map_err(|_| "the run panicked")??)
    })?;
    assert_eq!(ended, ReviewStage::Done);
    Ok(())
}

#[test]
fn the_folder_of_a_run_cut_short_goes_the_next_time_vivarium_starts() -> Test {
    let folder = || {
        tempfile::Builder::new()
            .prefix("vivarium-run-chat-")
            .tempdir_in("/private/tmp")
    };
    let (left, at_work) = (folder()?.keep(), folder()?);
    fs::write(left.join("system-prompt.md"), "equipo")?;
    let long_ago = SystemTime::now() - Duration::from_secs(2 * 24 * 60 * 60);
    fs::File::open(&left)?.set_modified(long_ago)?;
    let (events, _inbox) = mpsc::channel();
    let engine = Engine::start(events, || "2026-12-30T10:00:00+01:00".to_owned())?;
    engine.set_cache_dir(tempfile::tempdir()?.path());
    assert!(!left.exists());
    assert!(at_work.path().exists(), "another Vivarium may be using it");
    Ok(())
}
