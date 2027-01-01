//! The models each tool offers on this Mac, as the tool itself lists them. Claude Code is asked with the
//! `initialize` request of its stream, Codex with `model/list` of its app server: neither asks a model
//! anything, so it costs the author nothing. What comes back is a tool's output and is untrusted. It is kept
//! in memory for this run of the app, never in the author's folder; a tool that does not answer offers
//! nothing here, and the app offers what it always did. Claude Code's answer also carries her account: only
//! `models` is read of it.

use std::collections::HashSet;
use std::process::Stdio;
use std::sync::Mutex;
use std::time::Duration;

use serde::de::{DeserializeOwned, IgnoredAny};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use tokio::io::{AsyncBufReadExt, AsyncReadExt, AsyncWriteExt, BufReader, Lines, Take};
use tokio::process::{ChildStdin, ChildStdout, Command};
use tokio_util::sync::CancellationToken;
use ts_rs::TS;

use crate::base::assistants::Model;
use crate::base::locks::lock;
use crate::team::assistants::claude::{self, Claude};
use crate::team::assistants::codex::{self, Codex};
use crate::team::assistants::effort::Effort;
use crate::team::assistants::models::{name_ok, provider as model_provider};
use crate::team::assistants::process;

/// How long a tool may take to give its list.
const TIME: Duration = Duration::from_secs(10);
/// The most bytes read of a tool's answer.
const BYTES: u64 = 4 << 20;
/// The most models taken from a tool.
const ENTRIES: usize = 64;
/// The most characters of a model's name.
const NAME: usize = 60;
/// The most pages asked of Codex, and the longest cursor followed.
const PAGES: u64 = 10;
const CURSOR: usize = 1024;
/// The id of the one request made of Claude Code.
const REQUEST: &str = "vivarium-models";

/// One model a tool offers.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
pub struct ListedModel {
    /// What the tool takes: Claude Code's `--model`, Codex's `-m`.
    pub id: String,
    /// The tool's own name for it.
    pub name: String,
    /// An earlier version the tool still offers.
    pub earlier: bool,
    /// The levels of effort it admits, empty when it takes none; absent when the tool did not say.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub efforts: Option<Vec<Effort>>,
}

/// What each tool offers; an empty list where it has not said.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct ModelCatalogue {
    pub claude: Vec<ListedModel>,
    pub codex: Vec<ListedModel>,
    /// The levels of Claude Code's own choice of model, the one no name is given for.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub claude_own: Option<Vec<Effort>>,
    /// The same for Codex's.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub codex_own: Option<Vec<Effort>>,
}

impl ModelCatalogue {
    /// The levels the model that runs admits, when the list says them: `name` is the model given to the
    /// tool, none for its own choice.
    pub(crate) fn admitted(&self, tool: Model, name: Option<&str>) -> Option<&[Effort]> {
        let (list, own) = match tool {
            Model::Claude => (&self.claude, &self.claude_own),
            Model::Codex => (&self.codex, &self.codex_own),
        };
        match name {
            None => own.as_deref(),
            Some(name) => list
                .iter()
                .find(|model| model.id == name)?
                .efforts
                .as_deref(),
        }
    }
}

/// What one tool said: its models and the levels of its own choice.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
struct Listed {
    models: Vec<ListedModel>,
    own: Option<Vec<Effort>>,
}

/// One tool's list, asked once at a time and kept until the tool is checked again.
#[derive(Default)]
struct Shelf {
    asking: tokio::sync::Mutex<()>,
    /// How many times it was forgotten, so that a list asked before is not kept after; and the list.
    kept: Mutex<(u64, Option<Listed>)>,
}

impl Shelf {
    async fn list(&self, ask: impl Future<Output = Listed>) -> Listed {
        let _turn = self.asking.lock().await;
        let since = {
            let kept = lock(&self.kept);
            if let Some(list) = &kept.1 {
                return list.clone();
            }
            kept.0
        };
        let list = ask.await;
        let mut kept = lock(&self.kept);
        if kept.0 == since {
            kept.1 = Some(list.clone());
        }
        list
    }

    fn forget(&self) {
        let mut kept = lock(&self.kept);
        kept.0 += 1;
        kept.1 = None;
    }

    /// What is kept, without asking.
    fn peek(&self) -> Listed {
        lock(&self.kept).1.clone().unwrap_or_default()
    }
}

/// The two tools' lists, for this run of the app.
#[derive(Default)]
pub(super) struct Shelves {
    claude: Shelf,
    codex: Shelf,
}

impl Shelves {
    pub(super) async fn read(
        &self,
        claude: &Claude,
        codex: &Codex,
        stop: &CancellationToken,
    ) -> ModelCatalogue {
        let (claude, codex) = tokio::join!(
            self.claude.list(ask_claude(claude, stop)),
            self.codex.list(ask_codex(codex, stop)),
        );
        catalogue(claude, codex)
    }

