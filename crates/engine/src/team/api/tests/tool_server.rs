//! The MCP server the assistants reach Vivarium through, driven by the SDK's own client over Streamable
//! HTTP against a real author space in a temporary folder: what it answers, what it writes, and what
//! it refuses.

mod comments;
mod refusals;
mod skills;

use std::error::Error;
use std::fs;
use std::io::{BufRead, BufReader, Write};
use std::net::{Ipv4Addr, SocketAddr, TcpStream};
use std::os::unix::fs::symlink;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::mpsc::{self, Receiver};
use std::time::{Duration, Instant};

use rmcp::model::{CallToolRequestParams, CallToolResult, ContentBlock, Tool};
use rmcp::service::RunningService;
use rmcp::transport::StreamableHttpClientTransport;
use rmcp::transport::streamable_http_client::StreamableHttpClientTransportConfig;
use rmcp::{RoleClient, ServiceExt};
use serde_json::{Value, json};

use crate::base::locks::lock;
use crate::engine::{Engine, EngineEvent};
use crate::kit::species::SpeciesEdit;
use crate::roots::event::RootsEvent;
use crate::team::event::TeamEvent;
use crate::team::memory::SkillMode;
use crate::team::payload::ReviewStage;
use crate::team::tools::{self, Running, Vivarium};
use crate::writing::comments::Comment;

pub(crate) type Test = Result<(), Box<dyn Error>>;
pub(crate) type Client = RunningService<RoleClient, ()>;
pub(crate) type FileSnapshot = Vec<(PathBuf, Vec<u8>)>;

pub(crate) const WORK: &str = "tidewater";
pub(crate) const EPISODE: &str = "branches/ep3-harvest-festival/branch.md";
pub(crate) const CHAPTER: &str = "branches/ep3-harvest-festival/ch-05-iris/branch.md";
pub(crate) const PART_1: &str = "branches/ep3-harvest-festival/ch-05-iris/part-1.md";
pub(crate) const PART_2: &str = "branches/ep3-harvest-festival/ch-05-iris/part-2.md";
const LEAVES: &str =
    "tidewater/.vivarium/leaves/branches/ep3-harvest-festival/ch-05-iris/part-2.md.json";
const WHERE_WE_ARE: &str = "\nLa marea sube y el faro sigue apagado.\n";
const QUOTE: &str = "Cuando la campana dio las diez";
const RATIONALE: &str = "En la parte (I) solo Nora conoce la señal.";
const PROPOSAL: &str = "Cuando sonó la campana";
const ROOT: &str = "roots/objects/campana.md";
const PROSE_2: &str = "\nEl muelle olía a sal y a gasóleo frío de la noche. Iris caminaba delante, con las manos hundidas en el chaquetón.\n\nCuando la campana dio las diez, Iris se volvió por fin. Tenía la cara de quien ha decidido algo.\n\n—No hace falta que te quedes —dijo Nora.\n\n—Me quedo.\n\nDurante un rato solo se oyó el agua contra los pilotes. En el bar del puerto alguien silbaba una canción.\n\nNora se tocó el bolsillo del abrigo; allí seguía el fajo de cartas.\n\n—¿Piensas quedarte callada hasta que salga el ferry?\n\nEl faro seguía apagado.\n";
const QUOTES: [&str; 8] = [
    "El muelle olía a sal",
    "Cuando la campana dio las diez",
    "No hace falta que te quedes",
    "Me quedo.",
    "solo se oyó el agua contra los pilotes",
    "allí seguía el fajo de cartas",
    "hasta que salga el ferry",
    "El faro seguía apagado.",
];

// ── A space, an engine and the run's file ────────────────────────────────────────────────────────

