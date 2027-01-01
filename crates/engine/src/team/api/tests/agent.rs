//! The agent layer on a real author space: what the engine assembles from the files, what the chat's
//! read tools answer, and what the author's own writes do. The model is never in these tests.

use std::error::Error;
use std::fs;
use std::path::Path;

use serde_json::{Value, json};

use crate::base::error::EngineError;
use crate::base::locks::lock;
use crate::store::{self, Directory};
use crate::team::api::tests::tool_server::{
    Client, Config, PART_2, Run, Test, WORK, call, connect, files, opened, started, text,
};
use crate::team::chat::{ChatBranch, ChatStage, ChatTurn, Conversation};
use crate::team::memory::{
    self, AgentDocument, AgentDocumentView, AgentLayer, AgentNotice, Layers, NoticeKind, Origin,
    Piece, PieceId,
};
use crate::team::tools::{self, Running};

const AGENT: &str = ".vivarium/agent";

fn put(root: &Path, relative: &str, text: &str) -> Test {
    let file = root.join(relative);
    if let Some(parent) = file.parent() {
        fs::create_dir_all(parent)?;
    }
    fs::write(file, text)?;
    Ok(())
}

fn put_all(root: &Path, files: &[(&str, &str)]) -> Test {
    for (relative, text) in files {
        put(root, relative, text)?;
    }
    Ok(())
}

fn layers(run: &Run) -> Result<Layers, Box<dyn Error>> {
    let work = Directory::open(&run.space.path().join(WORK))?;
    Ok(Layers::open(&work)?)
}

fn piece(pieces: &[Piece], id: PieceId) -> Result<&Piece, Box<dyn Error>> {
    pieces
        .iter()
        .find(|piece| piece.id == id)
        .ok_or_else(|| "no such piece".into())
}

#[test]
fn a_space_with_no_agent_files_has_the_apps_identity_and_nothing_is_created() -> Test {
    let run = opened()?;
    let before = files(run.space.path())?;
    let assembly = memory::assemble(&layers(&run)?);
    let identity = piece(&assembly.pieces, PieceId::Identity)?;
    assert_eq!(identity.origin, Origin::App);
    assert!(identity.present && !identity.cut);
    for id in [
        PieceId::Author,
        PieceId::Work,
        PieceId::SpaceMemory,
        PieceId::WorkMemory,
    ] {
        assert!(!piece(&assembly.pieces, id)?.present, "{id:?}");
    }
    assert!(assembly.stable.contains("El equipo editorial"));
    assert!(assembly.notices.is_empty());
    assert_eq!(files(run.space.path())?, before, "assembling wrote nothing");
    assert!(!run.space.path().join(".vivarium/agent").exists());
    assert!(!run.space.path().join(WORK).join(AGENT).exists());
    Ok(())
}

const HERS: [(&str, &str); 5] = [
    (
        ".vivarium/agent/identity.md",
        "Somos el equipo de Marisa.\n",
    ),
    (
        ".vivarium/agent/author.md",
        "Prefiere que se le pregunte antes.\n",
    ),
    (
        "tidewater/.vivarium/agent/work.md",
        "En esta novela, Iris no miente.\n",
    ),
    (
        ".vivarium/agent/memory.md",
        "- [Ritmo](memory/ritmo.md) — tres golpes\n",
    ),
    (
        "tidewater/.vivarium/agent/memory.md",
        "- [Faro](memory/faro.md)\n",
    ),
];

#[test]
fn every_piece_says_which_layer_it_comes_from() -> Test {
    let run = opened()?;
    put_all(run.space.path(), &HERS)?;
    let assembly = memory::assemble(&layers(&run)?);
    let origins: Vec<(PieceId, Origin)> = assembly
        .pieces
        .iter()
        .map(|piece| (piece.id, piece.origin))
        .collect();
    assert_eq!(
        origins,
        [
            (PieceId::Identity, Origin::Space),
            (PieceId::Author, Origin::Space),
            (PieceId::Work, Origin::Work),
            (PieceId::SpaceMemory, Origin::Space),
            (PieceId::WorkMemory, Origin::Work),
            (PieceId::Skills, Origin::Space),
        ]
    );
    Ok(())
}

