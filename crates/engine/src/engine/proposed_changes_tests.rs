//! The changes an assistant proposes, from its tool to the author's answer. A card writes nothing until
//! she accepts it; accepting leaves the file as the app's own call would, and «Deshacer» gives it back.
//! The model is never here: a client calls the tools as an agent would.

use crate::notebook::NotebookEntry;
use crate::scenes::{SceneAction, SceneData};
use crate::store::Directory;
use crate::{DecisionMark, NotebookEdit};
use std::collections::BTreeMap;
use std::error::Error;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use vivarium_core::Document;

use serde_json::{Value, json};

use super::properties_tests::{LETTERS, NORA, PART_2, WORK, tidewater};
use super::tool_server_tests::{Client, Config, Test, call, connect, text};
use super::{Engine, lock};
use crate::ai::chat::{ChatAction, ChatDecision, Conversation, UndoScope};
use crate::payload::RootEdits;
use crate::property_views::{PropertyChange, PropertyValueView};
use crate::proposed_changes::{ChangeBlock, ChangeCard};
use crate::{DiscoveryChange, Stands};

const CONVERSATION: &str = "22222222-3333-4444-5555-666666666666";
const IRIS: &str = "roots/characters/iris-calloway.md";
const PAIR: &str = "roots/relationships/nora-iris.md";

struct Room {
    _space: tempfile::TempDir,
    engine: Engine,
    work: PathBuf,
    client: Client,
    server: crate::ai::Vivarium,
    _running: crate::ai::Running,
}

/// The changes with their kinds, from the action each case says.
fn kinded(area: &str, mut changes: Value) -> Value {
    for change in changes.as_array_mut().into_iter().flatten() {
        if let Some(change) = change.as_object_mut()
            && let Some(action) = change.remove("action")
        {
            let kind = format!("{area}.{}", action.as_str().unwrap_or_default());
            change.insert("kind".to_owned(), Value::String(kind));
        }
    }
    changes
}

async fn room() -> Result<Room, Box<dyn Error>> {
    let (space, engine, work) = tidewater()?;
    let whole = lock(&engine.server)
        .vivarium
        .clone()
        .ok_or("no serving work")?;
    let types: Arc<[_]> = engine.root_types_for(&work).into();
    let server = whole
        .chatting_with(PART_2, "turn", types)
        .ok_or("no chat server")?;
    let running = crate::ai::start(server.clone()).ok_or("no server")?;
    let config = Config {
        url: format!("http://{}/mcp", running.address),
        address: running.address,
        token: running.token.to_string(),
    };
    let client = connect(&config).await?;
    Ok(Room {
        _space: space,
        engine,
        work,
        client,
        server,
        _running: running,
    })
}

impl Room {
    async fn reads(&self, roots: &[&str]) -> Test {
        for root in roots {
            let said = call(&self.client, "read_root", json!({ "root": root })).await?;
            assert_ne!(said.is_error, Some(true), "{}", text(&said));
        }
        Ok(())
    }

    /// What the tool answers, and whether it refused. Each change is of the kind `area` and its action.
    async fn asks(&self, area: &str, changes: Value) -> Result<(bool, String), Box<dyn Error>> {
        let arguments = json!({
            "rationale": "Se lo ha contado hablando.",
            "changes": kinded(area, changes),
        });
        let said = call(&self.client, "propose_in_app", arguments).await?;
        Ok((said.is_error == Some(true), text(&said)))
    }

    /// Proposes, and keeps the card in a conversation as the engine does when the reply ends.
    async fn card(&self, tool: &str, changes: Value) -> Result<ChangeCard, Box<dyn Error>> {
        let (refused, said) = self.asks(tool, changes).await?;
        assert!(!refused, "{said}");
        let card = self.server.held_changes().pop().ok_or("no card")?;
        keep(&self.work, &card)?;
        Ok(card)
    }

    fn accept(&self, card: &ChangeCard) -> Result<Conversation, Box<dyn Error>> {
        let words = vec![None; card.items.len()];
        let action = ChatAction::Apply {
            shown: Box::new(card.clone()),
            words,
        };
        Ok(self
            .engine
            .decide_chat(WORK, CONVERSATION, &card.id, action)?)
    }

    fn undo(&self, card: &ChangeCard) -> Result<(), crate::EngineError> {
        let scope = UndoScope::Chat {
            conversation_id: CONVERSATION.to_owned(),
        };
        self.engine.undo_proposal(WORK, scope, &card.id)
    }

    /// The files but the templates, which a root turned to the new format leaves behind as in the app.
    fn written(&self) -> Result<BTreeMap<PathBuf, Vec<u8>>, Box<dyn Error>> {
        Ok(without_templates(self.files()?))
    }

    fn read(&self, file: &str) -> Result<String, Box<dyn Error>> {
        Ok(fs::read_to_string(self.work.join(file))?)
    }

    /// Every file of the work but what Vivarium keeps hidden.
    fn files(&self) -> Result<BTreeMap<PathBuf, Vec<u8>>, Box<dyn Error>> {
        let mut found = BTreeMap::new();
        walk(&self.work, &self.work, &mut found)?;
        Ok(found)
    }
}

fn walk(base: &Path, at: &Path, found: &mut BTreeMap<PathBuf, Vec<u8>>) -> Test {
    for entry in fs::read_dir(at)? {
        let entry = entry?;
        if entry.file_name().to_string_lossy().starts_with('.') {
            continue;
        }
        if entry.file_type()?.is_dir() {
            walk(base, &entry.path(), found)?;
        } else {
            let relative = entry.path().strip_prefix(base)?.to_owned();
            found.insert(relative, fs::read(entry.path())?);
        }
    }
    Ok(())
}

/// Says which files differ, in their words.
fn same(left: &BTreeMap<PathBuf, Vec<u8>>, right: &BTreeMap<PathBuf, Vec<u8>>, what: &str) {
    let text = |bytes: Option<&Vec<u8>>| bytes.map(|one| unnamed(&String::from_utf8_lossy(one)));
    let mut paths: Vec<&PathBuf> = left.keys().chain(right.keys()).collect();
    paths.sort();
    for path in paths {
        assert_eq!(
            text(left.get(path)),
            text(right.get(path)),
            "{what}: {}",
            path.display()
        );
    }
}

/// The text without the ids its scenes were given, which are drawn at random.
fn unnamed(text: &str) -> String {
    let mut parts = text.split("<!-- scene: ");
    let first = parts.next().unwrap_or_default().to_owned();
    parts.fold(first, |said, part| {
        let rest = part.find("-->").map_or(part, |at| &part[at..]);
        said + "<!-- scene: " + rest
    })
}

fn without_templates(mut files: BTreeMap<PathBuf, Vec<u8>>) -> BTreeMap<PathBuf, Vec<u8>> {
    files.retain(|path, _| !path.starts_with("templates"));
    files
}

fn keep(work: &Path, card: &ChangeCard) -> Test {
    let conversation = json!({
        "version": 1, "id": CONVERSATION, "title": "Nora", "updatedAt": "2026-12-11T10:00:00Z",
        "turns": [{
            "id": "turn", "branch": { "id": PART_2, "label": "Parte 2" }, "quote": null,
            "question": "Apunta esto", "model": null, "reading": [], "answer": "Te lo dejo.",
            "stage": "done", "resetAt": null, "proposals": [], "changes": [card],
            "branchProposals": []
        }]
    });
    let folder = work.join(".vivarium/conversations");
    fs::create_dir_all(&folder)?;
    fs::write(
        folder.join(format!("{CONVERSATION}.json")),
        serde_json::to_string(&conversation)?,
    )?;
    Ok(())
}

fn statuses(conversation: &Conversation) -> Vec<ChatDecision> {
    let cards = conversation.turns.iter().flat_map(|turn| &turn.changes);
    cards
        .flat_map(|card| &card.items)
        .map(|item| item.status)
        .collect()
}

/// The same change asked of the engine, as the screen asks it.
fn directly(engine: &Engine, root: &str, change: &PropertyChange) -> Test {
    let base = engine.root_properties(WORK, root)?.revision;
    engine.change_root_property(WORK, root, &base, change)?;
    Ok(())
}

fn words(words: &[&str]) -> PropertyValueView {
    PropertyValueView {
        words: words.iter().map(|word| (*word).to_owned()).collect(),
        ..PropertyValueView::default()
    }
}

fn add(name: &str, holds: &str) -> PropertyChange {
    PropertyChange::Add {
        name: name.to_owned(),
        holds: holds.to_owned(),
    }
}

fn put(name: &str, value: PropertyValueView) -> PropertyChange {
    PropertyChange::Put {
        name: name.to_owned(),
        value,
    }
}

/// One card: what the tool is asked and what the screen would ask for the same.
struct Case {
    what: &'static str,
    root: &'static str,
    /// The changes made before either, by hand, on both works.
    before: Vec<PropertyChange>,
    asked: Value,
    direct: Vec<PropertyChange>,
}

fn since() -> String {
    "../../branches/ep3-harvest-festival/ch-05-iris/part-2.md".to_owned()
}

fn cases() -> Vec<Case> {
    let mut cases = value_cases();
    cases.extend(replaced_cases());
    cases.extend(shape_cases());
    cases.extend(link_cases());
    cases
}

fn value_cases() -> Vec<Case> {
    let from = PropertyValueView {
        since: Some(since()),
        ..words(&["farera"])
    };
    let knows = PropertyValueView {
        who: Some("../characters/iris-calloway.md".to_owned()),
        ..words(&["suspects"])
    };
    vec![
        Case {
            what: "a new property with its value from a part on",
            root: NORA,
            before: Vec::new(),
            asked: json!([
                { "root": NORA, "action": "add", "name": "Oficio", "holds": "text" },
                { "root": "Nora", "action": "put", "name": "Oficio", "words": ["farera"], "since": PART_2 },
            ]),
            direct: vec![add("Oficio", "text"), put("Oficio", from)],
        },
        Case {
            what: "a list",
            root: NORA,
            before: vec![add("Manías", "list")],
            asked: json!([{ "root": NORA, "action": "put", "name": "Manías", "words": ["la sal", "las llaves"] }]),
            direct: vec![put("Manías", words(&["la sal", "las llaves"]))],
        },
        Case {
            what: "who suspects",
            root: LETTERS,
            before: vec![add("Lo saben", "who-knows")],
            asked: json!([{ "root": LETTERS, "action": "put", "name": "Lo saben", "who": "Iris Calloway", "words": ["suspects"] }]),
            direct: vec![put("Lo saben", knows)],
        },
        Case {
            what: "a root as value",
            root: NORA,
            before: vec![add("Hermana", "root")],
            asked: json!([{ "root": NORA, "action": "put", "name": "Hermana", "words": ["Iris Calloway"] }]),
            direct: vec![put("Hermana", words(&["./iris-calloway.md"]))],
        },
    ]
}

