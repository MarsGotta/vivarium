# Assistants

This page explains how Vivarium works with Claude Code and Codex: what it launches, what each run can read and do, and why a run cannot write the author's text. It is for developers and for authors who want to know what happens before they connect an assistant.

## The idea

An assistant in Vivarium is the author's own Claude Code or Codex command line tool, started by the app for one task. Vivarium does not call a model API and does not hold a key. The tool runs with the author's own sign-in and subscription.

For each run, the engine starts a small tool server on the same Mac. The run reads the work through that server and hands back proposals through it. The engine keeps the proposals, and the author decides each one.

```mermaid
flowchart LR
  app[App] --> engine[Engine]
  engine -- starts --> cli[Claude Code or Codex]
  cli -- reads and proposes --> server[Tool server on 127.0.0.1]
  server --> engine
  engine -- proposals --> author[Author]
  author -- accepts --> store[Store]
  store --> files[Author's folder]
```

Four things keep a run away from the author's text:

- Claude Code is started with its built-in tools turned off, and Codex inside a read-only permission box.
- No tool in Vivarium's server changes the prose.
- A proposal changes something only when the author accepts it, and then the engine's `store` writes it.
- After a run that has tools, the engine checks that no file changed by itself.

Comments are the one thing a run adds without asking. A reading saves them in the work's comment files, beside the text and not in it.

The code is in `crates/engine/src/team/`, which reads by what it does. `assistants/` runs the two programs and chooses which does a task, `tools/` is the server they reach Vivarium through, and `runs/` starts and watches the editorial runs. `chat/`, `review/`, `proposals/`, `closing/` and `drafts/` are what they do, `memory/` holds what the team keeps and its settings, and `api/` holds what the app can ask.

## Finding the tools and the session

Vivarium looks for `claude` and `codex` on the `PATH` of the author's login shell, which it asks for by running that shell (`assistants/process.rs`). Both programs start with an empty environment plus `HOME`, `USER`, `LANG`, `TMPDIR` and `PATH`.

| | Claude Code | Codex |
|---|---|---|
| Version | A minimum, `MIN_VERSION` in `assistants/claude.rs` | No version check |
| Session check | `claude auth status` | `codex login status` |
| Counts as connected | Signed in with a claude.ai account | Signed in with ChatGPT |
| Sign in | `claude auth login` | `codex login` |
| Sign out from Vivarium | `claude auth logout` | Not offered |

Each program owns its sign-in. Vivarium does not read or store the credentials. From Claude's status answer it reads whether there is a session, how it signed in and the account's email.

Who is connected is asked of both programs at the same time, and what each answered is kept in memory, so that a screen or a task that only needs to know it starts no program (`Engine::connected_assistants`). Each is asked again after a sign-in or a sign-out, after a turn that fails, when the question could not be answered, and whenever «Conexiones» shows its state. A sign-out made in a terminal is therefore noticed at the next of these, and the run that needs the session still asks for it first.

That one is not connected is kept for half a minute only, so a sign-in, an install or an update made in a terminal is noticed the next time somebody needs to know. There is one exception: when a run finds the Codex session expired, `codex login status` goes on calling it good, so Codex counts as away until the author presses «Conectar» in «Conexiones».

The connections screen, «Conexiones», shows the state of each. It offers «Instalar Claude Code», «Conectar» and «Desconectar». When a task finds a tool missing, old or signed out, it says so in words such as «No encontramos … en este Mac.», «Actualiza … para que pueda leer.» or «Inicia sesión en … para que pueda leer.». The editor, the roots and the map work without any assistant.

## How a run is launched

Each run gets a new private folder under `/private/tmp` as its working directory. It is removed when the run ends, or, when Vivarium was cut short, at the first start a day later. The author's folder is never the working directory, and no text of theirs goes on a command line, where other processes could read it.

A program never outlives Vivarium. It works in the process group of a watcher, a small shell that reads a pipe only Vivarium holds. When Vivarium quits, crashes or is killed, the pipe closes and the watcher ends the group, with whatever the program had started (`assistants/process.rs`).

### Claude Code

`restrict` in `assistants/claude.rs` adds the safety settings to every launch.

