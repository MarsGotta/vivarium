//! The review tray on a real author space: what the chat's tools propose, that nothing is written until
//! the author decides, what each decision writes, and what the engine records and offers at the closes.
//! The model is never in these tests: a client calls the tools as an assistant would.

use std::error::Error;
use std::fs;

use serde_json::{Value, json};

use crate::base::assistants::Model;
use crate::base::error::EngineError;
use crate::base::locks::lock;
use crate::engine::EngineEvent;
use crate::store::outcomes::{Decided, Verdict};
use crate::store::{self, Directory};
use crate::team::api::tests::tool_server::{
    Client, Config, PART_2, Run, Test, WORK, call, connect, files, opened, text,
};
use crate::team::assistants::Ran;
use crate::team::event::TeamEvent;
use crate::team::memory::{self, Layers, TrayDecision, TrayItem};
use crate::team::payload::ReviewStage;
use crate::team::review::ReviewTarget;
use crate::team::tools::{self, Running, Vivarium};
use crate::team::{closing, runs};

const AGENT: &str = ".vivarium/agent";

fn read(run: &Run, relative: &str) -> Result<String, Box<dyn Error>> {
    Ok(fs::read_to_string(run.space.path().join(relative))?)
}

fn put(run: &Run, relative: &str, text: &str) -> Test {
    let file = run.space.path().join(relative);
    fs::create_dir_all(file.parent().ok_or("no parent")?)?;
    fs::write(file, text)?;
    Ok(())
}

fn layers(run: &Run) -> Result<Layers, Box<dyn Error>> {
    let work = Directory::open(&run.space.path().join(WORK))?;
    Ok(Layers::open(&work)?)
}

/// A chat server and the proposals its reply holds, as the engine keeps them when the reply ends.
struct Chat {
    client: Client,
    server: Vivarium,
    _running: Running,
}

async fn chatting(run: &Run, prepare: bool) -> Result<Chat, Box<dyn Error>> {
    let whole = lock(&run.engine.server)
        .vivarium
        .clone()
        .ok_or("no serving work")?;
    let server = if prepare {
        whole.preparing(PART_2, "turn").ok_or("no chat server")?
    } else {
        whole.chatting(PART_2, "turn").ok_or("no chat server")?
    };
    let running = tools::start(server.clone()).ok_or("no server")?;
    let config = Config {
        url: format!("http://{}/mcp", running.address),
        address: running.address,
        token: running.token.to_string(),
    };
    Ok(Chat {
        client: connect(&config).await?,
        server,
        _running: running,
    })
}

impl Chat {
    async fn propose(&self, name: &str, arguments: Value) -> Result<Value, Box<dyn Error>> {
        let answer = call(&self.client, name, arguments).await?;
        Ok(json!({ "error": answer.is_error == Some(true), "text": text(&answer) }))
    }

    /// The reply ends and the engine keeps what it held, in the layers it is about.
    fn kept(&self, run: &Run) -> Test {
        let held = self.server.held_tray();
        let mut state = run.engine.state();
        memory::keep_tray(&mut state.store, &layers(run)?, held)?;
        Ok(())
    }
}

fn memory_args(target: &str, text: &str) -> Value {
    json!({
        "layer": "space", "target": target, "operation": "add", "text": text,
        "title": "Ritmo de cierre", "kind": "preference"
    })
}

fn items(run: &Run) -> Result<Vec<TrayItem>, Box<dyn Error>> {
    Ok(run.engine.tray(Some(WORK))?)
}

fn accept(run: &Run, id: &str, edited: Option<&str>) -> Result<Vec<TrayItem>, Box<dyn Error>> {
    let decision = TrayDecision::Accept {
        edited: edited.map(str::to_owned),
    };
    Ok(run.engine.decide_tray(Some(WORK), id, decision)?)
}

fn outcomes(run: &Run, layer: &str) -> Result<Vec<Value>, Box<dyn Error>> {
    let file = format!("{layer}{AGENT}/outcomes.jsonl");
    Ok(read(run, &file)?
        .lines()
        .map(serde_json::from_str)
        .collect::<Result<_, _>>()?)
}