fn replaced_cases() -> Vec<Case> {
    vec![
        Case {
            what: "a value replaced",
            root: NORA,
            before: vec![add("Oficio", "text"), put("Oficio", words(&["farera"]))],
            asked: json!([{ "root": NORA, "action": "replace", "name": "Oficio", "old_words": ["farera"], "words": ["patrona"] }]),
            direct: vec![PropertyChange::Replace {
                name: "Oficio".to_owned(),
                index: 0,
                value: words(&["patrona"]),
            }],
        },
        Case {
            what: "a value taken out",
            root: NORA,
            before: vec![add("Oficio", "text"), put("Oficio", words(&["farera"]))],
            asked: json!([{ "root": NORA, "action": "remove_value", "name": "Oficio", "old_words": ["farera"] }]),
            direct: vec![PropertyChange::RemoveValue {
                name: "Oficio".to_owned(),
                index: 0,
            }],
        },
    ]
}

fn shape_cases() -> Vec<Case> {
    let oficio = || vec![add("Oficio", "text"), put("Oficio", words(&["farera"]))];
    vec![
        Case {
            what: "options",
            root: NORA,
            before: vec![add("Estado", "option")],
            asked: json!([{ "root": NORA, "action": "options", "name": "Estado", "options": ["viva", "ausente"] }]),
            direct: vec![PropertyChange::Options {
                name: "Estado".to_owned(),
                options: vec!["viva".to_owned(), "ausente".to_owned()],
            }],
        },
        Case {
            what: "a property renamed",
            root: NORA,
            before: oficio(),
            asked: json!([{ "root": NORA, "action": "rename", "name": "Oficio", "to": "Trabajo" }]),
            direct: vec![PropertyChange::Rename {
                name: "Oficio".to_owned(),
                to: "Trabajo".to_owned(),
            }],
        },
        Case {
            what: "a property taken out",
            root: NORA,
            before: oficio(),
            asked: json!([{ "root": NORA, "action": "remove", "name": "Oficio" }]),
            direct: vec![PropertyChange::Remove {
                name: "Oficio".to_owned(),
            }],
        },
    ]
}

fn link_cases() -> Vec<Case> {
    let connect = || PropertyChange::Connect {
        with: "./iris-calloway.md".to_owned(),
        label: "hermanas".to_owned(),
        since: None,
    };
    vec![
        Case {
            what: "a connection",
            root: NORA,
            before: Vec::new(),
            asked: json!([{ "root": NORA, "action": "connect", "with": "Iris Calloway", "label": "hermanas" }]),
            direct: vec![connect()],
        },
        Case {
            what: "a connection taken out",
            root: NORA,
            before: vec![connect()],
            asked: json!([{ "root": NORA, "action": "disconnect", "with": IRIS }]),
            direct: vec![PropertyChange::Disconnect {
                with: "./iris-calloway.md".to_owned(),
            }],
        },
        Case {
            what: "a relationship's label from a part on",
            root: PAIR,
            before: Vec::new(),
            asked: json!([{ "root": PAIR, "action": "label", "label": "se pesan juntas", "since": PART_2 }]),
            direct: vec![PropertyChange::Label {
                label: "se pesan juntas".to_owned(),
                since: Some(since()),
            }],
        },
    ]
}

/// Two works alike: the one a card is accepted in, and the one the screen's calls are made in.
struct Twins {
    room: Room,
    _space: tempfile::TempDir,
    engine: Engine,
    other: PathBuf,
}

async fn twins(case: &Case) -> Result<Twins, Box<dyn Error>> {
    let room = room().await?;
    let (space, engine, other) = tidewater()?;
    for change in &case.before {
        directly(&room.engine, case.root, change)?;
        directly(&engine, case.root, change)?;
    }
    Ok(Twins {
        room,
        _space: space,
        engine,
        other,
    })
}

async fn holds(case: &Case) -> Test {
    let twins = twins(case).await?;
    let room = &twins.room;
    room.reads(&[case.root]).await?;
    let first = room.files()?;
    let card = room.card("property", case.asked.clone()).await?;
    assert_eq!(
        room.files()?,
        first,
        "{}: proposing writes nothing",
        case.what
    );
    accepted(room, &card, case.what)?;
    leaves_it_as_the_app(&twins, case)?;
    room.undo(&card)?;
    same(&room.written()?, &without_templates(first), case.what);
    Ok(())
}

fn leaves_it_as_the_app(twins: &Twins, case: &Case) -> Test {
    for change in &case.direct {
        directly(&twins.engine, case.root, change)?;
    }
    let theirs = fs::read_to_string(twins.other.join(case.root))?;
    assert_eq!(twins.room.read(case.root)?, theirs, "{}", case.what);
    Ok(())
}

/// Accepts the card and asks that every change of it was made.
fn accepted(room: &Room, card: &ChangeCard, what: &str) -> Test {
    let conversation = room.accept(card)?;
    let done = vec![ChatDecision::Accepted; card.items.len()];
    let blocked: Vec<_> = conversation.turns[0].changes[0]
        .items
        .iter()
        .map(|item| item.blocked)
        .collect();
    assert_eq!(statuses(&conversation), done, "{what}: {blocked:?}");
    Ok(())
}

#[tokio::test]
async fn every_property_change_is_proposed_accepted_as_the_app_writes_it_and_taken_back() -> Test {
    for case in cases() {
        holds(&case)
            .await
            .map_err(|error| format!("{}: {error}", case.what))?;
    }
    Ok(())
}

/// Accepts a root card, compares the work with what the direct calls leave, and takes it back.
async fn as_the_app(
    reads: &[&str],
    asked: Value,
    direct: impl Fn(&Engine) -> Test,
    undone: bool,
) -> Test {
    let room = room().await?;
    let (_other, engine, other) = tidewater()?;
    room.reads(reads).await?;
    let first = room.files()?;
    let card = room.card("root", asked.clone()).await?;
    assert_eq!(room.files()?, first, "{asked}: proposing writes nothing");
    accepted(&room, &card, &asked.to_string())?;
    direct(&engine)?;
    as_left((&room, &card), &other, (&asked, first, undone))
}

/// The work reads as the screen's calls leave it, and the card gives it back when the app can.
fn as_left(
    (room, card): (&Room, &ChangeCard),
    other: &Path,
    (asked, first, undone): (&Value, BTreeMap<PathBuf, Vec<u8>>, bool),
) -> Test {
    matches_work(room, other, asked)?;
    let undoable = card_now(room)?.items.iter().all(|item| item.undoable);
    assert_eq!(undoable, undone, "{asked}");
    taken_back(room, card, first, undone)
}

fn matches_work(room: &Room, other: &Path, asked: &Value) -> Test {
    let mut expected = BTreeMap::new();
    walk(other, other, &mut expected)?;
    same(
        &room.files()?,
        &expected,
        &format!("{asked}: as the app leaves it"),
    );
    Ok(())
}

fn taken_back(
    room: &Room,
    card: &ChangeCard,
    first: BTreeMap<PathBuf, Vec<u8>>,
    undone: bool,
) -> Test {
    if !undone {
        assert!(room.undo(card).is_err(), "nothing to take back");
        return Ok(());
    }
    room.undo(card)?;
    same(&room.written()?, &without_templates(first), "taken back");
    Ok(())
}

fn revision(engine: &Engine, root: &str) -> Result<String, Box<dyn Error>> {
    Ok(engine.peek_root(WORK, root)?.revision)
}

#[tokio::test]
async fn a_root_is_renamed_named_again_and_given_its_line_as_the_app_does() -> Test {
    as_the_app(
        &[NORA],
        json!([{ "action": "rename", "root": NORA, "name": "Nora Vance Ruiz" }]),
        |engine| {
            let base = revision(engine, NORA)?;
            engine.rename_root(WORK, NORA, &base, "Nora Vance Ruiz")?;
            Ok(())
        },
        true,
    )
    .await?;
    as_the_app(
        &[NORA],
        json!([{ "action": "add_alias", "root": NORA, "name": "Norita" }]),
        |engine| {
            let base = engine.open_root(WORK, NORA)?.revision;
            let changes = RootEdits {
                aliases: vec!["Norita".to_owned()],
                ..RootEdits::default()
            };
            engine.save_root(WORK, NORA, &base, changes)?;
            Ok(())
        },
        true,
    )
    .await?;
    as_the_app(
        &[NORA],
        json!([{ "action": "line", "root": NORA, "line": "La que vigila el puerto." }]),
        |engine| {
            let base = revision(engine, NORA)?;
            engine.describe_root(WORK, NORA, &base, "La que vigila el puerto.")?;
            Ok(())
        },
        true,
    )
    .await
}

#[tokio::test]
async fn a_root_is_retired_and_changes_template_as_the_app_does() -> Test {
    as_the_app(
        &[NORA],
        json!([{ "action": "retire", "root": NORA, "replacement": "Iris Calloway" }]),
        |engine| {
            let base = revision(engine, NORA)?;
            engine.deprecate_root(WORK, NORA, &base, Some(IRIS))?;
            Ok(())
        },
        true,
    )
    .await?;
    as_the_app(
        &[NORA],
        json!([{ "action": "template", "root": NORA, "template": "Place" }]),
        |engine| {
            engine.change_root_template(WORK, NORA, "Place")?;
            Ok(())
        },
        true,
    )
    .await
}

#[tokio::test]
async fn a_new_root_says_all_at_once_and_has_no_undo_of_its_own() -> Test {
    let asked = json!([{
        "action": "new", "template": "Character", "name": "Lena", "line": "La farera.",
        "text": "Llegó con la marea.",
        "properties": [{ "name": "Oficio", "holds": "text", "words": ["farera"] }],
    }]);
    as_the_app(
        &[],
        asked,
        |engine| {
            let kind = engine.root_type(&engine.work(WORK)?, "Character")?;
            let mut state = lock(&engine.state);
            let work = state.work(WORK)?;
            let file = format!(
                "{}Llegó con la marea.\n",
                crate::roots::template(&kind, "Lena", "2026-12-11T10:00:00Z")
            );
            let made =
                crate::roots::create_text(&mut state.store, &work, &kind, None, "Lena", file)?;
            let id = made.id().to_owned();
            drop(state);
            let base = revision(engine, &id)?;
            engine.describe_root(WORK, &id, &base, "La farera.")?;
            let had = engine.root_properties(WORK, &id)?;
            if !had.properties.iter().any(|one| one.name == "Oficio") {
                directly(engine, &id, &add("Oficio", "text"))?;
            }
            directly(engine, &id, &put("Oficio", words(&["farera"])))
        },
        false,
    )
    .await
}

fn retired(room: &Room) -> Result<String, Box<dyn Error>> {
    let base = revision(&room.engine, NORA)?;
    room.engine.deprecate_root(WORK, NORA, &base, None)?;
    room.read(NORA)
}