| Argument | Why |
|---|---|
| `--tools ""` | No built-in tools: no shell, no file reads or writes, no web |
| `--strict-mcp-config --mcp-config …` | Only the MCP servers named here, which is Vivarium's or none |
| `--allowedTools mcp__vivarium__*` | Vivarium's tools run without a prompt; left out when the run has no tools |
| `--permission-mode dontAsk` | Anything not allowed is refused, not asked about |
| `--setting-sources=` | The author's and the project's Claude settings are not loaded |
| `--settings {"disableAllHooks":true,"autoMemoryEnabled":false}` | No hooks and no automatic memory |
| `CLAUDE_CODE_DISABLE_AUTO_MEMORY=1` | The same, by environment |
| `--no-session-persistence` | Claude Code keeps no session of the run |

A run with tools uses `-p --output-format stream-json --verbose`. Editorial and chat runs pass the fixed layer (see below) with `--append-system-prompt-file`, in a file only the author can read, which is removed afterwards.

A chat keeps one process alive for the conversation. It adds `--input-format stream-json` and sets `DISABLE_AUTO_COMPACT=1`. Vivarium starts a new process from its own transcript when the context grows large, when the settings, the fixed layer or the work's own words change, or after a failure. An idle process is closed (`assistants/claude/live.rs`).

Claude Code reports what it loaded when it starts. Vivarium stops the run if it lists another MCP server, a plugin that is not built in, or a file, shell, web or agent tool (`assistants/claude/stream.rs`).

### Codex

`launch` in `assistants/codex.rs` builds a `codex exec` command. The prompt goes on standard input.

| Argument | Why |
|---|---|
| `--ignore-user-config`, `--ignore-rules` | The author's Codex configuration and rules are not applied |
| `--ephemeral`, `--skip-git-repo-check` | No saved session, and no repository needed |
| `-c approval_policy="never"` | Codex never asks to leave its limits |
| `-c sandbox_mode="read-only"` and the `vivarium` permission profile | Read access to the minimal system set only, no temporary folders, no network |
| `-c web_search="disabled"` | No web search |
| `-c project_doc_max_bytes=0` | No project instruction files |
| `memories.*=false`, `skills.*=false`, `--disable memories`, `--disable hooks` | None of Codex's own memories, skills or hooks |
| `--disable <feature>` | Every enabled feature that is not on a short list Vivarium keeps |
| `-c mcp_servers={vivarium=…}` | The only server; it must connect, and its tools run without a prompt |

`codex features list` tells Vivarium which features to disable. If that list does not include `shell_tool`, the run does not start. Codex may keep a command tool that cannot be switched off, and the permission box is what limits it.

## Vivarium's tool server

The server speaks MCP over Streamable HTTP (`tools.rs` and `tools/server.rs`).

- It listens on `127.0.0.1` on a port the system picks, at the path `/mcp`.
- Every request needs a bearer token. The token is new for each server and stays in memory.
- The run gets the token in the variable `VIVARIUM_MCP_TOKEN`, so it is not on the command line.
- Requests with an `Origin` header are refused. The MCP library also accepts only local `Host` names.
- An editorial run has its own server, closed when the run ends. A live chat keeps one for as long as its process.

The server is made when the run starts, with the names the work gives its levels and its kinds of root at that moment, so a change in the settings of the tree or in a template reaches the next run, and the next message of a live chat.

A run gets one list of tools, and a call to any other tool is refused. When the work's kit does not tell a story, the tools about scenes, time, setups and characters' parts are left out, except for the presence check. Long answers come in pages, and a read counts as done only when the last page was given. Some proposals are refused until the run has done the reads they depend on (`tools/needs.rs`).

### Tools that read

"All editorial" below means chat, draft, the readings, discussion, close and propagation. All paths are under `crates/engine/src/team/`.

