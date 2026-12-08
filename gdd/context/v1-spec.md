---
source: Private product specification by the product owner ("Vivarium · v1"), translated to English and de-identified for this repository
date: 2026-12-08
---

# Vivarium · First version

2026-12-08 · Product owner

## What Vivarium is and what v1 has to achieve

Vivarium is a desktop application for writing alongside an AI editorial team, with the works stored as Markdown on the writer's own computer. v1 is done when the author can keep writing their serialized novel *Tidewater* inside Vivarium, with everything they use today, without going back to Claude Docs or Claude Code.

This document is the brief for the agent that designs the interface with Kimen. It describes what is seen, what has to happen in each case and how the engine works underneath, so that the design fits what the engine can do. The design is already done: the Design section points to the canvas.

**Who v1 is for.** One person: the author, who writes serialized fiction in Spanish under a pen name and publishes it on Wattpad. There are no Vivarium accounts, no sync across computers, and no several people working at the same time.

**What it does.**

- A minimalist text editor, which is the center of the application.
- The roots of the work (characters, places, relationships, secrets, references) as linked notes that form a graph.
- An AI that converses in a chat, comments inside the text and writes drafts when asked to.
- An author voice that learns from what the author accepts as their own.
- Checks without AI: spelling and project health.

**Non-negotiable principles.**

- The author's text is never overwritten. The AI proposes; the prose only changes when the author accepts a proposal or says "fix it".
- Every piece of data has a single source. A fact lives in one file; everything else links to it or computes it.
- Everything belongs to the author: Markdown in their folder, git underneath, and nothing that ties them to Vivarium.
- Calm comes first: no word counters, no streaks, no notices that put on pressure.
- Whatever needs no judgment is not done by a model. The graph, mentions, spelling and project health are deterministic.
- One writes, another reviews. With two models connected, the task that drafts and the task that reviews consistency use different models.

The full vision, with market and business, is in earlier research notes, not in this repository; only v1 is covered here.

## Vocabulary

Vivarium speaks in botanical language, the same that Zeeds, the future reading network, will use. The interface uses the Spanish names; code and files use the internal names. In the interface, each term carries a "?" icon with its definition and sits next to a concrete word («Ramas · Episodios, capítulos y partes», "Branches · Episodes, chapters and parts"; «Raíces · Fuente de la verdad», "Roots · Source of truth"). The welcome screen introduces Árbol, Semilla, Rama, Raíz and Especie in "How we talk here". Verbs stay plain: write, review, publish. In v1, Hoja (leaf) and Bosque (forest) are not used: on screen the app says «comentario» (comment) and «Wattpad».

| In the app (UI, Spanish) | Internal name | What it is | In *Tidewater* |
| --- | --- | --- | --- |
| Semilla | Zeed | The idea the work grows from: premise, central problem and what story the author wants to tell | The starting point and the problem of season 2 |
| Raíz | Root | Everything that gives context and acts as the source of truth: character, place, object, relationship, secret, event, reference | Nora's profile, the Nora and Iris relationship, the secret of the letters |
| Árbol | Tree | The whole work: a folder inside the author space | The serialized novel itself |
| Rama | Branch | A piece of text, which can contain others | Episode 3, chapter 5, part (I) |
| Especie | Kit | The kind of writing and everything it brings: root types and their templates, branch shape, review criteria and skills | Long-form narrative |
| Espacio de autoría | Author space | What belongs to the author and not to a work: their voice, their practice guide and their works | The author's folder |
| Voz actual | Voice (current) | How the author writes today, drawn from what they write and what they accept as their own | The author's voice skill |
| Voz ideal | Voice (ideal) | How they want to sound as an author and how they wants each work to sound | What the author declares and the passages they mark as "this is it" |
| Mención | Mention | Every time the name or an alias of a root appears in the prose | "Nora" in chapter 5 |
| Ciclo | Cycle | One full pass over a branch: resume, prepare, write, review, check and close | Writing and publishing part (II) of chapter 5 |
| Propuesta | Proposal | A change the AI suggests to a root, a plan or the voice, which the author accepts or rejects | Adding Theo to "Who knows what" in the secret about the plan |
| Firme y borrador | Firm, draft | A fact is firm if it comes from a published part; if it comes from an unpublished part, it is a draft | What happens in the car, as long as part (II) is not published |

## v1 scope

v1 covers the complete cycle of one part of the novel, end to end, with the minimum in each piece. It runs on macOS, with the interface in Spanish.

**In v1**