#[tokio::test]
async fn a_retired_root_is_brought_back() -> Test {
    let room = room().await?;
    let retired = retired(&room)?;
    room.reads(&[NORA]).await?;
    let card = room
        .card("root", json!([{ "action": "bring_back", "root": NORA }]))
        .await?;
    room.accept(&card)?;
    assert!(room.read(NORA)?.contains("status: stable"));
    room.undo(&card)?;
    assert_eq!(room.read(NORA)?, retired);
    Ok(())
}

async fn refused(room: &Room, tool: &str, changes: Value, because: &str) -> Test {
    let first = room.files()?;
    let held = room.server.held_changes().len();
    let (refused, said) = room.asks(tool, changes).await?;
    assert!(refused && said.contains(because), "{because}: {said}");
    assert_eq!(room.server.held_changes().len(), held);
    assert_eq!(room.files()?, first);
    Ok(())
}

#[tokio::test]
async fn what_cannot_be_done_is_said_at_once_and_nothing_is_proposed() -> Test {
    let room = room().await?;
    let line = json!([{ "action": "line", "root": NORA, "line": "La que vigila." }]);
    refused(&room, "root", line.clone(), "read_root").await?;
    room.reads(&[NORA]).await?;
    let invented =
        json!([{ "action": "rename", "root": "roots/characters/nobody.md", "name": "X" }]);
    refused(&room, "root", invented, "there is no root").await?;
    let taken = json!([{ "action": "new", "template": "Character", "name": "iris calloway" }]);
    refused(&room, "root", taken, "already called").await?;
    let template = json!([{ "action": "new", "template": "Ghost", "name": "Lena" }]);
    refused(&room, "root", template, "no template").await?;
    let absent = json!([{ "root": NORA, "action": "put", "name": "Oficio", "words": ["farera"] }]);
    refused(&room, "property", absent, "add it first").await?;
    let nobody = json!([{ "root": NORA, "action": "connect", "with": "Nadie", "label": "x" }]);
    refused(&room, "property", nobody, "Nadie").await?;
    room.card("root", line.clone()).await?;
    refused(&room, "root", line, "already waits").await
}

#[tokio::test]
async fn a_card_stops_at_the_first_change_that_no_longer_holds() -> Test {
    let room = room().await?;
    directly(&room.engine, NORA, &add("Oficio", "text"))?;
    room.reads(&[NORA, IRIS]).await?;
    let card = room
        .card(
            "property",
            json!([
                { "root": IRIS, "action": "add", "name": "Voz", "holds": "text" },
                { "root": NORA, "action": "put", "name": "Oficio", "words": ["farera"] },
                { "root": IRIS, "action": "put", "name": "Voz", "words": ["ronca"] },
            ]),
        )
        .await?;
    // She says the value herself before she answers the card.
    directly(&room.engine, NORA, &put("Oficio", words(&["patrona"])))?;
    let hers = room.read(NORA)?;
    let conversation = room.accept(&card)?;
    let open = ChatDecision::Open;
    assert_eq!(
        statuses(&conversation),
        [ChatDecision::Accepted, open, open]
    );
    let kept = &conversation.turns[0].changes[0];
    assert_eq!(kept.items[1].blocked, Some(ChangeBlock::Changed));
    assert_eq!(room.read(NORA)?, hers);
    assert!(!room.read(IRIS)?.contains("ronca"));
    Ok(())
}

#[tokio::test]
async fn a_target_that_went_writes_nothing() -> Test {
    let room = room().await?;
    room.reads(&[NORA]).await?;
    let card = room
        .card(
            "root",
            json!([{ "action": "line", "root": NORA, "line": "Otra." }]),
        )
        .await?;
    fs::remove_file(room.work.join(NORA))?;
    let first = room.files()?;
    let conversation = room.accept(&card)?;
    let item = &conversation.turns[0].changes[0].items[0];
    assert_eq!(item.blocked, Some(ChangeBlock::Gone));
    assert_eq!(room.files()?, first);
    Ok(())
}

#[tokio::test]
async fn rejecting_writes_nothing_outside_vivarium_and_both_answers_are_in_the_log() -> Test {
    let room = room().await?;
    room.reads(&[NORA]).await?;
    let card = room
        .card(
            "root",
            json!([{ "action": "line", "root": NORA, "line": "Otra." }]),
        )
        .await?;
    let first = room.files()?;
    let reason = Some("No es así".to_owned());
    let conversation =
        room.engine
            .decide_chat(WORK, CONVERSATION, &card.id, ChatAction::Reject { reason })?;
    assert_eq!(statuses(&conversation), [ChatDecision::Rejected]);
    assert_eq!(room.files()?, first);
    let log = room.read(".vivarium/decisions.jsonl")?;
    assert!(
        log.contains("No es así") && log.contains(&format!("{}~0", card.id)),
        "{log}"
    );
    Ok(())
}

#[tokio::test]
async fn her_words_are_what_is_written_and_a_card_that_changed_is_not_accepted() -> Test {
    let room = room().await?;
    room.reads(&[NORA]).await?;
    let card = room
        .card(
            "root",
            json!([{ "action": "line", "root": NORA, "line": "Otra." }]),
        )
        .await?;
    let mut shown = card.clone();
    shown.rationale = "otra cosa".to_owned();
    let stale = ChatAction::Apply {
        shown: Box::new(shown),
        words: vec![None],
    };
    let first = room.files()?;
    assert!(
        room.engine
            .decide_chat(WORK, CONVERSATION, &card.id, stale)
            .is_err()
    );
    assert_eq!(room.files()?, first);
    let edited = ChatAction::Apply {
        shown: Box::new(card.clone()),
        words: vec![Some("La que se queda.".to_owned())],
    };
    room.engine
        .decide_chat(WORK, CONVERSATION, &card.id, edited)?;
    assert!(room.read(NORA)?.contains("La que se queda."));
    Ok(())
}

#[tokio::test]
async fn an_undo_over_what_she_wrote_since_leaves_it_as_it_is() -> Test {
    let room = room().await?;
    room.reads(&[NORA]).await?;
    let card = room
        .card(
            "root",
            json!([{ "action": "line", "root": NORA, "line": "Otra." }]),
        )
        .await?;
    room.accept(&card)?;
    directly(&room.engine, NORA, &add("Oficio", "text"))?;
    let hers = room.read(NORA)?;
    assert!(room.undo(&card).is_err());
    assert_eq!(room.read(NORA)?, hers);
    Ok(())
}

/// What the views ask of the engine for who finds out what, proposed, accepted and taken back.
async fn discovered(before: &[DiscoveryChange], asked: Value, direct: DiscoveryChange) -> Test {
    let room = room().await?;
    let (_other, engine, other) = twin()?;
    said_before(&room, &engine, before)?;
    reads_for_finding(&room).await?;
    let first = room.files()?;
    let card = room.card("find", json!([asked.clone()])).await?;
    assert_eq!(room.files()?, first, "{asked}: proposing writes nothing");
    accepted(&room, &card, &asked.to_string())?;
    engine.change_discovery(WORK, LETTERS, &direct)?;
    as_the_view_and_back(&room, &card, &other, first)
}

/// A second work, for what the app's own calls leave.
fn twin() -> Result<(tempfile::TempDir, Engine, PathBuf), Box<dyn Error>> {
    tidewater()
}

fn both(setup: fn(&Engine) -> Test, engines: [&Engine; 2]) -> Test {
    engines.into_iter().try_for_each(setup)
}

/// What both works say before either change.
fn said_before(room: &Room, engine: &Engine, before: &[DiscoveryChange]) -> Test {
    for change in before {
        room.engine.change_discovery(WORK, LETTERS, change)?;
        engine.change_discovery(WORK, LETTERS, change)?;
    }
    Ok(())
}

/// The secret reads as the view's own change leaves it, and the card gives it back.
fn as_the_view_and_back(
    room: &Room,
    card: &ChangeCard,
    other: &Path,
    first: BTreeMap<PathBuf, Vec<u8>>,
) -> Test {
    let theirs = fs::read_to_string(other.join(LETTERS))?;
    assert_eq!(room.read(LETTERS)?, theirs);
    room.undo(card)?;
    same(&room.written()?, &without_templates(first), "who finds out");
    Ok(())
}

async fn reads_knowledge(room: &Room) -> Test {
    room.reads(&[LETTERS]).await?;
    let read = call(&room.client, "read_knowledge", json!({ "root": LETTERS })).await?;
    assert_ne!(read.is_error, Some(true), "{}", text(&read));
    Ok(())
}

fn placed(know: Stands) -> DiscoveryChange {
    DiscoveryChange::Place {
        who: IRIS.to_owned(),
        know,
        part: Some(PART_2.to_owned()),
    }
}

fn discoveries_asked() -> Vec<(Vec<DiscoveryChange>, Value, DiscoveryChange)> {
    let iris = || IRIS.to_owned();
    let asks = |action: &str| json!({ "action": action, "root": LETTERS, "who": "Iris Calloway" });
    let with = |mut asked: Value, more: Value| {
        if let (Some(asked), Some(more)) = (asked.as_object_mut(), more.as_object()) {
            asked.extend(more.clone());
        }
        asked
    };
    vec![
        (
            Vec::new(),
            with(asks("place"), json!({ "know": "knows", "part": PART_2 })),
            placed(Stands::Knows),
        ),
        (
            vec![placed(Stands::Knows)],
            with(asks("stage"), json!({ "know": "suspects" })),
            DiscoveryChange::Stage {
                who: iris(),
                from: Stands::Knows,
                to: Stands::Suspects,
            },
        ),
        (
            vec![placed(Stands::Knows)],
            asks("remove"),
            DiscoveryChange::Remove { who: iris() },
        ),
        (
            vec![placed(Stands::Knows)],
            with(asks("believes"), json!({ "words": "que se perdieron" })),
            DiscoveryChange::Believes {
                who: iris(),
                words: "que se perdieron".to_owned(),
            },
        ),
        (
            Vec::new(),
            with(asks("stand"), json!({ "know": "suspects", "part": PART_2 })),
            DiscoveryChange::Stand {
                who: iris(),
                state: Some(Stands::Suspects),
                part: PART_2.to_owned(),
            },
        ),
    ]
}

#[tokio::test]
async fn who_finds_out_is_proposed_as_the_views_say_it_and_taken_back() -> Test {
    for (before, asked, direct) in discoveries_asked() {
        discovered(&before, asked, direct).await?;
    }
    Ok(())
}