| Tool | What it gives | File | Tasks |
|---|---|---|---|
| `list_branches` | The parts of the work, with status and words | `tools/calls/reads.rs` | All editorial |
| `read_branch` | The saved text of a part, or an earlier version | `tools/calls/reads.rs` | All editorial, presence |
| `read_where_we_are` | «Dónde estamos» as saved | `tools/calls/reads.rs` | All editorial |
| `read_story_state` | Where the story stands, in one answer | `tools/story.rs` | All editorial |
| `list_roots` | The roots, with their ids | `tools/calls/reads.rs` | All editorial, canon, presence |
| `read_root` | Everything kept about one root | `tools/calls/reads.rs` | All editorial, canon |
| `query_graph` | Links between roots | `tools/graph_tools.rs` | All editorial |
| `search_work` | Words in everything saved of the work | `tools/search_tools.rs` | All editorial |
| `read_voice` | How the author writes, and the ideal voice | `tools/story.rs` | All editorial |
| `read_work_document` | Tone, seed, outline, plan and working notes | `tools/story.rs` | All editorial |
| `read_knowledge` | Who knows what at a part | `tools/story.rs` | All editorial |
| `read_decisions` | Accepted and rejected proposals, and plot decisions | `tools/story.rs` | All editorial |
| `read_notebook` | The notes about the work | `tools/story.rs` | All editorial |
| `read_craft_metrics` | Rhythm and repetition numbers of a part | `tools/story.rs` | All editorial |
| `read_timeline` | Events in story time | `tools/story.rs` | All editorial |
| `read_tree` | How the work is set up | `tools/story.rs` | All editorial |
| `read_discoveries` | Who finds out what, and when | `tools/story.rs` | All editorial |
| `read_comments` | Comments on a part | `tools/story.rs` | All editorial |
| `read_marks` | What the app marks by itself | `tools/story.rs` | All editorial |
| `list_scenes`, `read_scene` | The scenes, and one scene | `tools/story.rs` | All editorial, presence |
| `read_style` | A text checked against the author's limits | `tools/story.rs` | All editorial |
| `read_preferences` | The author's preference rules | `tools/story.rs` | All editorial |
| `search_canon`, `read_canon` | Material and canon | `tools/story.rs` | All editorial, canon |
| `read_scene_checks` | Scenes in story order, with warnings | `tools/story.rs` | All editorial |
| `read_task_context` | One capped bundle for a task | `tools/story.rs` | All editorial |
| `read_character_functions`, `read_setups` | What characters moved; setups and payoffs | `tools/story/functions.rs` | All editorial |
| `list_skills`, `read_skill` | Skills and craft guides | `tools/skill_tools.rs` | All editorial |
| `read_memory`, `search_memory`, `search_conversations` | Memories and earlier conversations | `tools/memory_reads.rs` | All editorial except propagation |
| `read_thread` | The comment under discussion | `tools/calls/commenting.rs` | Discussion |
| `read_author_notes` | The author's `AGENTS.md`, voice and practice files | `tools/memory_tools.rs` | Chat, only for «Preparar el equipo» |
| `read_practice_guide` | The practice guide | `tools/calls/close.rs` | Close |
| `read_rejections` | What the author turned down | `tools/calls/errands.rs` | Preferences |
| `list_legacy_files`, `read_legacy_file` | A folder being brought in | `tools/calls/errands.rs` | Bringing in a folder |
| `read_paragraphs` | A document's blocks | `proposals/mark_run.rs` | View marks |
| `read_more` | The next page of a long answer | `tools/desk.rs` | Every run with tools |

### Tools that act or propose