/// One field of every outcome line, in order.
fn outcome_words(run: &Run, key: &str) -> Result<Vec<String>, Box<dyn Error>> {
    Ok(outcomes(run, "")?
        .iter()
        .filter_map(|line| line[key].as_str().map(str::to_owned))
        .collect())
}

fn contains_all(text: &str, wanted: &[&str]) {
    for wanted in wanted {
        assert!(text.contains(wanted), "{wanted} in {text}");
    }
}

fn names_of(tools: &[rmcp::model::Tool]) -> Vec<String> {
    tools.iter().map(|tool| tool.name.to_string()).collect()
}

fn failed(said: &Value) -> bool {
    said["error"] == true
}

fn mentions(said: &Value, word: &str) -> bool {
    said["text"]
        .as_str()
        .is_some_and(|text| text.contains(word))
}

#[tokio::test]
async fn the_chat_is_offered_two_proposals_and_only_the_preparation_reads_her_notes() -> Test {
    let run = opened()?;
    let chat = chatting(&run, false).await?;
    let names = names_of(&chat.client.peer().list_tools(None).await?.tools);
    assert!(names.contains(&"propose_memory".to_owned()));
    assert!(names.contains(&"propose_skill".to_owned()));
    assert!(!names.contains(&"read_author_notes".to_owned()));
    let preparing = chatting(&run, true).await?;
    let names = names_of(&preparing.client.peer().list_tools(None).await?.tools);
    assert!(names.contains(&"read_author_notes".to_owned()));
    Ok(())
}

#[tokio::test]
async fn a_proposal_writes_nothing_and_is_held_until_the_reply_is_kept() -> Test {
    let run = opened()?;
    let chat = chatting(&run, false).await?;
    let before = files(run.space.path())?;
    let args = memory_args("memory/ritmo", "Cierra la escena con un gesto.");
    let said = chat.propose("propose_memory", args).await?;
    assert!(!failed(&said) && mentions(&said, "waiting"), "{said}");
    assert_eq!(
        files(run.space.path())?,
        before,
        "a proposal writes nothing"
    );
    assert_eq!(chat.server.held_tray().len(), 1);
    assert!(
        items(&run)?.is_empty(),
        "it is held until the reply is kept"
    );
    Ok(())
}

#[tokio::test]
async fn what_the_tools_refuse_is_told_to_the_model() -> Test {
    let run = opened()?;
    let chat = chatting(&run, false).await?;
    let wrong_layer = json!({"layer":"work","target":"identity","operation":"add","text":"Somos."});
    let long = memory_args("memory/largo", &"x".repeat(2_600));
    for arguments in [wrong_layer, long, memory_args("memory/Mal Nombre", "Algo.")] {
        assert!(failed(&chat.propose("propose_memory", arguments).await?));
    }
    assert!(chat.server.held_tray().is_empty());
    Ok(())
}

#[tokio::test]
async fn an_exact_copy_that_waits_is_dropped_and_invisible_characters_do_not_hide_it() -> Test {
    let run = opened()?;
    let chat = chatting(&run, false).await?;
    let first = chat
        .propose("propose_memory", memory_args("memory/ritmo", "Un gesto."))
        .await?;
    assert!(!failed(&first));
    let again = chat
        .propose(
            "propose_memory",
            memory_args("memory/ritmo", "Un\u{200b} gesto."),
        )
        .await?;
    assert!(!failed(&again) && mentions(&again, "dropped"), "{again}");
    assert_eq!(chat.server.held_tray().len(), 1);
    Ok(())
}

async fn kept_ritmo(run: &Run) -> Result<TrayItem, Box<dyn Error>> {
    let chat = chatting(run, false).await?;
    let args = memory_args("memory/ritmo", "Cierra la escena con un gesto.");
    chat.propose("propose_memory", args).await?;
    chat.kept(run)?;
    items(run)?.pop().ok_or_else(|| "nothing waits".into())
}