#[tokio::test]
async fn a_value_says_only_what_its_property_takes_so_that_the_card_shows_all_of_it() -> Test {
    let room = room().await?;
    directly(&room.engine, NORA, &add("Oficio", "text"))?;
    directly(&room.engine, LETTERS, &add("Lo saben", "who-knows"))?;
    room.reads(&[NORA, LETTERS]).await?;
    let who = json!([{ "root": NORA, "action": "put", "name": "Oficio", "words": ["farera"], "who": IRIS }]);
    refused(&room, "property", who, "who is only for").await?;
    let of = json!([{ "root": NORA, "action": "put", "name": "Oficio", "words": ["farera"], "of": IRIS }]);
    refused(&room, "property", of, "of is only for").await?;
    let two = json!([{ "root": LETTERS, "action": "put", "name": "Lo saben", "who": IRIS, "words": ["knows", "todo"] }]);
    refused(&room, "property", two, "who knows takes who").await?;
    let kind = json!([{ "root": NORA, "action": "add", "name": "Voz", "holds": "cualquier cosa" }]);
    refused(&room, "property", kind, "holds is one of").await
}

#[tokio::test]
async fn only_what_the_property_holds_as_roots_is_called_by_their_names() -> Test {
    let room = room().await?;
    directly(&room.engine, NORA, &add("Oficio", "text"))?;
    directly(&room.engine, NORA, &add("Hermana", "root"))?;
    room.reads(&[NORA]).await?;
    let card = room
        .card(
            "property",
            json!([
                { "root": NORA, "action": "put", "name": "Oficio", "words": ["./iris-calloway.md"] },
                { "root": NORA, "action": "put", "name": "Hermana", "words": ["Iris Calloway"] },
            ]),
        )
        .await?;
    let named = |at: usize| card.items[at].names.get("ref:./iris-calloway.md");
    assert_eq!(named(0), None);
    assert_eq!(named(1).map(String::as_str), Some("Iris Calloway"));
    Ok(())
}

/// Keeps a root from the team, as its page does.
fn kept_from_team(room: &Room, root: &str) -> Test {
    let base = revision(&room.engine, root)?;
    let never = crate::payload::RootContext::Never;
    room.engine.set_root_context(WORK, root, &base, never)?;
    Ok(())
}

#[tokio::test]
async fn nothing_of_a_root_kept_from_the_team_is_confirmed_to_the_model() -> Test {
    let room = room().await?;
    directly(&room.engine, IRIS, &add("Oficio", "text"))?;
    kept_from_team(&room, IRIS)?;
    let absent = "there is no root";
    for (tool, change) in [
        (
            "property",
            json!({ "root": IRIS, "action": "put", "name": "Oficio", "words": ["x"] }),
        ),
        (
            "property",
            json!({ "root": IRIS, "action": "put", "name": "Nada", "words": ["x"] }),
        ),
        (
            "property",
            json!({ "root": IRIS, "action": "add", "name": "Oficio", "holds": "text" }),
        ),
        (
            "root",
            json!({ "action": "line", "root": IRIS, "line": "x" }),
        ),
    ] {
        refused(&room, tool, json!([change]), absent).await?;
    }
    // Its name is free for the model; the author is told of the clash when she accepts.
    let card = room
        .card(
            "root",
            json!([{ "action": "new", "template": "Character", "name": "Iris Calloway" }]),
        )
        .await?;
    let first = room.files()?;
    let conversation = room.accept(&card)?;
    let item = &conversation.turns[0].changes[0].items[0];
    assert_eq!(item.blocked, Some(ChangeBlock::Taken));
    assert_eq!(room.files()?, first);
    Ok(())
}

/// A change to the tree or the outline: proposed, accepted as the screen's calls leave the work, and
/// taken back when the app can.
async fn planned(
    area: &str,
    setup: fn(&Engine) -> Test,
    asked: Value,
    direct: impl Fn(&Engine) -> Test,
    undone: bool,
) -> Test {
    let room = room().await?;
    let (_other, engine, other) = twin()?;
    both(setup, [&room.engine, &engine])?;
    reads_first(&room).await?;
    let first = room.files()?;
    let card = room.card(area, json!([asked.clone()])).await?;
    assert_eq!(room.files()?, first, "{asked}: proposing writes nothing");
    accepted(&room, &card, &asked.to_string())?;
    direct(&engine)?;
    as_left((&room, &card), &other, (&asked, first, undone))
}

/// The card as its conversation keeps it.
fn card_now(room: &Room) -> Result<ChangeCard, Box<dyn Error>> {
    let kept = room.read(&format!(".vivarium/conversations/{CONVERSATION}.json"))?;
    let conversation: Conversation = serde_json::from_str(&kept)?;
    Ok(conversation.turns[0].changes[0].clone())
}

const CHAPTER: &str = "branches/ep3-harvest-festival/ch-05-iris/branch.md";
const PART_3: &str = "branches/ep3-harvest-festival/ch-05-iris/part-3.md";

fn nothing(_: &Engine) -> Test {
    Ok(())
}

fn third(engine: &Engine) -> Test {
    engine.add_branch(WORK, Some(CHAPTER), Some("part"))?;
    Ok(())
}

/// The outline is there before the change, as in a work that has one.
fn with_outline(engine: &Engine) -> Test {
    let change = serde_json::from_value(
        json!({ "kind": "summary", "branch": PART_2, "text": "Las llaves." }),
    )?;
    engine.outline_change(WORK, &change)?;
    Ok(())
}

#[tokio::test]
async fn a_new_part_and_its_place_are_made_as_the_navigator_makes_them() -> Test {
    planned(
        "part",
        nothing,
        json!({ "action": "new", "parent": CHAPTER, "type": "part", "name": "La marea" }),
        |engine| {
            let added = engine.add_branch(WORK, Some(CHAPTER), Some("part"))?;
            engine.rename_branch(WORK, &added.id, Some("La marea"))?;
            Ok(())
        },
        false,
    )
    .await?;
    planned(
        "part",
        third,
        json!({ "action": "move", "part": PART_3, "how": "up" }),
        |engine| {
            engine.move_branch(WORK, PART_3, &crate::BranchMove::Up)?;
            Ok(())
        },
        false,
    )
    .await
}

#[tokio::test]
async fn a_parts_name_date_and_point_of_view_are_written_and_taken_back() -> Test {
    planned(
        "part",
        nothing,
        json!({ "action": "rename", "part": PART_2, "name": "La marea" }),
        |engine| {
            engine.rename_branch(WORK, PART_2, Some("La marea"))?;
            Ok(())
        },
        true,
    )
    .await?;
    planned(
        "part",
        nothing,
        json!({ "action": "date", "part": PART_2, "day": "2026-12-18" }),
        dated,
        true,
    )
    .await?;
    planned(
        "part",
        nothing,
        json!({ "action": "point_of_view", "part": PART_2, "root": "Iris Calloway" }),
        |engine| {
            let view = engine.open_branch(WORK, PART_2)?;
            engine.set_branch_point_of_view(WORK, PART_2, Some(IRIS), &view.revision)?;
            Ok(())
        },
        true,
    )
    .await
}

fn dated(engine: &Engine) -> Test {
    let moves = [crate::DeliveryMove {
        branch_id: PART_2.to_owned(),
        change: crate::DeliveryChange::Day {
            day: Some("2026-12-18".to_owned()),
        },
    }];
    engine.change_deliveries(WORK, &moves)?;
    Ok(())
}

fn outlined(change: Value) -> impl Fn(&Engine) -> Test {
    move |engine| {
        let change = serde_json::from_value(change.clone())?;
        engine.outline_change(WORK, &change)?;
        Ok(())
    }
}

#[tokio::test]
async fn the_outlines_changes_are_proposed_as_its_views_make_them() -> Test {
    let episode = "branches/ep3-harvest-festival/branch.md";
    planned(
        "outline",
        with_outline,
        json!({ "action": "summary", "part": PART_2, "text": "Nora cuenta las llaves." }),
        outlined(json!({ "kind": "summary", "branch": PART_2, "text": "Nora cuenta las llaves." })),
        true,
    )
    .await?;
    planned(
        "outline",
        with_outline,
        json!({ "action": "narrator", "part": PART_2, "name": "Iris" }),
        outlined(json!({ "kind": "narrator", "branch": PART_2, "name": "Iris" })),
        true,
    )
    .await?;
    planned(
        "outline",
        nothing,
        json!({ "action": "group", "part": episode, "name": "La cosecha" }),
        outlined(json!({ "kind": "station", "station": episode, "name": "La cosecha" })),
        false,
    )
    .await?;
    planned(
        "outline",
        nothing,
        json!({ "action": "add_group" }),
        outlined(json!({ "kind": "addStation" })),
        false,
    )
    .await
}

#[tokio::test]
async fn a_card_taken_after_the_tree_changed_writes_nothing_over_it() -> Test {
    let room = room().await?;
    let card = room
        .card(
            "part",
            json!([{ "action": "rename", "part": PART_2, "name": "La marea" }]),
        )
        .await?;
    room.engine.rename_branch(WORK, PART_2, Some("El muelle"))?;
    let first = room.files()?;
    let conversation = room.accept(&card)?;
    let item = &conversation.turns[0].changes[0].items[0];
    assert_eq!(item.blocked, Some(ChangeBlock::Changed));
    assert_eq!(room.files()?, first);
    let absent = json!([{ "action": "rename", "part": "branches/nada.md", "name": "X" }]);
    refused(&room, "part", absent, "there is no branch").await?;
    let unknown = json!([{ "action": "explode", "part": PART_2 }]);
    refused(&room, "part", unknown, "unknown variant").await
}

/// A card of a newer version: a kind this one does not know, beside one it does.
#[tokio::test]
async fn a_change_of_a_newer_version_is_kept_as_written_and_not_applied() -> Test {
    let room = room().await?;
    let newer = json!({ "kind": "somethingNew", "of": PART_2 });
    let card: ChangeCard = serde_json::from_value(json!({
        "id": "33333333-3333-4444-5555-666666666666",
        "rationale": "x",
        "items": [{ "change": newer, "status": "open", "names": {}, "undoable": false }],
    }))?;
    keep(&room.work, &card)?;
    let first = room.files()?;
    let conversation = room.accept(&card)?;
    let item = &conversation.turns[0].changes[0].items[0];
    assert_eq!(item.blocked, Some(ChangeBlock::Refused));
    assert_eq!(serde_json::to_value(&item.change)?, newer);
    assert_eq!(room.files()?, first);
    Ok(())
}

/// The card is proposed, she changes what it would replace, and accepting it leaves hers.
async fn overtaken(setup: Value, asked: Value, replaced: &str, hers: Value) -> Test {
    let room = room().await?;
    by_hand(&room.engine, &setup)?;
    reads_first(&room).await?;
    let card = room.card("outline", json!([asked.clone()])).await?;
    assert_eq!(
        card.items[0].before.as_deref(),
        Some(replaced),
        "{asked}: the card shows what she loses"
    );
    by_hand(&room.engine, &hers)?;
    let first = room.files()?;
    let conversation = room.accept(&card)?;
    let item = &conversation.turns[0].changes[0].items[0];
    assert_eq!(item.blocked, Some(ChangeBlock::Changed), "{asked}");
    assert_eq!(room.files()?, first, "{asked}: hers stays");
    Ok(())
}