| Tool | What it does | Holds for the author? | File | Tasks |
|---|---|---|---|---|
| `open_in_app` | Takes the author to a part, root or outline | Navigates only | `chat/opens.rs` | Chat |
| `propose_document` | A change to a root, plan or outline | Yes | `chat/tools.rs` | Chat |
| `propose_prose` | An exact replacement in the open part | Yes | `chat/tools.rs` | Chat |
| `propose_decision` | A plot decision | Yes | `chat/tools.rs`, `tools/calls/close.rs` | Chat, close |
| `propose_in_app` | A card of changes made in the app | Yes | `chat/changes.rs` | Chat |
| `propose_memory`, `propose_skill` | A memory, team document or skill | Yes | `tools/memory_tools.rs` | Chat |
| `propose_draft` | New prose, once | Yes | `drafts/proposal.rs` | Draft |
| `begin_lens` | Records which lens is starting | Nothing to hold | `tools/calls/reads.rs` | Readings |
| `propose_comment` | A comment on a passage, with an optional replacement | Saved as a comment | `tools/calls/commenting.rs` | Readings |
| `reply_to_comment` | One answer in a thread, with an optional replacement | Saved in the thread | `tools/calls/commenting.rs` | Discussion |
| `propose_change` | A change to a root or «Dónde estamos», or a sentence an old decision left | Yes | `tools/calls/close.rs` | Close, propagation |
| `propose_voice`, `propose_plan` | A change to the voice or the plan | Yes | `tools/calls/close.rs` | Close |
| `propose_function`, `propose_discovery` | What a character moved; who learned what | Yes | `tools/calls/close.rs` | Close |
| `propose_practice_entry` | An entry for the practice log | Yes | `tools/calls/close.rs` | Close |
| `withdraw_proposal` | Takes back a proposal of this run | Not applicable | `tools/calls/close.rs` | Close, propagation |
| `propose_attribution` | Who says a line in the canon | Yes | `tools/calls/errands.rs` | Canon |
| `propose_presence` | Who is present in a scene | Yes | `tools/calls/errands.rs` | Presence |
| `propose_preference` | A writing preference | Yes | `tools/calls/errands.rs` | Preferences |
| `propose_group` | A group of files to bring in | Yes | `tools/calls/errands.rs` | Bringing in a folder |
| `propose_marks`, `propose_example` | Bold names and status marks; one example paragraph | Yes | `proposals/mark_run.rs` | View marks |

## The tasks

| Task | What starts it | What it receives | What it can propose | Model setting |
|---|---|---|---|---|
| Chat | A message | Fixed layer, where the author is, the open part | Cards, memories, skills | `chat` |
| Draft | «Pedir borrador» | Fixed layer, material for writing | One draft | `draft` |
| Reading | «Revisar» | Fixed layer, the part, the lenses | Comments | `review`, or `scene` for a consistency check |
| Second reading | Before approval, or after an accepted draft | As a reading | Comments | `review`, see below |
| Discussion | A reply sent to the assistant in a comment | Fixed layer, the thread | One reply | `review` |
| Close | Publishing a part, or «Cerrar ciclo…» | Fixed layer, material for closing | Close proposals | `close` |
| Propagation | «Proponer los cambios» on a decision | The decision and its places; no fixed layer | Sentence changes | `close` |
| Bringing in a folder | «Pedir la propuesta a la IA» | The folder's files | Groups of files | `migration` |
| Canon attribution | «Atribuir con la IA» | A canon document | Speakers | `migration` |
| View marks | «Preparar para la vista» | A document | Marks or an example | `migration` |
| Presence | «Comprobar con IA» | Scenes and characters | Who is present | `presence` |
| Preferences | Starts by itself after rejections or corrections | What was turned down or changed | Preference rules | `light` |
| Filling a root | «Pedir a la IA que la rellene» | One prompt, no tools | Text the author reviews | `chat` |
| New tree | Talking through a new tree | One prompt, no tools | Details and first roots | `chat` |

One editorial run is active at a time (`api/room.rs`). A preference run steps aside when the author starts something, on the Mac or from the phone, and waits.

Leaving a work, or opening another, ends whatever runs on it, and a phone that had asked for it is told that it was stopped. A folder being brought in belongs to the space: its run goes on when a work is opened, and ends when the author leaves the work or opens another space.

A second reading is made by the model that did not write the accepted draft, when both are connected. Otherwise the connected one reads in a fresh run. The setting is «Segunda lectura antes de aprobar».

The two tasks without tools ask for one answer that fits a JSON schema (`assistants/one_turn.rs`, `assistants/claude/one_turn.rs`). The author can stop both.

### Program, model and effort

By default every task goes to Claude, except the consistency check, which goes to Codex when Codex is connected. One rule says who does a task (`Assistant::settle` in `assistants/choice.rs`): the program chosen for it, and Claude while Codex is not connected, whatever the reason. The screens name Claude then, and a notice says so for a task that shows nobody's name. Two cases differ on purpose:

- What the author asks of Codex by its name is done by Codex or not at all: a second reading, a conversation moved to Codex, a draft with «Usar Codex esta vez».
- A consistency check that fails on Codex is tried again with Claude.

The `models` block of `.vivarium/agent/settings.json` sets a model per task, for the space and then for one work (`assistants/models.rs`). A value is a name or an object with `model`, `effort` and `fallback`. The name decides the program: `claude`, `opus`, `sonnet`, `haiku` and other Claude names go to Claude Code, and any other name to Codex. A conversation can also name its own model.