#[tokio::test]
async fn a_new_proposal_waits_with_its_source_and_nothing_of_it_is_on_disk() -> Test {
    let run = opened()?;
    let waiting = kept_ritmo(&run).await?;
    assert!(
        waiting
            .source
            .starts_with("tidewater/.vivarium/conversations/"),
        "{}",
        waiting.source
    );
    assert!(!waiting.stale && waiting.current.is_none());
    assert!(
        !run.space
            .path()
            .join(AGENT)
            .join("memory/ritmo.md")
            .exists()
    );
    assert!(!run.space.path().join(AGENT).join("memory.md").exists());
    Ok(())
}

#[tokio::test]
async fn accepting_writes_the_memory_with_its_header_and_its_index_line() -> Test {
    let run = opened()?;
    let waiting = kept_ritmo(&run).await?;
    assert!(accept(&run, &waiting.id, None)?.is_empty());
    let file = read(&run, ".vivarium/agent/memory/ritmo.md")?;
    contains_all(
        &file,
        &[
            "type: preference",
            "status: accepted",
            "created: 2026-12-09",
            "generated: { by: \"ai:claude\", at: \"2026-12-09\" }",
            "verified: { by: \"human:author\", at: \"2026-12-09\" }",
            "---\nCierra la escena con un gesto.\n",
        ],
    );
    let index = read(&run, ".vivarium/agent/memory.md")?;
    assert_eq!(index, "# Memoria\n\n- [Ritmo de cierre](memory/ritmo.md)\n");
    Ok(())
}

#[tokio::test]
async fn deciding_writes_one_outcome_line_and_empties_the_tray() -> Test {
    let run = opened()?;
    let waiting = kept_ritmo(&run).await?;
    accept(&run, &waiting.id, None)?;
    let decided = outcomes(&run, "")?;
    assert_eq!(decided.len(), 1);
    let line = &decided[0];
    assert_eq!(line["kind"], "memory");
    assert_eq!(line["label"], "preference");
    assert_eq!(line["outcome"], "accepted");
    assert!(read(&run, ".vivarium/agent/tray.json")?.contains("\"items\":[]"));
    Ok(())
}

#[tokio::test]
async fn editing_before_accepting_writes_her_words_and_rejecting_writes_nothing() -> Test {
    let run = opened()?;
    let waiting = two_waiting(&run).await?;
    accept(
        &run,
        &waiting[0].id,
        Some("Cierra con una imagen, no con una idea."),
    )?;
    run.engine
        .decide_tray(Some(WORK), &waiting[1].id, TrayDecision::Reject)?;
    assert!(read(&run, ".vivarium/agent/memory/ritmo.md")?.contains("con una imagen"));
    assert!(
        !run.space
            .path()
            .join(".vivarium/agent/memory/tono.md")
            .exists()
    );
    assert_eq!(outcome_words(&run, "outcome")?, ["edited", "rejected"]);
    Ok(())
}

fn changed_by_her(run: &Run) -> Test {
    put(
        run,
        ".vivarium/agent/memory/ritmo.md",
        "---\ntype: preference\nstatus: accepted\n---\nLo cambié yo.\n",
    )
}

async fn two_waiting(run: &Run) -> Result<Vec<TrayItem>, Box<dyn Error>> {
    let chat = chatting(run, false).await?;
    chat.propose(
        "propose_memory",
        memory_args("memory/ritmo", "Cierra con un gesto."),
    )
    .await?;
    chat.propose("propose_memory", memory_args("memory/tono", "Tono seco."))
        .await?;
    chat.kept(run)?;
    items(run)
}

async fn stale_update(run: &Run) -> Test {
    put(run, ".vivarium/agent/memory/ritmo.md", RITMO)?;
    let chat = chatting(run, false).await?;
    let update = json!({"layer":"space","target":"memory/ritmo","operation":"update","text":"Cierra con una imagen."});
    chat.propose("propose_memory", update).await?;
    chat.kept(run)?;
    changed_by_her(run)
}

const RITMO: &str =
    "---\ntype: preference\nstatus: accepted\ncreated: 2026-12-01\n---\nCierra con un gesto.\n";