#[test]
fn the_spaces_identity_replaces_the_apps_and_the_works_text_adds_to_the_rest() -> Test {
    let run = opened()?;
    put_all(run.space.path(), &HERS)?;
    let stable = memory::assemble(&layers(&run)?).stable;
    assert!(
        !stable.contains("El equipo editorial"),
        "hers replaced the app's"
    );
    let said = [
        "equipo de Marisa",
        "Prefiere",
        "Iris no miente",
        "tres golpes",
        "faro.md",
    ];
    let order = said.map(|text| stable.find(text));
    assert!(order.iter().all(Option::is_some), "{order:?}");
    assert!(order.windows(2).all(|pair| pair[0] < pair[1]), "{order:?}");
    Ok(())
}

#[test]
fn a_piece_over_its_cap_is_cut_at_the_cap_and_says_so_and_the_cap_comes_from_the_settings() -> Test
{
    let run = opened()?;
    let space = run.space.path();
    put(
        space,
        ".vivarium/agent/author.md",
        &"Una frase larga. ".repeat(100),
    )?;
    put(
        space,
        ".vivarium/agent/settings.json",
        r#"{"version":1,"caps":{"author":300,"work":200}}"#,
    )?;
    put(
        space,
        "tidewater/.vivarium/agent/settings.json",
        r#"{"version":1,"caps":{"work":150}}"#,
    )?;
    put(space, "tidewater/.vivarium/agent/work.md", &"x".repeat(180))?;
    let assembly = memory::assemble(&layers(&run)?);
    let author = piece(&assembly.pieces, PieceId::Author)?;
    assert_eq!((author.size, author.cap, author.cut), (1_700, 300, true));
    assert_eq!(author.text.chars().count(), 300);
    let work = piece(&assembly.pieces, PieceId::Work)?;
    assert_eq!(
        (work.size, work.cap, work.cut),
        (180, 150, true),
        "the work's cap wins"
    );
    let identity = piece(&assembly.pieces, PieceId::Identity)?;
    assert_eq!(identity.cap, 2_500, "a key nobody set keeps the default");
    assert!(
        assembly
            .stable
            .contains("is longer than its limit and is cut here")
    );
    Ok(())
}

#[test]
fn settings_that_do_not_validate_run_on_the_defaults_with_a_notice_and_a_newer_file_is_left_alone()
-> Test {
    let run = opened()?;
    let space = run.space.path();
    put(
        space,
        ".vivarium/agent/settings.json",
        r#"{"version":1,"caps":{"author":5}}"#,
    )?;
    let newer = r#"{"version":9,"caps":{"work":400},"future":true}"#;
    put(space, "tidewater/.vivarium/agent/settings.json", newer)?;
    let assembly = memory::assemble(&layers(&run)?);
    assert_eq!(piece(&assembly.pieces, PieceId::Author)?.cap, 2_500);
    assert_eq!(piece(&assembly.pieces, PieceId::Work)?.cap, 2_500);
    assert_eq!(
        assembly.notices,
        [
            AgentNotice {
                origin: Origin::Space,
                file: format!("{AGENT}/settings.json"),
                kind: NoticeKind::Invalid,
            },
            AgentNotice {
                origin: Origin::Work,
                file: format!("{AGENT}/settings.json"),
                kind: NoticeKind::Newer,
            },
        ]
    );
    assert_eq!(
        fs::read_to_string(space.join("tidewater/.vivarium/agent/settings.json"))?,
        newer
    );
    Ok(())
}