- Connecting the subscriptions: Claude, through Claude Code, and Codex, with "Sign in with ChatGPT".
- Opening the author space that already exists (the author's folder) and migrating *Tidewater* to Vivarium's format without losing anything.
- Creating a new tree by conversing, with the Long-form narrative Kit.
- An editor with underlined mentions, spelling, comments and versions.
- Roots in OKF format, editable by hand and from the chat.
- A graph computed without AI: mentions, relationships, who knows what, and consistency metrics.
- Two maps: the general one and the chapter one.
- A chat with the AI that reads the whole work and proposes changes to roots and plans.
- Review: comments with a label and a rationale, which are accepted, rejected or discussed.
- AI drafts with a note on top.
- The consistency pass before publishing and the copy-editing pass.
- The cycle close: proposals for the roots, "Where we are", the voice and the practice log.
- Marking a part as published.
- The current voice and the ideal voice. Polishing the voice is optional and is turned on in settings.
- Local voice dictation.
- Project health.
- Choosing which model does each task.
- Adding, grouping and reordering branches and roots from the navigator, by dragging or with the keyboard.
- Listening to a part or a selection with the macOS voices, without AI.
- Norm rules without AI (Spanish orthotypography): the dialogue dash (raya, —), quotation marks (« » rather than straight quotes), opening marks (¿ ¡), ellipses (…) and spacing.
- Craft metrics per part: sentence rhythm, dialogue ratio and repetitions, with no score.
- Reading time for each part and a planned delivery date, with no notices.
- Light, dark or system appearance.

**Out of v1**

- Publishing from Vivarium, to Wattpad or to Zeeds. The author copies the text from the editor and publishes by hand.
- The author's social media and brand. They stay in their folder and Vivarium does not touch them.
- The Poetry, Short story and Technical writing Kits.
- Accounts, sync, collaboration between people, mobile and web.
- Model fine-tuning and any data shared off the computer.
- Maps by root type, the evolution of a relationship chapter by chapter, and the map as a living garden.
- For v1.x, according to the sector research: progressions in the roots, internal chronology, open threads, POV and presence, and visible authorship.
- Never: streaks, daily goals, achievements or comparisons with other authors.

## Screen map and journey

The author connects the AI and chooses a work only once; from then on everything happens in the workspace, in six-step cycles for each part.

> Diagram not included in this copy: "v1 journey: 4 entry screens and the 6 steps of the cycle".

Step 5 ends outside Vivarium: the author publishes on Wattpad and comes back to mark the part as published, which opens the cycle close. Chat, roots, maps, metrics, voice and health open at any step without leaving the work.

## Screen by screen

v1 has fifteen screens or panels, and the workspace of a work (P5) is where almost all the time is spent. Each entry says what it is for, what is seen, what can be done and which states need to be designed. The identifiers (P1, P2…) are the ones the scenarios use.

### P1 · Welcome and connections

- **Purpose:** connect the AI the first time and whenever a connection fails.
- **What is seen:** one card per service. Claude, with the note "through Claude Code". Codex, with the note "with your ChatGPT account". Each card shows its state: not connected, connecting, connected (with the account) or error.
- **Welcome:** before the connections, a screen with three promises (the AI proposes, Markdown in your folder, no counters or streaks) and the vocabulary in "How we talk here".
- **Actions:** Connect opens each service's official sign-in in the browser. Vivarium never asks for or shows passwords or keys. If Claude Code is missing, the card explains it and offers to install it.
- **Dictation:** a third card downloads the local dictation model and states its size before downloading.
- **Exit:** Continue, with at least one AI connected. As a secondary action, Continue without AI: the editor, the roots and the graph work the same.
- **States:** service down, session expired, Claude Code out of date, download interrupted.

### P2 · Library

- **Purpose:** choose which work to work on.
- **What is seen:** the name of the author space (the author's pen name) and one card per tree with its title, its Kit, the first line of "Where we are" and the next planned delivery, if there is one.
- **Actions:** Open tree, New tree, Bring in an existing tree, Your voice, Practice guide and Settings.
- **First time:** it asks where the works live. The author picks a folder that already exists or creates a new one. If the folder does not keep versions yet, Vivarium asks permission to start.
- **States:** empty library ("No trees yet", inviting them to start one by conversing), work that is no longer in its folder, work with changes made outside Vivarium.

### P3 · New tree

- **Purpose:** start a work by talking, not by filling in a form.
- **Step 1:** name, Kit and form of the tree. In v1 only the Long-form narrative Kit is active; Poetry, Short story and Technical writing appear as "later". Forms of Long-form narrative: novel in chapters and serial in installments.
- **Step 2:** a full-screen conversation. The AI asks what the work is about and what the author wants to tell. To one side, the Zeed takes shape and cards of proposed roots appear (characters, places), which are accepted or discarded. Dictation is available.
- **Exit:** Create the tree, once there is a Zeed. Vivarium creates the folder, the first accepted roots and the first save.
- **States:** no AI connected (created with a blank Zeed), abandoned conversation (can be resumed).

### P4 · Bring in an existing tree

- **Purpose:** move *Tidewater* to Vivarium's format without losing anything. In v1 it knows the author's current folder format (bible, manuscript, tone and skills); an importer for any folder is left for later.
- **Step 1, inventory without AI:** the author picks the folder and Vivarium lists what it finds: bible, manuscript, tone, skills, and documents it does not recognize.
- **Step 2, plan:** a table of what becomes what. For example, `bible/04-nora-vance.md` becomes the Character root "Nora Vance", and each pair under Relationships becomes its own Relationship root.
- **Step 3, AI proposal:** by groups (characters, relationships, secrets, branches), with what it extracts from each file. The author accepts, corrects or discards each group.
- **Step 4, apply:** Vivarium saves a version of the state before, converts, and leaves the originals archived and linked to their replacement.
- **Final report:** what was migrated, which facts were left as drafts and what has to be reviewed by hand.
- **States:** file that cannot be read, interrupted migration (resumes where it stopped), conflict with a file that already exists.

### P5 · Workspace of the work

- **Purpose:** write. It is the main screen.
- **Left column, navigator:** at the top, the work's documents (Zeed, Tone, Outline, Where we are). Below, two tabs. Branches: the episode, chapter and part tree, each part with its status (draft or published). Roots: grouped by type, with a search box.
- **Adding and reordering:** each tab has a "+". In Branches it adds an episode, a chapter or a part; in Roots, a root of any type or a group within a type (for example "High school" in Characters). Hovering over an episode, a chapter or a group reveals its own "+". Everything is reordered by dragging the handle, or with ⌥↑ and ⌥↓. A published part does not move, and dragging a root to another group does not change its type.
- **Center, the editor:** the branch title, its status, its reading time, its planned date and the text. A minimal bar appears on selection (bold, italic, Comment, Ask the AI, Listen, Mark as "this is it").
- **Right column, panel:** tabs Chat, Comments and Versions. It collapses. Versions lists the branch's versions, automatic and named; each one can be read without editing, and Restore creates a new version with that text without deleting any.
- **Top bar:** the name of the work, Map, Metrics and the cycle actions: Review, Draft, Check before publishing, Mark as published and Close cycle.
- **Bottom bar:** save status, spelling, project health, AI status and the dictation button.
- **Focus mode:** hides the columns and leaves only the text.
- **Listen:** the headphones button in the header (⌥⌘L) reads the part with the macOS voices and highlights the sentence being read. A floating player moves from sentence to sentence and picks voice and speed. Editing can continue: reading resumes from whichever sentence is clicked. It uses no AI and no network.
- **Planned date:** set from the part's header ("Planned: Fri 12 Dec"). It is only shown on the branch and in the library: it does not notify, does not count days and does not change color if it passes.
- **States:** empty work (invites creating the first branch), empty branch (offers to write or to request a draft), AI working (discreet indicator in the bottom bar, never blocks the editor), external changes detected.
- **Prepare:** when an unfinished branch is opened, a collapsible card above the text shows the episode plan, who appears according to that plan and the mentions in the text (with their relationships and what each one knows), and what to practice according to the practice guide.
- **Practice guide and practice log:** they are author-space documents and open in the editor, like any other document.

### P6 · A root

- **Purpose:** view and edit a root, and reach it from a mention.
- **What is seen:** a card at the top with the type's fields and the free text below. Every root has a name, aliases and a status (firm or draft). A Relationship also shows between whom it is and its label. A Secret shows who knows it and since which part, and who does not.
- **Below:** Mentions (how many and where, by chapter, with the sentence of each one), Links (which roots link to it and which roots it links to) and History.
- **Actions:** edit by hand, add an alias, open in the map, ask the AI about this root.
- **From the editor:** hovering over a mention shows a preview of the root, and one click opens it.
- **States:** pending AI proposal (shown as a marked-up change), root with no mentions, malformed root (health flags it).

### P7 · Chat

- **Purpose:** ideate, plan and think with the AI.
- **What is seen:** the list of the work's conversations and the open conversation. While it works, the AI shows in a discreet line what it is reading ("Reading: Nora and Iris").
- **Proposals:** when the AI wants to change a root, a plan or the Outline, a card appears with the marked-up change and Accept, Reject or Edit.
- **The prose:** from the chat, the AI does not change a branch's text. If the author asks "fix it", the answer arrives as a proposal on that branch.
- **Context:** the conversation knows which branch the author is on. Ask the AI from a selection opens the chat with that fragment quoted.
- **At the top:** which model answers (Claude or Codex), changeable per conversation.
- **States:** thinking, usage limit reached, AI disconnected, error with retry.

### P8 · Comments and review

- **Purpose:** review a branch with the AI and discuss each proposal.
- **Review:** launched on the branch or on a selection. By default it runs all the lenses (craft, voice, tone, continuity and norm); they can be unchecked.
- **In the text:** each comment highlights its fragment. In the panel, its card.
- **The card:** label (norm, craft, voice, continuity or taste), the quote, the proposal if there is one, the rationale and, for continuity, the root the text contradicts, linked.
- **Actions:** Accept (applies the proposal), Reject (with an optional reason: error or style), Reply (opens a thread with the AI) and Go to root. The author also comments on their own fragments, for themselves or sending them to the AI.
- **Filters:** by label and by status (open, resolved).
- **Detached comments:** if the commented fragment disappears, the comment moves to a separate section and never points somewhere else.

### P9 · AI draft

- **Purpose:** get unstuck.
- **Requesting it:** from an empty branch or from the cursor. An optional field says what the draft has to move forward, and it comes prefilled with the Outline and the episode plan. Dictation is available.
- **What arrives:** the text appears in the branch as a draft block, visually distinct, with a note on top: what it moves forward, what it has invented and what it has decided without asking.
- **Actions:** Accept (it becomes normal text), edit it directly, Ask for another version or Discard. Every version is saved and can be restored.
- **States:** generating, usage limit reached, draft discarded.

### P10 · Check before publishing

- **Purpose:** the consistency pass and the copy-editing pass.
- **First, what needs no AI:** pending spelling errors, names that look like roots but are not, possible aliases, and norm warnings (dialogue dash, quotation marks, opening marks, ellipses and spacing), which are fixed all at once or one by one. Below, the "Craft of this part" card: sentence rhythm, dialogue ratio and what repeats most, with a link to Metrics.
- **Then, consistency:** the AI reads the part against what has been published, the graph and "Who knows what". Its findings arrive as continuity comments, each one with the root it contradicts.
- **Finally, copy-editing:** an AI pass on fine punctuation and style, as norm comments; the fixed rules already came out in the first phase.
- **Summary:** how many comments remain open per label. Nothing blocks: the author decides when the part is ready.
- **Publishing:** Mark as published opens a dialog with Copy text for publishing, which copies italics, bold and dialogue dashes ready to paste into Wattpad, together with the reading time. A notice confirms the copy: "Part (II) copied · about 7 min read".

### P11 · Cycle close

- **Purpose:** write down what changed, so as not to lose the thread.
- **What is seen:** the AI's proposals, grouped. Roots (each one with its marked-up change), Who knows what, Where we are, Episode plan (what is still to be decided), Voice and Practice log.
- **Actions:** Accept, Reject or Edit each proposal, and Accept the whole group. Finish saves a named version ("Cycle closed: chapter 5, part II").
- **When it appears:** when a part is marked as published, or when the author asks for it.

### P12 · Maps

- **General map:** the roots as nodes, with shape or color by type, and the relationships as lines with their label. Filters by type. One click opens the root.
- **Chapter map:** only the roots that appear in that chapter, their relationships and what each one knows at that moment.
- **Interaction:** zoom in, zoom out and pan the view. Layout is automatic.
- **States:** work with no roots, root with no relationships.

### P13 · Metrics

- **Purpose:** help with consistency and with reviewing craft. It does not measure productivity.
- **What is seen:** per root, how many times it appears, in which chapters and when it last appeared. For the work: who has gone several chapters without appearing, which objects were planted and have not come back, and who shares scenes with whom.
- **Always honest:** they are presented as "mentions by name and alias", not as absolute truth.
- **Two views:** Roots, with the above, and Craft: one row per part with reading time, sentence rhythm paragraph by paragraph, dialogue ratio and what repeats most. Below, the flat stretches, the crutch words the author chooses to track, and the upcoming planned deliveries. No score, no goals and no comparison with anyone.

### P14 · Your voice

- **Purpose:** view and polish the author's voice, shared across all their works.
- **What is seen:** Current voice, with one section per kind of writing. Ideal voice, with what they declare and the passages marked as "this is it". The distance between the two, with examples. And the dated change log.
- **Actions:** edit by hand, accept or reject the proposals from the cycle close, turn "Polish my voice" on or off.

### P15 · Project health and settings

- **Health:** a discreet dot in the bottom bar. When opened, the list of checks with their fix: missing files, malformed roots, broken links, aliases repeated across roots, dropped connections and dictation model not downloaded.
- **Settings:** connections, which model does each task (chat, draft, review, consistency, close and migration), voice polishing, dictation (keyboard shortcut), spelling (custom dictionary and norm rules, which can be turned off), appearance (Light, Dark or System, which is the default; font, width and size of the text) and the author-space folder.

## Design

The v1 design is in the design canvas (private), "Vivarium · v1 macOS": every screen in this document with its dropdowns and its states, on eight pages ordered by the flow. The first page has the scenario index, with links to the artboards where each one is shown.

- **Direction:** moss and paper. A single accent, moss, for selection, links, focus and mentions; ink fills the primary action. Prose is set in Literata at 18 px and the interface in the macOS system font.
- **Tokens:** `vivarium.css` defines Vivarium's own tokens (`--vv-*`) and re-assigns Kimen's (`--ki-*`), so the components are painted as Vivarium without touching their CSS. Screens carry no hand-written colors.
- **Dark mode:** the same tokens with other values and no pure black: window `#1B1C19`, paper `#161714`, moss `#88B897`. Paper is the darkest surface, and whatever floats gets lighter, with an edge of light. All text meets 4.5:1 or more. It is switched on with `class="vv-dark"`, `data-ki-theme="vivarium"` and `data-ki-color-scheme="dark"` on the window root.
- **Canvas pages:** 0 Index and foundations · 1 First launch · 2 Library and trees · 3 Write · 4 Review and publish · 5 Roots and map · 6 Voice and settings · 7 Dark mode.

## Scenarios

v1 meets 58 scenarios. The original writes them in Gherkin in Spanish so they also serve as acceptance tests; this copy has them in English Gherkin in [v1-scenarios.md](v1-scenarios.md), with the same IDs (E01–E58). In parentheses, the screen where each one happens.

Project health needs no scenarios of its own: each P15 check shows up as a notice with its fix and never prevents writing.

## The engine inside

The engine is a Rust core inside a Tauri app, and it stores nothing of its own that matters: the truth is in the Markdown files in the folder, and everything else can be deleted and recomputed. The interface, built with Kimen and a separate text editor, only talks to that core.

The engine launches Claude Code and connects Codex; both read the work, but any change comes back to the engine as a proposal and is only written to the folder when the author accepts it.

> Diagram not included in this copy: "v1 architecture: UI, engine, AI and folder".

### Files and versions

- **A single git repository per author space.** Today the author's folder (`author-space/`) is not a repository: Vivarium creates it, with permission, the first time it opens the space. That way the versions also capture the voice and the practice, and there is never a repository inside another. Text saves itself, a few seconds after the author stops typing.
- **Stable format.** Before saving, a formatter always leaves the Markdown identical for identical content. That way versions only capture real changes.
- **Versions without git in sight.** The engine groups changes into versions after a long pause, when a proposal is accepted and when a cycle is closed, which gets a name.
- **Outside changes.** A watcher detects when another program touches a file; the engine reloads and recomputes.

### Roots in OKF

Each root is a concept in [OKF 0.3](https://github.com/open-knowledge-format/open-knowledge-format/blob/main/SPEC.md): a Markdown file with a YAML header and a mandatory `type`. The whole work is an OKF package.

- **Types of the Long-form narrative Kit:** Character, Place, Object, Relationship, Secret, Event and Reference.
- **Links:** ordinary Markdown links between roots. OKF does not count `[[wikilinks]]` as links.
- **Vivarium's own fields,** with the `x-vivarium-` prefix: aliases, former names, a relationship's label, and who knows a secret and since which branch.
- **Firm, draft and deprecated:** OKF's `status` field (`stable`, `draft`, `deprecated`). A root that is renamed or replaced during the migration becomes `deprecated` and points to the new one with `superseded_by`.
- **Who wrote it and who confirmed it:** OKF's `generated` and `verified` fields. What the AI proposes and the author accepts is marked as verified by them.
- **Where each fact comes from:** `sources` and footnotes pointing to the branch where it happens. If that branch is a draft, so is the fact.

### The index and the graph, without AI

- **What it reads:** the headers and links of the roots, and the text of the branches.
- **What it builds:** nodes (roots and branches), declared edges (links and fields) and appearance edges (mentions). It stores them in an SQLite database inside `.vivarium/`, outside git and regenerable.
- **Mentions:** exact, whole-word search for the name and the aliases, with the branch and the paragraph of each occurrence. It is recomputed per paragraph while the author writes, so the underline is immediate. Dismissed mentions are remembered.
- **Who knows what:** each Secret says who knows it and since which branch. With the order of the branches, the engine answers "what does Theo know in chapter 4".
- **Metrics:** they are queries to the index. They need no AI and do not leave the computer.

### The AI: Claude Code and Codex with Vivarium's tools

- **Claude:** the engine launches the official Claude Code program, unmodified, in non-interactive mode and with the session the author opened through Anthropic's flow. Vivarium never reads, copies or stores Claude credentials.
- **Codex:** "Sign in with ChatGPT" with permission to use the plan, through its official route for open-source apps that run locally. It is in a limited trial.
- **Vivarium's tools:** a local MCP server that the engine offers to both models. It is used to read a branch's context, query the graph and propose: a change to a root or a plan, a comment, a draft, an alias or a voice change.
- **Nothing is written without the author.** The agents can read the work's files but not write them. Every change arrives as a proposal and is applied when it is accepted.
- **Just-enough context:** instead of rereading the whole bible, the agent receives the roots that appear in the branch and their neighbors in the graph. If it needs more, it asks for it through the tools.
- **Layered judgment:** the Kit brings the craft and the copy-editing, the author brings their voice and each work its tone. If they clash, tone wins, then voice and finally craft. Copy-editing goes last.
- **Each task, its model:** chat, draft, review, consistency, close and migration. By default everything goes to Claude except consistency, which goes to Codex if it is connected.

### Comments

- They are stored outside the prose, one file per branch, in `.vivarium/leaves/`.
- Each one is anchored by the exact quote plus a few words before and after it. If the quote is no longer there, the comment becomes detached. The anchoring research is in earlier research notes, not in this repository.
- They keep their message thread and their status: open, accepted, or rejected with a reason.

### Decision log and voice

- **Log:** `.vivarium/decisions.jsonl` records, never deleting anything, every acceptance, every rejection with its reason, every draft and every rewrite. For each fragment it says whether the author wrote it, whether the AI proposed it and they accepted it, or whether the AI drafted it and they rewrote it. It never leaves the computer.
- **Voice:** lives in the author space, with the current voice and the ideal voice per kind of writing and a dated log. When a cycle is closed, the agent compares what the author wrote and accepted with the two voices and proposes changes, quoting passages. With "Polish my voice" off, it proposes nothing toward the ideal voice.

### Spelling, norm, craft, listening, dictation and health

- **Spelling:** local and without AI. It uses a Spanish dictionary, the names and aliases of the roots, and the custom dictionary.
- **Dictation:** Parakeet, running locally, in its multilingual version, which understands Spanish. It writes into the active field. The audio is neither stored nor sent off the computer.
- **Health:** AI-free checks on opening and in the background. It checks that the work has its structure, that every root has valid YAML and a `type`, that links resolve and that there are no repeated aliases. Also that Claude Code responds with an open session, that Codex's permission is still valid, that the dictation model is downloaded and that the index is up to date.
- **Norm and craft:** the norm rules and the craft metrics are deterministic. The engine computes them per part while the author writes, and they do not leave the computer.
- **Listen:** uses the macOS system voices. Reading goes through neither the AI nor the network.

## On-disk format

Everything the author creates is Markdown files readable without Vivarium; only `.vivarium/` stores app-specific things. The work stays in its usual folder (`author-space/tidewater/`) and the migration reorganizes its interior.

### Author space

```text
author-space/                     author space
├── AGENTS.md                     kept for other tools
├── voice/                        OKF package for the voice
│   ├── index.md
│   ├── current/narrative.md
│   ├── ideal/narrative.md
│   └── log.md                    dated change log
├── practice/
│   ├── narrative-guide.md
│   └── practice-log.md
├── skills/                       the author's own craft and copy-editing skills, if any
├── tidewater/                    one work: "Tidewater"
├── social/  brand/               outside Vivarium, not touched
└── .vivarium/space.json          settings: models per task, dictation, voice
```

### A work

```text
tidewater/
├── index.md                      okf_version "0.3", title, kit and form
├── zeed.md                       type: Zeed
├── tone.md                       type: Tone
├── outline.md                    type: Outline
├── where-we-are.md               type: State
├── roots/
│   ├── characters/nora-vance.md
│   ├── relationships/nora-iris.md
│   ├── secrets/old-messages.md
│   └── places/ objects/ events/ references/
├── branches/
│   └── ep3-harvest-festival/
│       ├── episode.md            type: Episode, with the episode plan
│       ├── eve-ruby.md           type: Part
│       └── ch-05-iris/
│           ├── chapter.md        type: Chapter, with its guide
│           ├── part-1.md         type: Part, published
│           └── part-2.md         type: Part, draft
├── archive/                      pre-migration originals, deprecated
└── .vivarium/                    outside the OKF package
    ├── index.sqlite              regenerable, outside git
    ├── leaves/                   comments, one file per branch
    ├── conversations/            the work's chats
    └── decisions.jsonl           decision log
```

`index.md` and `log.md` are reserved names in OKF; that is why the episode and the chapter go in `episode.md` and `chapter.md`.

### Example: a character

```markdown
---
type: Character
title: Nora Vance
x-vivarium-alias: [Nora]
x-vivarium-former-names: []
status: stable
generated: { by: "human:author", at: "2026-12-08" }
---

# Nora Vance

Relationships: [Iris](../relationships/nora-iris.md) · [Margot](../relationships/nora-margot.md)
```

### Example: a relationship

```markdown
---
type: Relationship
title: Nora and Iris
x-vivarium-between:
  - ../characters/nora-vance.md
  - ../characters/iris-calloway.md
x-vivarium-label: they look for each other in the dark
sources:
  - id: p3-1
    resource: ../../branches/ep2-winter-concert/ch-03-iris/part-1.md
---

## In what is published

- Nora sees the old messages on Iris's screen.[^p3-1]

## What each of them knows
## How they treat each other
## What is coming
```

### Example: a secret

```markdown
---
type: Secret
title: Iris keeps Nora's old messages
x-vivarium-known-by:
  - who: ../characters/iris-calloway.md
    since: always
  - who: ../characters/nora-vance.md
    since: ../../branches/ep2-winter-concert/ch-03-iris/part-1.md
---
```

### Example: a part

```markdown
---
type: Part
title: "5 · Harvest Festival · Iris: Part 2"
status: draft
x-vivarium-published: null
---

Prose only: no links, no tool markup and no comments inside.
```

A published part has `status: stable` and the date in `x-vivarium-published`.

## How the interface connects to the engine

The interface does not read files or talk to the models: it asks the engine for things and listens to its notifications. This tells the design what data each screen has and what can change while it is being looked at.

| Screen | Asks the engine for | The engine notifies it of |
| --- | --- | --- |
| P1 Connections | Status of Claude Code, Codex and the dictation model; sign in; download the model | Connection changed, download progress |
| P2 Library | Author space, list of trees with their "Where we are" and their next planned delivery | Work changed outside Vivarium |
| P3 New tree | The Kit's templates; create the tree | Zeed and proposed roots while the conversation goes on |
| P4 Bring in a tree | Folder inventory, plan, proposals per group; apply | Progress per step, conflicts, final report |
| P5 Workspace | Tree of branches and roots, branch text, mentions and spelling errors in the visible text; add, group and reorder; set the planned date | Mentions and spelling errors recomputed per paragraph, save done, external changes, AI status |
| P6 Root | Fields, body, mentions per chapter, links, history | New proposal on this root |
| P7 Chat | Conversations; send a message with the branch and the selection | What the AI is reading, answer text as it arrives, proposal cards, usage limit |
| P8 Comments | Launch a review with its lenses; accept, reject, reply | Each comment as it is created, detached comments |
| P9 Draft | Request a draft or another version; accept or discard | Text as it arrives, the draft note |
| P10 Check | AI-free checks (spelling, norm and craft of the part) and launching consistency and copy-editing | Results of each phase, summary per label |
| P11 Close | Grouped proposals; apply the accepted ones | Named version saved |
| P12 Maps | Graph nodes and edges, whole or for one chapter; what each one knows at that branch | Graph recomputed |
| P13 Metrics | Counts, absences, objects that have not come back, co-occurrences; craft per part | Counts updated while writing |
| P14 Voice | Current and ideal voice, distance, log | Voice proposals from the close |
| P15 Health and settings | List of checks and their fix; read and change settings | Health changed |

Two rules for the design. Nothing the AI does blocks the editor: writing remains possible while it reviews or drafts. And anything that comes from the engine may take time, so every area with data needs its loading state.

## Kimen: what to use and what is missing

Kimen covers the controls and surfaces of v1, but not the editor, the tree, resizable panels, popup menus or the map. The inventory comes from `packages/elements/llms.txt` in the Kimen repository, with 29 components as of December 8, 2026. Before using a component, read its contract (`kimen.dev/llms/<tag>.md`) and respect its "when not to use it".

| Vivarium need | Kimen component |
| --- | --- |
| Actions (Accept, Reject, Review, Connect) | `ki-button`; `ki-icon-button` for icon-only ones, such as the microphone |
| Connection, work, proposal and comment cards | `ki-card` |
| A comment's label, a part's status, a tree's Kit | `ki-badge` |
| Health and connection dot | `ki-status` |
| Notices that stay (usage limit, dropped connection, conflict) | `ki-alert` |
| Confirm publishing, choose a version after an external change | `ki-dialog` |
| Branches and Roots, Chat and Comments, Current and ideal voice | `ki-tabs`, `ki-tab`, `ki-tab-panel` |
| A root's fields, search box, chat box | `ki-input`, `ki-textarea` |
| Model per task, root type, form of the work | `ki-select`, `ki-option` |
| Polish my voice and other toggles | `ki-switch` |
| Lenses of a review | `ki-checkbox` |
| Dictation model download, migration, AI working | `ki-progress` |
| A root's mentions, voice log, migration report, health | `ki-list`, `ki-list-item` |
| Scrolling panels | `ki-scroller` |
| Icon hints and the "?" on each term | `ki-tooltip` |

**What is built inside Vivarium and moves to Kimen if it turns out generic**

- The text editor. TipTap on ProseMirror, as decided in August, with its own layers for mentions, spelling errors, comments and draft blocks. Styled with the `--ki-*` tokens.
- The tree of branches and roots, collapsible and keyboard-operable.
- The three-column layout with panels that collapse and change width.
- Menus and popovers: the bar that appears on text selection and the root preview when hovering over a mention. The current list has no `ki-menu` or `ki-popover`.
- Transient notices ("Proposal applied"). The `ki-alert` contract mentions a future `ki-toast` that does not exist yet.
- The change view of a proposal: what is removed and what is added.
- The chat thread, with text that arrives little by little.
- The map, drawn separately and colored with the tokens.
- The Listen player, floating over the editor.
- The rhythm and dialogue-ratio bars of the craft metrics.
- The dark theme: `.vv-dark` re-assigns Vivarium's tokens and, with `data-ki-theme`, Kimen re-derives its own on that element.

## Decisions and risks

The product owner took the decisions in this table on December 8, 2026. The open ones carry a proposal that holds as long as nothing else is decided.

| Topic | Decision |
| --- | --- |
| v1 bar | Keep writing *Tidewater* inside Vivarium, without Claude Docs or Claude Code |
| Way of building | The complete cycle, thin, from day one; then each piece is polished |
| Code | New repository; an earlier private prototype, not in this repository, stays as a reference |
| Technology | Tauri, engine in Rust, interface with Kimen, TipTap editor |
| Roots | OKF 0.3, one note per thing, Markdown links |
| Graph | Computed without AI; the AI proposes changes and does not build the graph |
| AI | Claude through Claude Code; Codex with "Sign in with ChatGPT" |
| Writing | Collaborative: the AI comments and writes drafts; the prose only changes if the author accepts |
| Conversation | A chat that proposes changes to roots and plans, and comments in the text |
| Voice | What the author accepts as their own; current and ideal voice; polishing it is optional |
| Without AI | Spelling and project health |
| Mentions | Subtle underline, link to the root and consistency metrics |
| Dictation | Parakeet, local |
| Maps | General and per chapter in v1 |
| Out | Accounts, publishing from the app, social media and brand |
| Names in the interface | Botanical, in Spanish, with a "?" that defines each term: Semilla, Raíz, Árbol, Rama and Especie (formerly Kit). Hoja and Bosque are not used in v1 |
| Additions from the research | Listen, norm rules without AI, craft metrics per part (in Metrics and in Check), reading time and planned date without notices |
| Navigator | "+" to add and group, and reordering by dragging, in Branches and in Roots |
| Appearance | Light, dark or system, with the same tokens |

**Decided while reviewing the document, unless the product owner says otherwise:**

- **Git:** a single repository for the whole author space, created by Vivarium with permission, because the author's folder is not one yet.
- **Migration:** tailored to the author's current folder format; the general importer is out of v1.
- **Versions:** consulted and restored per branch, in the Versions tab. Rolling back the whole work only exists to undo a migration.
- **Text formatting:** bold and italic. No underline and no links inside the prose.

**Open, with a proposal**

- **Open source.** The official route for using the ChatGPT plan is documented for open-source apps that run locally. Decided on December 8: Vivarium will be open source, so Codex enters v1 through that route. The license is still to be chosen.
- **Kit skills.** Proposal: the Long-form narrative Kit brings generic craft and copy-editing, and the author's own craft and Spanish style-correction skills take precedence when they exist.
- **Branch shape.** Proposal: the part is a file and the chapter a folder, because the part is what gets published. The alternative is one file per chapter with the parts as sections.
- **Creating a work.** The product owner's phrase "which section it is" («qué sección es») was interpreted as the form of the work (novel in chapters or serial in installments). Still to be confirmed.
- **Kimen gaps.** Decided on December 8: the tree, the menus, the transient notices and the panels are built inside Vivarium with Kimen's tokens, and those that turn out generic move to Kimen later.
- **Order, groups and date on disk.** Proposal: a group of roots is a subfolder of its type (`roots/characters/high-school/`). The order set by dragging goes in `x-vivarium-order` in each file, without renaming it. The planned date goes in the part's `x-vivarium-planned`.

**Risks**

- **Codex access.** Use of the ChatGPT plan is in a limited trial, and it is not known whether an open-source app needs approval.
- **Anthropic's terms.** The Claude Code route is the one allowed today; if that changes, it will be necessary to move to an API key.
- **Comments that survive editing.** It is the hardest technical piece. A detached comment is preferable to a misplaced one.
- **The editor regenerates the Markdown.** If the formatter is not stable, the versions fill up with noise.
- **The migration.** The AI may extract a fact from the bible wrongly; that is why it is reviewed by groups before applying.
- **Dictation in Spanish.** Parakeet's quality has to be measured with the author's own voice.
- **Size.** Fifteen screens, 58 scenarios and five additions from the research. To keep v1 from growing, each piece starts in its minimal version.

## Sources

- [OKF 0.3 specification](https://github.com/open-knowledge-format/open-knowledge-format/blob/main/SPEC.md). Google's previous repository became obsolete on November 18, 2026.
- [Claude Code: legal and compliance](https://code.claude.com/docs/en/legal-and-compliance), on using the subscription from other apps.
- [Hermes providers](https://hermesagent.com/docs/integrations/providers) and [its Claude subscription plugin](https://hermesagent.com/marketplace/claude-subscription-directsdk), as a reference for how to use Claude Code underneath.
- [Sign in with ChatGPT: using the plan in open-source apps](https://developers.openai.com/siwc/token-sharing-open-source).
- [Kimen: component index](https://kimen.dev/llms.txt).
- Earlier research notes, not in this repository: the full vision; why Vivarium builds its own index; comment anchoring; and the author's current writing process.
- The sector research (private), "Vivarium · Sector research and what to add": where the five additions come from and what is left for v1.x.
- The design canvas (private), "Vivarium · v1 macOS": the canvas with the design, in light and dark.

To build, the agent needs to read the author's folder (or a copy) and the cited earlier research notes, which are not in this repository. The scenarios are the acceptance criteria for v1.

## Glossary of Spanish UI labels

The v1 interface ships in Spanish. This table maps the Spanish labels that appear in this spec to the English used above. The botanical terms are in the Vocabulary table.

| Spanish UI label | English used in this spec |
| --- | --- |
| Cómo hablamos aquí | How we talk here |
| a través de Claude Code / con tu cuenta de ChatGPT | through Claude Code / with your ChatGPT account |
| Conectar / Conectada | Connect / Connected |
| Continuar / Seguir sin IA | Continue / Continue without AI |
| Biblioteca | Library |
| Abrir árbol / Nuevo árbol / Traer un árbol existente | Open tree / New tree / Bring in an existing tree |
| Crear el árbol | Create the tree |
| Aún no hay árboles | No trees yet |
| más adelante | later |
| Narrativa larga / Poesía / Cuento / Escritura técnica | Long-form narrative / Poetry / Short story / Technical writing (Kits) |
| novela por capítulos / serie por entregas | novel in chapters / serial in installments (forms) |
| Tu voz / Voz actual / Voz ideal | Your voice / Current voice / Ideal voice |
| Pulir mi voz | Polish my voice |
| Guía de práctica / Bitácora de práctica | Practice guide / Practice log |
| Ajustes | Settings |
| Tono | Tone |
| Escaleta | Outline (scene-by-scene step outline) |
| Dónde estamos | Where we are |
| Plan del episodio | Episode plan |
| Quién sabe qué | Who knows what |
| Ramas / Raíces | Branches / Roots (navigator tabs) |
| Personajes / Instituto | Characters / High school (example root group) |
| Comentar / Preguntar a la IA / Escuchar | Comment / Ask the AI / Listen |
| Marcar como «esto es» | Mark as "this is it" |
| «esto es» | "this is it" |
| «esta no es» | "not this one" (dismisses a false mention) |
| «arréglalo» | "fix it" |
| Chat / Comentarios / Versiones | Chat / Comments / Versions |
| Recuperar | Restore |
| Mapa / Métricas | Map / Metrics |
| Revisar / Borrador | Review / Draft |
| Comprobar antes de publicar | Check before publishing |
| Marcar como publicada | Mark as published |
| Cerrar ciclo / Terminar | Close cycle / Finish |
| Ciclo cerrado: capítulo 5, parte II | Cycle closed: chapter 5, part II |
| Prevista: vie 12 dic | Planned: Fri 12 Dec |
| Leyendo: … | Reading: … |
| Aceptar / Rechazar / Editar / Responder | Accept / Reject / Edit / Reply |
| Ir a la raíz | Go to root |
| Pedir otra versión / Descartar | Ask for another version / Discard |
| norma, oficio, voz, tono, continuidad, gusto | norm, craft, voice, tone, continuity, taste (comment labels and review lenses) |
| error / estilo | error / style (reasons for rejecting a comment) |
| abiertos / resueltos / sueltos | open / resolved / detached (comment filters and section) |
| Oficio de esta parte | Craft of this part |
| Arreglar los 3 | Fix all 3 |
| Copiar el texto para publicar | Copy text for publishing |
| Parte (II) copiada · unos 7 min de lectura | Part (II) copied · about 7 min read |
| Propuesta aplicada | Proposal applied |
| Plantados que no han vuelto | Planted and not returned |
| Raíces / Oficio (Metrics views) | Roots / Craft |
| menciones por nombre y alias | mentions by name and alias |
| Claro / Oscuro / Como el sistema | Light / Dark / System |