    /// What the tools have said so far.
    pub(super) fn known(&self) -> ModelCatalogue {
        catalogue(self.claude.peek(), self.codex.peek())
    }

    /// The tool is checked again: its list is asked again when it is next needed.
    pub(super) fn forget(&self, tool: Model) {
        match tool {
            Model::Claude => self.claude.forget(),
            Model::Codex => self.codex.forget(),
        }
    }
}

fn catalogue(claude: Listed, codex: Listed) -> ModelCatalogue {
    ModelCatalogue {
        claude: claude.models,
        codex: codex.models,
        claude_own: claude.own,
        codex_own: codex.own,
    }
}

async fn ask_claude(claude: &Claude, stop: &CancellationToken) -> Listed {
    let Ok(directory) = process::run_folder("models") else {
        return Listed::default();
    };
    let Ok(command) = claude.command(stop).await else {
        return Listed::default();
    };
    let command = claude::list_command(command, directory.path());
    ask(command, Model::Claude, stop, TIME).await
}

async fn ask_codex(codex: &Codex, stop: &CancellationToken) -> Listed {
    let Ok(command) = codex.command(stop).await else {
        return Listed::default();
    };
    ask(codex::list_command(command), Model::Codex, stop, TIME).await
}

/// A tool started to be asked one thing, over its stdin and stdout.
struct Talk {
    child: process::Program,
    input: Option<ChildStdin>,
    output: Lines<BufReader<Take<ChildStdout>>>,
}

impl Talk {
    fn start(mut command: Command, stop: &CancellationToken) -> Option<Self> {
        command.stdin(Stdio::piped()).stdout(Stdio::piped());
        let mut child = process::spawn(&mut command, stop).ok()?;
        let input = child.stdin.take();
        let output = BufReader::new(child.stdout.take()?.take(BYTES)).lines();
        Some(Self {
            child,
            input,
            output,
        })
    }

    async fn say(&mut self, message: &Value) -> Option<()> {
        let input = self.input.as_mut()?;
        let line = format!("{message}\n");
        input.write_all(line.as_bytes()).await.ok()
    }

    /// The first line that is the reply wanted; every other line is passed over and kept nowhere.
    async fn hear<T: DeserializeOwned>(&mut self, wanted: impl Fn(&T) -> bool) -> Option<T> {
        while let Ok(Some(line)) = self.output.next_line().await {
            if let Ok(reply) = serde_json::from_str::<T>(&line)
                && wanted(&reply)
            {
                return Some(reply);
            }
        }
        None
    }
}

/// Asks a started tool for its list, within `limit`. The process is always ended and waited for.
async fn ask(command: Command, tool: Model, stop: &CancellationToken, limit: Duration) -> Listed {
    let Some(mut talk) = Talk::start(command, stop) else {
        return Listed::default();
    };
    let found = {
        let exchange = async {
            match tool {
                Model::Claude => claude_exchange(&mut talk).await,
                Model::Codex => codex_exchange(&mut talk).await,
            }
        };
        tokio::select! {
            biased;
            () = stop.cancelled() => None,
            found = tokio::time::timeout(limit, exchange) => found.ok().flatten(),
        }
    };
    process::terminate(&mut talk.child).await;
    found.unwrap_or_default()
}

/// Claude Code's reply to `initialize`: nothing but the models is taken from it.
#[derive(Deserialize)]
struct ClaudeReply {
    #[serde(rename = "type")]
    kind: String,
    response: ClaudeAnswer,
}

#[derive(Deserialize)]
struct ClaudeAnswer {
    request_id: String,
    response: ClaudeModels,
}

#[derive(Deserialize)]
struct ClaudeModels {
    models: Vec<Value>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct ClaudeModel {
    value: String,
    display_name: String,
    #[serde(default)]
    overflow: bool,
    #[serde(default)]
    supports_effort: bool,
    supported_effort_levels: Option<Vec<Value>>,
}

async fn claude_exchange(talk: &mut Talk) -> Option<Listed> {
    let request = json!({"type": "control_request", "request_id": REQUEST, "request": {"subtype": "initialize"}});
    talk.say(&request).await?;
    talk.input = None;
    let reply: ClaudeReply = talk
        .hear(|reply: &ClaudeReply| {
            reply.kind == "control_response" && reply.response.request_id == REQUEST
        })
        .await?;
    let entries: Vec<ListedModel> = reply
        .response
        .response
        .models
        .into_iter()
        .filter_map(claude_entry)
        .collect();
    // «default» is not listed, being our «Claude», but says what that choice admits.
    let own = entries
        .iter()
        .find(|entry| entry.id == "default")
        .and_then(|entry| entry.efforts.clone());
    Some(Listed {
        models: kept(Model::Claude, entries.into_iter()),
        own,
    })
}

fn claude_entry(entry: Value) -> Option<ListedModel> {
    let entry: ClaudeModel = serde_json::from_value(entry).ok()?;
    let efforts = if entry.supports_effort {
        entry
            .supported_effort_levels
            .map(|words| levels(words.iter()))
    } else {
        Some(Vec::new())
    };
    Some(ListedModel {
        id: entry.value,
        name: entry.display_name,
        earlier: entry.overflow,
        efforts,
    })
}

/// The levels of a list that this app knows, from the least to the most, each once.
fn levels<'a>(words: impl Iterator<Item = &'a Value>) -> Vec<Effort> {
    let mut levels: Vec<Effort> = words
        .filter_map(Value::as_str)
        .filter_map(Effort::named)
        .collect();
    levels.sort_unstable();
    levels.dedup();
    levels
}