/// Her own change from the screen: one of the outline's, or the new name of a branch.
fn by_hand(engine: &Engine, change: &Value) -> Test {
    if let Some(name) = change["rename"].as_str() {
        let branch = change["branch"].as_str().ok_or("no branch")?;
        engine.rename_branch(WORK, branch, Some(name))?;
        return Ok(());
    }
    engine.outline_change(WORK, &serde_json::from_value(change.clone())?)?;
    Ok(())
}

const EPISODE: &str = "branches/ep3-harvest-festival/branch.md";

#[tokio::test]
async fn an_outline_card_never_writes_over_what_she_changed_meanwhile() -> Test {
    let said =
        |kind: &str, key: &str, value: &str| json!({ "kind": kind, "branch": PART_2, key: value });
    overtaken(
        said("day", "day", "2026-09-01"),
        json!({ "action": "story_day", "part": PART_2, "day": "2026-09-04" }),
        "2026-09-01",
        said("day", "day", "2026-09-10"),
    )
    .await?;
    overtaken(
        said("summary", "text", "Las llaves."),
        json!({ "action": "summary", "part": PART_2, "text": "Nora cuenta las llaves." }),
        "Las llaves.",
        said("summary", "text", "Iris esconde las llaves."),
    )
    .await?;
    overtaken(
        said("narrator", "name", "Iris"),
        json!({ "action": "narrator", "part": PART_2, "name": "Nora" }),
        "Iris",
        said("narrator", "name", "Theo"),
    )
    .await?;
    overtaken(
        json!({ "branch": EPISODE, "rename": "La feria" }),
        json!({ "action": "group", "part": EPISODE, "name": "La cosecha" }),
        "La feria",
        json!({ "branch": EPISODE, "rename": "La marea" }),
    )
    .await?;
    let station =
        |summary: &str| json!({ "kind": "station", "station": EPISODE, "summary": summary });
    overtaken(
        station("Llega la feria."),
        json!({ "action": "group", "part": EPISODE, "text": "Se cierra el puerto." }),
        "Llega la feria.",
        station("No llega nadie."),
    )
    .await
}

#[tokio::test]
async fn an_outline_that_cannot_be_read_is_not_taken_for_an_empty_one() -> Test {
    let room = room().await?;
    let outline = room.work.join("outline.md");
    if outline.exists() {
        fs::remove_file(&outline)?;
    }
    fs::create_dir(&outline)?;
    let asked = json!([{ "action": "add_group" }]);
    refused(&room, "outline", asked, "the outline cannot be read").await
}

#[tokio::test]
async fn a_name_is_taken_off_a_root_as_its_page_takes_it_off_and_given_back() -> Test {
    let room = room().await?;
    let (_other, engine, other) = tidewater()?;
    let asked = json!([{ "action": "remove_alias", "root": NORA, "name": "Norita" }]);
    both_named(&room.engine, &engine)?;
    room.reads(&[NORA]).await?;
    let first = room.files()?;
    let card = room.card("root", asked.clone()).await?;
    accepted(&room, &card, "remove_alias")?;
    saved(&engine, &[], Some("Norita"))?;
    as_left((&room, &card), &other, (&asked, first, true))?;
    no_such_name(&room).await
}

async fn no_such_name(room: &Room) -> Test {
    let unknown = json!([{ "action": "remove_alias", "root": NORA, "name": "Nadie" }]);
    refused(room, "root", unknown, "no other name").await
}

/// Nora's page saved with a name more, or with one taken off.
fn saved(engine: &Engine, aliases: &[&str], dropped: Option<&str>) -> Test {
    let base = engine.open_root(WORK, NORA)?.revision;
    let changes = RootEdits {
        aliases: aliases.iter().map(|one| (*one).to_owned()).collect(),
        dropped: dropped.map(|one| vec![one.to_owned()]),
        ..RootEdits::default()
    };
    engine.save_root(WORK, NORA, &base, changes)?;
    Ok(())
}

fn both_named(one: &Engine, other: &Engine) -> Test {
    saved(one, &["Norita"], None)?;
    saved(other, &["Norita"], None)
}

/// What the text says happens in this part, with the words that show it.
#[tokio::test]
async fn that_it_happens_in_this_part_is_proposed_with_its_words_and_taken_back() -> Test {
    let direct = DiscoveryChange::Reached {
        who: IRIS.to_owned(),
        know: Stands::Knows,
        part: PART_2.to_owned(),
        quote: Some(SHOWN.to_owned()),
        property: "Quién lo sabe".to_owned(),
    };
    discovered(&[], reached(LETTERS), direct).await
}

/// A root that kept nobody gets the property the card names.
#[tokio::test]
async fn that_it_happens_in_this_part_names_the_property_it_would_make() -> Test {
    let room = room().await?;
    room.reads(&[HARBOUR]).await?;
    reads_first(&room).await?;
    let read = call(&room.client, "read_knowledge", json!({ "root": HARBOUR })).await?;
    assert_ne!(read.is_error, Some(true), "{}", text(&read));
    let card = room.card("find", json!([reached(HARBOUR)])).await?;
    let item = &card.items[0];
    assert_eq!(
        item.names.get("property").map(String::as_str),
        Some("Quién lo sabe")
    );
    let kept = serde_json::to_string(&item.change)?;
    assert!(kept.contains(SHOWN), "{kept}");
    Ok(())
}

const HARBOUR: &str = "roots/places/harbour.md";
const SHOWN: &str = "Iris abre la primera carta.";

fn reached(root: &str) -> Value {
    json!({
        "action": "reached", "root": root, "who": "Iris Calloway", "know": "knows",
        "part": PART_2, "quote": SHOWN, "property": "Quién lo sabe",
    })
}

/// The screen's action on the scenes of the second part.
fn scened(engine: &Engine, action: impl Fn(&Document) -> SceneAction) -> Test {
    let view = engine.open_branch(WORK, PART_2)?;
    let file = engine.work(WORK)?.join(PART_2);
    let document = Document::parse(fs::read_to_string(file)?);
    engine.scene_action(WORK, PART_2, &view.revision, action(&document))?;
    Ok(())
}

fn split_after_staying(document: &Document) -> SceneAction {
    let block = document
        .blocks()
        .iter()
        .find(|block| document.text_of(block).contains("Me quedo."));
    SceneAction::SplitAfter {
        block: block.map_or_else(String::new, |block| block.id.clone()),
    }
}

fn two_scenes(engine: &Engine) -> Test {
    scened(engine, split_after_staying)
}

#[tokio::test]
async fn the_scenes_of_a_part_are_cut_and_told_as_its_page_does_them() -> Test {
    planned(
        "scene",
        nothing,
        json!({ "action": "split", "part": PART_2, "after": "Me quedo." }),
        two_scenes,
        true,
    )
    .await?;
    planned(
        "scene",
        two_scenes,
        json!({ "action": "join", "part": PART_2, "scene": 1 }),
        |engine| scened(engine, |_| SceneAction::Join { scene: 1 }),
        true,
    )
    .await?;
    planned(
        "scene",
        nothing,
        json!({ "action": "set", "part": PART_2, "scene": 0, "when": "Al amanecer" }),
        |engine| {
            scened(engine, |_| SceneAction::Set {
                scene: 0,
                data: SceneData {
                    when: Some("Al amanecer".to_owned()),
                    place: None,
                    present: Vec::new(),
                    kind: None,
                },
            })
        },
        true,
    )
    .await?;
    planned(
        "scene",
        nothing,
        json!({ "action": "who", "part": PART_2, "scene": 0, "root": "Iris Calloway", "there": false }),
        |engine| Ok(engine.set_scene_presence(WORK, PART_2, 0, IRIS, Some(false))?),
        true,
    )
    .await
}

const NOTED: &str = "La marea";

fn noted(engine: &Engine) -> Test {
    engine.create_note(WORK, NOTED, Vec::new())?;
    Ok(())
}

fn decided(engine: &Engine) -> Test {
    engine.write_down_decision(WORK, "La carta se queda sin abrir.")?;
    Ok(())
}

/// The id the notebook gave the entry titled `title`.
fn entry(engine: &Engine, title: &str) -> Result<NotebookEntry, Box<dyn Error>> {
    let work = engine.work(WORK)?;
    let keys = engine.notebook_config(&work)?;
    let found = crate::notebook::read_entries(&Directory::open(&work)?, &keys);
    let found = found.into_iter().find(|one| one.title.contains(title));
    Ok(found.ok_or("no such entry")?)
}

#[tokio::test]
async fn a_note_and_a_decision_are_written_as_the_notebook_writes_them() -> Test {
    planned(
        "note",
        nothing,
        json!({ "action": "new", "title": NOTED, "text": "Sube a las cinco." }),
        |engine| {
            let whole = crate::payload::BlockEdit::NewFixed {
                id: String::new(),
                text: "Sube a las cinco.".to_owned(),
            };
            engine.create_note(WORK, NOTED, vec![whole])?;
            Ok(())
        },
        false,
    )
    .await?;
    planned(
        "note",
        nothing,
        json!({ "action": "decide", "text": "La carta se queda sin abrir." }),
        decided,
        true,
    )
    .await
}

#[tokio::test]
async fn a_note_and_a_decision_are_changed_and_marked_as_their_pages_do() -> Test {
    for (setup, asked, direct) in notebook_changes() {
        changed_in_notebook(setup, asked, direct).await?;
    }
    Ok(())
}

type Setup = fn(&Engine) -> Test;

fn notebook_changes() -> Vec<(Setup, Value, Setup)> {
    vec![
        (
            noted,
            json!({ "action": "change", "title": "La marea baja" }),
            |engine| edited(engine, NOTED, Some("La marea baja"), None),
        ),
        (
            decided,
            json!({ "action": "change", "text": "La carta se abre." }),
            |engine| edited(engine, "carta", None, Some("La carta se abre.")),
        ),
        (
            decided,
            json!({ "action": "mark", "mark": "retired" }),
            |engine| {
                let one = entry(engine, "carta")?;
                engine.mark_decision(WORK, &one.id, &one.revision, DecisionMark::Retired)?;
                Ok(())
            },
        ),
    ]
}

fn edited(engine: &Engine, title: &str, new: Option<&str>, text: Option<&str>) -> Test {
    let one = entry(engine, title)?;
    let edit = NotebookEdit {
        title: new.map(str::to_owned),
        text: text.map(str::to_owned),
        ..NotebookEdit::default()
    };
    engine.edit_notebook_entry(WORK, &one.id, &one.revision, &edit)?;
    Ok(())
}

async fn changed_in_notebook(setup: Setup, mut asked: Value, direct: Setup) -> Test {
    let room = room().await?;
    setup(&room.engine)?;
    named_note(&room.engine, &mut asked)?;
    let (_other, engine, other) = tidewater()?;
    setup(&engine)?;
    reads_first(&room).await?;
    let (first, card) = proposed(&room, "note", &asked).await?;
    accepted(&room, &card, &asked.to_string())?;
    direct(&engine)?;
    as_left((&room, &card), &other, (&asked, first, true))
}

