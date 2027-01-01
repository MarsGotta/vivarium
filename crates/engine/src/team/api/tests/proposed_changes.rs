//! The changes an assistant proposes, from its tool to the author's answer. A card writes nothing until
//! she accepts it; accepting leaves the file as the app's own call would, and «Deshacer» gives it back.
//! The model is never here: a client calls the tools as an assistant would.

mod cards;
mod kept_from_team;
mod notebook_changes;
mod outline;
mod parts;
mod phone;
mod root_changes;
mod settings;

use std::collections::BTreeMap;
use std::error::Error;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use serde_json::{Value, json};
use vivarium_core::Document;

use crate::base::error::EngineError;
use crate::base::locks::lock;
use crate::engine::Engine;
use crate::kit::species::SpeciesEdit;
use crate::kit::templates::{TemplatePlace, TemplatePropertyEdit, root_type, root_types_of};
use crate::library::space;
use crate::notebook::decisions::DecisionMark;
use crate::notebook::{self, NotebookEdit, NotebookEntry};
use crate::phone::host::ai::{AiCall, AiContext, AiReply};
use crate::publishing::deliveries::{DeliveryChange, DeliveryMove};
use crate::publishing::publication::PublicationChange;
use crate::roots;
use crate::roots::api::tests::open_root::Page;
use crate::roots::api::tests::properties::{LETTERS, NORA, PART_2, WORK, tidewater};
use crate::roots::payload::{RootContext, RootEdits};
use crate::roots::property_views::{PropertyChange, PropertyValueView};
use crate::store::Directory;
use crate::story::discoveries::{DiscoveryChange, Stands};
use crate::team::api::tests::tool_server::{Client, Config, Test, call, connect, text};
use crate::team::chat::{ChatAction, ChatDecision, Conversation, UndoScope};
use crate::team::proposals::{ChangeBlock, ChangeCard};
use crate::team::tools::{self, Running, Vivarium};
use crate::text::payload::BlockEdit;
use crate::text::scenes::{SceneAction, SceneData};
use crate::tree::payload::BranchMove;
use crate::writing::api::tests::open_part::held_at;

const CONVERSATION: &str = "22222222-3333-4444-5555-666666666666";

const IRIS: &str = "roots/characters/iris-calloway.md";

struct Room {
    _space: tempfile::TempDir,
    engine: Engine,
    work: PathBuf,
    client: Client,
    server: Vivarium,
    _running: Running,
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
    let types: Arc<[_]> = root_types_of(&work).into();
    let server = whole
        .chatting_with(PART_2, "turn", types)
        .ok_or("no chat server")?;
    let running = tools::start(server.clone()).ok_or("no server")?;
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

    fn undo(&self, card: &ChangeCard) -> Result<(), EngineError> {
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

fn retired(room: &Room) -> Result<String, Box<dyn Error>> {
    let base = revision(&room.engine, NORA)?;
    room.engine.deprecate_root(WORK, NORA, &base, None)?;
    room.read(NORA)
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

fn named(part: &str) -> Value {
    json!({ "kind": "part.rename", "part": part, "name": "La marea" })
}

/// A second work, for what the app's own calls leave.
fn twin() -> Result<(tempfile::TempDir, Engine, PathBuf), Box<dyn Error>> {
    tidewater()
}

fn both(setup: fn(&Engine) -> Test, engines: [&Engine; 2]) -> Test {
    engines.into_iter().try_for_each(setup)
}

async fn reads_knowledge(room: &Room) -> Test {
    room.reads(&[LETTERS]).await?;
    let read = call(&room.client, "read_knowledge", json!({ "root": LETTERS })).await?;
    assert_ne!(read.is_error, Some(true), "{}", text(&read));
    Ok(())
}

/// Keeps a root from the team, as its page does.
fn kept_from_team(room: &Room, root: &str) -> Test {
    let base = revision(&room.engine, root)?;
    let never = RootContext::Never;
    room.engine.set_root_context(WORK, root, &base, never)?;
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

fn dated(engine: &Engine) -> Test {
    let moves = [DeliveryMove {
        branch_id: PART_2.to_owned(),
        change: DeliveryChange::Day {
            day: Some("2026-12-18".to_owned()),
        },
    }];
    engine.change_deliveries(WORK, &moves)?;
    Ok(())
}

const EPISODE: &str = "branches/ep3-harvest-festival/branch.md";

const SHOWN: &str = "Iris abre la primera carta.";

fn reached(root: &str) -> Value {
    json!({
        "action": "reached", "root": root, "who": "Iris Calloway", "know": "knows",
        "part": PART_2, "quote": SHOWN, "property": "Quién lo sabe",
    })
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
    let found = notebook::read_entries(&Directory::open(&work)?, &keys);
    let found = found.into_iter().find(|one| one.title.contains(title));
    Ok(found.ok_or("no such entry")?)
}

type Setup = fn(&Engine) -> Test;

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

/// What a change to the scenes, the outline or the notebook takes to have been read.
async fn reads_first(room: &Room) -> Test {
    reads_all(room, &[]).await?;
    reads_notebook(room).await
}

async fn reads_notebook(room: &Room) -> Test {
    let said = call(&room.client, "read_notebook", json!({})).await?;
    assert_ne!(said.is_error, Some(true), "{}", text(&said));
    Ok(())
}

async fn reads_all(room: &Room, roots: &[&str]) -> Test {
    room.reads(roots).await?;
    let outline = json!({ "document": "outline" });
    call(&room.client, "read_work_document", outline).await?;
    call(&room.client, "read_branch", json!({ "branch": PART_2 })).await?;
    Ok(())
}

const WHO: &str = "Character";

/// The character template with a property of her own, so that there is one to change.
fn with_voice(engine: &Engine) -> Test {
    let edit = TemplatePropertyEdit {
        name: Some("Voz".to_owned()),
        holds: Some("text".to_owned()),
        ..TemplatePropertyEdit::default()
    };
    engine.add_template_property(WORK, WHO, &edit)?;
    Ok(())
}