/// An author space with the work "Tidewater": an episode, a chapter, a published part and a draft.
pub(crate) fn space() -> Result<tempfile::TempDir, Box<dyn Error>> {
    let dir = tempfile::tempdir()?;
    let work = dir.path().join(WORK);
    let chapter = work.join("branches/ep3-harvest-festival/ch-05-iris");
    fs::create_dir_all(&chapter)?;
    fs::write(
        dir.path().join("vivarium.yml"),
        "vivarium: 1\nkind: author-space\n",
    )?;
    fs::write(
        work.join("index.md"),
        "---\nokf_version: \"0.3\"\ntitle: Tidewater\n---\n",
    )?;
    fs::write(
        work.join("where-we-are.md"),
        format!("---\ntype: State\n---\n{WHERE_WE_ARE}"),
    )?;
    fs::write(work.join(EPISODE), branch("episode", 3, "stable"))?;
    fs::write(chapter.join("branch.md"), branch("chapter", 5, "draft"))?;
    fs::write(
        chapter.join("part-1.md"),
        part(1, "stable", "\nLa parte publicada.\n"),
    )?;
    fs::write(chapter.join("part-2.md"), part(2, "draft", PROSE_2))?;
    Ok(dir)
}

fn branch(level: &str, order: u32, status: &str) -> String {
    format!(
        "---\ntype: Branch\nx-vivarium-level: {level}\nstatus: {status}\nx-vivarium-order: {order}\n---\n\nGuía de la rama.\n"
    )
}

fn part(order: u32, status: &str, prose: &str) -> String {
    format!(
        "---\ntype: Branch\nx-vivarium-level: part\nstatus: {status}\nx-vivarium-order: {order}\n---{prose}"
    )
}

/// An engine on a fresh space, with the channel its events come through.
pub(crate) struct Run {
    pub(crate) engine: Engine,
    pub(crate) space: tempfile::TempDir,
    pub(crate) events: Receiver<EngineEvent>,
}

impl Run {
    /// Whether the page of the open root was told, since this was last asked, at what revision its file was left.
    pub(crate) fn page_told(&self) -> bool {
        let mut since = self.events.try_iter();
        since.any(|event| matches!(event, EngineEvent::Roots(RootsEvent::Written { .. })))
    }

    /// The tools of the open work, as a chat that starts now is given them.
    pub(crate) fn tools(&self) -> Option<Vivarium> {
        self.engine.room_for_a_run().ok()?.vivarium.clone()
    }

    /// She calls the parts of the work `name` from now on, in the settings of its tree.
    pub(crate) fn call_parts(&self, name: &str) -> Test {
        let mut levels = self.engine.species(WORK)?.levels;
        let part = levels.last_mut().ok_or("the work has no levels")?;
        name.clone_into(&mut part.singular);
        let edit = SpeciesEdit {
            levels: Some(levels),
            ..SpeciesEdit::default()
        };
        self.engine.set_species(WORK, &edit)?;
        Ok(())
    }

    pub(crate) async fn client(&self) -> Result<Client, Box<dyn Error>> {
        connect(&self.config()?).await
    }
}

pub(crate) fn started() -> Result<Run, Box<dyn Error>> {
    started_at("2026-12-09T12:00:00Z")
}

/// The same with the clock of the engine standing at `now`.
pub(crate) fn started_at(now: &'static str) -> Result<Run, Box<dyn Error>> {
    let space = space()?;
    let (events, inbox) = mpsc::channel();
    let engine = Engine::start(events, move || now.to_owned())?;
    engine.open_space(space.path());
    Ok(Run {
        space,
        engine,
        events: inbox,
    })
}

pub(crate) fn opened() -> Result<Run, Box<dyn Error>> {
    opened_at("2026-12-09T12:00:00Z")
}

/// The same with the clock of the engine standing at `now`.
pub(crate) fn opened_at(now: &'static str) -> Result<Run, Box<dyn Error>> {
    let run = started_at(now)?;
    run.open_work()?;
    Ok(run)
}

/// The bound address and the credential delivered to the MCP client in memory.
pub(crate) struct Config {
    pub(crate) url: String,
    pub(crate) address: SocketAddr,
    pub(crate) token: String,
}