fn named_note(engine: &Engine, asked: &mut Value) -> Test {
    let title = if asked["title"].is_string() {
        NOTED
    } else {
        "carta"
    };
    asked["note"] = Value::String(entry(engine, title)?.id);
    Ok(())
}

#[tokio::test]
async fn a_notes_new_text_is_saved_as_its_page_saves_it_and_given_back() -> Test {
    let room = room().await?;
    let page = room.engine.create_note(WORK, NOTED, Vec::new())?;
    let id = page.entry.id;
    reads_first(&room).await?;
    let first = room.files()?;
    let asked = json!([{ "action": "change", "note": id, "text": "Baja a las once." }]);
    let card = room.card("note", asked).await?;
    accepted(&room, &card, "a note's text")?;
    assert!(room.read(&id)?.contains("Baja a las once."));
    taken_back(&room, &card, first, true)
}

#[tokio::test]
async fn a_scene_card_over_a_part_she_cut_meanwhile_writes_nothing() -> Test {
    let room = room().await?;
    reads_first(&room).await?;
    let asked = json!([{ "action": "set", "part": PART_2, "scene": 0, "when": "Al amanecer" }]);
    let card = room.card("scene", asked).await?;
    two_scenes(&room.engine)?;
    reads_first(&room).await?;
    let first = room.files()?;
    let conversation = room.accept(&card)?;
    let item = &conversation.turns[0].changes[0].items[0];
    assert_eq!(item.blocked, Some(ChangeBlock::Changed));
    assert_eq!(room.files()?, first);
    let absent = json!([{ "action": "split", "part": PART_2, "after": "Nada de esto." }]);
    refused(&room, "scene", absent, "one paragraph").await
}

#[tokio::test]
async fn an_entry_is_added_to_the_notebook_as_the_notebook_adds_it() -> Test {
    planned(
        "note",
        nothing,
        json!({ "action": "entry", "type": "revision", "title": "Revisar el muelle", "about": PART_2 }),
        |engine| {
            engine.create_notebook_entry(WORK, "revision", "Revisar el muelle", Some(PART_2))?;
            Ok(())
        },
        false,
    )
    .await
}

fn two_events(engine: &Engine) -> Test {
    for name in ["La feria", "La marea"] {
        engine.create_root(WORK, "Event", name, "2026-12-11", None)?;
    }
    Ok(())
}

#[tokio::test]
async fn an_event_is_put_in_the_storys_order_as_the_chronology_puts_it() -> Test {
    let room = room().await?;
    let (_other, engine, other) = tidewater()?;
    both_have_events(&room.engine, &engine)?;
    let [first_event, second] = ["roots/events/la-feria.md", "roots/events/la-marea.md"];
    room.reads(&[second]).await?;
    let asked = json!([{ "action": "order", "root": second, "before": first_event }]);
    let first = room.files()?;
    let card = room.card("root", asked.clone()).await?;
    accepted(&room, &card, "order")?;
    let base = engine.open_root(WORK, second)?.revision;
    engine.arrange_event(WORK, second, &base, Some(first_event))?;
    as_left((&room, &card), &other, (&asked, first, true))
}

fn both_have_events(one: &Engine, other: &Engine) -> Test {
    two_events(one)?;
    two_events(other)
}

/// The card of one change and the work before it, which proposing leaves as it was.
async fn proposed(
    room: &Room,
    area: &str,
    asked: &Value,
) -> Result<(BTreeMap<PathBuf, Vec<u8>>, ChangeCard), Box<dyn Error>> {
    let first = room.files()?;
    let card = room.card(area, json!([asked.clone()])).await?;
    assert_eq!(room.files()?, first, "{asked}: proposing writes nothing");
    Ok((first, card))
}

/// Marks the file `id` as one that never goes to the team.
fn never_goes(room: &Room, id: &str) -> Test {
    let source = room.read(id)?;
    let marked = match source.strip_prefix("---\n") {
        Some(rest) => format!("---\nx-vivarium-context: never\n{rest}"),
        None => format!("---\nx-vivarium-context: never\n---\n{source}"),
    };
    fs::write(room.work.join(id), marked)?;
    Ok(())
}

/// What is answered about `asked` with `id` in it, and about the same with an id nobody has.
async fn answered_as_absent(
    room: &Room,
    tool: &str,
    asked: &Value,
    (id, absent): (&str, &str),
) -> Test {
    let first = room.files()?;
    let held = room.asks(tool, json!([asked])).await?;
    let other = asked.to_string().replace(id, absent);
    let nobody = room.asks(tool, json!([serde_json::from_str::<Value>(&other)?]));
    let nobody = nobody.await?;
    assert!(held.0, "{asked}: {}", held.1);
    assert_eq!(held.1.replace(id, absent), nobody.1, "{asked}");
    assert_eq!(room.files()?, first);
    Ok(())
}

/// What a change to the scenes, the outline or the notebook takes to have been read.
async fn reads_first(room: &Room) -> Test {
    reads_all(room, &[]).await?;
    reads_notebook(room).await
}

async fn reads_for_finding(room: &Room) -> Test {
    reads_knowledge(room).await?;
    reads_first(room).await
}

async fn reads_notebook(room: &Room) -> Test {
    let said = call(&room.client, "read_notebook", json!({})).await?;
    assert_ne!(said.is_error, Some(true), "{}", text(&said));
    Ok(())
}

#[tokio::test]
async fn a_note_kept_from_the_team_is_answered_as_one_that_is_not_there() -> Test {
    let room = room().await?;
    decided(&room.engine)?;
    let id = entry(&room.engine, "carta")?.id;
    let absent = "notebook/decisions/nadie.md";
    never_goes(&room, &id)?;
    reads_notebook(&room).await?;
    for asked in [
        json!({ "action": "mark", "note": id, "mark": "retired" }),
        json!({ "action": "change", "note": id, "text": "Otra cosa." }),
        json!({ "action": "change", "note": id, "title": "Otra" }),
    ] {
        answered_as_absent(&room, "note", &asked, (&id, absent)).await?;
    }
    Ok(())
}

/// A note whose header says `key` of Iris, who is kept from the team.
async fn not_there_when_it_says_iris(key: &str) -> Test {
    let room = room().await?;
    noted(&room.engine)?;
    let id = entry(&room.engine, NOTED)?.id;
    let source = room.read(&id)?;
    let line = format!("---\n{key}: Iris Calloway\n");
    fs::write(room.work.join(&id), source.replacen("---\n", &line, 1))?;
    kept_from_team(&room, IRIS)?;
    reads_notebook(&room).await?;
    let asked = json!({ "action": "change", "note": id, "text": "Otra cosa." });
    answered_as_absent(&room, "note", &asked, (&id, "notebook/notes/nadie.md")).await
}

#[tokio::test]
async fn a_note_about_someone_kept_from_the_team_is_not_there_either() -> Test {
    not_there_when_it_says_iris("x-vivarium-who").await
}

#[tokio::test]
async fn a_note_she_decided_or_that_holds_until_her_is_not_there_either() -> Test {
    not_there_when_it_says_iris("x-vivarium-decided-by").await
}

#[tokio::test]
async fn a_card_for_a_note_she_then_keeps_writes_nothing() -> Test {
    let room = room().await?;
    decided(&room.engine)?;
    let id = entry(&room.engine, "carta")?.id;
    reads_notebook(&room).await?;
    let asked = json!([{ "action": "mark", "note": id, "mark": "retired" }]);
    let card = room.card("note", asked).await?;
    never_goes(&room, &id)?;
    let first = room.files()?;
    let conversation = room.accept(&card)?;
    let item = &conversation.turns[0].changes[0].items[0];
    assert_eq!(item.blocked, Some(ChangeBlock::Gone));
    assert_eq!(room.files()?, first);
    Ok(())
}

#[tokio::test]
async fn a_connection_to_someone_kept_from_the_team_is_answered_as_no_connection() -> Test {
    let room = room().await?;
    room.reads(&[NORA]).await?;
    let connect = json!([{ "root": NORA, "action": "connect", "with": IRIS, "label": "hermana" }]);
    let card = room.card("property", connect).await?;
    room.accept(&card)?;
    kept_from_team(&room, IRIS)?;
    room.reads(&[NORA]).await?;
    let asked = json!({ "root": NORA, "action": "disconnect", "with": IRIS });
    let absent = "roots/characters/nobody.md";
    answered_as_absent(&room, "property", &asked, (IRIS, absent)).await
}

/// Proposes and accepts `first`, keeps Iris from the team, and asks `then` over what names her.
async fn never_shown(tool: &str, roots: &[&str], first: Value, then: Value) -> Test {
    let room = room().await?;
    reads_all(&room, roots).await?;
    let card = room.card(tool, first).await?;
    accepted(&room, &card, tool)?;
    kept_from_team(&room, IRIS)?;
    reads_all(&room, roots).await?;
    let before = room.files()?;
    let (refused, said) = room.asks(tool, then.clone()).await?;
    assert!(refused, "{then}: {said}");
    assert!(!said.to_lowercase().contains("iris"), "{then}: {said}");
    assert_eq!(room.files()?, before);
    Ok(())
}

async fn reads_all(room: &Room, roots: &[&str]) -> Test {
    room.reads(roots).await?;
    let outline = json!({ "document": "outline" });
    call(&room.client, "read_work_document", outline).await?;
    call(&room.client, "read_branch", json!({ "branch": PART_2 })).await?;
    Ok(())
}

#[tokio::test]
async fn what_a_card_would_replace_never_names_someone_kept_from_the_team() -> Test {
    let who = json!([
        { "root": NORA, "action": "add", "name": "Cuida de", "holds": "root" },
        { "root": NORA, "action": "put", "name": "Cuida de", "words": [IRIS] },
    ]);
    let gone = json!([{ "root": NORA, "action": "remove", "name": "Cuida de" }]);
    never_shown("property", &[NORA], who, gone).await?;
    never_shown(
        "scene",
        &[],
        json!([{ "action": "set", "part": PART_2, "scene": 0, "place": "Iris Calloway" }]),
        json!([{ "action": "set", "part": PART_2, "scene": 0, "place": "El faro" }]),
    )
    .await?;
    never_shown(
        "outline",
        &[],
        json!([{ "action": "narrator", "part": PART_2, "name": "Iris Calloway" }]),
        json!([{ "action": "narrator", "part": PART_2, "name": "Theo" }]),
    )
    .await?;
    never_shown(
        "part",
        &[],
        json!([{ "action": "point_of_view", "part": PART_2, "root": IRIS }]),
        json!([{ "action": "point_of_view", "part": PART_2, "root": NORA }]),
    )
    .await
}