#[test]
fn a_link_or_a_binary_file_in_the_layer_is_not_read_and_is_said() -> Test {
    let run = opened()?;
    let space = run.space.path();
    put(space, "elsewhere.md", "Secreto fuera de la capa.\n")?;
    fs::create_dir_all(space.join(".vivarium/agent"))?;
    std::os::unix::fs::symlink(
        space.join("elsewhere.md"),
        space.join(".vivarium/agent/author.md"),
    )?;
    fs::write(space.join("tidewater/.vivarium"), b"")?;
    let assembly = memory::assemble(&layers(&run)?);
    assert!(!assembly.stable.contains("Secreto"));
    assert!(
        assembly
            .notices
            .iter()
            .any(|notice| notice.kind == NoticeKind::Unreadable)
    );
    Ok(())
}

// ── The chat's read tools ───────────────────────────────────────────────────────────────────────

async fn chatting(run: &Run, turn: &str) -> Result<(Client, Running), Box<dyn Error>> {
    chatting_about(run, PART_2, turn).await
}

async fn chatting_about(
    run: &Run,
    part: &str,
    turn: &str,
) -> Result<(Client, Running), Box<dyn Error>> {
    let whole = lock(&run.engine.server)
        .vivarium
        .clone()
        .ok_or("no serving work")?;
    let server = whole.chatting(part, turn).ok_or("no chat server")?;
    let running = tools::start(server).ok_or("no server")?;
    let config = Config {
        url: format!("http://{}/mcp", running.address),
        address: running.address,
        token: running.token.to_string(),
    };
    Ok((connect(&config).await?, running))
}

fn memory(kind: &str, status: &str, body: &str) -> String {
    format!("---\ntype: {kind}\nstatus: {status}\nmodified: 2026-12-12\n---\n{body}\n")
}

fn put_memories(space: &Path) -> Test {
    put(
        space,
        ".vivarium/agent/memory/ritmo.md",
        &memory(
            "preference",
            "accepted",
            "Cierra la escena con un gesto, no con una idea.",
        ),
    )?;
    put(
        space,
        ".vivarium/agent/memory/faro.md",
        &memory("agreement", "accepted", "El faro del espacio."),
    )?;
    put(
        space,
        "tidewater/.vivarium/agent/memory/faro.md",
        &memory(
            "rejected",
            "accepted",
            "El faro de esta obra: Año Nuevo sin luz.",
        ),
    )?;
    put(
        space,
        ".vivarium/agent/memory.md",
        "- [Ritmo de cierre](memory/ritmo.md) — con un gesto\n",
    )?;
    Ok(())
}

#[tokio::test]
async fn a_question_about_the_whole_work_reads_any_part_and_changes_the_prose_of_none() -> Test {
    let run = opened()?;
    let (client, _server) = chatting_about(&run, "", "turn").await?;
    let read = call(&client, "read_branch", json!({ "branch": PART_2 })).await?;
    assert_ne!(read.is_error, Some(true), "{}", text(&read));
    call(&client, "read_decisions", json!({})).await?;
    let change = json!({ "quote": "Nora", "replacement": "Iris", "rationale": "Otro nombre." });
    let refused = call(&client, "propose_prose", change).await?;
    assert_eq!(refused.is_error, Some(true));
    assert!(
        text(&refused).contains("which part to open"),
        "{}",
        text(&refused)
    );
    Ok(())
}

#[tokio::test]
async fn the_chat_is_offered_three_read_tools_for_memory_and_conversations_and_they_only_read()
-> Test {
    let run = opened()?;
    let (client, _server) = chatting(&run, "turn").await?;
    let tools = client.peer().list_tools(None).await?.tools;
    for name in ["read_memory", "search_memory", "search_conversations"] {
        let tool = tools.iter().find(|tool| tool.name == name).ok_or(name)?;
        let read_only = tool
            .annotations
            .as_ref()
            .and_then(|notes| notes.read_only_hint);
        assert_eq!(read_only, Some(true), "{name}");
    }
    Ok(())
}

