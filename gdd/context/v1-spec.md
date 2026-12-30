---
source: Private product specification by the product owner ("Vivarium · v1"), translated to English and de-identified for this repository
date: 2026-12-08
---

# Vivarium · First version

2026-12-08 · Product owner

## What Vivarium is and what v1 has to achieve

Vivarium is an application for Mac, iPhone and iPad for writing alongside an AI editorial team, with the works stored as Markdown on the writer's own computer. v1 is done when the author can keep writing their serialized novel *Tidewater* inside Vivarium, with everything they use today, without going back to Claude Docs or Claude Code.

This document is the brief for the agent that designs the interface with Kimen. It describes what is seen, what has to happen in each case and how the engine works underneath, so that the design fits what the engine can do. The design is already done: the Design section points to the canvas.

**Who v1 is for.** One person: the author, who writes serialized fiction in Spanish under a pen name. The application does not assume that fiction is being written: it serves any text (P28). There are no Vivarium accounts and no several people working at the same time. The same person can follow their work on several devices, with the copy in the cloud (P25).

**What it does.**

- A minimalist text editor, which is the center of the application.
- The roots of the work (characters, places and secrets in a novel; concepts and sources in a guide) as linked notes that form a graph.
- An AI that converses in a chat, comments inside the text and writes drafts when asked to.
- An author voice that learns from what the author accepts as their own.
- Checks without AI: spelling and project health.

**Non-negotiable principles.**

1. The author's text is never overwritten. The AI proposes; the prose only changes when the author accepts a proposal or says "fix it".
2. Every piece of data has a single source. A fact lives in one file; everything else links to it or computes it.
3. Everything belongs to the author: Markdown in their folder, git underneath, and nothing that ties them to Vivarium.
4. Calm comes first: no word counters, no streaks, no notices that put on pressure.
5. Whatever needs no judgment is not done by a model. The graph, mentions, spelling and project health are deterministic.
6. One writes, another reviews. With two models connected, the task that drafts and the task that reviews consistency use different models.
7. The application does not know what is being written. What belongs to each kind of work (names, questions, templates, what comes out on publishing, what the AI reads) lives in its species, as data. Where the species says nothing, words that serve any work are used.

The full vision, with market and business, is in earlier research notes, not in this repository; only v1 is covered here.

## Vocabulary

Vivarium speaks in botanical language, the same that Zeeds, the future reading network, will use. The interface uses the Spanish names; code and files use the internal names. In the interface, each term carries a "?" icon with its definition and sits next to a concrete word («Ramas · Episodios, capítulos y partes», «Raíces · Fuente de la verdad»), which the species gives. The welcome screen introduces Árbol, Semilla, Rama, Raíz and Especie in "How we talk here". Verbs stay plain: write, review, publish. In v1, Hoja (leaf) and Bosque (forest) are not used: on screen the app says «comentario» (comment) and «donde publiques», without naming any platform.

| In the app (UI, Spanish) | Internal name | What it is | In *Tidewater* |
| --- | --- | --- | --- |
| Semilla | Zeed | The idea the work grows from: what it is about, who it is for and what it wants to achieve. The species gives the exact questions | The starting point and the problem of season 2 |
| Raíz | Root | Everything that gives context and acts as the source of truth: a character, a place, a secret, the source of an essay or whatever each person invents | Nora's profile, the Nora and Iris relationship, the secret of the old messages |
| Plantilla | Template | What is proposed when a root is created: its properties and its group in the lateral. It can be changed or invented | Character, Place, Secret |
| Propiedad | Property | A named piece of data in a root. What it holds decides what it connects with, and it can say from which part it holds | Theo's boat, grey since 8 (III) |
| Árbol | Tree | The whole work: a folder inside the author space | The serialized novel itself |
| Rama | Branch | A piece of text, which can contain others | Episode 3, chapter 5, part (I) |
| Especie | Species (kit) | The kind of writing and everything that changes with it: the levels and their names, the questions of the Zeed, the templates, what comes out on publishing, what the AI reads, the metrics and the skills. They are data, not code (P28) | Long-form narrative |
| Nivel | Level | Each step of the branches, up to three named, with the name the species or the author gives it. The last one is the one that holds the text | Episode, chapter and part |
| Material | Material | What is consulted to write and is not published: interviews, transcripts, documents, pages and images. Each tree calls it as it wants (P18) | It is called Canon: the transcripts of the series |
| Quien lee | Reader | Whoever will read the work, with what they already know at each point. Always present in Discoveries and not a root (P22) | Knows about the old messages since 2 (I) |
| Vistas | Views | The pages of the Tree that join branches and roots. They come out by themselves when they have something to show and fold into one line | Timeline, Discoveries, Canon and Calendar |
| Descubrimientos | Discoveries | Who finds out what, and at which moment (P22) | Theo finds out about the old messages in 10 (I) |
| Calendario | Calendar | When each part comes out, in works that come out in installments (P16) | 8 (III), on Tuesday, December 15 |
| Espacio de autoría | Author space | What belongs to the author and not to a work: their voice, their practice guide and their works | The author's folder |
| Voz actual | Voice (current) | How the author writes today, drawn from what they write and what they accept as their own | The author's voice skill |
| Voz ideal | Voice (ideal) | How they want to sound as an author and how they want each work to sound | What the author declares and the passages they mark as "this is it" |
| Mención | Mention | Every time the name or an alias of a root appears in the prose | "Nora" in chapter 5 |
| Ciclo | Cycle | One full pass over a branch: resume, prepare, write, review, publish and close | Writing and publishing part (II) of chapter 5 |
| Propuesta | Proposal | A change the AI suggests to a root, a plan or the voice, which the author accepts or rejects | Adding Theo to "Who knows" in the secret about the plan |
| Firme y borrador | Firm, draft | A fact is firm if it comes from a published text or, in works that come out all together, from an approved one. Otherwise it is a draft | What happens in the car, as long as part (II) is not published |

## v1 scope

v1 covers the complete cycle of one part of the novel, end to end, with the minimum in each piece. It runs on macOS, iPhone and iPad, with the interface in Spanish.

**In v1**

- Connecting the subscriptions: Claude, through Claude Code, and Codex, through its own program, with the ChatGPT account.
- Opening the author space that already exists and migrating *Tidewater* to Vivarium's format without losing anything.
- Creating a new tree by conversing, with the Long-form narrative species or with Libre («Free»), which serves any text and lets the author give the names. «Poemario» (a collection of poems) and «Texto breve» (a short text) are ready too.
- An editor with underlined mentions, spelling, comments and versions.
- Roots in OKF format, editable by hand and from the chat.
- A graph computed without AI: mentions, relationships, who knows each thing, and consistency metrics.
- Two maps: the general one and the chapter one.
- A chat with the AI that reads the whole work and proposes changes to roots and plans.
- Review: comments with a label and a rationale, which are accepted, rejected or discussed.
- AI drafts with a note on top.
- A single Review: what needs no AI, right away, and three readings with AI, which in Long-form narrative are Story, Writing and Correction.
- The cycle close: proposals for the roots, "Where we are", the voice and the practice log.
- Marking a part as published.
- The current voice and the ideal voice. Polishing the voice is optional and is turned on in settings.
- Local voice dictation.
- Project health.
- Choosing which model does each task.
- Adding, grouping and reordering branches and roots from the navigator, by dragging or with the keyboard.
- Listening to a part or a selection with the macOS voices, without AI.
- Norm rules without AI (Spanish orthotypography): the dialogue dash (raya, —), quotation marks, opening marks (¿ ¡), ellipses (…) and spacing.
- Craft metrics per part: sentence rhythm, dialogue ratio and repetitions, with no score.
- Reading time for each part and a planned delivery date, with no notices.
- Light, dark or system appearance.
- The Notebook (decisions, revisions and notes), the Calendar, the Timeline and the material.
- The same application on iPhone and iPad, with all the screens: tabs and sheets on the iPhone, lateral and panel on the iPad. The whole work lives on each device and dictation is the system's.
- A "/" menu with 38 blocks, from the heading to the verse and the chart, kept as Markdown.
- Adding text or a block to a root that exists, or creating a new one, without leaving the part.
- Views that are touched: each one explains what it is for, shows the detail without leaving it and is edited in place where that applies.
- Loading states on all screens and buttons that wait, finish or fail in view.
- Talking to the AI from focus mode, without leaving it.
- States of the trees, sorting, archive and deletion in the Library.
- A notice of changes made outside Vivarium and a right-click menu on the text.
- The chat in the whole window.
- Approving a part, with an optional second reading by another model.
- Searching the whole work, without AI.
- Notes in the Notebook, with the conversations of the chat that were kept.
- An optional header image on each part, and saving the part as HTML and PDF.
- The copy in the cloud: the work safe outside the Mac and up to date on the iPhone, the iPad and other Macs.
- Roots for any work: a base model, templates that are changed or invented, and properties that can say from which part they hold.
- The species as data, with the tree's settings to change its names, its levels and what comes out on publishing, at any time.
- Publishing the whole work, when it comes out all together: what comes out and with what, as HTML and PDF.
- Material of any kind (interviews, documents, pages and images), quoted with its source.
- What the reader knows, and a Timeline with days, months, years and eras.

**Out of v1**

- Publishing directly from Vivarium. The author copies the text from the editor and publishes by hand.
- The author's social media and brand (`redes/`, `marca/`). They stay in their folder and Vivarium does not touch them.
- The Script and Technical writing species. Until they arrive, those texts are written in Libre.
- Vivarium accounts, a server of its own, collaboration between people and web.
- Model fine-tuning, and sending data anywhere other than the AI or the copy the author connects.
- Maps by template, drawing the evolution of a relationship chapter by chapter (its changes are kept and read in "How it changes") and the map as a living garden.
- For v1.x, according to the sector research: visible authorship. Open threads, point of view and presence came in with v1.
- Never: streaks, daily goals, achievements or comparisons with other authors.

## Screen map and journey

The author connects the AI and chooses a work only once; from then on everything happens in the workspace, in six-step cycles for each part.

> Diagram not included in this copy: "v1 journey: 4 entry screens and the 6 steps of the cycle". The steps are resume («Where we are»), prepare, write, review, publish and close the cycle.

Publishing ends outside Vivarium: the author publishes where they usually do and comes back to mark the part as published, which opens the cycle close. In a work that comes out all together, each text is approved and closed, and publishing is a single step at the end (P27). Chat, roots, maps, metrics, voice and health open at any step without leaving the work.

## Navigation

Every thing has a fixed place. The lateral never goes away, with the Tree fixed at its top and three tabs below it, and the bar at the top carries Map, Metrics and the actions of what is open. The first version was decided on 13 December 2026, the next one on the 24th, and on the 27th the views moved to the Tree.

- **Bar:** back and forward, where you are (tree, section and item), Map and Metrics always in view, and the actions of what is open, all with text. Review, Draft and Mark as published only come out with a draft part open; if the work comes out all together, the place of Mark as published belongs to Approve, with the name of the level («Aprobar el tema»). There is no "More views" menu.
- **Lateral:** at the top, Search (P24) and the Tree, always fixed: Zeed, Tone, the order of the work (Outline in Long-form narrative, «Índice» in Libre), Where we are and one line, «Vistas». Below it, three tabs. When it scrolls, the Tree, the tabs and the header of the current group stay at the top.
  - **Branches,** to write: the levels of the species.
  - **Roots,** what is true in the work: the roots by template, with a search box. Only the groups that have any come out.
  - **Notebook,** the memory of the work: Decisions, Revisions and Notes.
- **Views:** in the Tree, under Where we are. They are the pages that join branches and roots: Timeline («Cuándo pasa cada cosa»), Discoveries («Quién se entera de qué, y en qué momento»), Material (Canon in *Tidewater*) and Calendar («Cuándo sale cada parte»). They start folded into one line that says how many there are. A click opens them right there, without changing what is in the centre, and each work remembers how they were left. The one being looked at is never hidden, even if the others are folded. Each comes out only if it has something to show; with none, the line does not come out either.
- **Centre:** what is opened from the lateral or the bar, be it a part, a root, a view or a page of the Notebook.
- **Panel:** Chat and Comments. Review, Versions and the detail of the map take it for a while, and then it returns.
- **Status bar:** saving, copy in the cloud, AI and dictation. It only shows notices that ask for something.
- **The author space:** at the foot of the lateral, a menu named after it, with Library, Your voice, Practice guide, Copy in the cloud and Settings, which belong to the author space and not to the work.

| What | Before | Now |
| --- | --- | --- |
| Map and Metrics | Buttons in the bar that made the lateral go away | In the bar, always, with the lateral in view |
| Timeline, Canon and Calendar | Icons without text in the bar | Tree › Views |
| Zeed, Tone and Outline | At the top of the lateral, as a "Branch" | In the Tree, fixed at the top of the lateral |
| Where we are | A document, a card over the text and a paragraph in the library | In the Tree; a card on returning and two lines in the library |
| Discoveries | A section of the Notebook | Tree › Views, computed from «Quién lo sabe» in each root |
| Prepare | A card over the text and a tab of the panel | Only the card, folded into one line |
| Versions | A tab of the panel | ⋯ › Versions, in the panel |
| Review and Check | Two buttons that overlapped | A single Review, in the panel, with the part in view |
| Your voice, Practice guide and Settings | At the foot of the lateral, on loose pages | The author space's menu |
| Copy in the cloud | Did not exist | The author space's menu, and its state at the bottom, beside «Guardado» |

## Interaction and waits

Every visual view (maps, calendars, charts and documents in View) is used with the same gestures, and everything that takes time behaves the same way.

### Six gestures