impl Run {
    fn config(&self) -> Result<Config, Box<dyn Error>> {
        let server = lock(&self.engine.server);
        let running = server.test_server.as_ref().ok_or("no serving work")?;
        Ok(Config {
            url: format!("http://{}/mcp", running.address),
            address: running.address,
            token: running.token.to_string(),
        })
    }

    pub(crate) fn open_work(&self) -> Test {
        self.engine.open_work(WORK)?;
        self.engine.serve_work(WORK);
        let mut server = lock(&self.engine.server);
        server.test_server = server.vivarium.clone().and_then(tools::start);
        Ok(())
    }
}

// ── Talking to the server ────────────────────────────────────────────────────────────────────────

pub(crate) async fn connect(config: &Config) -> Result<Client, Box<dyn Error>> {
    let mut settings = StreamableHttpClientTransportConfig::with_uri(config.url.clone());
    settings.auth_header = Some(config.token.clone());
    Ok(
        ().serve(StreamableHttpClientTransport::from_config(settings))
            .await?,
    )
}

fn request(name: &str, arguments: Value) -> Result<CallToolRequestParams, Box<dyn Error>> {
    let mut params = CallToolRequestParams::new(name.to_owned());
    params.arguments = Some(serde_json::from_value(arguments)?);
    Ok(params)
}

pub(crate) async fn call(
    client: &Client,
    name: &str,
    arguments: Value,
) -> Result<CallToolResult, Box<dyn Error>> {
    Ok(client.peer().call_tool(request(name, arguments)?).await?)
}

/// The text a tool answered with.
pub(crate) fn text(result: &CallToolResult) -> String {
    result
        .content
        .iter()
        .filter_map(|block| match block {
            ContentBlock::Text(text) => Some(text.text.clone()),
            _ => None,
        })
        .collect()
}

/// What the server of the tools at `url` answers to the read `name`.
pub(crate) async fn read_at(
    url: &str,
    token: &str,
    name: &'static str,
) -> Result<String, Box<dyn Error>> {
    let config = Config {
        url: url.to_owned(),
        address: SocketAddr::from((Ipv4Addr::LOCALHOST, 0)),
        token: token.to_owned(),
    };
    let client = connect(&config).await?;
    Ok(text(&call(&client, name, json!({})).await?))
}

pub(crate) fn names(tools: &[Tool]) -> Vec<String> {
    tools.iter().map(|tool| tool.name.to_string()).collect()
}

// ── What the tests compare with ───────────────────────────────────────────────────────────────────

/// The prose of a branch file: every byte after the line that closes its front matter.
pub(crate) fn prose_of(file: &str) -> &str {
    let opened = file.strip_prefix("---\n").unwrap_or(file);
    opened
        .find("\n---\n")
        .map_or(opened, |at| &opened[at + "\n---\n".len()..])
}

/// Every file under `dir` with its bytes, in path order.
pub(crate) fn files(dir: &Path) -> Result<FileSnapshot, Box<dyn Error>> {
    let mut out = Vec::new();
    let mut pending = vec![dir.to_path_buf()];
    while let Some(folder) = pending.pop() {
        for entry in fs::read_dir(&folder)? {
            let path = entry?.path();
            if path.is_dir() {
                pending.push(path);
            } else {
                out.push((path.clone(), fs::read(&path)?));
            }
        }
    }
    out.sort();
    Ok(out)
}

// ── tools-1 ───────────────────────────────────────────────────────────────────────────────────────

// ── tools-2 ───────────────────────────────────────────────────────────────────────────────────────

// ── tools-3 ───────────────────────────────────────────────────────────────────────────────────────

// ── tools-4 ───────────────────────────────────────────────────────────────────────────────────────

// ── tools-5 ───────────────────────────────────────────────────────────────────────────────────────

// ── tools-6 ───────────────────────────────────────────────────────────────────────────────────────

// ── tools-7 ───────────────────────────────────────────────────────────────────────────────────────

// ── the author's skills ───────────────────────────────────────────────────────────────────────────

// ── a part's header image ─────────────────────────────────────────────────────────────────────────