#[tokio::test]
async fn an_update_shows_what_the_entry_says_now() -> Test {
    let run = opened()?;
    put(&run, ".vivarium/agent/memory/ritmo.md", RITMO)?;
    let chat = chatting(&run, false).await?;
    let update = json!({"layer":"space","target":"memory/ritmo","operation":"update","text":"Cierra con una imagen."});
    let said = chat.propose("propose_memory", update).await?;
    assert!(!failed(&said), "{said}");
    chat.kept(&run)?;
    let waiting = items(&run)?;
    assert_eq!(waiting[0].current.as_deref(), Some("Cierra con un gesto."));
    accept(&run, &waiting[0].id, None)?;
    let file = read(&run, ".vivarium/agent/memory/ritmo.md")?;
    contains_all(
        &file,
        &[
            "created: 2026-12-01",
            "modified: 2026-12-09",
            "Cierra con una imagen.",
        ],
    );
    Ok(())
}

#[tokio::test]
async fn a_proposal_goes_stale_when_its_entry_changes_and_is_never_applied() -> Test {
    let run = opened()?;
    stale_update(&run).await?;
    let waiting = items(&run)?;
    assert!(waiting[0].stale, "the entry is not what it was");
    assert!(accept(&run, &waiting[0].id, None).is_err());
    assert!(read(&run, ".vivarium/agent/memory/ritmo.md")?.contains("Lo cambié yo."));
    run.engine
        .decide_tray(Some(WORK), &waiting[0].id, TrayDecision::Reject)?;
    assert!(items(&run)?.is_empty(), "a stale proposal can be set aside");
    Ok(())
}

#[tokio::test]
async fn invalidating_moves_the_memory_under_the_history_and_deletes_nothing() -> Test {
    let run = opened()?;
    put(&run, ".vivarium/agent/memory/ritmo.md", RITMO)?;
    put(
        &run,
        ".vivarium/agent/memory.md",
        "# Memoria\n\n- [Ritmo](memory/ritmo.md)\n- [Otro](memory/otro.md)\n",
    )?;
    let chat = chatting(&run, false).await?;
    let stop = json!({"layer":"space","target":"memory/ritmo","operation":"invalidate","text":"Ya no cierra así."});
    chat.propose("propose_memory", stop).await?;
    chat.kept(&run)?;
    accept(&run, &items(&run)?[0].id, None)?;
    assert_invalidated(&run)
}

fn assert_invalidated(run: &Run) -> Test {
    let file = read(run, ".vivarium/agent/memory/ritmo.md")?;
    contains_all(
        &file,
        &[
            "status: invalid",
            "invalidated: 2026-12-09",
            "created: 2026-12-01",
            "---\nCierra con un gesto.\n",
        ],
    );
    let index = read(run, ".vivarium/agent/memory.md")?;
    assert_eq!(
        index,
        "# Memoria\n\n- [Otro](memory/otro.md)\n\n## Historial\n\n- [Ritmo](memory/ritmo.md)\n"
    );
    Ok(())
}

async fn identity_and_skill_kept(run: &Run) -> Test {
    put(
        run,
        "skills/continuidad/SKILL.md",
        "---\nname: continuidad\ndescription: Antes.\n---\nPasos de antes.\n",
    )?;
    let chat = chatting(run, false).await?;
    let identity = json!({"layer":"space","target":"identity","operation":"add","text":"Somos el equipo de Marisa."});
    let skill = json!({"layer":"space","name":"continuidad","text":"---\nname: continuidad\ndescription: Después.\n---\nPasos nuevos.\n"});
    chat.propose("propose_memory", identity).await?;
    chat.propose("propose_skill", skill).await?;
    chat.kept(run)
}

#[tokio::test]
async fn her_documents_are_written_only_when_she_accepts() -> Test {
    let run = opened()?;
    identity_and_skill_kept(&run).await?;
    assert!(
        !run.space
            .path()
            .join(".vivarium/agent/identity.md")
            .exists()
    );
    for item in items(&run)? {
        accept(&run, &item.id, None)?;
    }
    assert_eq!(
        read(&run, ".vivarium/agent/identity.md")?,
        "Somos el equipo de Marisa.\n"
    );
    assert!(read(&run, "skills/continuidad/SKILL.md")?.contains("Pasos nuevos."));
    Ok(())
}