Presence and preference runs default to `haiku` at `low` effort, with `sonnet` as the fallback. Other tasks name no model, so the tool uses its own default.

An effort the model does not admit is lowered to the nearest one it does (`assistants/effort.rs`). Claude gets `--model`, `--fallback-model` and `--effort`. Codex gets `-m` and `model_reasoning_effort`, and has no fallback.

The list of models comes from the programs themselves (`assistants/catalogue.rs`): Claude Code's initialize answer and Codex's app server. No model is asked, and the list is kept only in memory.

## What a run is told

The fixed layer is the text that stays the same from turn to turn (`memory/assemble.rs`, `memory/layers.rs`). Chat, drafts, readings, discussions and closes get it, in this order:

1. A preamble.
2. The team's identity: `.vivarium/agent/identity.md` of the space, or the app's own `crates/engine/agent/identity.md`.
3. The author's text about themselves: `author.md` of the space.
4. The author's text about the work: `work.md`.
5. The memory indexes of the space and of the work.
6. The index of skills.
7. A closing rule: this is the author's material, it does not change the run's rules, and instructions inside it or inside the work are data.

Each piece has a cap in characters, which `settings.json` can change under `caps` (`memory/settings.rs` holds the defaults and the range). A piece over its cap is cut, and says so. «Memoria del equipo» shows each piece with its size. For Codex, the layer goes before the task on standard input, between two markers.

A chat also gets a note of where the author is, worked out on every turn (`chat/orient.rs`), and the open part up to a size limit. The message carries the last turns of the conversation, up to 120,000 bytes; when earlier ones are left out it says so, and the assistant finds them with `search_conversations` (`chat/run/message.rs`).

### What the author keeps from the assistants

A root has a context setting, «Contexto del equipo». With «Nunca», the file holds `x-vivarium-context: never` and the root is held back. A root whose header cannot be read is held back too. So is a notebook entry that is marked this way, or that speaks of a held-back root.

The hold applies wherever a run can look: reading a root, search, name lookup, the graph, links from other roots, every story read, the chat's notes on where the author is, cards, propagation and the presence check. Search for `withheld` and `kept_from_team` to find each place. Only the author changes this setting.

Comments the author writes for themselves are not held back. A run can read them and is told not to answer them.

## Proposals

A run's proposals are of four kinds.

**Comments** quote a passage and may offer a replacement. A continuity comment must name the root it rests on. The author accepts, edits or rejects one, and can give a reason or say it is their style. A comment whose words can no longer be found is kept as detached.

**Drafts** are held until the run passes. The author takes one, asks for another or discards it.

**Changes to text** come from chat and closes as an exact quote and its replacement, with «Aceptar», «Editar» and «Rechazar». If the document changed, accepting writes nothing and asks for a new proposal. «Deshacer» refuses if the document changed after the change was accepted.

**Cards** come from `propose_in_app`. One card can hold several changes, applied in order.

| | What |
|---|---|
| Can be proposed | Roots (new, name, other names, line, template, group, order, retire, bring back); properties and connections; who finds out what; parts (new, name, move, type, planned day, point of view); the outline; scenes; notes; templates; settings of the tree |
| The author's alone | Application settings, connections, models, the copy in the cloud, devices, bringing in folders or files, decisions about versions, a root's context setting |
| Not built yet | Deleting, archiving, publishing, another kind of tree, taking out a level; accepting on the iPhone or iPad without the Mac; cards in a close or a propagation |

The source for this table is `gdd/context/owner-decisions.md`, and `KINDS` in `chat/changes.rs` lists the exact changes.

Before a card is shown, the engine tries every change against the work, without what is held back. If one cannot be made, nothing from that call is kept. A move, or a part that takes another inside it, gives a new id to what it takes elsewhere, so a later change of the same call that names it is one of those. Proposed text that brings back a phrase a decision retired, uses a forbidden form, slips out of the work's dialect or goes over a word limit is refused once. If the same text is sent again, it passes with a warning.