#[tokio::test]
async fn read_memory_takes_the_works_over_the_spaces_and_reads_nothing_else() -> Test {
    let run = opened()?;
    put_memories(run.space.path())?;
    let before = files(run.space.path())?;
    let (client, _server) = chatting(&run, "turn").await?;
    let answer = call(&client, "read_memory", json!({ "slug": "faro" })).await?;
    let found: Value = serde_json::from_str(&text(&answer))?;
    assert_eq!(found["layer"], "work");
    assert!(text(&answer).contains("sin luz"));
    let space = call(
        &client,
        "read_memory",
        json!({ "slug": "faro", "layer": "space" }),
    )
    .await?;
    assert!(text(&space).contains("El faro del espacio."));
    let only_space = call(&client, "read_memory", json!({ "slug": "ritmo" })).await?;
    assert_eq!(only_space.is_error, Some(false));
    assert_eq!(files(run.space.path())?, before, "reading wrote nothing");
    Ok(())
}

#[tokio::test]
async fn read_memory_refuses_a_name_that_is_not_one_plain_memory() -> Test {
    let run = opened()?;
    put_memories(run.space.path())?;
    let (client, _server) = chatting(&run, "turn").await?;
    for slug in [
        "../faro",
        "memory/faro",
        "/etc/hosts",
        "FARO",
        "faro.md",
        "",
        "nada",
    ] {
        let refused = call(&client, "read_memory", json!({ "slug": slug })).await?;
        assert_eq!(refused.is_error, Some(true), "{slug}");
    }
    let unknown = call(
        &client,
        "read_memory",
        json!({ "slug": "faro", "layer": "app" }),
    )
    .await?;
    assert_eq!(unknown.is_error, Some(true));
    Ok(())
}

#[tokio::test]
async fn search_memory_finds_words_in_both_layers_without_caring_for_accents() -> Test {
    let run = opened()?;
    put_memories(run.space.path())?;
    let (client, _server) = chatting(&run, "turn").await?;
    let found = results(&call(&client, "search_memory", json!({ "query": "ano nuevo" })).await?)?;
    assert_eq!(found.len(), 1);
    assert_eq!(
        (found[0]["layer"].as_str(), found[0]["slug"].as_str()),
        (Some("work"), Some("faro"))
    );
    assert_eq!(found[0]["kind"], "rejected");
    assert!(
        found[0]["snippet"]
            .as_str()
            .unwrap_or_default()
            .contains("Año Nuevo")
    );
    let both = results(&call(&client, "search_memory", json!({ "query": "FARO" })).await?)?;
    assert_eq!(both.len(), 2);
    Ok(())
}

#[tokio::test]
async fn search_memory_wants_some_words_and_not_a_page_of_them() -> Test {
    let run = opened()?;
    let (client, _server) = chatting(&run, "turn").await?;
    for refused in [
        json!({ "query": "" }),
        json!({ "query": "x".repeat(201) }),
        json!({}),
    ] {
        assert_eq!(
            call(&client, "search_memory", refused).await?.is_error,
            Some(true)
        );
    }
    Ok(())
}

/// The `results` an answer of a search holds.
fn results(answer: &rmcp::model::CallToolResult) -> Result<Vec<Value>, Box<dyn Error>> {
    let found: Value = serde_json::from_str(&text(answer))?;
    Ok(found["results"].as_array().cloned().unwrap_or_default())
}

fn turn(id: &str, question: &str, answer: &str) -> ChatTurn {
    ChatTurn {
        id: id.to_owned(),
        branch: Some(ChatBranch {
            id: PART_2.to_owned(),
            label: "Parte (II)".to_owned(),
        }),
        quote: None,
        question: question.to_owned(),
        model: None,
        reading: Vec::new(),
        answer: answer.to_owned(),
        stage: ChatStage::Done,
        reset_at: None,
        proposals: Vec::new(),
        changes: Vec::new(),
        branch_proposals: Vec::new(),
        selection: None,
        anchor: None,
        sent: None,
        given: Vec::new(),
        citations: Vec::new(),
        opens: None,
        prepare: false,
    }
}