#[tokio::test]
async fn a_skill_keeps_the_version_it_replaces_in_its_archive_and_deletes_nothing() -> Test {
    let run = opened()?;
    identity_and_skill_kept(&run).await?;
    for item in items(&run)? {
        accept(&run, &item.id, None)?;
    }
    let archive = run.space.path().join("skills/continuidad/.archive");
    let kept: Vec<_> = fs::read_dir(archive)?.collect::<Result<_, _>>()?;
    assert_eq!(kept.len(), 1);
    let old = fs::read_to_string(kept[0].path())?;
    assert_eq!(
        old,
        "---\nname: continuidad\ndescription: Antes.\n---\nPasos de antes.\n"
    );
    assert_eq!(outcome_words(&run, "kind")?, ["memory", "skill"]);
    Ok(())
}

#[tokio::test]
async fn the_bootstrap_reads_her_notes_through_one_tool() -> Test {
    let run = opened()?;
    put(
        &run,
        "AGENTS.md",
        "Escribo en español. Quiero que me pregunten antes.\n",
    )?;
    put(&run, "voice/voz.md", "Frases cortas.\n")?;
    put(&run, "practice/guia.md", "Practico los finales.\n")?;
    let chat = chatting(&run, true).await?;
    let notes = chat.propose("read_author_notes", json!({})).await?;
    assert!(!failed(&notes), "{notes}");
    let found: Value = serde_json::from_str(notes["text"].as_str().ok_or("no text")?)?;
    assert_eq!(
        found["agents"]["text"],
        "Escribo en español. Quiero que me pregunten antes.\n"
    );
    assert_eq!(found["voice"][0]["path"], "voice/voz.md");
    assert_eq!(found["practice"][0]["path"], "practice/guia.md");
    Ok(())
}

#[tokio::test]
async fn an_ordinary_chat_cannot_read_her_notes() -> Test {
    let run = opened()?;
    put(&run, "AGENTS.md", "Privado.\n")?;
    let plain = chatting(&run, false).await?;
    assert!(failed(
        &plain.propose("read_author_notes", json!({})).await?
    ));
    Ok(())
}

#[tokio::test]
async fn the_tray_is_offered_once_and_a_second_close_has_nothing_to_say() -> Test {
    let run = opened()?;
    let chat = chatting(&run, false).await?;
    chat.propose("propose_memory", memory_args("memory/ritmo", "Un gesto."))
        .await?;
    chat.kept(&run)?;
    let mut state = run.engine.state();
    assert_eq!(memory::offer_tray(&mut state.store, &layers(&run)?), 1);
    assert_eq!(memory::offer_tray(&mut state.store, &layers(&run)?), 0);
    Ok(())
}

fn entry(at: &str) -> memory::Entry<'_> {
    memory::Entry {
        at,
        what: "chat",
        conversation: "c",
        work: "tidewater",
        branch: PART_2,
        tools: &[],
        proposals: &[],
        unknown: &[],
        archive: false,
        ended: "",
        ran: None,
    }
}

#[test]
fn a_journal_only_ever_grows() -> Test {
    let run = opened()?;
    let work = Directory::open(&run.space.path().join(WORK))?;
    let mut state = run.engine.state();
    memory::journal(&mut state.store, &work, &entry("2026-12-09T09:00:00Z"))?;
    let day = read(&run, "tidewater/.vivarium/agent/journal/2026-12-09.md")?;
    memory::journal(&mut state.store, &work, &entry("2026-12-09T10:30:00Z"))?;
    let later = read(&run, "tidewater/.vivarium/agent/journal/2026-12-09.md")?;
    assert!(later.starts_with(&day), "what was written is never changed");
    contains_all(&later, &["## 09:00 · chat", "## 10:30 · chat"]);
    assert!(memory::journal(&mut state.store, &work, &entry("../../x")).is_err());
    Ok(())
}