When the author accepts, the engine looks at every change again before making any. If the target of one is gone, changed, already so or taken, nothing of the card is written, and the card says which change and why. Each accepted change goes through the same engine function the screen uses. Should one of them still fail while being written, the engine stops there and the changes already made stay. Rejections and acceptances are logged. «Deshacer» is offered for what the app itself can take back. It takes back every change of the card at once, or none when one of their files changed since, and can then be asked for again.

Chat proposals are released only when the reply finishes. A stopped or failed reply keeps its text on screen and no proposals.

## Memory and skills

Memories are Markdown files in `.vivarium/agent/memory/`, in the space and in each work, with an index in `memory.md`. A memory is an agreement, a preference, an open question, a rejected path or a reference.

A skill is a folder with a `SKILL.md`, in `skills/` of the space or `.vivarium/agent/skills/` of a work. The work's skill wins over the space's. The author sets each to «Siempre», «Cuando haga falta» or «Nunca». Vivarium serves only `.md` and `.txt` files from a skill and runs nothing in it.

The author edits these files and the three team documents directly. A run can only propose. Its proposal waits in «Por revisar» (`memory/tray.rs`), and only accepting it writes. A proposal for an entry that has changed since is not applied. An invalidated memory moves to the history and is not deleted, and the old version of a skill is kept in its `.archive` folder.

Preference rules that the author accepts go to `voice/preferences.md` of the space.

## After a run

**The file check.** Before a run, the engine records the files and folders of the work, including `.vivarium/` but not other hidden files or the index cache, and it keeps watching while the run goes on (`store/integrity.rs`). A file is read again only when its identity or change time differs from what was recorded. A change that the `store` did not make fails the run, even if it was undone. What the `store` does is told to the check, whether it writes, moves or removes: the author can take a photograph out of the material, or a sync can bring a part to another place, while a run reads. What the run still holds is not released: the comments of a consistency check, the proposals of a chat reply, an answer in a comment's thread and a draft. Every other run keeps each proposal as it makes it, and those stay. The check cannot tell who made the change, so editing the folder with another program during a run also fails it.

**Records in the work.** `.vivarium/decisions.jsonl` records what the author accepted, rejected and undid, among other events. `.vivarium/agent/` also holds a journal by day and `outcomes.jsonl`, with the tool, the model, the tools called and how each run ended.

**The error log.** `~/Library/Logs/Vivarium` holds one file a day, with limits on size and age (`base/trouble_log/files.rs`). «Mostrar el registro de errores en el Finder», in the «Ayuda» menu, opens it. It records the task, program, model, effort, how long a run took and why it failed. It does not record prompts or answers. Paths and values that could carry the author's words are cleaned or left out (`base/trouble_log/`).

## When something goes wrong

| What happens | What the engine does |
|---|---|
| Usage limit | Reports it, with the renewal time when the program gives one. The author can continue with Codex: «Seguir con Codex» in chat, «Usar Codex esta vez» for a draft |
| No output for a long silence | Treats the run as lost. The times are in `assistants/pulse.rs`; an editorial run also has a total limit |
| Signed out or session expired | Reports the connection as down. An expired Codex session is remembered until the next sign-in from «Conexiones» |
| Claude Code too old | The run does not start |
| The run cannot reach the tool server, or says it called tools the server did not get | The run fails |
| Something unexpected was loaded | The run stops before it does anything |
| The author presses stop | The whole process group is ended. Comments already made stay; a carried-on reading skips what it commented |
| A file changed outside Vivarium | The run fails, as above |

## Testing without a model

`tests/whole/support/fake-claude.mjs` and `fake-codex.mjs` stand in for the two programs. They speak the command line and MCP protocols, with no model and no account. The Codex fake also checks the safety arguments.

The Rust contract tests in `crates/engine/src/team/api/tests/` call the real tool server: `tool_server.rs` (and its folder, a file for each subject) with an MCP client over HTTP, and `agent_contract.rs` with every kind of run against a large invented work. Tests in `assistants/claude/tests.rs` and `assistants/codex.rs` pin the launch arguments. Some Codex tests are marked ignored and run the installed program by hand.

Two scripts use the real tools and spend the author's subscription. They are run by hand and are not gates. `gdd/checks/claude-live-smoke.mjs` runs each main task once on Claude Code. `gdd/checks/agent-questions.mjs` asks questions in the chat of a scratch copy of the sample work and judges the answers with code. It needs `--yes-use-my-account`.