pub(crate) fn put_conversation(run: &Run, turns: Vec<ChatTurn>) -> Test {
    let id = "11111111-2222-3333-4444-555555555555";
    let conversation = Conversation {
        version: 1,
        id: id.to_owned(),
        title: "La campana".to_owned(),
        updated_at: "2026-12-10T10:00:00Z".to_owned(),
        model: None,
        model_name: None,
        pinned: false,
        turns,
    };
    put(
        run.space.path(),
        &format!("{WORK}/.vivarium/conversations/{id}.json"),
        &serde_json::to_string(&conversation)?,
    )
}

/// What a search tool answers with, as the list of results.
async fn search(client: &Client, tool: &str, query: &str) -> Result<Vec<Value>, Box<dyn Error>> {
    results(&call(client, tool, json!({ "query": query })).await?)
}

pub(crate) fn two_turns() -> Vec<ChatTurn> {
    vec![
        turn(
            "t1",
            "¿Por qué suena la campana?",
            "Porque Iris la toca al ANOCHECER.",
        ),
        turn("t2", "Sigue con el faro", "El faro queda apagado."),
        turn("now", "¿Y la campana otra vez?", ""),
    ]
}

#[tokio::test]
async fn search_conversations_returns_the_literal_messages_with_their_conversation_and_turn() -> Test
{
    let run = opened()?;
    put_conversation(&run, two_turns())?;
    let before = files(run.space.path())?;
    let (client, _server) = chatting(&run, "now").await?;
    let asked = search(&client, "search_conversations", "campana").await?;
    assert_eq!(asked.len(), 1, "the turn being answered is not searched");
    assert_eq!(
        asked[0]["conversation"],
        "11111111-2222-3333-4444-555555555555"
    );
    assert_eq!(
        (asked[0]["turn"].as_str(), asked[0]["number"].as_u64()),
        (Some("t1"), Some(1))
    );
    assert_eq!(asked[0]["role"], "author");
    assert_eq!(asked[0]["text"], "¿Por qué suena la campana?");
    assert_eq!(files(run.space.path())?, before);
    Ok(())
}

#[tokio::test]
async fn search_conversations_gives_the_assistants_words_as_they_were_written() -> Test {
    let run = opened()?;
    put_conversation(&run, two_turns())?;
    let (client, _server) = chatting(&run, "now").await?;
    let said = search(&client, "search_conversations", "anochecer").await?;
    assert_eq!(said[0]["role"], "assistant");
    assert_eq!(said[0]["text"], "Porque Iris la toca al ANOCHECER.");
    assert_eq!(said[0]["truncated"], false);
    Ok(())
}

// ── The author's own writes ─────────────────────────────────────────────────────────────────────

#[test]
fn the_panel_lists_the_pieces_the_memories_and_what_the_last_turn_sent() -> Test {
    let run = opened()?;
    put_memories(run.space.path())?;
    let context = run.engine.agent_context(Some(WORK))?;
    let ids: Vec<PieceId> = context.pieces.iter().map(|piece| piece.id).collect();
    assert_eq!(
        ids,
        [
            PieceId::Identity,
            PieceId::Author,
            PieceId::Work,
            PieceId::SpaceMemory,
            PieceId::WorkMemory,
            PieceId::Skills
        ]
    );
    let titles: Vec<(AgentLayer, &str, &str)> = context
        .memories
        .iter()
        .map(|entry| (entry.layer, entry.slug.as_str(), entry.title.as_str()))
        .collect();
    assert_eq!(
        titles,
        [
            (
                AgentLayer::Work,
                "faro",
                "El faro de esta obra: Año Nuevo sin luz."
            ),
            (AgentLayer::Space, "faro", "El faro del espacio."),
            (AgentLayer::Space, "ritmo", "Ritmo de cierre"),
        ]
    );
    assert!(context.last.is_none());
    let mut sent = turn("t1", "Hola", "Buenas.");
    sent.sent = Some(memory::SentContext {
        pieces: context.pieces.clone(),
        where_text: "Where you are".to_owned(),
        material: vec!["Parte (II)".to_owned()],
    });
    put_conversation(&run, vec![sent])?;
    let last = run
        .engine
        .agent_context(Some(WORK))?
        .last
        .ok_or("the last turn")?;
    assert_eq!(last.where_text, "Where you are");
    assert_eq!(last.pieces.len(), 6);
    Ok(())
}