#[derive(Deserialize)]
struct CodexReply {
    id: Option<u64>,
    method: Option<IgnoredAny>,
    result: Option<CodexPage>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct CodexPage {
    #[serde(default)]
    data: Vec<Value>,
    #[serde(default)]
    next_cursor: Option<String>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct CodexModel {
    model: String,
    display_name: String,
    #[serde(default)]
    hidden: bool,
    #[serde(default)]
    is_default: bool,
    supported_reasoning_efforts: Option<Vec<CodexEffort>>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct CodexEffort {
    #[serde(default)]
    reasoning_effort: Value,
}

impl Talk {
    /// Makes a request of Codex's app server and waits for its result; an error ends the exchange.
    async fn request(&mut self, id: u64, method: &str, params: Value) -> Option<CodexPage> {
        self.say(&json!({"id": id, "method": method, "params": params}))
            .await?;
        self.hear(|reply: &CodexReply| reply.method.is_none() && reply.id == Some(id))
            .await?
            .result
    }
}

async fn codex_exchange(talk: &mut Talk) -> Option<Listed> {
    let client =
        json!({"name": "vivarium", "title": "Vivarium", "version": env!("CARGO_PKG_VERSION")});
    talk.request(1, "initialize", json!({"clientInfo": client}))
        .await?;
    talk.say(&json!({"method": "initialized"})).await?;
    let mut entries = Vec::new();
    let mut own = None;
    let mut cursor: Option<String> = None;
    for id in 2..2 + PAGES {
        let params = cursor.map_or_else(|| json!({}), |cursor| json!({"cursor": cursor}));
        let page = talk.request(id, "model/list", params).await?;
        for (entry, is_default) in page.data.into_iter().filter_map(codex_entry) {
            if is_default {
                own.clone_from(&entry.efforts);
            }
            entries.push(entry);
        }
        cursor = page.next_cursor.filter(|cursor| cursor.len() <= CURSOR);
        if cursor.is_none() || entries.len() >= ENTRIES {
            break;
        }
    }
    Some(Listed {
        models: kept(Model::Codex, entries.into_iter()),
        own,
    })
}

/// A model the app may offer, and whether it is the one Codex takes by itself.
fn codex_entry(entry: Value) -> Option<(ListedModel, bool)> {
    let entry: CodexModel = serde_json::from_value(entry).ok()?;
    let efforts = entry
        .supported_reasoning_efforts
        .map(|list| levels(list.iter().map(|effort| &effort.reasoning_effort)));
    let listed = ListedModel {
        id: entry.model,
        name: entry.display_name,
        earlier: false,
        efforts,
    };
    (!entry.hidden).then_some((listed, entry.is_default))
}

/// The entries the app offers: each id once, a model of its tool by its name, under a plain name, and no more
/// than the limit.
fn kept(tool: Model, entries: impl Iterator<Item = ListedModel>) -> Vec<ListedModel> {
    let mut seen = HashSet::new();
    entries
        .filter(|entry| offered(tool, entry) && seen.insert(entry.id.clone()))
        .take(ENTRIES)
        .collect()
}

/// «default», «claude» and «codex» are not models: they are the app's own choice of a tool.
fn offered(tool: Model, entry: &ListedModel) -> bool {
    name_ok(&entry.id)
        && !matches!(entry.id.as_str(), "default" | "claude" | "codex")
        && model_provider(&entry.id) == tool
        && plain(&entry.name)
}

/// Plain text of a sane length: no control character and none that turns the text around or hides in it.
fn plain(name: &str) -> bool {
    !name.trim().is_empty()
        && name.chars().count() <= NAME
        && !name.chars().any(|ch| {
            ch.is_control()
                || matches!(ch, '\u{200b}'..='\u{200f}' | '\u{2028}'..='\u{202e}' | '\u{2060}'..='\u{206f}' | '\u{feff}')
        })
}

#[cfg(test)]
mod tests;