fn rejected<'a>(id: &'a str, label: &'a str, part: &'a str) -> Verdict<'a> {
    Verdict {
        kind: "comment",
        label,
        outcome: Decided::Rejected,
        id,
        part: Some(part),
        quote: "q",
        proposed: "p",
    }
}

#[test]
fn a_proposal_has_one_outcome_line_however_many_times_it_is_written() -> Test {
    let run = opened()?;
    let work = Directory::open(&run.space.path().join(WORK))?;
    let mut state = run.engine.state();
    crate::store::outcomes::decided(
        &mut state.store,
        &work,
        "2026-12-09T10:31:00Z",
        &rejected("c1", "oficio", PART_2),
    );
    crate::store::outcomes::decided(
        &mut state.store,
        &work,
        "2026-12-09T10:32:00Z",
        &rejected("c1", "oficio", PART_2),
    );
    drop(state);
    assert_eq!(outcomes(&run, "tidewater/")?.len(), 1);
    Ok(())
}

fn anchored_memories(run: &Run, pinned: &str) -> Test {
    put(
        run,
        "tidewater/.vivarium/agent/memory/final.md",
        &format!(
            "---\ntype: agreement\nstatus: accepted\nvalid-from: {PART_2}\nvalid-from-hash: {pinned}\n---\nIris no miente.\n"
        ),
    )?;
    put(
        run,
        "tidewater/.vivarium/agent/memory/otra.md",
        "---\ntype: agreement\nstatus: accepted\nroot: roots/characters/nadie.md\n---\nSobre una raíz que no está.\n",
    )
}

#[test]
fn closing_a_part_flags_the_memory_whose_root_is_gone_and_applies_nothing() -> Test {
    let run = opened()?;
    let part = run.space.path().join(WORK).join(PART_2);
    anchored_memories(&run, &store::hash(&fs::read(&part)?))?;
    run.engine.part_closed(WORK, PART_2);
    let first: Vec<_> = items(&run)?.into_iter().map(|item| item.target).collect();
    assert_eq!(
        first,
        ["memory/otra"],
        "only the root that is gone: the part has not changed"
    );
    assert!(read(&run, "tidewater/.vivarium/agent/memory/otra.md")?.contains("status: accepted"));
    Ok(())
}

#[test]
fn closing_a_part_flags_the_memory_whose_part_changed_once_and_writes_its_journal() -> Test {
    let run = opened()?;
    let part = run.space.path().join(WORK).join(PART_2);
    anchored_memories(&run, &store::hash(&fs::read(&part)?))?;
    run.engine.part_closed(WORK, PART_2);
    fs::write(
        &part,
        format!("{}Un párrafo nuevo.\n", fs::read_to_string(&part)?),
    )?;
    run.engine.part_closed(WORK, PART_2);
    let again = items(&run)?;
    let targets: Vec<_> = again.iter().map(|item| item.target.as_str()).collect();
    assert_eq!(
        targets,
        ["memory/otra", "memory/final"],
        "no second proposal for the same memory"
    );
    assert!(again[1].text.contains("ha cambiado"), "{}", again[1].text);
    let journal = read(&run, "tidewater/.vivarium/agent/journal/2026-12-09.md")?;
    assert_eq!(journal.matches("· part closed").count(), 2);
    Ok(())
}

#[test]
fn a_close_that_leaves_something_new_waiting_tells_the_author_once() -> Test {
    let run = opened()?;
    let part = run.space.path().join(WORK).join(PART_2);
    anchored_memories(&run, &store::hash(&fs::read(&part)?))?;
    run.engine.part_closed(WORK, PART_2);
    run.engine.part_closed(WORK, PART_2);
    let told = run
        .events
        .try_iter()
        .filter(|event| matches!(event, EngineEvent::Team(TeamEvent::TrayOffered(_))))
        .count();
    assert_eq!(told, 1, "the second close had nothing new to say");
    Ok(())
}