fn save(
    run: &Run,
    document: AgentDocument,
    text: &str,
    base: Option<&str>,
) -> Result<AgentDocumentView, EngineError> {
    run.engine
        .save_agent_document(Some(WORK), document, text, base)
}

#[test]
fn the_author_edits_her_documents_through_the_store() -> Test {
    let run = opened()?;
    let space = run.space.path();
    let fresh = run
        .engine
        .agent_document(Some(WORK), AgentDocument::Identity)?;
    assert_eq!((fresh.origin, fresh.hash.clone()), (Origin::App, None));
    assert!(fresh.text.contains("El equipo editorial"));
    let saved = save(&run, AgentDocument::Identity, "Somos otro equipo.\n", None)?;
    assert_eq!(
        (saved.origin, saved.text.as_str()),
        (Origin::Space, "Somos otro equipo.\n")
    );
    let identity = fs::read_to_string(space.join(".vivarium/agent/identity.md"))?;
    assert_eq!(identity, "Somos otro equipo.\n");
    let work = save(&run, AgentDocument::Work, "Iris no miente.", None)?;
    assert_eq!(work.origin, Origin::Work);
    let kept = fs::read_to_string(space.join("tidewater/.vivarium/agent/work.md"))?;
    assert_eq!(kept, "Iris no miente.");
    Ok(())
}

#[test]
fn a_file_that_changed_since_she_opened_it_is_never_overwritten() -> Test {
    let run = opened()?;
    let space = run.space.path();
    let saved = save(&run, AgentDocument::Identity, "Somos otro equipo.\n", None)?;
    // Another program writes the file between her opening it and her saving it.
    fs::write(
        space.join(".vivarium/agent/identity.md"),
        "Escrito desde fuera.\n",
    )?;
    let stale = save(
        &run,
        AgentDocument::Identity,
        "Mi versión.",
        saved.hash.as_deref(),
    );
    assert!(matches!(stale, Err(EngineError::ExternalEditConflict)));
    let held = fs::read_to_string(space.join(".vivarium/agent/identity.md"))?;
    assert_eq!(held, "Escrito desde fuera.\n");
    let again = save(&run, AgentDocument::Author, "x", Some("not-a-hash"));
    assert!(matches!(again, Err(EngineError::ExternalEditConflict)));
    assert!(!space.join(".vivarium/agent/author.md").exists());
    Ok(())
}

#[test]
fn emptying_a_document_takes_her_file_away_so_the_layer_below_speaks_again() -> Test {
    let run = opened()?;
    let space = run.space.path();
    let saved = run.engine.save_agent_document(
        Some(WORK),
        AgentDocument::Identity,
        "Somos otro equipo.\n",
        None,
    )?;
    let emptied = run.engine.save_agent_document(
        Some(WORK),
        AgentDocument::Identity,
        "  \n",
        saved.hash.as_deref(),
    )?;
    assert!(!space.join(".vivarium/agent/identity.md").exists());
    assert_eq!((emptied.origin, emptied.hash), (Origin::App, None));
    let long = "x".repeat(300_000);
    assert!(
        run.engine
            .save_agent_document(Some(WORK), AgentDocument::Author, &long, None)
            .is_err()
    );
    assert!(
        run.engine
            .save_agent_document(Some(WORK), AgentDocument::Author, "a\0b", None)
            .is_err()
    );
    Ok(())
}