#[tokio::test]
async fn what_a_change_touches_is_read_first() -> Test {
    let room = room().await?;
    noted(&room.engine)?;
    with_outline(&room.engine)?;
    let id = entry(&room.engine, NOTED)?.id;
    let note = json!([{ "action": "change", "note": id, "text": "Otra cosa." }]);
    refused(&room, "note", note, "read_notebook").await?;
    let scene = json!([{ "action": "join", "part": PART_2, "scene": 1 }]);
    refused(&room, "scene", scene, "read_branch").await?;
    let outline = json!([{ "action": "narrator", "part": PART_2, "name": "Theo" }]);
    refused(&room, "outline", outline, "read_work_document").await?;
    reads_knowledge(&room).await?;
    room.reads(&[NORA]).await?;
    let reached = json!([{
        "action": "reached", "root": NORA, "who": "reader", "know": "knows",
        "part": PART_2, "quote": "Me quedo.", "property": "Lo que pasa",
    }]);
    refused(&room, "find", reached, "read_branch").await
}

/// An entry of each kind with the phrase «marea», one of them a decision that retires a phrase.
fn entries_to_keep(room: &Room) -> Result<[String; 2], Box<dyn Error>> {
    let engine = &room.engine;
    let note = engine.create_notebook_entry(WORK, "note", "La marea del faro", Some(PART_2))?;
    engine.write_down_decision(WORK, "La marea no vuelve.")?;
    let made = entry(engine, "no vuelve")?;
    let edit = NotebookEdit {
        phrases: Some(vec!["la marea volvía".to_owned()]),
        ..NotebookEdit::default()
    };
    engine.edit_notebook_entry(WORK, &made.id, &made.revision, &edit)?;
    Ok([note.id, made.id])
}

/// Every way an assistant reads the notebook, as one text.
async fn all_read(room: &Room, ids: &[String]) -> Result<String, Box<dyn Error>> {
    let mut asked = vec![
        ("read_notebook", json!({})),
        ("read_decisions", json!({})),
        ("read_task_context", json!({})),
        ("search_work", json!({ "query": "marea" })),
    ];
    asked.extend(ids.iter().map(|id| ("read_notebook", json!({ "id": id }))));
    let mut read = String::new();
    for (tool, arguments) in asked {
        read.push_str(&text(&call(&room.client, tool, arguments).await?));
    }
    Ok(read)
}

/// Reads before and after `keep`: what was told of the two entries is told no longer, and each of
/// them asked by its id is answered as one that is not there.
async fn no_reader_tells(keep: fn(&Room, &str) -> Test) -> Test {
    let room = room().await?;
    let ids = entries_to_keep(&room)?;
    let before = all_read(&room, &ids).await?;
    for said in ["La marea del faro", "La marea no vuelve", "la marea volvía"] {
        assert!(before.contains(said), "{said}: {before}");
    }
    for id in &ids {
        keep(&room, id)?;
    }
    let after = all_read(&room, &[]).await?;
    holds_none(&after);
    for id in &ids {
        answered_as_no_entry(&room, id).await?;
    }
    told_nowhere(&room, &ids[1])
}

fn holds_none(read: &str) {
    for said in ["La marea del faro", "La marea no vuelve", "la marea volvía"] {
        assert!(!read.contains(said), "{said}: {read}");
    }
}

async fn answered_as_no_entry(room: &Room, id: &str) -> Test {
    let kept = call(&room.client, "read_notebook", json!({ "id": id })).await?;
    let nobody = json!({ "id": "notebook/notes/nadie.md" });
    let nobody = call(&room.client, "read_notebook", nobody).await?;
    assert_eq!(kept.is_error, nobody.is_error);
    assert_eq!(
        text(&kept).replace(id, "notebook/notes/nadie.md"),
        text(&nobody)
    );
    Ok(())
}

/// What a propagation of the kept decision would be asked about.
fn told_nowhere(room: &Room, decision: &str) -> Test {
    let work = room.engine.work(WORK)?;
    let config = room.engine.notebook_config(&work)?;
    let kit = room.engine.work_kit(&work);
    let directory = Directory::open(&work)?;
    let report = super::propagation::told(&directory, &kit, &config, decision);
    assert!(report.is_none_or(|report| report.places.is_empty()));
    Ok(())
}

#[tokio::test]
async fn no_reader_tells_an_entry_marked_by_hand_to_stay() -> Test {
    no_reader_tells(never_goes).await
}

fn about_iris(room: &Room, id: &str) -> Test {
    let source = room.read(id)?;
    let about = source.replacen("---\n", "---\nx-vivarium-who: Iris Calloway\n", 1);
    fs::write(room.work.join(id), about)?;
    if room.read(IRIS)?.contains("x-vivarium-context: never") {
        return Ok(());
    }
    kept_from_team(room, IRIS)
}

#[tokio::test]
async fn no_reader_tells_an_entry_about_someone_she_keeps() -> Test {
    no_reader_tells(about_iris).await
}

#[tokio::test]
async fn an_entry_with_a_mark_in_doubt_is_kept_and_one_without_it_is_not() -> Test {
    let room = room().await?;
    noted(&room.engine)?;
    let id = entry(&room.engine, NOTED)?.id;
    let source = room.read(&id)?;
    let body = source.strip_prefix("---\n").ok_or("no header")?;
    for (mark, kept) in [
        ("x-vivarium-context: \"never\"", true),
        ("x-vivarium-context: never # mía", true),
        ("x-vivarium-context: no", true),
        ("x-vivarium-context: [never]", true),
        ("x-vivarium-context: never\nroto: [", true),
        ("x-vivarium-context: always", false),
        ("x-vivarium-context: detected", false),
        ("# x-vivarium-context: never", false),
    ] {
        fs::write(room.work.join(&id), format!("---\n{mark}\n{body}"))?;
        reads_notebook(&room).await?;
        let asked = json!([{ "action": "change", "note": id, "text": "Otra cosa." }]);
        let (refused, said) = room.asks("note", asked).await?;
        assert_eq!(
            said.contains("there is no note"),
            kept,
            "{mark}: {refused} {said}"
        );
        room.server.held_changes();
    }
    Ok(())
}

/// A who-knows of the letters with a value about Iris, and a text per root of Nora's about her too.
fn secrets_about_iris(engine: &Engine) -> Test {
    directly(engine, LETTERS, &add("Quién", "who-knows"))?;
    let knows = PropertyValueView {
        who: Some("../characters/iris-calloway.md".to_owned()),
        ..words(&["knows"])
    };
    directly(engine, LETTERS, &put("Quién", knows))?;
    directly(engine, NORA, &add("Lo que piensa", "text-per-root"))?;
    let thought = PropertyValueView {
        of: Some("./iris-calloway.md".to_owned()),
        ..words(&["La echa de menos."])
    };
    directly(engine, NORA, &put("Lo que piensa", thought))
}

#[tokio::test]
async fn a_value_that_names_her_in_any_field_is_neither_shown_nor_written_over() -> Test {
    let room = room().await?;
    secrets_about_iris(&room.engine)?;
    kept_from_team(&room, IRIS)?;
    reads_knowledge(&room).await?;
    room.reads(&[NORA, LETTERS]).await?;
    let first = room.files()?;
    for (tool, asked) in [
        (
            "property",
            json!({ "root": LETTERS, "action": "replace", "name": "Quién", "words": ["suspects"], "who": "reader" }),
        ),
        (
            "property",
            json!({ "root": LETTERS, "action": "remove_value", "name": "Quién" }),
        ),
        (
            "property",
            json!({ "root": LETTERS, "action": "remove", "name": "Quién" }),
        ),
        (
            "property",
            json!({ "root": NORA, "action": "replace", "name": "Lo que piensa", "words": ["x"] }),
        ),
        (
            "property",
            json!({ "root": NORA, "action": "remove_value", "name": "Lo que piensa" }),
        ),
        (
            "property",
            json!({ "root": NORA, "action": "remove", "name": "Lo que piensa" }),
        ),
        (
            "find",
            json!({ "action": "remove", "root": LETTERS, "who": IRIS }),
        ),
        (
            "find",
            json!({ "action": "believes", "root": LETTERS, "who": IRIS, "words": "x" }),
        ),
    ] {
        let (refused, said) = room.asks(tool, json!([asked.clone()])).await?;
        assert!(refused, "{asked}: {said}");
        let told = said.to_lowercase().replace(IRIS, "");
        assert!(!told.contains("iris"), "{asked}: {said}");
    }
    assert_eq!(room.files()?, first);
    Ok(())
}

/// A card of three changes accepted with the second one blocked, and the block then lifted.
async fn stopped_halfway(
    room: &Room,
) -> Result<(ChangeCard, BTreeMap<PathBuf, Vec<u8>>), Box<dyn Error>> {
    directly(&room.engine, NORA, &add("Oficio", "text"))?;
    room.reads(&[NORA, IRIS]).await?;
    let first = room.files()?;
    let changes = json!([
        { "root": IRIS, "action": "add", "name": "Voz", "holds": "text" },
        { "root": NORA, "action": "put", "name": "Oficio", "words": ["farera"] },
        { "root": IRIS, "action": "put", "name": "Voz", "words": ["ronca"] },
    ]);
    let card = room.card("property", changes).await?;
    directly(&room.engine, NORA, &put("Oficio", words(&["patrona"])))?;
    room.accept(&card)?;
    let remove = PropertyChange::RemoveValue {
        name: "Oficio".to_owned(),
        index: 0,
    };
    directly(&room.engine, NORA, &remove)?;
    Ok((card, first))
}

fn holds_once(room: &Room) -> Test {
    assert!(room.read(NORA)?.contains("farera"));
    let iris = room.read(IRIS)?;
    assert!(iris.contains("ronca"), "{iris}");
    assert_eq!(iris.matches("Voz").count(), 1, "{iris}");
    Ok(())
}

#[tokio::test]
async fn a_card_that_stopped_halfway_applies_only_what_is_left_and_takes_all_of_it_back() -> Test {
    let room = room().await?;
    let (card, first) = stopped_halfway(&room).await?;
    let half = card_now(&room)?;
    let conversation = room.accept(&half)?;
    assert_eq!(statuses(&conversation), [ChatDecision::Accepted; 3]);
    holds_once(&room)?;
    room.undo(&card)?;
    assert_eq!(
        room.read(IRIS)?,
        String::from_utf8(first[Path::new(IRIS)].clone())?
    );
    Ok(())
}

#[tokio::test]
async fn a_pasted_scheme_is_added_after_what_the_outline_already_says() -> Test {
    let room = room().await?;
    with_outline(&room.engine)?;
    reads_first(&room).await?;
    let hers = room.read("outline.md")?;
    let scheme =
        json!([{ "action": "scheme", "stations": [{ "name": "Invierno", "units": ["Nieva."] }] }]);
    let card = room.card("outline", scheme).await?;
    accepted(&room, &card, "a scheme")?;
    let after = room.read("outline.md")?;
    for line in hers.lines() {
        assert!(after.contains(line), "{line}: {after}");
    }
    assert!(
        after.contains("Invierno") && after.contains("Nieva."),
        "{after}"
    );
    Ok(())
}