- **Hover, to understand:** after 200 ms a card comes out with the name, the summary and the fact in words. It does not cover what is being looked at. With the keyboard it comes out on arriving with the arrows.
- **One click, to see more:** the detail opens on the right and the view stays as it was. A click never leads to another screen. In the Outline the detail is the parts of the episode, and it opens below.
- **"Open", to go:** only what says "Open" or "Go to", a double click and ⌘↵ navigate. ⌘[ returns to the view with the same thing selected.
- **Drag, to move:** only where the order or the date means something. Always with Undo, and with another way of doing the same without dragging.
- **Write in place:** press the text and write there. ↵ ends and Esc leaves it as it was. What is calculated from the text is not edited, and the panel says so.
- **How it is read:** each view explains it the first time, in a line or in the panel. Where it is a line, "Got it" puts it away and the "?" brings it back.

The iPhone and the iPad have no hover: a tap opens the same explanation in a sheet (iPhone) or in the panel (iPad).

| View | What it is for | On hover | With a click | How it is edited |
| --- | --- | --- | --- | --- |
| Where we are | What today asks for and what is left | Each day, what came out; each pending thing, where it is | The day or the pending thing | The note for tomorrow, in place; the rest comes from the work |
| Zeed | What the work is about | Each decision, when it was taken | The decision, with its history | Press the text and write; the AI proposes, it does not change |
| Tone | How it sounds, with examples | On a dial, a sentence of your own at that point | The trait, with more examples | Drag the dial or use the arrows; it shows an example before applying |
| Practice guide | What is being trained | On each square, the part and whether it came off | The sentence where it shows | What is practised is changed; the squares are not touched |
| Map | Who has to do with whom | On a line, its label and in which part it changed | The root or the connection | Drag to arrange; pulling from one root to another joins them |
| Timeline | When each thing happens: days, months, years or eras | On a fact, who is there and in which part | The fact, with its parts | Drag to another day; it warns if it clashes with what is published |
| Discoveries | Who finds out what, and when | On a circle of the Journey, who it is and in which part they find out | Where to place it, what they believe until then and the clues | Choose the part or drag |
| Metrics | Who appears and how it sounds | On a part, its summary and who appears | The journey or the sentences | Not edited; a question can be set aside |
| Calendar | What comes out and when | What the part is about and where it stands | The detail | Drag or press "Change" |
| Outline | In what order it happens | On an episode, a chapter or a thread, what happens | The parts of the episode | Press a summary; on the Board, drag |

### Waits

| If it takes | What is seen |
| --- | --- |
| Less than 200 ms | Nothing |
| Up to 1 second | The button goes off and spins |
| From 1 to 10 seconds | A gap with the shape of what is coming |
| More than 10 seconds | What it is doing, how long it has been and how to stop it |

- **A button that waits** is disabled when pressed, spins without changing its width, says it has finished ("Copied") and goes back to rest after two seconds. It cannot be pressed twice.
- **If it fails,** the reason comes out beside the button, and the same button becomes "Try again".
- **Gaps while loading:** only the content waits; the lateral and the bar are already there. The gap breathes slowly (2.4 seconds), with no shine running across it. When the content arrives nothing jumps, and if only one fact changes, only that fact waits.
- **The AI:** Vivarium's mark breathes and a line says what it is reading. The answer replaces the gap line by line. It can always be stopped.
- **A long wait** shows a real count ("12 of 41 parts"), never an invented percentage. If the author changes view, it goes on in the status bar.
- **Saving:** "Saving…" comes out in the status bar only after a second.
- **No answer:** after 30 seconds it says so and offers to go on waiting or to stop. Nothing spins for ever.
- **Reduce motion:** with that setting of the system, the gaps stay still.

## Screen by screen

v1 has twenty-eight screens or panels, and the workspace of a work (P5) is where almost all the time is spent. Each entry says what it is for, what is seen, what can be done and which states need to be designed. The identifiers (P1, P2…) are the ones the scenarios use.

### P1 · Welcome and connections

- **Purpose:** connect the AI the first time and whenever a connection fails.
- **What is seen:** one card per service. Claude, with the note "through Claude Code". Codex, with the note "with your ChatGPT account". Each card shows its state: not connected, connecting, connected (with the account) or error.
- **Welcome:** before the connections, a screen with three promises (the AI proposes, Markdown in your folder, no counters or streaks) and the vocabulary in "How we talk here". The Mac uses the same words as the iPhone, with the motto «Donde crece lo que escribes».
- **Actions:** Connect opens each service's official sign-in in the browser. Vivarium never asks for or shows passwords or keys of the AI. If Claude Code is missing, the card explains it and offers to install it.
- **Dictation:** a third card downloads the local dictation model and states its size before downloading.
- **Exit:** Continue, with at least one AI connected. As a secondary action, Continue without AI: the editor, the roots and the graph work the same.
- **States:** service down, session expired, Claude Code out of date, download interrupted.

### P2 · Library

- **Purpose:** choose which work to work on.
- **What is seen:** the name of the author space (the author's pen name) and one card per tree with its title, its state, its species, the first line of "Where we are" and the next planned delivery, if there is one.
- **Actions:** Open tree, New tree, Import tree, Your voice, Practice guide and Settings.
- **The ⋯ menu of a card:** Open (↵), Rename, Tree settings… (P28), Publish the work… (P27), Show in the Finder, Archive and Delete…. It is the same as the one of the right click.
- **State of a tree:** Idea (loose notes), In progress, In revision (the text is whole and is being polished), On hold (left on purpose) or Finished. It is changed from the card itself and can be undone. The author always sets it: a new tree is born as an Idea and, when its first part is written, a line proposes moving it to In progress. The states are told apart by the shape of their symbol, not by its colour.
- **Sorting:** by last use, by state or by name. By state the trees come out in groups: In progress, In revision, Idea, On hold and Finished; the empty groups do not come out. It remembers the last choice.
- **Archive:** takes the tree out of view without asking, with Undo. The folder does not move and the tree keeps its state. The view Archived has Recover and Delete.
- **Delete:** an alert says what goes with it (texts, roots and conversations) and that the folder goes to the Mac's Trash. It offers Archive as a way out, and the focus starts on Cancel. The whole folder goes to the Trash or none of it does. With the copy connected, the tree is also taken off the other devices and is recovered from Copy in the cloud (P25). On the iPhone and the iPad, which have no Trash, it is always recovered from there.
- **First time:** it asks where the works live. The author picks a folder that already exists or creates a new one. If the folder does not keep versions yet, Vivarium asks permission to start. The third option, «Traer mi espacio», downloads it from the copy in the cloud (P25).
- **States:** empty library ("No trees yet", inviting them to start one by conversing), work that is no longer in its folder, work with changes made outside Vivarium, no archived tree, and a tree that could not be deleted.

### P3 · New tree

- **Purpose:** start a work by talking, not by filling in a form.
- **Step 1:** name, species and whatever that species asks. v1 has Libre, Long-form narrative, «Poemario» and «Texto breve»; Script and Technical writing appear as "later". Forms of Long-form narrative: novel in chapters and serial in installments.
- **In Libre the author chooses how it is divided:** only texts, chapters, blocks and topics, sections and poems, or with their own words, up to three levels. For each level they write the name, the plural and whether it takes «el» or «la»; Vivarium proposes the last two. Below, how it will read is shown: «Nuevo tema en el bloque 2», «Aprobar el tema», «7 de 14 temas aprobados».
- **And how it comes out:** all together, when it is ready, or in installments. It decides whether each text is approved or marked as published, and whether there is a Calendar.
- **Step 2:** a full-screen conversation. The AI starts with «Cuéntame de qué va» and goes on with the questions the species puts in the Zeed. In Libre they are who it is for and what the reader takes away. To one side, the Zeed takes shape and cards of proposed roots appear, which are accepted or discarded. Dictation is available.
- **Exit:** Create the tree, once there is a Zeed. Vivarium creates the folder, the first accepted roots and the first save.
- **States:** no AI connected (created with a blank Zeed), abandoned conversation (can be resumed), two levels with the same name (it does not let the author go on).

### P4 · Import a tree

- **Purpose:** move *Tidewater* to Vivarium's format without losing anything. In v1 it knows the author's current folder format (bible, manuscript, tone and skills); an importer for any folder is left for later.
- **Where it opens:** Import tree, beside New tree, opens the window Add tree with the folders of the author space that are not in the Library. Each one says what it holds and what can be done with it: import it (it goes on with the plan), add it as it is because it already is a tree, or nothing, if Vivarium cannot import it yet. "Choose another folder…" is always there; if the folder is outside the author space, it asks whether to copy it or move it.
- **Step 1, inventory without AI:** the author picks the folder and Vivarium lists what it finds: bible, manuscript, tone, skills, and documents it does not recognize.
- **Step 2, plan:** a table of what becomes what. For example, `bible/04-nora-vance.md` becomes the Character root "Nora Vance", and each pair under Relationships becomes its own Relationship root.
- **Step 3, AI proposal:** by groups (characters, relationships, secrets, branches), with what it extracts from each file. The author accepts, corrects or discards each group.
- **Step 4, apply:** Vivarium saves a version of the state before, converts, and leaves the originals archived and linked to their replacement.
- **Final report:** what was migrated, which facts were left as drafts and what has to be reviewed by hand.
- **States:** file that cannot be read, interrupted migration (resumes where it stopped), conflict with a file that already exists.

### P5 · Workspace of the work

- **Purpose:** write. It is the main screen.
- **Left column, the lateral:** the fixed Tree and the three tabs (see Navigation). In Branches, the levels the species gives, here episodes, chapters and parts; only the last one shows its status (draft, approved or published). When it scrolls, the current episode stays fixed at the top.
- **Adding and reordering:** Branches and Roots have a "+". In Branches it adds any of its levels, with its name («Nuevo episodio», «Nuevo tema»); in Roots, a root with any template, a blank one («En blanco») or a group within a template (for example "High school" in Characters). Material is added from ⋯ or from its row (P18). Hovering over an episode, a chapter or a group reveals its own "+". Everything is reordered by dragging the handle, or with ⌥↑ and ⌥↓. A published part does not move, and dragging a root to another group does not change its template.
- **Centre, the editor:** the branch title, its status, its reading time, who narrates (if the species uses it), its planned date, the action Approve (P23) and the text. A minimal bar appears on selection (bold, italic, Comment, Add to a root, Ask the AI, Listen, Mark as "this is it"). With "/" or with the "+" of the margin a block is inserted (P20).
- **Right column, panel:** tabs Chat and Comments, 340 px wide at first and as wide as the author wants, which folds by itself only below a window of 1200 px. Review, Versions (from ⋯) and the detail of the map take it for a while, and then it returns to the chat. Versions lists the branch's versions, automatic and named; each one can be read without editing, and Restore creates a new version with that text without deleting any.
- **Top bar:** back and forward, where you are, Map and Metrics, and the actions of what is open, always with text. In a draft part: Review, Draft and Mark as published (or Approve, if the work comes out all together); Close cycle, Add material, Tree settings and Publish the work are in ⋯. The Tree menu of macOS carries the same actions, besides New branch, New root, Listen to the part and Focus mode. In a root: Ask the AI, and Map opens around it. Timeline, Discoveries, Material and Calendar are opened from Views, in the Tree.
- **Status bar:** saving, the misspellings of the open part, the state of the AI and dictation. Vivarium's mark says how the AI is: still when it is ready, moving when it works, and with its word in outline when writing without AI. Health only appears when something asks to be put right; there are no fixed counters.
- **Focus mode:** hides the columns and leaves only the text. On the right stays Vivarium's mark, which almost goes out while writing and returns when the pointer moves. A click, or ⌥⌘J, opens beside it a card with the same conversation of the panel, without moving the text. If a sentence is selected, the question is about it. A proposed change only enters the text with Apply, and ⌘Z undoes it. With the card closed, the mark moves while the AI thinks and a dot says that there is an answer. In a narrow window the card goes to the foot. Without AI the mark comes out in outline and offers Connect.
- **Right click on the text:** Cut (⌘X), Copy (⌘C), Paste (⌘V), Look up (⌃⌘D) and Turn off spelling (⌥⌘;), always the five and in that order; those that cannot be used are dimmed. Over a misspelling the suggestions come first, and over a root, its actions. In a published part Cut and Paste are dimmed. Look up opens the macOS dictionary with the selected word or the one under the pointer. Turn off spelling takes the underlines away in that tree; Review still finds the misspellings.
- **Changes made outside Vivarium:** what is new loads by itself, with a version saved from before, and a notice at the bottom left lists the files with "See what changed". It waits until the author stops writing and never moves the caret. It is closed with the ×, and a line stays ("3 changes from outside") until it is looked at. It only asks when there are two versions of the same part: go on with the one from outside, keep theirs or see the differences.
- **Listen:** the headphones button in the header (⌥⌘L) reads the part with the macOS voices and highlights the sentence being read. A floating player moves from sentence to sentence and picks voice and speed. Editing can continue: reading resumes from whichever sentence is clicked. It uses no AI and no network.
- **Planned date:** set from the part's header ("Planned: Fri 12 Dec"). It is shown on the branch, in the library and in the Calendar, where it is changed too: it does not notify, does not count days and does not change color if it passes. It exists only in works that come out in installments.
- **The work's documents:** Zeed, Tone, Outline and Where we are (in the Tree) and the Practice guide open in View: without reading time, without "Point of view" and without the card Prepare. The panel opens closed. What each one is like is in P19.
- **States:** empty work (invites creating the first branch), empty branch (offers to write or to request a draft), AI working (discreet indicator in the status bar, never blocks the editor), external changes detected, no AI (a neutral state, "You write without AI", never in red), and published part (a line with a padlock and "Edit anyway").
- **Prepare:** when an unfinished branch is opened, a collapsible card above the text shows the plan of the level above (here, the episode plan), which roots appear according to that plan and the mentions in the text (with their connections, what each one knows and what the reader already knows), and what to practice according to the practice guide. It is folded to one line and has no tab in the panel. Opened, it says, among those in the scene, what each one keeps quiet, believes and suspects and what they already know, and also what is found out in that part, with a link to Discoveries (P22). In a guide: what the reader already knows, what they learn here and what they do not know yet. What has nothing to say does not come out.
- **Header image:** each part can carry one, above the title. "Add a header image" comes out when hovering over the title and is in ⋯ of the part. It is dragged, pasted or chosen; JPG, PNG, HEIC, GIF and WebP are valid. It is seen whole, never cropped, 320 px high at most. Hovering over it brings out Change, Describe (for whoever cannot see it), Show in the Finder and Remove. Changing and removing it can be undone, so they do not ask. In a published part only Show in the Finder comes out. It is not shown in focus mode and does not count for the reading time. On the iPhone, a tap opens those actions; on the iPhone and the iPad "Save to Photos" replaces the Finder, and it can be chosen from Photos, from Files, or taken with the camera.
- **States of the header image:** without an image, choose, with an image dragged over it, saving, in place, hovered, describe, changed, removed, the file is not an image, it could not be saved, and it cannot be found (Look for it or Remove; it comes out in Health too).
- **Practice guide and practice log:** they are author-space documents and open in the editor, like any other document, never as Markdown in a text box. They are reached from the menu of the author space.

### P6 · A root

- **Purpose:** view and edit a root, and reach it from a mention.
- **Three layers:** the base model, which every root carries; the properties its template proposes (P26); and those added only in that root. It works the same for a character and for the source of an essay.
- **The base model:** name and aliases, template, «En una línea» (in one line), status (firm or draft), connections, the source of each piece of data and free text. Only what Vivarium needs to join any root with the work goes in. Age or role do not: they belong to a template.
- **What is seen:** at the top, the initials or the icon, the template (which is a button), the status, the name, the aliases and the one line. Below, the properties that have a value and the free text. What is empty is not seen and waits in «Añadir una propiedad» (add a property). Only in a new root are the empty ones its template marks that way seen, with their help in grey.
- **The detail of a property:** a click opens it on the right, where the connections were. It shows what it holds, whether it belongs to the template or only to that root, its values, since when each one holds and which part it comes from. Closing it brings the connections back. On the iPhone it rises in a sheet.
- **Since when:** any value can say from which part it holds, and so can the label of a connection and who knows something. By default it holds «Desde siempre» (since always). The card shows the last one with the one before beside it: «Desde 8 (III) · antes, a blue boat». What was there before is never erased.
- **What each part uses:** in a part, the preview, the AI, Review, Discoveries and the chapter Map use what holds at that moment, not the latest.
- **Adding a property:** it is looked for among those missing from its template and those already used in other roots, or a new one is created with a name, what it holds and where: only in this root or in the template.
- **On the right, what Vivarium puts without AI:** Connections (with whom, their label and how many scenes), Kept quotes, Knows (what and since when), How it changes (everything that has a «Desde», in order) and Appears (a strip by chapter and the total of mentions). Below the text, the Mentions with their sentence.
- **Connecting:** joining two roots asks for a label and since when, and creates no other root. It shows in both cards and on the Map. If there is more to tell, «Crear su raíz» makes one with the Relationship template and keeps the label and its «Desde».
- **A relationship:** the two roots joined by their label. «Cómo la vive cada una» compares them in two columns, with their text-per-root properties. «Juntas a lo largo de la obra» puts one dot per chapter: full if there is a published scene together, outlined if it is only in a draft, grey if they do not meet or it is still to be written. Below, the last scenes together. The scenes of season 1 live in Canon (P18) and are not listed as links.
- **Actions:** write in place, with no save button; add an alias; change template, which says first what it gains and what it keeps; remove a property, which does not ask because it can be undone; and, from the bar, see on the Map and ask the AI.
- **From the editor:** hovering over a mention shows a preview of the root, with its one line, and one click opens it. To take text to a root, P21.
- **States:** new root; everything empty but the name; a value that comes from a draft; it already changes in that part; the part of a «Desde» no longer exists; the linked root is no longer there; repeated property name; AI proposal; root with no mentions; root with no known template; properties that are not understood; loading.

**What a property can hold.** Vivarium does not look at what it is called, only at what it holds. That is why what each person invents connects too.

| What it holds | What is written | What Vivarium does |
| --- | --- | --- |
| Text | A sentence or a paragraph | Shows it and finds it in searches |
| List | Several things, one per line | Shows it and finds it |
| Option | One of those written down | Shows it and finds it |
| Another root | One root or several, of any template or of one | Draws the line on the Map and shows on both cards |
| Moment | A day of the story or a part | Places it on the Timeline |
| Who knows | Who knows, who suspects and who does not yet, with their part | Takes it to Discoveries and to Prepare |
| Text per root | A text for each chosen root | Shows them side by side |

### P7 · Chat

- **Purpose:** ideate, plan and think with the AI.
- **What is seen:** the list of the work's conversations and the open conversation. While it works, the AI shows in a discreet line what it is reading ("Reading: Nora and Iris").
- **Proposals:** when the AI wants to change something the author can change in the work, a card appears with the marked-up change and Accept, Reject or Edit. Deleting, archiving, publishing, settings, connections and versions stay the author's alone.
- **The prose:** from the chat, the AI does not change a branch's text. If the author asks "fix it", the answer arrives as a proposal on that branch.
- **Context:** the conversation knows which branch the author is on. Ask the AI from a selection opens the chat with that fragment quoted.
- **At the top:** which model answers (Claude or Codex), changeable per conversation.
- **In the whole window:** a button in the header of the panel, or ⇧⌘J, enlarges the chat to the whole window, with the conversation in the middle and the list of conversations on the left, which folds and remembers how it was left. "Back to the panel", ⇧⌘J or Esc return to the part that was open. It is the same conversation: neither the reading point nor what was being written is lost.
- **Conversations:** they are grouped by date, searched by name and by content, and can be renamed, pinned to the top or deleted, with an alert. What was accepted from a deleted conversation stays in the roots and in the text. The label "In: 8 (III)" says which part is being talked about; without it, the question is about the whole work.
- **States:** thinking, usage limit reached, AI disconnected (it can still be read and searched), error with retry, new conversation, search with no results, and narrow window (below 900 px the list starts folded and opens on top).

### P8 · Review and comments

- **Purpose:** go over a part in one place, with AI or without it, and discuss each proposal.
- **Review:** one button, which opens the panel with the part in view. It has two blocks. It replaces the earlier Review and Check before publishing.
- **Right away, without AI:** misspellings, norm warnings (dialogue dash, quotation marks, opening marks, ellipses and spacing), names that look like roots but are not, possible aliases and what is named before it is explained (P22). They are fixed all at once or one by one. Below, the craft of the part: sentence rhythm, what repeats most and, in Long-form narrative, the dialogue ratio, with a link to Metrics. It always works, whether or not an AI is connected.
- **Have the AI read it:** three readings the species gives, checked and unchecked, over the part or a selection; Vivarium remembers the last choice. In Long-form narrative, Story compares it with what has been published, the graph and Discoveries; Writing looks at the craft, the voice and the tone; Correction, at the fine punctuation and the style the fixed rules do not see. In Libre the first is called Content: it looks at whether the text contradicts other texts or the roots, or uses something not yet explained. It says when the last reading was and how much has changed since.
- **In the text:** each comment highlights its fragment. In the panel, its card.
- **The card:** label (the reading it comes from, or Yours), the quote, the proposal if there is one, the rationale and, in Story or Content, the root the text contradicts, linked.
- **Actions:** Accept (applies the proposal), Reject (with an optional reason: error or style), Reply (opens a thread with the AI) and Go to root. The author also comments on their own fragments, for themselves (the assistants can read these notes and do not answer them) or sending them to the AI.
- **Filters:** by label and by status (open, resolved).
- **Detached comments:** if the commented fragment disappears, the comment moves to a separate section and never points somewhere else.

### P9 · AI draft

- **Purpose:** get unstuck.
- **Requesting it:** from an empty branch or from the cursor. An optional field says what the draft has to move forward, and it comes prefilled with the order of the work and the plan of the level above. Dictation is available.
- **What arrives:** the text appears in the branch as a draft block, visually distinct, with a note on top: what it moves forward, what it has invented and what it has decided without asking.
- **Actions:** Accept (it becomes normal text), edit it directly, Ask for another version or Discard. Every version is saved and can be restored.
- **States:** generating, usage limit reached, draft discarded.

### P10 · Mark as published

- **Purpose:** take a part as published knowing what is still open.
- **When it comes out:** only in works that come out in installments. If the work comes out all together (a novel in chapters too), Approve takes its place, with the name of the level, and the work is published whole at the end (P27).
- **Where it opens:** from the bar, in a dialog over the part. Reviewing is no longer a step that has to come first.
- **Still open:** the misspellings and the unresolved comments, per label, and whether the text has changed since the last reading, with a button that leads to Review. Nothing blocks: the author decides when it is ready.
- **Publishing:** Mark as published opens a dialog with Copy text for publishing, which copies italics, bold, dialogue dashes and scene breaks ready to paste wherever the author publishes, together with the reading time. A notice confirms the copy: "Part (II) copied · about 7 min read". The working blocks and the images are not copied, and the notice says which were left out; the images are uploaded by hand where it is published.
- **HTML and PDF:** in the same dialog, "Save as HTML and PDF…", with its explanation: an HTML to paste where it is published and a PDF to read on the phone, with the same text and its scene breaks, without the title or notes. It asks for the folder and remembers the last one. While it saves, the button waits; at the end a notice says "HTML and PDF saved", with Show in the Finder. If one fails, it says which and offers to try again. On the iPhone and the iPad they go to Files.
- **What comes out and what does not:** the scene break (`***`) always comes out, in the copied text, the HTML and the PDF, because it is for the reader. Scene titles, notes, comments and working blocks do not. That is what Long-form narrative decides; each block can be changed on its own (P20).
- **If the part has a header image:** the dialog shows it, says to upload it where the part is published, at the start, and offers Show in the Finder (Save to Photos on the iPhone and the iPad). It goes neither in the copied text, nor in the HTML, nor in the PDF, and the notice says so: "Part (III) copied, without the header image". Without an image, that line does not come out.
- **No platform is named.** The dialog says that Vivarium does not publish for the author, who does it where they usually do and comes back to mark the part.

### P11 · Cycle close

- **Purpose:** write down what changed, so as not to lose the thread.
- **What is seen:** the AI's proposals, grouped. Roots (each one with its marked-up change), Discoveries, Where we are, the Plan with the name of the level above (here, the episode plan: what is still to be decided), Voice and Practice log.
- **Actions:** Accept, Reject or Edit each proposal, and Accept the whole group. Finish saves a named version ("Cycle closed: chapter 5, part II").
- **When it appears:** when a part is marked as published, when it is approved if the work comes out all together, or when the author asks for it.

### P12 · Maps

- **Three views:** Around, which is where it starts: a root in the middle, its connections around it and, further out, its places and secrets. A chapter: the roots of that chapter and what each one knows at that moment. Everything: all the roots, to look for gaps. The templates are filtered with chips in the bar of the map, and "Suggestions from the scenes" is a switch.
- **Pointing and clicking:** resting the pointer on a node, or reaching it with the keyboard, shows its detail in the right panel; a click draws the map again around it; a double click opens it.
- **Detail:** of a root or a line, in the right panel (label, since when it holds, scenes together, open its root or create it, change one end), never something floating over the drawing.
- **Three lines:** solid, a connection with a label; dotted, the one that comes from a property that holds another root; dashed, the one the scenes suggest. In a chapter, each label is the one that holds in that chapter. "Scenes" and "chapter" are words of this species; in Libre it says «pasajes» and the name of the first level.
- **Interaction:** zoom in, zoom out and pan the view. Layout is automatic.
- **States:** work with no roots, root with no connections, connection with no root of its own, chapter with no mentions. A chapter opens by default on the one of the current part.

### P13 · Metrics

- **Purpose:** see whether anything or anyone has been lost along the way and what each part sounds like. It does not measure productivity.
- **Where it is:** in the bar, always, with the lateral in view.
- **Two tabs:** The story (who appears and when) and The writing (what a part sounds like). In Libre the first is called «Lo que sale» and its table «Qué sale y cuándo». Each fact has beside it what it means and what can be done with it.
- **Questions, in The story:** whole sentences, not loose figures. Who has gone several parts without appearing ("June has not appeared since 5 (II). That is 8 parts now."), which object came up once and has not come back, who have not shared a scene and what is named before it is explained. They start from the fifth part. Each one has See it and "It is fine like this", which sets it aside; it only returns if the fact changes.
- **Who appears and when:** one row per root and one column per written part, grouped by episode. Darker, appears more; in outline, the part is a draft. It is filtered by template. Hovering over a part shows its name, its summary and who appears. Pressing a square opens how many times it appears, with "Read the sentences". Pressing a name opens its journey: first and last time, longest gap and "Decide where it returns", which leaves a note in the chosen part.
- **Does it always go at the same pace?, in The writing:** one bar per paragraph with the words each sentence has on average. High, the scene lingers; low, it runs. If six paragraphs in a row or more differ by three words or less, the stretch is marked in another colour with a sentence: if calm is what was wanted, leave it; if not, cut or join a sentence. "It is on purpose" turns it off in that part.
- **How much talk is there?:** the paragraphs with dialogue, in order, their ratio and the longest stretch in which nobody speaks. Only in Long-form narrative.
- **Which sentences are hard to follow?:** those of more than 40 words, without counting lists or tables, with a link to their paragraph. It comes out in Libre, where the dialogue one would be.
- **What do you repeat without noticing?:** the repeated words and the crutch words the author chooses, never the names of the roots. Pressing one marks in the bars where it falls. It can be seen in the text, or no longer counted.
- **List of parts:** only the ones with text, from the last to the first, with their reading time and a small drawing of their rhythm.
- **Always honest:** they are presented as "mentions by name and alias", not as absolute truth. No score, no goals and no comparison with anyone.
- **States:** no parts, few parts (it says so and draws no conclusions), a name that may be of two roots (it asks whose it is), counting again after writing, and a part that could not be read.

### P14 · Your voice

- **Purpose:** view and polish the author's voice, shared across all their works.
- **What is seen:** the current voice and the ideal voice, by kind of writing; the distance between the two, with examples, and the dated change log. The current voice is a list of traits, not a running text.
- **Editing:** each voice is edited in its own view, never in a text box or in a window. On the left, the traits; on the right, the one that is open. It is written like any document, with no Markdown symbols, it saves by itself and ⌘Z undoes.
- **A trait has** a name, "What it is like", "When not" (optional) and "It sounds like this", with the author's own passages linked to their part. It is marked "I like it like this" or "I want to change it"; the second takes it to The distance. The traits are sorted by dragging: the ones at the top weigh more when the AI writes or reviews.
- **Ideal voice:** what the author declares, in their words, and the passages marked "This is it", each with an optional note. They are marked from the text of a part and saved when pressed.
- **Proposals from the cycle close:** seen with what it says now, what it would say and the passages that explain it. They are accepted, edited first or rejected, with an optional reason (That is not me, It was only in this chapter). Nothing changes until the author decides.
- **Log:** going back to an earlier version creates another entry; it deletes none.
- **Polish my voice:** the switch is only in Settings › Voice.
- **States:** no voice yet (have the AI read what is published, write the first trait or bring in a document), no ideal voice, distance without data, new trait, passage whose sentence has changed in the part, no AI, and Polish my voice off. Deleting a trait is the only thing that asks for confirmation.

### P15 · Project health and settings

- **Health:** a dot in the status bar that only appears when something asks to be put right. It opens upwards, inside the window, with each notice in plain language, with no file paths, and its fix: missing files, properties of a root that are not understood, broken links, aliases repeated across roots, dropped connections and dictation model not downloaded. It does not check `redes/` and `marca/`, which stay outside Vivarium.
- **Settings:** connections (Claude and Codex, as in the welcome), which model does each task and with how much effort (chat, draft, the three readings, which in Long-form narrative are Story, Writing and Correction, close and import), second reading before approving (on when two models are connected), polishing the voice, dictation (keyboard shortcut), spelling (custom dictionary and norm rules, which can be turned off), appearance (Light, Dark or System, which is the default; font, width and size of the text, the size being a slider from 80 % to 200 % that enlarges the whole app) and the author-space folder. These are the author's and hold for all their works; what belongs to one work is in the tree's settings (P28).

### P16 · Notebook and Calendar

- **Purpose:** the Notebook is the working memory of the work: what was decided, what was revised and the loose ideas. The Calendar says when each part comes out.
- **What is seen:** in the Notebook tab, Decisions, Revisions and Notes. The Calendar and Where we are are in the Tree, and Metrics in the bar.
- **Decisions:** each with its title, its state (Up to date, Still to be taken to the text, or Withdrawn), the date and the parts it affects, with a filter by state. Vivarium looks in the whole work for the sentences a decision withdrew and, if any remain, marks it "Still to be taken to the text" with a link to the sentence. A click opens it on the right (in a sheet, on the iPhone), with Go to the sentence, It is already in the text, Edit and It no longer holds, and it can be undone. A new one is written at the top; when it is saved, Vivarium looks for the parts where it shows.
- **Revisions:** what was reworked in each part and why. When a passage is reworked, Vivarium writes down the change with its date and its before and now; the author writes the reason whenever they want. They are grouped by part and filtered by published parts and without a reason. A click opens it on the right (in a sheet, on the iPhone), where the reason is written too; it links the two versions and the sentence, and can become a decision. A revision tells what was reworked; a decision, what holds from now on.
- **Notes:** loose ideas that do not have a place yet. They decide nothing; what is decided goes in Decisions. The list is on the left and the note on the right. It is filtered by All, Yours and Conversations, only when there are both kinds.
- **Writing a note:** "Write a note…" opens a blank one, with a title and a text. It is written where it is read, with no edit mode and no save button. Selecting brings out a bar with Bold, Italic, Add to a root and Ask the AI; "/", "+" and the shortcuts work as in a document, and a Markdown sign is never seen. Without a title, the first sentence acts as the title in the list. An empty note is not kept.
- **A conversation that was kept:** with "Keep as a note in the Notebook", in the menu of the conversation (⋯ or right click). A notice says "Conversation kept in Notes", with Undo. The questions go on the right, with a background and "Tú" above; the answers on the left, without a background and with the name of the AI. Never with ">". It is a copy that can be touched up message by message; the chat does not change. "Open the conversation" opens it in the chat, if it still exists. Keeping it again makes another note.
- **Removing a note:** "Remove" asks first: the note is deleted and cannot be undone, and the text and the roots do not change. If it is a conversation, it says that the conversation is still in the chat. The focus starts on Cancel.
- **Notes on the iPhone and the iPad:** they are read, written, removed and conversations are kept, as on the Mac. On the iPhone, Remove is in ⋯ inside the note and by swiping it in the list; keeping a conversation, in ⋯ beside its name. On the iPad they are where they are on the Mac.
- **Calendar:** in Views, inside the Tree, and only in works that come out in installments. Under the title it says «Cuándo sale cada parte». By month, or as a list, with what is published, approved and planned. Hovering over a delivery says what it is about. A click opens its detail on the right, without leaving the calendar: summary, date, where it stands (Draft, Approved, Published) and the actions Take it as approved, Copy for publishing, Open the part and Remove the date.
- **Moving a delivery to another day:** by dragging it, with "Change" and a click on the new day, or by writing "Friday" or "22". It can always be undone. The published ones do not move. If the change alters the order of publication, it asks whether to move only that one or the ones behind it too. Pressing a free day lets a part without a date be placed there.
- **If a date passes:** nothing happens, with no notices, red or countdowns. Pressing the delivery offers to move it to today, to remove the date or to say it is already published.
- **States:** empty notebook, decision with no parts affected, filter with no results, month with no deliveries, day with more than three deliveries, approved part touched afterwards (it returns to draft and says why), and change of date that was not saved (the delivery returns to its day). In Notes: empty section, new note, without a title, loading, a note that is not being saved ("Not saved" in the list, and it tries again by itself), a conversation that could not be kept and a note that cannot be read.

### P17 · Timeline

- **Purpose:** see when each thing happens and, in a novel, which threads are open.
- **Where it is:** in Views, inside the Tree, because it joins the parts with the roots. Under the title it says «Cuándo pasa cada cosa».
- **What is seen:** an axis with the scale the dates call for (days, months, years or centuries), which can be changed by hand. In *Tidewater*, the days of the story, with the episodes as bands; the parts, full if published and in outline if they are drafts; and the threads from where they are planted to where they are fulfilled. It switches between «Por fecha» (by date) and «Por orden de lectura» (by reading order).
- **Where the dates come from:** from the field "When" of each part and from the properties of the roots that hold a Moment (when an Event happens, where a Thread is planted and fulfilled), never from the AI. The parts without a date are placed by order.
- **Dates that are not a day:** a moment can be a text of the work, a day, a month, a year, an era or a span ("from February to April"). It is written as it comes ("March", "1789", "16th century", "around 1920", in Spanish) and Vivarium shows what it understood before keeping it. What says «hacia» (around) is drawn with soft edges. In a bread guide it shows the months in which each flour is milled or each ferment is started.
- **States:** things without a date (they come out apart, with «Ponerle fecha»), thread left open. While nothing has a date, the view does not come out.

### P18 · Material

- **Purpose:** have at hand what is consulted to write: interviews, transcripts, documents, pages and images. It is not published and it does not change the text. Each tree calls it as it wants; in *Tidewater* it is called Canon and holds the transcripts of the series.
- **Where it is:** in Views, inside the Tree, with the name each tree gives it.
- **What is seen:** on the left, the list by class (interviews, documents, images; in the Canon, the episodes, with how much is attributed); in the centre, what is open, and if it is an interview or a transcript, who speaks in each line; on the right, where it has been used. A single search box with chips (Speaks, To, Says, Where).
- **Actions:** add material and attribute a line by hand or with the AI. Pressing the name of whoever speaks links it to a root. In a transcript, the attributed scene counts in "Together through the story" of the relationship.
- **Adding material:** from ⋯ with the tree open, from the Tree menu, by hovering over its row in Views or from the view itself; on the iPhone, from the «+» of Branches. A file is dragged or a link pasted: text, subtitles, PDF, images and web pages. Of a page, the text of that day is kept, in case it changes or goes away. On the iPhone and the iPad a photo can also be taken, or an interview recorded, which is written out by itself on the device.
- **Using it:** selecting a line brings out Quote in 3.2 (it puts it as a quote where the caret was, with its source below), Add to a root (P21) and Copy. On publishing, the source of a quote comes out only if asked for («De dónde sale cada cita»).
- **Where it stays:** in the work's `material/` folder. It goes up to the copy in the cloud like everything else (P25); only files over 100 MB stay out. There is no switch per thing.
- **Changing its name:** in the tree's settings (P28): Material, Canon, Sources, Archive… Only the word changes. The older canon folder is read for ever, with its transcripts, who speaks, its filters and its search.
- **States:** no material yet (seen only when arriving from Add material…), a PDF (read and underlined; what is scanned is seen but cannot be searched, and it says so), a web page without connection (the link is kept and the text arrives later), a file that cannot be read, removing something that has been quoted (the quotes stay, without a link) and something that is on another device.

### P19 · The work's documents

- **Purpose:** see the work and its rules at a glance, not only read them. It holds for the Outline, the Zeed, the Tone, Where we are and the Practice guide.
- **View and Text:** the document is still text. Vivarium draws the view from what is already written: a bold at the start of a paragraph, "(decidido)" or "(propuesta)", roots, parts and dates. What it does not recognise stays in "Unclassified", at the end of the view. In Text there is a normal editor, with no Markdown symbols. Pressing a text of the view writes right there. "Prepare for the view" proposes the marks an old document lacks, and they are accepted one by one.
- **Outline:** two views. *Journey*: the episodes as stops from left to right, with "You are here"; below, lined up with each episode, the chapters with the colour of their point of view, who narrates the day before, the threads and the parts (full published, half draft, empty still to be written); at the foot, the chosen episode part by part. Hovering over an episode, a chapter, a thread or a part says what happens there; pressing an episode opens its parts below; pressing a summary lets it be changed; each part, here and on the Board, shows what is found out in it (P22), and moving it takes that moment along; the "+" between two parts adds another, and each thread can be hidden. *Board*: one column per episode, to move things. What is not published is dragged and can be undone; if it breaks the chronology, it asks whether to change the date too or to leave it as a jump back. Pressing a card lets its summary and its narrator be changed. "Hide published" leaves only what is missing.
- **Threads of the Outline:** a small dot, the thread shows; a large one, it weighs; a key, a key moment. When a thread is created, the episodes where it stands are pressed: one click shows, two weighs, three is a key moment and four removes it.
- **States of the Outline:** new work (first episode, or paste an outline), episode with no parts, change that arrived from the Text or from the AI (it is marked for a moment and goes out by itself), and the explanation of the first time.
- **The outline in each species:** the species decides the name (Outline, syllabus or «Índice»), the levels, the axis of the journey (date of the story, reading order or pages) and which lines go below (plots, concepts or motifs). It can be renamed in the tree's settings. In Libre it is called «Índice»: the blocks go in reading order, without dates; each one says what the reader will know when they finish it, and below go the roots that are chosen, with a full dot where they are explained.
- **Zeed:** the work in one sentence, the question of the season, the main characters with what they want and what they fear, and the decisions as cards: decided, proposed by the AI (Decide or Discard) and "Kept for the end", which the AI does not give away. That is the one of Long-form narrative. In Libre it shows what it is about, who it is for and what the reader takes away, with the same decision cards.
- **Tone:** the three layers (this work, your voice and the craft; the top one rules), four dials (distance, the said and the unsaid, rhythm and humour), a card per head with a sample sentence, and the list of yes and never with the warnings Review finds. The dials and the heads are those of Long-form narrative. In Libre the dials are closeness, detail, rhythm and humour, and instead of the heads there is «Así suena», with sentences marked as "this is it".
- **Where we are:** what today asks for, with "Go on writing", the season, the publication calendar, what was published and decided in the last days, what is pending and the note the last session closed with. What was decided at one time is grouped under a single title with its date, and each line starts with what it decides; a decision that touches several parts comes out only once. If the work comes out all together, how much is approved takes the place of the calendar («7 de 14 temas aprobados»).
- **Practice guide:** what is being practised now, with an example of not like this and like this and in how many of the last parts it was worked on; the list of before publishing, which comes out in Review; and what is already settled. It opens from the menu of the author space.
- **Colour:** four thread tones for the point of view and the threads. A status never goes by colour, only by shape.

### P20 · Insert a block

- **Purpose:** put more than paragraphs in the text without leaving the keyboard.
- **How it opens:** with "/" at the start of a line or after a space, or with the "+" that comes out in the margin when the pointer passes. The menu goes under the line being written, and upwards if it does not fit. On the iPhone it is the Insert button of the bar, which raises a sheet.
- **What is seen:** the blocks by group, with their icon and their shortcut, and beside them a preview of the chosen one. In a part «Para la obra» (for the work) goes first; in the documents and the roots, what was last used and "Text".
- **Search:** by writing after "/", with accents ignored and also by similar words ("dibujo" finds Image; "base de datos", View of roots). If there is no such block, it offers to create a root with that name or to leave it as text.
- **The handle of a block:** beside the "+", to drag it and, with a click: Turn into, Add to a root, Comment, Duplicate, Move up, Move down and Delete. Turn into only offers forms that lose nothing.
- **Shortcuts:** the ones of Markdown, with one exception: in a part of Long-form narrative, the hyphen at the start of a paragraph writes the dialogue dash, not a list. In the documents and in Libre it does make a list. The species decides it and it is changed in the tree's settings. ⌘Z gives back what was typed.
- **In a part:** every block can be used. In Long-form narrative only the text comes out; the working ones carry the mark «No sale al publicar», and Copy for publishing leaves them out and says so. Listen, the reading time and the craft metrics pass them by.
- **What comes out, block by block:** the species decides the usual and each block can be changed on its own, from its handle. In Libre everything comes out but the task list, the view of roots, the card to fill in and the comments; «Solo para mí» (only for me) keeps any other one in. In Long-form narrative, «Que salga» makes that table or image come out, not all of them. The mark is seen only on blocks that do not come out or do something other than usual: «Solo para mí · no sale al publicar», «No sale al publicar» or «Sale al publicar».
- **Verse:** one verse per line and a blank line between stanzas; a long one wraps with an indent. It is basic: it works in any species.
- **View of roots:** shows roots that already exist, of one type or with a filter, as a table, a board, a gallery or a calendar. A change made there changes the root.
- **Card to fill in:** the author fills it in. It does not collect answers from other people.
- **States:** no AI (only Request a draft and Ask the AI go off, with a button to connect), no results, empty image waiting for a file.

| Block | Shortcut | How it is kept | When publishing, in Long-form narrative |
| --- | --- | --- | --- |
| Scene break | `***` | A line with `***` | Copied |
| Mention a root | `@` | The name as it is; the index holds the link | Copied |
| Create a root | | A new file in `roots/` | Stays |
| Link to a part | `[[` | Markdown link to the part | Stays |
| Comment for me | ⇧⌘M | Outside the text, with the comments | Stays |
| Text, headings 1 to 4, list, numbered list, quote | `#` to `####`, `*`, `1.`, `>` | Markdown | Copied |
| Task list | `[]` | `- [ ] task` | Stays |
| Toggle | | `<details>`, HTML inside Markdown | Stays |
| Verse | | One verse per line, ending in `\`; a blank line starts another stanza | Copied |
| Highlighted note | `!` | `> [!NOTE]`, as on GitHub | Stays |
| Table | vertical bar | Markdown table | Stays |
| Divider | `---` | `---` | Copied |
| Image, gallery, video, audio, file | | Markdown image or link, with the file beside the text | Stays |
| Link with preview | | Markdown link | Stays |
| Code | three backticks | Code block | Stays |
| View of roots | | Block `vista` | Stays |
| Bar, horizontal, line and ring charts, and Figure | | Block `grafica`, with its data as text | Stays |
| Diagram | | Mermaid block | Stays |
| Card to fill in | | List "field: value" | Stays |
| Date | | The date, written | Copied |
| Request a draft here | ⌥⌘B | Normal text once accepted | Copied |
| Ask the AI | | Nothing: it opens the chat | Stays |
| Dictate | ⌥ Space | Normal text | Copied |

### P21 · Add to a root

- **Purpose:** keep in a root what has just been written, without losing the place.
- **From where:** from a selection, from the handle of a block, from the chat and the Canon, or with ⇧⌘A.
- **Where it comes out:** in a card beside the selection, not in a window in the middle, so that the sentence is still seen. On the iPhone it rises as a sheet.
- **Step 1, choose the root:** a search box, the roots mentioned near the sentence and the last ones used. If it does not exist, the same search box creates it (⌘↵).
- **Step 2, how to keep it:** Property (the one chosen, or a new one), Quote (the sentence as it is, linked to the part) or Alias. With one to three words Alias is proposed; with a sentence, Property. It is a fixed rule, without AI. If the property already says something, the author chooses: it is added, or it changes from that part on. What is kept can be summarised before adding it.
- **By root:** if it has «Quién lo sabe», as secrets do, «Alguien se entera aquí» (someone finds out here) is proposed, with who and whether they know it or suspect it, and that changes Discoveries. If they were already foreseen to find out in another part, it says so and moves it to this one; if here they only suspect it, what was foreseen stays where it was. In a Relationship, «Escena juntas».
- **New root:** name, template and whether the selected word is recognised as an alias too. It is born as a draft, with the part as its source.
- **When it ends:** a notice with Open and Undo, and a discreet mark in the margin of the sentence. The text of the part never changes.
- **Firm or draft:** what comes from a draft part enters as a draft and becomes firm when the part is published, or approved if the work comes out all together. From a published part it enters as firm.
- **States:** the name does not exist yet; the card says something else (leave the card and add a comment on the sentence, change from that part on, or change it altogether because it was a mistake; a fact is never overwritten without asking); a property that does not exist, which is born as Text only in that root; the sentence was already kept; a whole block, which the root shows without duplicating the file.

### P22 · Discoveries

- **Purpose:** decide in which part each one finds out each thing, and not lose sight of what is still open.
- **Where it is:** in Views, inside the Tree. Under the title it says «Quién se entera de qué, y en qué momento».
- **What is seen:** moments: someone who finds something out, or starts to suspect it, in a part. They come from «Quién lo sabe» in each root, whether it is a secret or not. They are looked at in two ways, Moments and Journey, switched at the top, which show the same data. The first time it opens in Moments; after that, in the last one used. What is chosen stays chosen on going from one to the other.
- **Moments:** to decide and write. A list in reading order with four groups: already happened (folded, with how many), now (the part being written), what is coming and «Sin decidir dónde» (not decided where). Each row says the part, who, what and why it matters: "Iris finds out. The reader has been waiting since 2 (I)." An empty group does not come out.
- **Journey:** to see each secret whole. One row per root, with what each one knows in a sentence and a line that runs through the episodes (the first level of the work, with its name) and ends in the column «Sin decidir». It carries one circle per person: filled, what has already happened; outlined, what will come; dotted, what has no part yet. Below it, the part or «sospecha» (suspects), so it needs no legend. It is grouped into the reader is ahead (knows something someone does not yet) and the reader is behind (someone knows something not yet told). What has nothing pending is folded under «Ya no se esconde».
- **Who appears:** only the people the author puts in «Quién lo sabe». Someone not being there means nothing. Pressing a name at the top leaves only theirs.
- **The reader:** is always there and is not a root. In a novel it says whether they are ahead of or behind the characters. In a guide or an essay it is all that is needed, and the names at the top do not come out: Moments says what they learn and in which part, and Journey shows where each thing is named, explained and used. The species gives the words («Qué aprende quien lee, y en qué momento»).
- **Named before explained:** computed without AI, comparing the mentions with the reader's «Desde». It comes out at the top, under «Para mirar», and also in Metrics, in Where we are and in Review. «Está bien así» sets it aside.
- **To look at:** a group that goes first and exists only if something does not fit, without AI: someone knows it before suspecting it, something is named before it is explained, or a part with a foreseen moment has been published or approved with no sentence pointed out ("Does Theo find out here?").
- **Not seen for a long time:** if a whole episode passes without something that is still open being named, its row says so: «No sale en el texto desde 5 (II)». It counts names and aliases, without AI, and is not a notice.
- **Detail:** in Moments, what is to come opens «¿Dónde se entera?»: the next parts with their summary and what is already found out in them, what that person believes until then, the clues already there (the property «Pistas») and what happens if it becomes known. What is already written opens its history: each moment with its sentence and the link to the part. In Journey the history opens, with «Elegir dónde» or «Cambiar» on what is missing. On the iPhone, the panel is a sheet.
- **Changing it:** the part is chosen in the panel or the moment is dragged, in either way of looking, and it can be undone. «Todavía no lo sé» returns it to «Sin decidir dónde». A moment is «Empieza a sospecharlo» or «Se entera»; the same person can have both, each in its part. What changes is «Quién lo sabe» in the root: the view keeps nothing of its own. If a part moves, its moments go with it; if it is deleted, they return to «Sin decidir dónde» and say where they were.
- **Where they come from:** a sentence of the text, with «Alguien se entera aquí» (P21); the button Add, which asks what is found out and by whom; the card of the root; and what the AI proposes when the cycle closes, which does not count until accepted.
- **While writing:** the Prepare card uses the same data (P5), and the Outline shows in each part what is found out in it (P19).
- **States:** the 27 cases, with their exact words, are on the artboard of states of Discoveries. Among them: the part is already written, two moments in the same episode, a long work, nobody has anything to find out, and it could not be saved.

### P23 · Approve a part

- **Purpose:** say "I leave it like this" before publishing. A part goes from Draft to Approved, and from there to Published. If the work comes out all together, Approved is the last step of each text and what makes its facts firm; the button carries the name of the level («Aprobar el tema»). The day of the approval is written in the text.
- **Where it is asked for:** in the header of the part, in its menu and in the Calendar, with "Take it as approved".
- **Second reading:** if it is on in Settings, another model reads the part before it is approved, without knowing who wrote what. It only leaves comments; it does not change the text. The model that did not write the draft reads it; with only one connected, that one reads it in a new conversation.
- **While it reads:** a card under the header says who is reading and where it is (Story, Writing and Correction), with Stop and "Approve without waiting". The author can go on writing; if they change something, they are reminded at the end.
- **When it ends:** without comments, the part is approved and that can be undone. With comments, it stays a draft until the author chooses Approve or Keep it as a draft. The comments come out in their tab, grouped as "Second reading", and are kept even if the part is approved.
- **If it fails:** it says why and offers Try again, having the other model read it or "Approve without a reading". The part stays a draft.
- **It never blocks:** without AI, or with the setting off, the part is approved when the button is pressed.
- **Afterwards:** if an approved part is changed, it returns to draft and says so, with "See what changed" and "Leave it approved". Correcting a misspelling does not return it. The same reading is also made on an AI draft that has just been accepted, without approving anything.

### P24 · Search the whole work

- **Purpose:** find where the work says something. It looks for what is written, as it is written, without AI. It interprets nothing and replaces nothing.
- **How to get there:** "Search", always at the top of the lateral; ⇧⌘F from anywhere; Edit › Search the whole work; and the button "Search the whole work" of the chat, which takes the word already written. From focus mode, ⇧⌘F leaves it and, on coming back, the part is where it was and in focus mode again. On the iPhone, a magnifying glass at the top of Branches, Roots and Notebook; on the iPad, one in the bar.
- **What it is:** a page in the centre, not a window on top. The results stay in view while they are looked at, and Back works as everywhere else.
- **Where it looks:** in the text of the parts; in the roots, with their name and aliases; in Zeed, Tone, Outline and Where we are; in Decisions, Revisions and Notes; in Material; and in the conversations of the chat.
- **How it looks:** whole words. Several words are looked for one after another. Capitals, accents and the dieresis do not matter; the ñ is another letter. Punctuation and dashes do not count. It starts when the author stops typing, or with ↵.
- **Results:** each one says where it is and shows the sentence with the word marked. They come in groups: Branches, Roots, Tree, Notebook, Material and Conversations, and inside Branches in reading order. Above them, one filter per place with its number; places without results do not come out.
- **Hundreds:** with more than 50 in one place they are folded, the text by the first level of the branches and the roots by template. "See more" brings 50 each time. The names of the parts come from the work's species, and those of the roots, from their templates.
- **One click** shows the result on the right, with what comes before and after. The arrows ↑ ↓ do it too. The first one is already chosen. On the iPhone a sheet comes up. Below 900 px the detail opens over the list.
- **Open:** "Open", a double click or ⌘↵ lead to the exact place with the word marked: the paragraph of the part, the field of the root, the card of the document, the entry of the Notebook or the message of the chat.
- **Coming back:** a strip at the top says "Back to the search", which result this is and out of how many, and has Previous, Next and a × to leave it. The word, the filter, the chosen result and the height of the list are as they were. ⇧⌘F and Back do the same.
- **The last searches:** the last five of each tree, only on that computer, with "Forget".
- **States:** nothing written yet, the first time, searching, few results, hundreds, the word is not there, the sentence is not there as written (it offers each word with its number), nothing in the filtered place, one file could not be looked at, the search failed, the sentence has changed, the result no longer exists, and without AI (the same).

### P25 · Copy in the cloud

- **Purpose:** not lose the work if something happens to the device, and follow it on another Mac, the iPhone or the iPad. It belongs to the whole author space, not to each tree.
- **Name:** «Copia en la nube». The interface does not say git, commit, push, pull or sync: it says version, upload, bring and «Poner al día», which does both. GitHub is named only when connecting and in notices that ask to sign in again.
- **How to get there:** the author space's menu › Copia en la nube, with its state beside it; the Library; Settings › Author space; and at the bottom, beside «Guardado». On the iPhone, in the tab Tú.
- **Connecting, in three steps:** 1, where (GitHub, or the address of another repository); 2, sign in to GitHub from the browser with a code, or create the account there, through a GitHub App of Vivarium; 3, the first upload, which does not make anyone wait. The copy is always private. It can also be asked for when the space is created, with «Tener también una copia en la nube».
- **It runs by itself:** it uploads each version when it is saved and brings what is new on opening the app and on coming back to it. «Poner al día» saves a version, uploads and brings, for who does not want to wait.
- **What is seen:** the state and the last time; «Tus dispositivos», with when each was brought up to date; and «Últimos cambios» by day, with what changed, from which device and at what time. A click shows the change on the right (in a sheet on the iPhone), with Open and See versions. Without a connection, the list is still there with that device's changes.
- **What goes up:** the whole trees with their versions, the voice, the practice guide, the comments, the conversations, the authorship log and the material. What stays on each device: files over 100 MB and the folders Vivarium does not use (`redes/`, `marca/`). A window, «Qué se sube», says it before connecting.
- **If two devices change:** different passages join by themselves. If it is the same passage, the author is asked: go on with the other device's, keep this one's, keep both or decide later. Both are kept in Versions. While undecided, writing goes on.
- **What arrives from another device is not an outside change:** it does not raise the notice of P5, unless it changes the open part. Then it waits until the author stops writing, marks what is new and does not move the caret.
- **Deleting a tree:** it is taken off every device and recovered from this page, with «Recuperar el árbol».
- **Bringing my space:** on the first start of another device, the author signs in to GitHub, chooses the copy and downloads it. The Library can be entered before it ends.
- **On the iPhone and the iPad:** each has the whole work and talks to the copy on its own, without depending on the Mac. It only comes up to date with the app open.
- **Disconnecting:** deletes nothing, on the device or on GitHub.
- **States:** not connected, up to date, catching up, changes to upload, could not upload, has to sign in again, the copy is gone, a file that does not fit, two versions, deleted in one place and changed in another, there is already a copy in that account, the folder is in iCloud, the code has expired, no permission, the address is not valid, the repository is not empty, no copy to bring, download cut off, no room and no changes yet. None stops writing and none warns about having no internet.

### P26 · Templates

- **Purpose:** decide what Vivarium proposes when a root is created. What is particular to fiction lives here, as data of the species, and not in the code.
- **How to get there:** «Editar las plantillas…» in the «+» of Roots, and the template's name above the title of any root.
- **The list:** those of the species, «Tuyas» (yours) and «Sin plantilla», with how many roots use each. A click shows on the right what it proposes, with Open, Duplicate and Create a root.
- **The editor:** at the top, what every root carries, which cannot be removed. Below, two groups: «Se ven al crearla» (seen when it is created) and «Se ofrecen en Añadir una propiedad». Dragging sorts and moves from one group to the other. A click opens on the right the property's name, what it holds, which roots it accepts and how many, its options, its help and whether it is seen when a root is created.
- **Creating one:** the name, the plural name of the group in the lateral and what it starts with: nothing or the properties of another. It is a copy: if the first changes later, this one does not. It takes the icon of the copied one or, from scratch, that of a leaf.
- **It proposes, it does not oblige:** in a root a property is added, removed or renamed without touching the template.
- **What is written is never lost:** what is removed from a template stays, as a property of that root only, where it was already written. On changing template, what the new one does not bring stays in the root. On deleting a template, its roots become blank ones with everything.
- **Adding to the template does not bother:** the property is not seen and does not warn in existing roots. It waits in «Añadir una propiedad».
- **Changing what it holds:** asks only if something is written, and says how many values link by themselves and how many stay as text.
- **One level only:** all come from the base model, not from each other.
- **Whose they are:** they are copied to the tree when it is created and belong to that tree from then on. A new version of Vivarium does not touch them. They can be renamed, copied to another tree and returned to the species' one.
- **In the lateral:** roots are grouped by template and only the groups that have any come out. The «+» offers the four most used in the work, more templates, «En blanco», new group and «Editar las plantillas…».
- **States:** no templates of their own yet, just created with no properties, repeated name, changing template, new property for all, reordering, removing a property, changing what it holds with things written, renaming, deleting, returning to the species' one, copying to another tree and root with no known template.

**Those of Long-form narrative.** Nine, besides «En blanco», which carries only the base model. Libre proposes none. «Motivo» and «Arco» stay as templates of the author's own in the works that use them. In brackets, what each property holds. The names are in Spanish because they are data the author reads.

| Template | In the lateral | Seen when created | Offered later |
| --- | --- | --- | --- |
| Personaje (character) | Personajes | What they want (text) · What they hide (another root: secrets, several) · Age (text) · What they are like (text) · How they speak (text) | What is at stake (text) · Role (text) · Always and never (list) · Where they live (another root: places, one) |
| Lugar (place) | Lugares | Where it is (text) · How it feels to be there (text) · What it is like inside (text) · What it allows or prevents (text) · Who goes (another root: characters, several) | What it means (text per root: characters) · What has happened here (list) |
| Objeto (object) | Objetos | What it is like (text) · Who has it (another root: characters, one) · What it is there for (text) · What it means (text) | Where it is (another root: places, one) |
| Relación (relationship) | Relaciones | Between (another root: any, two) · What each feels (text per root: those of «Entre») · How each names it (text per root) · What they keep quiet (text) | Their boundary (text per root) · How they treat each other (text) |
| Secreto (secret) | Secretos | Who knows (who knows: characters) · What happens if it is known (text) | Clues (list) |
| Evento (event) | Eventos | When (moment) · Where (another root: places, one) · Who was there (another root: characters, several) · What changes after (text) | None |
| Hilo (thread) | Hilos y arcos | What it promises (text) · Planted (moment) · Fulfilled (moment) · Who carries it (another root: characters, several) | None |
| Colectivo (group) | Colectivos | Who is in it (another root: characters, several) · What unites them (text) · What it wants (text) | Its rules (list) |
| Referencia (reference) | Referencias | Where it comes from (text) · What it serves you for (text) | None |

### P27 · Publish the work

- **Purpose:** take out the whole work when it comes out all together: a guide, an essay, a collection of poems or a novel in chapters. Vivarium does not publish for the author: it prepares the file.
- **Where it opens:** «Publicar la obra…», in ⋯ with the tree open and in ⋯ of its card in the Library. In a work in installments it gathers what is published in one file, and the first option says «Solo lo publicado».
- **What comes out:** each block with how many topics it has approved ("3 of 3"), and a choice: only what is approved (empty blocks do not come out) or everything written (it says how many are drafts).
- **With what:** title and authorship; an index, with links in the HTML and pages in the PDF; tables, images and charts; and where each quote comes from, at the end. The first three come ticked. Below it says what stays: «Se quedan aquí 3 comentarios y 1 bloque «Solo para mí»».
- **Save as HTML and PDF…:** asks for the folder and remembers the last one. While it lasts it says «Preparando el PDF…» and can be cancelled; if it takes under a second, nothing comes out. On the iPhone and the iPad it goes to Files, with Share.
- **At the end:** «HTML y PDF guardados», with Show in the Finder, Not now and Mark as published. Marking it saves a version with its date. The state of the tree is still set by the author.
- **If it is corrected later:** the order of the work says so («Has cambiado 2 temas desde entonces», with their names), with «Ver qué cambió» and «Publicar otra vez…». Each publication stays as a version with its date, and the changes go to Revisions.
- **Copying a single text:** carries text, lists, tables, code and links. The notice says «Tema 3.2 copiado · unos 4 min de lectura», and adds what does not fit on copying: «sin 2 imágenes: van en el HTML y el PDF».
- **States:** topics still to approve, all approved, nothing approved yet, saving, saved, could not be saved (it says which, why, and never leaves a half file), published and changed later, and a novel that comes out whole.

### P28 · The species and the tree's settings

- **Purpose:** make Vivarium work for any text without knowing beforehand which. The app knows trees, branches and roots; what changes from one work to another is written in its species, as data.
- **Those in v1:** Long-form narrative and Libre, plus «Poemario» and «Texto breve». Libre carries only what serves any text, and it is also what is used when a species does not say something. There is never a gap.
- **Names agree by themselves:** each level has its singular, its plural and its grammatical gender, and the sentences are composed with them: «Nuevo tema en el bloque 2», «Aprobar la lección», «7 de 14 temas aprobados». No fixed text of the app says part, episode, chapter, scene, character or story. This document uses those words because they are those of *Tidewater*.
- **It is copied to the tree when it is created:** it belongs to that tree from then on. A new version of Vivarium does not change the names or rules of a work in progress.
- **Tree settings:** opened from ⋯ with the tree open and from ⋯ of its card. It holds the species, how it is divided (the levels), the numbers (3.2 or none), what the order is called, how it comes out (all together or in installments), what comes out on publishing (everything or only the text), what a hyphen does at the start (a list or the dialogue dash) and the Tree's views: which come out and why, with the name of the material. Everything is saved on change and can be undone.
- **Changing the name of a level:** changes the whole work at once, menus and states too. Files do not move.
- **Adding or removing a level:** up to three named. When one is added above, what exists goes inside a new one («Se crea «Parte 1» con todos dentro»). When one is removed, the texts stay in a single list, in the same order, and their names are kept in a note of the Notebook. The last one cannot be removed: it is where the writing happens. Branches can nest deeper than three; a deeper one takes the name of the deepest level named. Nothing else follows from the depth.
- **Changing species:** says what is gained and what is kept, and saves a version first. What is written, the levels, the own templates, the names and how it comes out stay. What the new one does not ask in the Zeed goes to «Sin clasificar».
- **Views come out by themselves:** Timeline, if something has a date; Discoveries, if some root says «Quién lo sabe»; Material, if something is kept; Calendar, if the work comes out in installments. The first time a notice says so (with «Verla»). A collection of poems with none of that does not see the «Vistas» line.
- **States:** a single level, levels with names of their own, two levels with the same name, changing a name, adding and removing a level, changing species, firm on approval and an unknown species (it opens with the basic words and nothing of it is changed on saving).

**What each species decides.** The Libre column is also what holds when a species says nothing.

| What | Libre | Long-form narrative |
| --- | --- | --- |
| Levels | Whatever the author says, up to three | Episode, chapter and part; or chapter and part |
| The order is called | Índice | Outline |
| The Zeed asks | What it is about, who it is for and what the reader takes away | The question, who carries it and what is kept for the end |
| The Tone is measured in | Closeness, detail, rhythm and humour | Distance, the said and the unsaid, rhythm and humour; and how each head narrates |
| Root templates | Blank, and those invented | The nine of P26 |
| Blocks it adds | None: it already has all the basic ones | Scene break |
| A hyphen at the start | Makes a list | Writes the dialogue dash |
| Comes out on publishing | Everything but what P20 says | The text; the rest, if asked |
| A fact is firm | On approving the text it comes from; in installments, on publishing | On publishing the part; in a novel in chapters, on approving it |
| The AI reads | Content, Writing and Correction | Story, Writing and Correction |
| Metrics looks at | What appears, rhythm, long sentences and repetitions | The story, rhythm, dialogue and repetitions |
| Two roots meet in | Passages | Scenes |

**The basic words.** On the left, what Long-form narrative says; on the right, what is read in any other work.

| In Long-form narrative | Basic |
| --- | --- |
| Para no perder a nadie por el camino | Para no dejar nada por el camino |
| Quién sale y cuándo | Qué sale y cuándo |
| Escenas juntas | Pasajes juntos |
| Cambio de escena (***) | Salto (***) |
| Canon | Material |
| La temporada | La obra |
| Plan del episodio | Plan, with the name of the first level |

**The same for all.** Árbol, Ramas, Raíces and Cuaderno are always called that. So are Buscar, Versiones, the chat, the comments, the author's voice, the Map and the Verse block.

## Design

The v1 design is in the design canvas (private), "Vivarium · v1 macOS": every screen in this document with its dropdowns and its states, on fourteen pages ordered by the flow. The first page has the scenario index, with links to the artboards where each one is shown.

- **Direction:** moss and paper. A single accent, moss, for selection, links, focus and mentions; ink fills the primary action. Prose is set in Literata at 18 px and the interface in the macOS system font.
- **Tokens:** `vivarium.css` defines Vivarium's own tokens (`--vv-*`) and re-assigns Kimen's (`--ki-*`), so the components are painted as Vivarium without touching their CSS. Screens carry no hand-written colors.
- **Dark mode:** the same tokens with other values and no pure black: window `#1B1C19`, paper `#161714`, moss `#88B897`. Paper is the darkest surface, and whatever floats gets lighter, with an edge of light. All text meets 4.5:1 or more. It is switched on with `class="vv-dark"`, `data-ki-theme="vivarium"` and `data-ki-color-scheme="dark"` on the window root.
- **Canvas pages:** 0 Index and foundations · 1 First launch · 2 Library and trees · 3 Write · 4 Review and publish · 5 Roots and map · 6 Voice, copy in the cloud and settings · 7 Dark mode · 8 Notebook and Metrics · 9 The work's documents · 10 Mobile version · 11 Logo · 12 Archive · 13 Any work.
- **Mobile version:** page 10 takes every screen to the iPhone and the iPad. On the iPhone the lateral becomes four tabs (Branches, Roots, Notebook and Tú) with the Tree at the start of Branches (its four pages in two columns and Views in one line that opens there), and the panel, Review and health rise in sheets; the Map opens Roots and the Metrics, the Notebook. On the iPad, lateral, part and panel as on the Mac, with the same bar.
- **Any work:** page 13 holds what the species decides, the tree's settings, a sample guide in Libre from the Zeed to publishing it, and the Tree's views when the work is not fiction. They are the same screens with other words: there is no piece that exists only for guides.
- **Visual rules:** what is selected is marked in moss or raised, never filled with ink. Ink fills only the primary action, one per screen. Red appears only on deleting. No Markdown in view. Short dates in Spanish («dom 13 dic»). Dialogs show the window behind.
- **Logo:** Copa, a paragraph that is the crown of a tree; the light word is the one being written. It is in the welcome, the connections, the library and the Mac's status bar, and in the welcome of the iPhone and the iPad. Under 32 px a simpler drawing of three lines is used.
- **Where the app differs from the canvas:** in the Map, pointing shows the description, a click redraws around the root and a double click opens it; the size is a slider that enlarges the whole app; a change of scene is written `***`; «Dónde estamos» shows today's words.

## Scenarios

v1 has 175 scenarios. The original writes them in Gherkin in Spanish so they also serve as acceptance tests; this copy has them in English Gherkin in [v1-scenarios.md](v1-scenarios.md), with the same IDs (E01–E175). In parentheses, the screen where each one happens. E164 does not apply.

Project health needs no scenarios of its own: each P15 check shows up as a notice with its fix and never prevents writing.

## The engine inside

The engine is a Rust core inside a Tauri app, and it stores nothing of its own that matters: the truth is in the Markdown files in the folder, and everything else can be deleted and recomputed. The interface, built in Angular with Kimen components and a separate text editor, only talks to that core.

The engine launches Claude Code and connects Codex; both read the work, but any change comes back to the engine as a proposal and is only written to the folder when the author accepts it.

> Diagram not included in this copy: "v1 architecture: UI, engine, AI and folder".

### Files and versions

- **A single git repository per author space.** Vivarium creates it, with permission, the first time it opens a space that is not one. That way the versions also capture the voice and the practice, and there is never a repository inside another. Text saves itself, a few seconds after the author stops typing.
- **Stable format.** Before saving, a formatter always leaves the Markdown identical for identical content. That way versions only capture real changes.
- **Versions without git in sight.** The engine groups changes into versions after a long pause, when a proposal is accepted and when a cycle is closed, which gets a name.
- **Outside changes.** A watcher detects when another program touches a file; the engine reloads and recomputes.
- **Copy in the cloud.** It is a private remote of the same repository. The engine uploads after saving each version and brings on opening the app, on coming back to it and with «Poner al día», in the background and without blocking writing. It never forces an upload and never rewrites what is already in the copy.
- **Joining changes.** Text, notes and documents are joined by paragraphs; roots and templates, by properties; decisions, by fields. Comments, conversations and the authorship log are united without asking. Only the same paragraph, property or field changed in two places reaches the author. The version not chosen is kept.
- **What stays out.** The regenerable index, the folders Vivarium does not use (`redes/`, `marca/`), files over 100 MB and a few device-only files under `.vivarium/`. Before the first upload it is checked that they are not in old versions either, because the history goes up too; if they are, what is sent is a second line of the same versions without them, and the author's history is never rewritten.
- **iPhone and iPad.** The engine carries git built in (libgit2), without depending on the system's `git` or on the Mac. The work lives in the app's folder, visible in Files.
- **No iCloud.** The copy does not connect if the folder is inside iCloud, because it can duplicate or rename the repository's files. Vivarium proposes moving it.

### Roots in OKF

Each root is a concept in [OKF 0.3](https://github.com/open-knowledge-format/open-knowledge-format/blob/main/SPEC.md): a Markdown file with a YAML header and a mandatory `type`. The whole work is an OKF package. The names on disk are in English; what the author reads is in Spanish and comes from data.

- **Template:** the `type` of a root is the id of its template, of the species or invented. A blank root has `type: Root`.
- **The base model in the file:** `title` is the name, `description` is the one line, `status` is the state, `x-vivarium-alias` the aliases, `sources` the parts the data come from and the body the free text.
- **Properties:** `x-vivarium-properties` is a list. Each has `name`, `holds` (`text`, `list`, `option`, `root`, `moment`, `who-knows` or `text-per-root`) and `values`. It is joined to its template by name, without case or accents, and the template gives the order.
- **Values:** each has `value` and, if needed, `since` (the path of the branch) and `source` (one of `sources`). Without `since`, it holds since always. There is at most one per branch, and the one before is not erased.
- **Moments:** `value` is the path of a branch or what the author wrote, and beside it goes what was understood, in `understood`: `kind` (`day`, `month`, `year`, `era` or `span`), `from`, `to` and `approximate`. If it is not understood, the text is kept and it does not come out on the Timeline.
- **Who knows:** each value is `{ who, value, since, source, planned, believes }`. `who` is the path of a root or `reader`; `value` is `knows`, `suspects` or `not-yet`; what is to come is in `planned`, with its `value` and `in` (the path of the branch), and without `in` it is undecided; `believes` keeps in one sentence what that person thinks until then. When the sentence where it happens is pointed out, `planned` becomes a value with its `since`.
- **Text per root:** each value is `{ of, value, since, source }`.
- **Connections:** `x-vivarium-connections` has `with` (which root) and `labels`, a list of `{ value, since }`. It is kept once, in the root it was made from, and the index shows it in both. If the connection has its own root, the label lives there: a relationship keeps `x-vivarium-label`, a list of `{ value, since }`, and «Entre» is a property that holds roots.
- **What is not known is not touched:** an unknown `holds` is shown as text and written back as it was.
- **Templates:** one file per template in `templates/`, inside the work, so they travel with it.
- **What was written in the format of before** (`x-vivarium-known-by`, `-unknown-by`, which becomes `not-yet`, `-between`, `-label` as plain text, `-fields`, `-links` with its labels and every fixed field of the kits) is read for ever and converted when that root is saved. `-hidden-links` and `-dismissed-links` stay. Before the first root of a work is converted, the engine saves a version («Antes de convertir al formato nuevo»). Opening and reading convert nothing. What cannot be converted stays under its old key and Health reports it.
- **Links:** ordinary Markdown links between roots. OKF does not count `[[wikilinks]]` as links.
- **Firm, draft and deprecated:** OKF's `status` field (`stable`, `draft`, `deprecated`). A root that is renamed or replaced during the migration becomes `deprecated` and points to the new one with `superseded_by`.
- **Who wrote it and who confirmed it:** OKF's `generated` and `verified` fields. What the AI proposes and the author accepts is marked as verified by them.
- **Where each fact comes from:** `sources` and footnotes pointing to the branch where it happens. Whether a fact is firm is not kept in each value: it is computed from the branch, so it becomes firm on publishing it, or on approving it if the tree's species says so. A fact without a branch follows the state of its root.

### The index and the graph, without AI

- **What it reads:** the headers and links of the roots, and the text of the branches.
- **What it builds:** nodes (roots and branches), declared edges (links, connections and properties that hold another root) and appearance edges (mentions). It stores them in an SQLite database inside `.vivarium/`, outside git and regenerable.
- **Mentions:** exact, whole-word search for the name and the aliases, with the branch and the paragraph of each occurrence. It is recomputed per paragraph while the author writes, so the underline is immediate. Dismissed mentions are remembered.
- **Discoveries:** each root with who knows says who and since which branch, secret or not. With the order of the branches, the engine answers "what does Theo know in chapter 4". With the reader it also compares each mention with its `since` and says what is named before it is explained.
- **Since when:** with the same order, the engine answers what each property and label is worth in a branch: the last value whose `since` is that branch or an earlier one. If a branch changes place, it is recomputed.
- **Metrics:** they are queries to the index. They need no AI and do not leave the computer.

### The AI: Claude Code and Codex with Vivarium's tools

- **Claude:** the engine launches the official Claude Code program, unmodified, in non-interactive mode and with the session the author opened through Anthropic's flow. Vivarium never reads, copies or stores Claude credentials.
- **Codex:** the engine launches the official Codex program, unmodified, with the ChatGPT session the author opened in it. Vivarium never reads, copies or stores its credentials.
- **Vivarium's tools:** a local MCP server that the engine offers to both models. It is used to read a branch's context, query the graph and propose: any change the author can make in the work, a comment, a draft or a voice change. The tools are listed in `docs/assistants.md`.
- **Nothing is written without the author.** The agents reach the work only through Vivarium's tools, and none of them writes. Every change arrives as a proposal and is applied when it is accepted.
- **Just-enough context:** instead of rereading the whole bible, the agent receives the roots that appear in the branch and their neighbors in the graph, with the values that hold in that branch. If it needs more, it asks for it through the tools.
- **Layered judgment:** the species brings the craft and the copy-editing, the author brings their voice and each work its tone. If they clash, tone wins, then voice and finally craft. Copy-editing goes last.
- **Each task, its model:** chat, draft, the three readings, close and import. By default everything goes to Claude except the first reading (Content, or Story in Long-form narrative), which goes to Codex if it is connected.

### Comments

- They are stored outside the prose, one file per branch, in `.vivarium/leaves/`.
- Each one is anchored by the exact quote plus a few words before and after it. If the quote is no longer there, the comment becomes detached. The anchoring research is in earlier research notes, not in this repository.
- They keep their message thread and their status: open, accepted, or rejected with a reason.

### Decision log and voice

- **Log:** `.vivarium/decisions.jsonl` records, never deleting anything, every acceptance, every rejection with its reason, every draft and every rewrite. For each fragment it says whether the author wrote it, whether the AI proposed it and they accepted it, or whether the AI drafted it and they rewrote it. It goes up with the copy in the cloud (P25), so that it is the same on every device.
- **Voice:** lives in the author space, with the current voice and the ideal voice per kind of writing and a dated log. When a cycle is closed, the agent compares what the author wrote and accepted with the two voices and proposes changes, quoting passages. With "Polish my voice" off, it proposes nothing toward the ideal voice.

### Spelling, norm, craft, listening, dictation and health

- **Spelling:** local and without AI. It uses the system's Spanish checker, the names and aliases of the roots, and the custom dictionary.
- **Dictation:** Parakeet, running locally, in its multilingual version, which understands Spanish. It writes into the active field. The audio is neither stored nor sent off the computer. On iPhone and iPad it is the system's.
- **Health:** AI-free checks on opening and in the background. It checks that the work has its structure, that every root has valid YAML and properties that are understood, that links resolve and that there are no repeated aliases. A root without `type`, or with one of no template, is not an error: it shows as blank. Also that Claude Code responds with an open session, that Codex's permission is still valid, that the dictation model is downloaded and that the index is up to date.
- **Norm and craft:** the norm rules and the craft metrics are deterministic. The engine computes them per part while the author writes, and they do not leave the computer.
- **Listen:** uses the macOS system voices. Reading goes through neither the AI nor the network.

## On-disk format

Everything the author creates is Markdown files readable without Vivarium; only `.vivarium/` stores app-specific things. The work stays in its usual folder and the migration reorganizes its interior.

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
├── redes/  marca/                outside Vivarium, not touched
├── vivarium.yml                  marks the folder as an author space
└── .vivarium/                    space.json (dictation, appearance), voice.json, agent/ (models per task, memory)
```

### A work

```text
tidewater/
├── index.md                      okf_version "0.3", title, x-vivarium-kit and -form; the tree's state and the day it was archived
├── zeed.md                       type: Zeed
├── tone.md                       type: Tone
├── outline.md                    type: Outline
├── where-we-are.md               type: State
├── species.md                    type: Species, this tree's copy with its settings
├── templates/character.md        type: Template, one per file
├── roots/
│   ├── characters/nora-vance.md
│   ├── relationships/nora-iris.md
│   ├── secrets/old-messages.md
│   └── places/ objects/ events/ references/ …
├── branches/
│   └── ep3-harvest-festival/
│       ├── branch.md             type: Branch, the level's own text (the episode plan)
│       └── ch-05-iris/
│           ├── branch.md         type: Branch, with its guide
│           ├── part-1.md         type: Branch, published
│           └── part-2.md         type: Branch, draft
├── material/                     type: Material, one file per thing; <name>.assets/ beside it
├── notebook/                     decisions/, revisions/, notes/, one file per entry
├── archive/                      pre-migration originals, deprecated
└── .vivarium/                    outside the OKF package
    ├── index.sqlite              regenerable, outside git
    ├── leaves/                   comments, one file per branch
    ├── conversations/            the work's chats
    ├── metrics-set-aside.json    the questions of the metrics the author has set aside
    ├── spelling-ignored.json     whether spelling is off in this tree
    ├── publication.json          the publications of the whole work
    └── decisions.jsonl           decision log
```

`index.md` and `log.md` are reserved names in OKF; that is why a level that holds others keeps its text in `branch.md`. A file attached to a part or a root goes beside it, in `<name>.assets/`.

A branch has a title, a text, a place and an order, and it can hold others. It carries nothing else of its own: no number, no kind, no state, no date. Everything else is data that is there only when given: the level (`x-vivarium-level`, an id that does not change when the level is renamed), a name (`x-vivarium-name`), a number, a state, a narrator, a planned date, a cover. No code knows a kind of branch. Nesting has no fixed limit in the engine; the names go by depth, the settings name up to three, and a deeper branch takes the name of the deepest one named. A number is shown only when the work's data asks for numbers at that level and the branch does not say otherwise. A level without a number such as the eve of *Tidewater* is not shipped by any species: a work that has it keeps it in its own `species.md`, and nothing is lost.

A work with no `templates/` uses its species' until the author changes one or a root is converted. A work with no `species.md` reads its species from the kit; the name of the outline and `.vivarium/types.json` are read and move to `species.md` when the author changes a setting of the tree. What a species does not say takes Libre's value.

### Example: a character

```markdown
---
type: Character
title: Theo
description: Nora's neighbour. He learns things before he is told.
status: stable
x-vivarium-alias: [Theo]
x-vivarium-properties:
  - name: Cómo habla
    holds: text
    values:
      - value: He jokes when something matters to him
  - name: Barca
    holds: text
    values:
      - value: A blue boat
        source: p3-1
      - value: A grey boat
        since: ../../branches/ep4-first-frost/ch-08-nora/part-3.md
        source: p8-3
x-vivarium-connections:
  - with: ./nora-vance.md
    labels:
      - { value: neighbours }
sources:
  - id: p3-1
    resource: ../../branches/ep2-winter-concert/ch-03-iris/part-1.md
  - id: p8-3
    resource: ../../branches/ep4-first-frost/ch-08-nora/part-3.md
generated: { by: "human:author", at: "2026-12-08" }
---

He asks for no explanations. He stays close and waits to be given them.
```

### Example: a relationship

```markdown
---
type: Relationship
title: Nora and Iris
status: stable
x-vivarium-label:
  - value: they look for each other in the dark
x-vivarium-properties:
  - name: Entre
    holds: root
    values:
      - value:
          - ../characters/nora-vance.md
          - ../characters/iris-calloway.md
  - name: Cómo lo nombra
    holds: text-per-root
    values:
      - of: ../characters/nora-vance.md
        value: She does not name it
      - of: ../characters/iris-calloway.md
        value: She names it and asks for more
sources:
  - id: p3-1
    resource: ../../branches/ep2-winter-concert/ch-03-iris/part-1.md
---

Nora sees the old messages on Iris's screen.[^p3-1]
```

### Example: a secret

```yaml
---
type: Secret
title: Iris keeps Nora's old messages
x-vivarium-properties:
  - name: Quién lo sabe
    holds: who-knows
    values:
      - { who: ../characters/iris-calloway.md, value: knows }
      - { who: ../characters/nora-vance.md, value: knows, since: ../../branches/ep2-winter-concert/ch-03-iris/part-1.md }
      - who: ../characters/theo.md
        value: suspects
        since: ../../branches/ep4-first-frost/ch-08-nora/part-3.md
        planned: { value: knows, in: ../../branches/ep5-thaw/ch-10-nora/part-1.md }
      - who: ../characters/june.md
        value: not-yet
        planned: { value: knows }
        believes: That the messages were deleted long ago.
---
```

### Example: a template

```markdown
---
type: Template
title: Ingrediente
x-vivarium-id: Ingrediente
x-vivarium-group: Ingredientes
x-vivarium-icon: wheat
x-vivarium-properties:
  - { name: Cuánto, holds: text, shown-at-creation: true }
  - { name: Se guarda en, holds: root, accepts: [Tecnica], how-many: one, help: Where it keeps, shown-at-creation: false }
---
```

The `x-vivarium-id` never changes; the author's own templates get theirs from their first name.

### Example: the species of a tree

```markdown
---
type: Species
title: Libre
x-vivarium-species: free             # long-form-narrative | poetry | short-prose | free | an unknown one, left as it is
x-vivarium-levels:                   # from the outside in
  - { id: n1, singular: Bloque, plural: Bloques, gender: masculine, numbered: true }
  - { id: n2, singular: Tema, plural: Temas, gender: masculine, numbered: true }
x-vivarium-numbers: "3.2"            # or none
x-vivarium-outline-name: Índice
x-vivarium-material-name: Material
x-vivarium-released: together        # or installments
x-vivarium-firm-at: approve          # or publish
x-vivarium-goes-out: all             # or text
x-vivarium-dash: list                # or dialogue
x-vivarium-zeed: [De qué va, Para quién, Qué se lleva quien lo lea]
x-vivarium-tone: [Cercanía, Detalle, Ritmo, Humor]
x-vivarium-readings: [Contenido, Escritura, Corrección]
---
```

### Example: a verse and a block that does not come out

```markdown
Flour on the window sill,\
the dough asleep under a cloth,\
and nobody in a hurry.

<!-- vivarium: only-me -->
- [ ] Ask how long the dough rests in August
```

A line `<!-- vivarium: only-me -->` or `<!-- vivarium: goes-out -->` goes before a block that does not do what its species does. A verse is a paragraph whose lines end in a hard break (`\`).

### Example: a part

```markdown
---
type: Branch
x-vivarium-level: part
status: draft
x-vivarium-order: 2
---

Prose, with no tool markup: mentions and comments are outside. It only carries something else if the author inserts a block (P20), always in Markdown.
```

A published part has `status: stable` and the date in `x-vivarium-published`. In a work that comes out all together, an approved text also carries `x-vivarium-approved: YYYY-MM-DD`, the day it was approved; going back to draft removes it. The Mac and the phone both read and write it, through the engine; no other work gets the line.

### Example: a view of roots and a chart

````markdown
```vista
raices: secretos
forma: tabla
```

```grafica
tipo: barras
titulo: Escenas por personaje
datos:
  Nora: 41
  Iris: 33
  Theo: 23
```
````

## How the interface connects to the engine

The interface does not read files or talk to the models: it asks the engine for things and listens to its notifications. This tells the design what data each screen has and what can change while it is being looked at.

| Screen | Asks the engine for | The engine notifies it of |
| --- | --- | --- |
| P1 Connections | Status of Claude Code, Codex and the dictation model; sign in; download the model | Connection changed, download progress |
| P2 Library | Author space, list of trees with their "Where we are", state and next planned delivery; change the state, archive, recover and delete | Work changed outside Vivarium |
| P3 New tree | Species with levels, questions and templates; the plural and article proposed for a level; create the tree | Zeed and proposed roots while the conversation goes on |
| P4 Import a tree | Folders not in the Library; add one that is a tree; inventory, plan, proposals per group; apply | Progress per step, conflicts, final report |
| P5 Workspace | Tree of branches and roots, branch text, mentions and spelling errors in the visible text; add, group and reorder; set the planned date; header image | Mentions and errors recomputed per paragraph, save done, external changes grouped, AI status |
| P6 Root | Properties with their values and since when, what holds in a branch, text, mentions by chapter, connections and history; add, change and remove a property; connect two roots and create the connection's root; change template; undo | New proposal on this root; the branch of a «Desde» or a linked root is gone |
| P7 Chat | Conversations: search, rename, pin, delete; send a message with the branch and the selection | What the AI is reading, answer text as it arrives, proposal cards, usage limit |
| P8 Review | Compute what needs no AI and fix it; launch the species' readings; accept, reject, reply | Warnings right away, each comment as it is created, detached comments |
| P9 Draft | Request a draft or another version; accept or discard | Text as it arrives, the draft note |
| P10 Publish | Mark as published; copy for publishing; save as HTML and PDF; the header image | What is still open, and whether there are changes since the last reading |
| P11 Close | Grouped proposals; apply the accepted ones | Named version saved |
| P12 Maps | Nodes and edges, whole or of a chapter, with the label that holds there and where each line comes from; what each one knows | Graph recomputed |
| P13 Metrics | Questions, counts per part, what is named before explained, rhythm, long sentences, repetitions, dialogue if the species measures it | Counts updated while writing |
| P14 Voice | Traits, ideal voice, distance and log; edit; search passages; answer a proposal | Voice proposals from the close |
| P15 Health and settings | List of checks and their fix; read and change settings | Health changed |
| P16 Notebook and Calendar | Decisions, revisions and notes; keep a conversation; a month's deliveries, change dates, approve, undo | Date or state changed, new revision, note saved or not |
| P17 Timeline | What has a date and what does not, with its scale; understand a written date; change a date | A date changed; the view starts or stops having something to show |
| P18 Material | The list by class and where each thing is used; add a file, a link or a recording; search; attribute a line; quote; remove | Progress of a transcript, a page that could be kept, a file that cannot be read |
| P19 Outline | Episodes, chapters, parts and threads with their summaries; change a summary or narrator; add and move a part, undo | The outline changed from Text or from the AI; a move breaks the chronology |
| P20 Insert | Keep an attachment; the roots of a view; whether a block comes out, and change it; copy without those that do not | A root in the view changed |
| P21 Add to a root | Near and recent roots; properties and what they say; add, create and undo | The data exists already or the card says otherwise |
| P22 Discoveries | The moments in order; the history of a root; place, change and remove a moment; what each person knows on reaching a part; what does not fit | Who knows changed, or a part moved, was deleted or published |
| P23 Approve | Approve a part, with or without a second reading; stop it; undo | Where the reading is, each comment, approved part changed |
| P24 Search | A word or sentence in the whole work, with counts; more results; recent searches and forget them | Results as they arrive, a file that cannot be read, a result that changed |
| P25 Copy in the cloud | The sign-in code and cancel it; connect an address; find an existing copy; bring the space; bring up to date; latest changes; choose between two versions; recover a tree; disconnect | State and changes to upload, permission granted or expired, progress, changes brought, two versions of a passage, a file that does not fit |
| P26 Templates | The tree's templates and how many roots use each; create, duplicate, rename, delete, copy to another tree and return to the species'; add, sort, change and remove a property; preview a change of what it holds; undo | A template changed outside or on another device |
| P27 Publish the work | How much is approved; what comes out and what stays; save the work and cancel; mark as published; what changed since | Progress, saved or failed, a text changed after publishing |
| P28 Species and tree settings | The species with all its names; change a name, level or rule; add and remove a level; gain and keep on changing species, and change it; undo | Names changed: the interface composes them again; an unknown species |

Two rules for the design. Nothing the AI does blocks the editor: writing remains possible while it reviews or drafts. And anything that comes from the engine may take time, so every area with data needs its loading state.

## Kimen: what to use and what is missing

Kimen covers the controls and surfaces of v1; what it lacks is the editor. The first inventory (29 components) came from an old local copy. The application uses Kimen 0.17.0, which has about 160 components or more and covers the tree, panels, menus, popovers, notices, the change view and the chat. Before using a component, read its contract (`kimen.dev/llms/<tag>.md`) and respect its "when not to use it". For recordings, images, files and transcripts, Kimen's components are used (`ki-audio`, `ki-transcript`, `ki-voice-input`, `ki-file-upload`, `ki-file-card`, `ki-image`, `ki-lightbox`, `ki-citation`), except where they cannot show the application's own media.

| Vivarium need | Kimen component |
| --- | --- |
| Actions (Accept, Reject, Review, Connect) | `ki-button`; `ki-icon-button` for icon-only ones, such as the microphone |
| Connection, work, proposal and comment cards | `ki-card` |
| A comment's label, a part's status, a tree's species | `ki-badge` |
| Health and connection dot | `ki-status` |
| Notices that stay (usage limit, dropped connection, conflict) | `ki-alert` |
| Confirm publishing, choose a version after an external change | `ki-dialog` |
| Branches and Roots, Chat and Comments, Current and ideal voice | `ki-tabs`, `ki-tab`, `ki-tab-panel` |
| A root's properties, search box, chat box | `ki-input`, `ki-textarea` |
| Model per task, what a template starts with, form of the work | `ki-select`, `ki-option` |
| Polish my voice and other toggles | `ki-switch` |
| Readings chosen in Review | `ki-checkbox` |
| Dictation model download, migration, AI working | `ki-progress` |
| A root's mentions, voice log, migration report, health | `ki-list`, `ki-list-item` |
| Scrolling panels | `ki-scroller` |
| Icon hints and the "?" on each term | `ki-tooltip` |
| A button that waits | `ki-button` with `loading` and `loading-label` |
| Loading gaps | `ki-skeleton`, with the 2.4-second breathing of `vivarium.css` |
| Saving, searching | `ki-spinner` |
| Card on hovering over a view | `ki-popover` |

**What is built inside Vivarium and moves to Kimen if it turns out generic**

- The text editor. TipTap on ProseMirror, as decided in August, with its own layers for mentions, spelling errors, comments and draft blocks. Styled with the `--ki-*` tokens.
- The tree of branches and roots, collapsible and keyboard-operable.
- The three-column layout with panels that collapse and change width.
- Menus and popovers: the selection bar, the "/" menu, the handle of a block, the card «Añadir a una raíz» and the preview of a mention. They are built with `ki-menu` and `ki-popover`.
- Transient notices («Propuesta aplicada», «9 (I), el martes 22 · Deshacer»), built with `ki-toast`.
- The change view of a proposal: what is removed and what is added.
- The chat thread, with text that arrives little by little.
- The map, drawn separately and colored with the tokens.
- The Listen player, floating over the editor.
- The charts of Metrics (who appears and the rhythm and dialogue bars), the Calendar and the Journey and Board of the Outline.
- The dark theme: `.vv-dark` re-assigns Vivarium's tokens and, with `data-ki-theme`, Kimen re-derives its own on that element.

## Decisions and risks

The product owner took the decisions in this table on December 8, 2026. The open ones carry a proposal that holds as long as nothing else is decided.

| Topic | Decision |
| --- | --- |
| v1 bar | Keep writing *Tidewater* inside Vivarium, without Claude Docs or Claude Code |
| Way of building | The complete cycle, thin, from day one; then each piece is polished |
| Code | New open source repository, with code, documentation and commits in English and no AI attribution; an earlier private prototype stays as a reference |
| Technology | Tauri, engine in Rust, interface in Angular 22 with Kimen, editor on the core of TipTap |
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
| Out | Vivarium accounts, publishing from the app, social media and brand |
| Names in the interface | Botanical, in Spanish, with a "?" that defines each term: Semilla, Raíz, Árbol, Rama and Especie (formerly Kit). Hoja and Bosque are not used in v1 |
| Additions from the research | Listen, norm rules without AI, craft metrics per part (in Metrics and in Check), reading time and planned date without notices |
| Navigator | "+" to add and group, and reordering by dragging, in Branches and in Roots |
| Appearance | Light, dark or system, with the same tokens |

**Decided while reviewing the document, unless the product owner says otherwise:**

- **Git:** a single repository for the whole author space, created by Vivarium with permission, because the author's folder is not one yet.
- **Migration:** tailored to the author's current folder format; the general importer is out of v1.
- **Versions:** consulted and restored per branch, from ⋯ › Versions. Rolling back the whole work only exists to undo a migration or recover a deleted tree (P25).
- **Text formatting:** every kind of Markdown block and mark the editor can model, links included (12 December). No underline.

Decided on December 8, preparing the repository:

- **Vision.** Vivarium serves any kind of document and editorial project. Everything particular to fiction (root templates, shape of the branches, what each character knows, dialogue metrics) lives in the species as data, never in the engine's code.
- **Architecture.** A modular monolith with the core isolated: interface → app (Tauri) → engine → core in pure Rust, without input or output. The files are the only truth and SQLite is a cache that can be rebuilt. There is a single write path, in the `store` module. The AI stays outside: it reads and proposes over MCP. No plugins, no event bus.
- **Interface.** Angular 22, with components from Kimen. What is generic and missing is added to Kimen; what is Vivarium's own is an Angular component.
- **Norm.** The orthotypographic rules go with the language of the work, not with the species.
- **Format on disk.** Folders and keys with English names.

Decided on December 13, on reviewing the app:

- **Navigation.** The lateral has three modes and never disappears. The bar only carries the actions of what is open. Voice, practice guide and settings go to the author space's menu.
- **Panel.** Chat and Comments. Review, Versions and the map's detail take it for a while.
- **One source.** What each character knows is computed from «Quién lo sabe» in each root.
- **Calm.** No fixed counters, «sin IA» as neutral and Health only when something asks to be put right.

Decided on December 20: v1 works on iPhone and iPad too, with page 10 of the canvas.

Decided on December 24 to 27:

- **Logo** Copa; **a single Review**; the Tree fixed at the top of the lateral; **every block, also in a part**; add to a root; views that are touched; metrics with questions; waits; the assistant in focus mode; the voice by traits; the state of a tree; "Import", not "bring"; approve.
- **Copy in the cloud** (26th): part of v1, with GitHub and without iCloud. Sharing the work with another person stays out.
- **Roots for any work** (26th): the base model carries only what joins any root with the work; templates propose the rest. «Desde cuándo» is in v1. Thread and Group became templates of Long-form narrative.
- **The species decides, not the app** (26th): Libre, for any text, is in v1.
- **Publishing a work that comes out all together** (26th): each text is approved, its facts become firm then and the work is published once, whole.
- **What comes out on publishing** (26th): Long-form narrative publishes only the text; Libre everything but the notes to oneself; both can change it block by block.
- **Canon becomes Material** (26th). It goes up to the copy like everything else (decided on the 27th).
- **Views in the Tree** (27th), in one line that opens and folds. **Discoveries and Calendar** are the new names of who-knows-what and deliveries. **Discoveries counts moments** (27th): the table was hard to read; where each one will find out is kept in the root and the Outline shows it.
- **The license** is Apache-2.0 (8th).
- **The form of a work** is how it comes out: a novel in chapters or a serial in installments.
- **Order, groups and date on disk.** A group of roots is a subfolder of its template. The order set by dragging goes in `x-vivarium-order`, without renaming the file. The planned date goes in `x-vivarium-planned`.
- **The AI on iOS** (20th). Claude and Codex run on the Mac. The phone sends what the author asks and gets the proposals back.
- **What is set aside in Metrics** is kept in `.vivarium/metrics-set-aside.json`.
- **Signing in to GitHub.** A GitHub App, `vivarium-app`, that only reaches the repositories the author gives it, with the code typed in the browser.

**Open, with a proposal**

1. **Species skills.** Proposal: Long-form narrative brings generic craft and copy-editing, and the author's own skills take precedence when they exist.
2. **Similar marks.** Registered marks similar to the name Vivarium or the symbol Copa have to be checked before publishing the app.

**Risks**

- **Codex access.** Vivarium launches the author's own Codex, with its session. If OpenAI's terms or the program change, it will be necessary to look for another way in.
- **Anthropic's terms.** The Claude Code route is the one allowed today; if that changes, it will be necessary to move to an API key.
- **Claude Code in the author's folder.** It would run the hooks and MCP servers that are in that folder. That is why each run works in a private folder of its own, with none of the program's own tools and only Vivarium's.
- **Comments that survive editing.** It is the hardest technical piece. A detached comment is preferable to a misplaced one.
- **The editor regenerates the Markdown.** If the formatter is not stable, the versions fill up with noise; each new block needs its test of saving and reopening without changes.
- **Outside changes.** They are found by looking now and then, so a change can land between two looks. That is why each save compares the file on disk with what it was based on, and an outside edit is never overwritten.
- **The migration.** The AI may extract a fact wrongly; that is why it is reviewed by groups before applying.
- **Dictation in Spanish.** Parakeet's quality has to be measured with the author's own voice.
- **GitHub's rules** forbid sexually graphic content, also in text, with some margin for art, and do not say what happens in private repositories. That is why another service is allowed from the start and each device keeps the whole work.
- **iOS does not work in the background.** On leaving the app there are a few seconds to upload; what does not arrive waits for the next time.
- **Size.** Twenty-eight screens, 175 scenarios, on Mac, iPhone and iPad. Each piece starts in its minimal version.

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
| Abrir árbol / Nuevo árbol / Importar árbol / Añadir árbol | Open tree / New tree / Import tree / Add tree |
| Idea / En curso / En revisión / En pausa / Terminado | Idea / In progress / In revision / On hold / Finished (states of a tree) |
| Archivar / Archivados / Recuperar / Eliminar | Archive / Archived / Recover / Delete |
| Crear el árbol | Create the tree |
| Aún no hay árboles | No trees yet |
| más adelante | later |
| Narrativa larga / Libre / Poemario / Texto breve / Guion / Escritura técnica | Long-form narrative / Free / Collection of poems / Short text / Script / Technical writing (species) |
| novela por capítulos / serie por entregas | novel in chapters / serial in installments (forms) |
| Tu voz / Voz actual / Voz ideal | Your voice / Current voice / Ideal voice |
| Pulir mi voz | Polish my voice |
| Guía de práctica / Bitácora de práctica | Practice guide / Practice log |
| Ajustes | Settings |
| Tono | Tone |
| Escaleta | Outline (scene-by-scene step outline) |
| Dónde estamos | Where we are |
| Plan del episodio | Episode plan |
| Descubrimientos / Momentos / Recorrido / Sin decidir dónde | Discoveries / Moments / Journey / Not decided where |
| Árbol / Ramas / Raíces / Cuaderno | Tree / Branches / Roots / Notebook (the lateral) |
| Decisiones / Revisiones / Calendario | Decisions / Revisions / Calendar |
| Cronología / Material (Canon) / Vistas | Timeline / Material (Canon) / Views |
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
| Al momento, sin IA / Que la lea la IA | Right away, without AI / Have the AI read it |
| Historia / Escritura / Corrección / Tuyo | Story / Writing / Correction / Yours (readings and comment labels) |
| Aprobar / Dar por aprobada / Segunda lectura | Approve / Take it as approved / Second reading |
| Aprobar sin esperar / Aprobar sin lectura | Approve without waiting / Approve without a reading |
| Marcar como publicada | Mark as published |
| Cerrar ciclo / Terminar | Close cycle / Finish |
| Ciclo cerrado: capítulo 5, parte II | Cycle closed: chapter 5, part II |
| Prevista: vie 12 dic | Planned: Fri 12 Dec |
| Leyendo: … | Reading: … |
| Aceptar / Rechazar / Editar / Responder | Accept / Reject / Edit / Reply |
| Ir a la raíz | Go to root |
| Pedir otra versión / Descartar | Ask for another version / Discard |
| norma, oficio, voz, tono, continuidad, gusto | norm, craft, voice, tone, continuity, taste (comment labels before 24 December 2026; older comments keep them) |
| error / estilo | error / style (reasons for rejecting a comment) |
| abiertos / resueltos / sueltos | open / resolved / detached (comment filters and section) |
| Oficio de esta parte | Craft of this part |
| Arreglar los 3 | Fix all 3 |
| Copiar el texto para publicar | Copy text for publishing |
| Parte (II) copiada · unos 7 min de lectura | Part (II) copied · about 7 min read |
| Propuesta aplicada | Proposal applied |
| La historia / La escritura (Metrics tabs) | The story / The writing |
| Verlo / Está bien así | See it / It is fine like this |
| Recorrido / Tablero / Vista / Texto | Journey / Board / View / Text (the Outline and the documents) |
| Me gusta así / Quiero cambiarlo / La distancia | I like it like this / I want to change it / The distance |
| Consultar / Desactivar la ortografía | Look up / Turn off spelling |
| Añadir a una raíz / Propiedad / Cita / Alias | Add to a root / Property / Quote / Alias |
| No sale al publicar | Not in what is published |
| menciones por nombre y alias | mentions by name and alias |
| Claro / Oscuro / Como el sistema | Light / Dark / System |
| Copia en la nube / Conectar / Poner al día / Desconectar | Copy in the cloud / Connect / Bring up to date / Disconnect |
| Traer mi espacio / Recuperar el árbol | Bring my space / Recover the tree |
| Tus dispositivos / Últimos cambios / Qué se sube | Your devices / Latest changes / What is uploaded |
| Plantilla / Propiedad / En blanco / Tuyas / Sin plantilla | Template / Property / Blank / Yours / No template |
| Editar las plantillas… / Añadir una propiedad / En una línea | Edit the templates… / Add a property / In one line |
| Desde siempre / Desde / Cambia en otro momento | Since always / Since / It changes at another moment |
| Lo sabe / Lo sospecha / Todavía no / Quien lee | Knows / Suspects / Not yet / The reader |
| Publicar la obra… / Solo lo aprobado / Todo lo escrito | Publish the work… / Only what is approved / Everything written |
| Aprobar / Aprobada / Borrador / Publicada | Approve / Approved / Draft / Published |
| Ajustes del árbol / Cambiar de especie… | Tree settings / Change species… |
| Índice / Escaleta / Temario | Table of contents / Outline / Syllabus |
| Todo junto / Por entregas | All together / In installments |
| Que salga / Solo para mí / No sale al publicar | Let it out / Only for me / Not in what is published |
| Verso | Verse |
| Material / Añadir material… / Citar en … | Material / Add material… / Quote in … |
| De dónde sale cada cita | Where each quote comes from |