#[test]
fn deleting_a_memory_is_hers_and_takes_its_line_out_of_the_index() -> Test {
    let run = opened()?;
    let space = run.space.path();
    put_memories(space)?;
    put(
        space,
        ".vivarium/agent/memory.md",
        "# Memoria\n- [Ritmo de cierre](memory/ritmo.md) — con un gesto\n- [Faro](memory/faro.md)\n",
    )?;
    let view = run
        .engine
        .agent_memory(Some(WORK), AgentLayer::Space, "ritmo")?;
    assert!(view.text.contains("Cierra la escena"));
    run.engine
        .delete_agent_memory(Some(WORK), AgentLayer::Space, "ritmo")?;
    assert!(!space.join(".vivarium/agent/memory/ritmo.md").exists());
    assert!(
        space.join(".vivarium/agent/memory/faro.md").exists(),
        "another memory is untouched"
    );
    assert_eq!(
        fs::read_to_string(space.join(".vivarium/agent/memory.md"))?,
        "# Memoria\n- [Faro](memory/faro.md)\n"
    );
    assert!(
        run.engine
            .delete_agent_memory(Some(WORK), AgentLayer::Space, "ritmo")
            .is_err()
    );
    for slug in ["../author", "memory/faro", "..", ""] {
        assert!(
            run.engine
                .delete_agent_memory(Some(WORK), AgentLayer::Space, slug)
                .is_err(),
            "{slug}"
        );
        assert!(
            run.engine
                .agent_memory(Some(WORK), AgentLayer::Work, slug)
                .is_err(),
            "{slug}"
        );
    }
    Ok(())
}

#[test]
fn what_the_author_writes_is_a_file_of_her_folder_that_the_versions_keep() -> Test {
    let run = opened()?;
    run.engine.save_agent_document(
        Some(WORK),
        AgentDocument::Author,
        "Prefiere preguntas.",
        None,
    )?;
    let root = run.space.path();
    for args in [&["init", "-q"][..], &["add", "-A"]] {
        let started = std::process::Command::new("git")
            .args(args)
            .current_dir(root)
            .status()?;
        assert!(started.success());
    }
    let kept = store::tracked_files(root, &[".vivarium"]).ok_or("no repository")?;
    assert!(
        kept.iter().any(|path| path == ".vivarium/agent/author.md"),
        "{kept:?}"
    );
    Ok(())
}

#[test]
fn settings_without_a_work_open_shows_the_space_alone() -> Test {
    let run = started()?;
    let space = run.space.path();
    put(space, ".vivarium/agent/author.md", "Prefiere preguntas.")?;
    put(
        space,
        ".vivarium/agent/memory/ritmo.md",
        &memory("preference", "accepted", "Cierra con un gesto."),
    )?;
    put(space, "tidewater/.vivarium/agent/work.md", "De la obra.")?;
    let context = run.engine.agent_context(None)?;
    assert!(piece(&context.pieces, PieceId::Author)?.present);
    assert!(
        !piece(&context.pieces, PieceId::Work)?.present,
        "the work's text is not offered"
    );
    assert_eq!(context.memories.len(), 1);
    assert!(context.last.is_none());
    Ok(())
}

#[test]
fn settings_without_a_work_open_writes_only_in_the_space() -> Test {
    let run = started()?;
    let space = run.space.path();
    put(
        space,
        ".vivarium/agent/memory/ritmo.md",
        &memory("preference", "accepted", "Cierra con un gesto."),
    )?;
    run.engine
        .save_agent_document(None, AgentDocument::Identity, "Un equipo.", None)?;
    assert_eq!(
        fs::read_to_string(space.join(".vivarium/agent/identity.md"))?,
        "Un equipo."
    );
    assert!(
        run.engine
            .save_agent_document(None, AgentDocument::Work, "x", None)
            .is_err()
    );
    assert!(
        run.engine
            .agent_memory(None, AgentLayer::Work, "ritmo")
            .is_err()
    );
    run.engine
        .delete_agent_memory(None, AgentLayer::Space, "ritmo")?;
    assert!(!space.join(".vivarium/agent/memory/ritmo.md").exists());
    Ok(())
}