#[test]
fn the_audit_can_be_turned_off_and_the_rejections_are_counted_by_label_and_part() -> Test {
    let run = opened()?;
    put(
        &run,
        "tidewater/.vivarium/agent/memory/otra.md",
        "---\ntype: agreement\nstatus: accepted\nroot: roots/characters/nadie.md\n---\nX.\n",
    )?;
    put(
        &run,
        ".vivarium/agent/settings.json",
        r#"{"version":1,"events":{"closeAudit":false,"preferenceFromRejections":{"after":2}}}"#,
    )?;
    let work = Directory::open(&run.space.path().join(WORK))?;
    {
        let mut state = run.engine.state();
        for (id, label, part) in [
            ("a", "oficio", PART_2),
            ("b", "oficio", PART_2),
            ("c", "voz", PART_2),
            ("d", "oficio", "other.md"),
        ] {
            crate::store::outcomes::decided(
                &mut state.store,
                &work,
                "2026-12-09T10:00:00Z",
                &rejected(id, label, part),
            );
        }
    }
    run.engine.part_closed(WORK, PART_2);
    assert!(items(&run)?.is_empty(), "the audit is off");
    let after = memory::resolve_events(&layers(&run)?).after;
    let groups = closing::rejections(&work, PART_2, after);
    assert_eq!(groups.len(), 1);
    assert_eq!(
        (groups[0].label.as_str(), groups[0].rejected.len()),
        ("oficio", 2)
    );
    assert!(closing::rejections(&work, PART_2, 3).is_empty());
    Ok(())
}

type Kept = std::sync::Arc<std::sync::Mutex<Vec<String>>>;

async fn lessons_client(run: &Run, kept: &Kept) -> Result<(Client, Running), Box<dyn Error>> {
    let whole = lock(&run.engine.server)
        .vivarium
        .clone()
        .ok_or("no serving work")?;
    let groups = vec![closing::Group {
        label: "oficio".to_owned(),
        rejected: vec![
            closing::Rejection {
                quote: "Cuando sonó".to_owned(),
                proposed: "Al sonar".to_owned(),
                ..closing::Rejection::default()
            };
            3
        ],
    }];
    let sink = kept.clone();
    let write: runs::LessonsWriter = Box::new(move |asked| {
        sink.lock()
            .map_err(|_| EngineError::Invalid("lock".to_owned()))?
            .push(asked.rule);
        Ok(())
    });
    let server = runs::lessons_checking(whole, groups, write).ok_or("no server")?;
    let running = tools::start(server).ok_or("no server")?;
    let config = Config {
        url: format!("http://{}/mcp", running.address),
        address: running.address,
        token: running.token.to_string(),
    };
    Ok((connect(&config).await?, running))
}

#[tokio::test]
async fn the_lessons_run_has_two_tools_and_reads_only_what_she_rejected() -> Test {
    let run = opened()?;
    let kept = Kept::default();
    let (client, _running) = lessons_client(&run, &kept).await?;
    let tools = names_of(&client.peer().list_tools(None).await?.tools);
    assert_eq!(
        tools,
        ["read_rejections", "propose_preference", "read_more"]
    );
    let read = text(&call(&client, "read_rejections", json!({})).await?);
    contains_all(&read, &["Al sonar", "oficio"]);
    Ok(())
}

#[tokio::test]
async fn the_lessons_run_may_propose_only_for_a_rejected_label_with_words_in_range() -> Test {
    let run = opened()?;
    let kept = Kept::default();
    let (client, _running) = lessons_client(&run, &kept).await?;
    let good = json!({"label":"oficio","rule":"Prefiere «Cuando sonó» a «Al sonar».","before":"Al sonar","after":"Cuando sonó"});
    let result = call(&client, "propose_preference", good).await?;
    assert_ne!(result.is_error, Some(true), "{}", text(&result));
    for bad in [
        json!({"label":"voz","rule":"Otra.","before":"a","after":"b"}),
        json!({"label":"oficio","rule":"  ","before":"a","after":"b"}),
        json!({"label":"oficio","rule":"R.","before":"","after":"b"}),
    ] {
        assert_eq!(
            call(&client, "propose_preference", bad).await?.is_error,
            Some(true)
        );
    }
    assert_eq!(kept.lock().map_err(|_| "lock")?.len(), 1);
    Ok(())
}

const CONVERSATION: &str = "11111111-2222-3333-4444-555555555555";