#[tokio::test]
async fn what_someone_believes_about_her_is_not_written_over() -> Test {
    let room = room().await?;
    directly(&room.engine, LETTERS, &add("Quién", "who-knows"))?;
    let knows = PropertyValueView {
        who: Some("../characters/nora-vance.md".to_owned()),
        believes: Some("Iris Calloway".to_owned()),
        ..words(&["suspects"])
    };
    directly(&room.engine, LETTERS, &put("Quién", knows))?;
    kept_from_team(&room, IRIS)?;
    reads_knowledge(&room).await?;
    room.reads(&[LETTERS]).await?;
    let asked = json!({ "action": "believes", "root": LETTERS, "who": NORA, "words": "x" });
    refused(&room, "find", json!([asked]), "herself").await
}

#[tokio::test]
async fn a_decision_that_tells_of_her_in_any_key_of_its_header_is_not_there() -> Test {
    for key in [
        "x-vivarium-decision",
        "x-vivarium-replaces",
        "una-clave-de-otra-herramienta",
    ] {
        not_there_when_it_says_iris(key).await?;
    }
    Ok(())
}

fn from_the_phone(
    room: &Room,
    call: crate::mac_ai::AiCall,
) -> Result<Conversation, Box<dyn Error>> {
    let root = room.work.parent().ok_or("no space")?;
    let space = crate::space::keep_id(root, None)?;
    let context = crate::mac_ai::AiContext {
        folder: room.work.as_path(),
        device: "iPhone de prueba",
        space: Some(&space),
    };
    match room.engine.serve_phone_ai(&context, call) {
        crate::mac_ai::AiReply::Conversation { conversation } => {
            Ok(serde_json::from_value(conversation)?)
        }
        other => Err(format!("{other:?}").into()),
    }
}

fn accept_on_the_phone(card: &ChangeCard, words: &str) -> crate::mac_ai::AiCall {
    crate::mac_ai::AiCall::Decide {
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
    let undo = crate::mac_ai::AiCall::Undo {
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

const WHO: &str = "Character";

/// The character template with a property of her own, so that there is one to change.
fn with_voice(engine: &Engine) -> Test {
    let edit = crate::templates::TemplatePropertyEdit {
        name: Some("Voz".to_owned()),
        holds: Some("text".to_owned()),
        ..crate::templates::TemplatePropertyEdit::default()
    };
    engine.add_template_property(WORK, WHO, &edit)?;
    Ok(())
}

fn voice(engine: &Engine, to: Option<&str>, help: Option<&str>) -> Result<(), crate::EngineError> {
    let edit = crate::templates::TemplatePropertyEdit {
        name: to.map(str::to_owned),
        help: help.map(str::to_owned),
        ..crate::templates::TemplatePropertyEdit::default()
    };
    engine.change_template_property(WORK, WHO, "Voz", &edit)?;
    Ok(())
}

/// Each change to a template, what it is asked as and what the templates page calls for it.
fn template_changes() -> Vec<(Value, Setup)> {
    vec![
        (json!({ "action": "reset", "template": WHO }), |engine| {
            Ok(engine.reset_template(WORK, WHO)?)
        }),
        (
            json!({ "action": "arrange", "template": WHO, "places": [{ "name": "Voz", "shown": true }] }),
            |engine| {
                let places = [crate::templates::TemplatePlace {
                    name: "Voz".to_owned(),
                    shown_at_creation: true,
                }];
                Ok(engine.arrange_template(WORK, WHO, &places)?)
            },
        ),
        (
            json!({ "action": "new", "title": "Canción", "group": "Canciones" }),
            |engine| {
                engine.create_template_in(WORK, "Canción", Some("Canciones"), None)?;
                Ok(())
            },
        ),
        (
            json!({ "action": "rename", "template": WHO, "title": "Persona" }),
            |engine| Ok(engine.rename_template_in(WORK, WHO, "Persona", None)?),
        ),
        (
            json!({ "action": "change_property", "template": WHO, "name": "Voz", "to": "Timbre" }),
            |engine| Ok(voice(engine, Some("Timbre"), None)?),
        ),
        (
            json!({ "action": "change_property", "template": WHO, "name": "Voz", "help": "Cómo suena" }),
            |engine| Ok(voice(engine, None, Some("Cómo suena"))?),
        ),
        (
            json!({ "action": "holds", "template": WHO, "name": "Voz", "holds": "list" }),
            |engine| {
                engine.change_template_holds(WORK, WHO, "Voz", "list")?;
                Ok(())
            },
        ),
        (
            json!({ "action": "remove_property", "template": WHO, "name": "Voz" }),
            |engine| Ok(engine.remove_template_property(WORK, WHO, "Voz")?),
        ),
    ]
}

#[tokio::test]
async fn a_template_is_changed_as_its_page_changes_it() -> Test {
    for (asked, direct) in template_changes() {
        // A new one is a new file, which the app has no «Deshacer» for.
        let undone = asked["action"] != "new";
        planned("template", with_voice, asked, direct, undone).await?;
    }
    Ok(())
}

fn with_dials(engine: &Engine) -> Test {
    let edit = crate::templates::SpeciesEdit {
        released: Some("together".to_owned()),
        ..crate::templates::SpeciesEdit::default()
    };
    engine.set_species(WORK, &edit)?;
    Ok(())
}

fn settings() -> Vec<(Value, Setup)> {
    vec![
        (
            json!({ "action": "set", "outline_name": "Temario", "dash": "list" }),
            |engine| {
                let edit = crate::templates::SpeciesEdit {
                    outline_name: Some("Temario".to_owned()),
                    dash: Some("list".to_owned()),
                    ..crate::templates::SpeciesEdit::default()
                };
                engine.set_species(WORK, &edit)?;
                Ok(())
            },
        ),
        (
            json!({ "action": "level", "level": "part", "singular": "Entrega", "plural": "Entregas", "gender": "feminine" }),
            |engine| {
                let mut levels = engine.species(WORK)?.levels;
                for level in levels.iter_mut().filter(|level| level.id == "part") {
                    level.singular = "Entrega".to_owned();
                    level.plural = "Entregas".to_owned();
                    level.gender = "feminine".to_owned();
                }
                let edit = crate::templates::SpeciesEdit {
                    levels: Some(levels),
                    ..crate::templates::SpeciesEdit::default()
                };
                engine.set_species(WORK, &edit)?;
                Ok(())
            },
        ),
    ]
}

#[tokio::test]
async fn the_settings_of_the_tree_are_changed_as_their_window_changes_them() -> Test {
    for (asked, direct) in settings() {
        // The first setting of a work makes its file; later ones rewrite it and can be taken back.
        planned("tree", nothing, asked.clone(), direct, false).await?;
        planned("tree", with_dials, asked, direct, true).await?;
    }
    Ok(())
}

#[tokio::test]
async fn a_template_or_setting_that_is_not_there_or_already_so_is_not_proposed() -> Test {
    let room = room().await?;
    with_voice(&room.engine)?;
    for (area, asked, because) in [
        (
            "template",
            json!({ "action": "reset", "template": "nadie" }),
            "nadie",
        ),
        (
            "template",
            json!({ "action": "add_property", "template": WHO, "name": "Voz", "holds": "text" }),
            "already",
        ),
        (
            "template",
            json!({ "action": "remove_property", "template": WHO, "name": "Nada" }),
            "Nada",
        ),
        ("tree", json!({ "action": "set", "dash": "otro" }), "one of"),
        (
            "tree",
            json!({ "action": "level", "level": "tomo", "singular": "Tomo" }),
            "tomo",
        ),
    ] {
        refused(&room, area, json!([asked]), because).await?;
    }
    Ok(())
}

/// An old note says until when it holds in its text, not in its header.
#[tokio::test]
async fn a_note_that_holds_until_her_in_its_text_is_not_there_either() -> Test {
    let room = room().await?;
    noted(&room.engine)?;
    let id = entry(&room.engine, NOTED)?.id;
    let source = room.read(&id)?;
    fs::write(
        room.work.join(&id),
        format!("{source}\n**Hasta.** Iris Calloway\n"),
    )?;
    kept_from_team(&room, IRIS)?;
    reads_notebook(&room).await?;
    let asked = json!({ "action": "change", "note": id, "text": "Otra cosa." });
    answered_as_absent(&room, "note", &asked, (&id, "notebook/notes/nadie.md")).await
}

/// Nora and Iris both have the property of the template, and Iris is kept from the assistants.
async fn two_with_voice() -> Result<Room, Box<dyn Error>> {
    let room = room().await?;
    with_voice(&room.engine)?;
    for root in [NORA, IRIS] {
        directly(&room.engine, root, &add("Voz", "text"))?;
    }
    kept_from_team(&room, IRIS)?;
    Ok(room)
}

fn rewrites() -> [Value; 2] {
    [
        json!({ "action": "change_property", "template": WHO, "name": "Voz", "to": "Timbre" }),
        json!({ "action": "holds", "template": WHO, "name": "Voz", "holds": "list" }),
    ]
}

fn told_nothing(said: &str) {
    for hers in ["2", "Iris", IRIS, "roots"] {
        assert!(!said.contains(hers), "{hers}: {said}");
    }
}

fn blocked_untouched(room: &Room, first: &BTreeMap<PathBuf, Vec<u8>>) -> Test {
    let item = card_now(room)?.items[0].clone();
    assert_eq!(item.blocked, Some(ChangeBlock::Changed));
    assert_eq!(&room.files()?, first);
    Ok(())
}

#[tokio::test]
async fn a_change_that_rewrites_roots_tells_her_how_many_and_the_assistant_nothing() -> Test {
    for asked in rewrites() {
        let room = two_with_voice().await?;
        let (refused, said) = room.asks("template", json!([asked.clone()])).await?;
        assert!(!refused, "{said}");
        told_nothing(&said);
        let card = room.server.held_changes().pop().ok_or("no card")?;
        keep(&room.work, &card)?;
        assert_eq!(card.items[0].names["roots"], "2", "{asked}");
        room.accept(&card)?;
        assert!(room.read(IRIS)? != room.read(NORA)?);
        // All of it or none: what one file cannot give back is not offered.
        assert!(!card_now(&room)?.items[0].undoable);
        assert!(room.undo(&card).is_err());
    }
    Ok(())
}

#[tokio::test]
async fn a_root_that_gains_the_property_after_the_proposal_blocks_it() -> Test {
    for asked in rewrites() {
        let room = room().await?;
        with_voice(&room.engine)?;
        directly(&room.engine, NORA, &add("Voz", "text"))?;
        let card = room.card("template", json!([asked.clone()])).await?;
        directly(&room.engine, IRIS, &add("Voz", "text"))?;
        let first = room.files()?;
        room.accept(&card)?;
        blocked_untouched(&room, &first)?;
    }
    Ok(())
}