fn offers(run: &Run) -> Vec<u32> {
    run.events
        .try_iter()
        .filter_map(|event| match event {
            EngineEvent::Team(TeamEvent::TrayOffered(offer)) => Some(offer.count),
            _ => None,
        })
        .collect()
}

#[tokio::test]
async fn when_a_conversation_ends_its_journal_says_so_and_what_waits_is_offered_once() -> Test {
    let run = opened()?;
    crate::team::api::tests::agent::put_conversation(
        &run,
        crate::team::api::tests::agent::two_turns(),
    )?;
    let chat = chatting(&run, false).await?;
    chat.propose("propose_memory", memory_args("memory/ritmo", "Un gesto."))
        .await?;
    chat.kept(&run)?;
    run.engine.close_chat(WORK, CONVERSATION);
    run.engine.close_chat(WORK, CONVERSATION);
    assert_eq!(
        offers(&run),
        [1],
        "told once, and the second close had nothing new"
    );
    let journal = read(&run, "tidewater/.vivarium/agent/journal/2026-12-09.md")?;
    contains_all(&journal, &["· session end", CONVERSATION]);
    assert_eq!(items(&run)?.len(), 1, "offering decides nothing");
    Ok(())
}

#[test]
fn a_conversation_nobody_wrote_in_has_nothing_to_close() -> Test {
    let run = opened()?;
    run.engine.close_chat(WORK, CONVERSATION);
    run.engine.close_chat(WORK, "not-a-conversation");
    assert!(offers(&run).is_empty());
    assert!(!run.space.path().join("tidewater/.vivarium/agent").exists());
    Ok(())
}

fn review_target(consistency: bool) -> ReviewTarget {
    ReviewTarget {
        consistency,
        work_id: WORK.to_owned(),
        branch_id: PART_2.to_owned(),
        selection: None,
        lenses: Vec::new(),
        discussion: None,
        skip_commented: false,
        copyedit: false,
        reading: None,
        avoid: Vec::new(),
        second_reading: None,
        journal: None,
        watch: None,
    }
}

#[test]
fn a_review_and_a_check_leave_their_journal_entry_like_a_chat_turn() -> Test {
    let run = opened()?;
    let work = Directory::open(&run.space.path().join(WORK))?;
    (run.engine.review_journal(&review_target(false), &work))(
        ReviewStage::Done,
        2,
        &Ran::chosen(Model::Claude),
    );
    (run.engine.review_journal(&review_target(true), &work))(
        ReviewStage::UsageLimit,
        0,
        &Ran::chosen(Model::Claude),
    );
    (run.engine.review_journal(&review_target(true), &work))(
        ReviewStage::Missing,
        0,
        &Ran::chosen(Model::Claude),
    );
    let journal = read(&run, "tidewater/.vivarium/agent/journal/2026-12-09.md")?;
    contains_all(
        &journal,
        &[
            "## 12:00 · review\n\n- AI: Claude Code\n- Work: tidewater\n",
            &format!("- Branch: {PART_2}\n- Proposals: 2 comments\n"),
            "## 12:00 · check\n",
            "- Ended: UsageLimit\n",
        ],
    );
    assert!(
        !journal.contains("- Proposals: 0"),
        "a check that left nothing says nothing of it"
    );
    assert_eq!(
        journal.matches("· check").count(),
        1,
        "a check that found no agent to ask was no task"
    );
    Ok(())
}

#[test]
fn a_draft_leaves_its_journal_entry_with_what_it_proposed() -> Test {
    let run = opened()?;
    let work = Directory::open(&run.space.path().join(WORK))?;
    let state = std::sync::Arc::downgrade(&run.engine.state);
    crate::team::api::tray::journal_task(
        &state,
        &work,
        "2026-12-09T12:05:00Z",
        ("draft", PART_2, &["one draft".to_owned()], ""),
        &Ran::chosen(Model::Claude),
    );
    let journal = read(&run, "tidewater/.vivarium/agent/journal/2026-12-09.md")?;
    contains_all(&journal, &["## 12:05 · draft", "- Proposals: one draft\n"]);
    Ok(())
}
