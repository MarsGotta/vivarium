---
source: Private product specification by the product owner ("Vivarium · v1"), translated to English and de-identified for this repository
date: 2026-12-08
---

# Vivarium · First version

2026-12-08 · Product owner

## What Vivarium is and what v1 has to achieve

Vivarium is a desktop application for writing alongside an AI editorial team, with the works stored as Markdown on the writer's own computer. v1 is done when the author can keep writing their serialized novel *Tidewater* inside Vivarium, with everything they use today, without going back to Claude Docs or Claude Code.

This document is the brief for the agent that designs the interface with Kimen. It describes what is seen, what has to happen in each case and how the engine works underneath, so that the design fits what the engine can do. The design is already done: the Design section points to the canvas.

**Who v1 is for.** One person: the author, who writes serialized fiction in Spanish under a pen name and publishes it online by hand. There are no Vivarium accounts, no sync across computers, and no several people working at the same time.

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

Vivarium speaks in botanical language, the same that Zeeds, the future reading network, will use. The interface uses the Spanish names; code and files use the internal names. In the interface, each term carries a "?" icon with its definition and sits next to a concrete word («Ramas · Episodios, capítulos y partes», "Branches · Episodes, chapters and parts"; «Raíces · Fuente de la verdad», "Roots · Source of truth"). The welcome screen introduces Árbol, Semilla, Rama, Raíz and Especie in "How we talk here". Verbs stay plain: write, review, publish. In v1, Hoja (leaf) and Bosque (forest) are not used: on screen the app says «comentario» (comment) and «donde publiques», without naming any platform.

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
- Searching the whole work, without AI.
- Notes in the Notebook, with the conversations of the chat that were kept.
- An optional header image on each part, and saving the part as HTML and PDF.

**Out of v1**

- Publishing directly from Vivarium. The author copies the text from the editor and publishes by hand.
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

Step 5 ends outside Vivarium: the author publishes where they usually do and comes back to mark the part as published, which opens the cycle close. Chat, roots, maps, metrics, voice and health open at any step without leaving the work.

## Navigation

Every thing has a fixed place. The lateral never goes away, with the Tree fixed at its top and three tabs below it, and the bar at the top carries Map, Metrics and the actions of what is open. The first version was decided on 13 December 2026, and this one on the 24th, after using the app.

- **Bar:** back and forward, where you are (tree, section and item), Map and Metrics always in view, and the actions of what is open, all with text. Review, Draft and Mark as published only come out with a draft part open. There is no "More views" menu.
- **Lateral:** at the top, Search (P24) and the Tree, always fixed: Zeed, Tone, Outline and Where we are. Below it, three tabs. When it scrolls, the Tree, the tabs and the header of the current group stay at the top.
  - **Branches,** to write: the episodes, chapters and parts.
  - **Roots,** the world of the work: the views Timeline, Who knows what and Canon, and below them the roots by type, with a search box.
  - **Notebook,** the memory of the work: Decisions, Revisions, Notes and Deliveries.
- **Centre:** what is opened from the lateral or the bar, be it a part, a root, a view or a page of the Notebook.
- **Panel:** Chat and Comments. Review, Versions and the detail of the map take it for a while, and then it returns.
- **Status bar:** saving, AI and dictation. It only shows notices that ask for something.
- **The author space:** at the foot of the lateral, a menu with Library, Your voice, Practice guide and Settings, which belong to the author space and not to the work.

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

v1 has twenty-four screens or panels, and the workspace of a work (P5) is where almost all the time is spent. Each entry says what it is for, what is seen, what can be done and which states need to be designed. The identifiers (P1, P2…) are the ones the scenarios use.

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
- **What is seen:** the name of the author space (the author's pen name) and one card per tree with its title, its state, its Kit, the first line of "Where we are" and the next planned delivery, if there is one.
- **Actions:** Open tree, New tree, Import tree, Your voice, Practice guide and Settings.
- **State of a tree:** Idea (loose notes), In progress, In revision (the text is whole and is being polished), On hold (left on purpose) or Finished. It is changed from the card itself and can be undone. The author always sets it: a new tree is born as an Idea and, when its first part is written, a line proposes moving it to In progress. The states are told apart by the shape of their symbol, not by its colour.
- **Sorting:** by last use, by state or by name. By state the trees come out in groups: In progress, In revision, Idea, On hold and Finished; the empty groups do not come out. It remembers the last choice.
- **Archive:** takes the tree out of view without asking, with Undo. The folder does not move and the tree keeps its state. The view Archived has Recover and Delete.
- **Delete:** an alert says what goes with it (texts, roots and conversations) and that the folder goes to the Mac's Trash. It offers Archive as a way out, and the focus starts on Cancel. The whole folder goes to the Trash or none of it does.
- **First time:** it asks where the works live. The author picks a folder that already exists or creates a new one. If the folder does not keep versions yet, Vivarium asks permission to start.
- **States:** empty library ("No trees yet", inviting them to start one by conversing), work that is no longer in its folder, work with changes made outside Vivarium, no archived tree, and a tree that could not be deleted.

### P3 · New tree

- **Purpose:** start a work by talking, not by filling in a form.
- **Step 1:** name, Kit and form of the tree. In v1 only the Long-form narrative Kit is active; Poetry, Short story and Technical writing appear as "later". Forms of Long-form narrative: novel in chapters and serial in installments.
- **Step 2:** a full-screen conversation. The AI asks what the work is about and what the author wants to tell. To one side, the Zeed takes shape and cards of proposed roots appear (characters, places), which are accepted or discarded. Dictation is available.
- **Exit:** Create the tree, once there is a Zeed. Vivarium creates the folder, the first accepted roots and the first save.
- **States:** no AI connected (created with a blank Zeed), abandoned conversation (can be resumed).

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
- **Left column, the lateral:** the fixed Tree and the three tabs (see Navigation). In Branches, the episodes, chapters and parts; only the parts show their status (draft or published). When it scrolls, the current episode stays fixed at the top.
- **Adding and reordering:** Branches and Roots have a "+". In Branches it adds an episode, a chapter or a part; in Roots, a root of any type or a group within a type (for example "High school" in Characters). Hovering over an episode, a chapter or a group reveals its own "+". Everything is reordered by dragging the handle, or with ⌥↑ and ⌥↓. A published part does not move, and dragging a root to another group does not change its type.
- **Centre, the editor:** the branch title, its status, its reading time, its planned date, the action Approve (P23) and the text. A minimal bar appears on selection (bold, italic, Comment, Add to a root, Ask the AI, Listen, Mark as "this is it"). With "/" or with the "+" of the margin a block is inserted (P20).
- **Right column, panel:** tabs Chat and Comments, 340 px wide, which folds by itself only below a window of 1200 px. Review, Versions (from ⋯) and the detail of the map take it for a while, and then it returns to the chat. Versions lists the branch's versions, automatic and named; each one can be read without editing, and Restore creates a new version with that text without deleting any.
- **Top bar:** back and forward, where you are, Map and Metrics, and the actions of what is open, always with text. In a draft part: Review, Draft and Mark as published; Close cycle is in ⋯. In a root: Ask the AI, and Map opens around it. Timeline, Who knows what and Canon are opened from Roots.
- **Status bar:** saving, the misspellings of the open part, the state of the AI and dictation. Vivarium's mark says how the AI is: still when it is ready, moving when it works, and with its word in outline when writing without AI. Health only appears when something asks to be put right; there are no fixed counters.
- **Focus mode:** hides the columns and leaves only the text. On the right stays Vivarium's mark, which almost goes out while writing and returns when the pointer moves. A click, or ⌥⌘J, opens beside it a card with the same conversation of the panel, without moving the text. If a sentence is selected, the question is about it. A proposed change only enters the text with Apply, and ⌘Z undoes it. With the card closed, the mark moves while the AI thinks and a dot says that there is an answer. In a narrow window the card goes to the foot. Without AI the mark comes out in outline and offers Connect.
- **Right click on the text:** Cut (⌘X), Copy (⌘C), Paste (⌘V), Look up (⌃⌘D) and Turn off spelling (⌥⌘;), always the five and in that order; those that cannot be used are dimmed. Over a misspelling the suggestions come first, and over a root, its actions. In a published part Cut and Paste are dimmed. Look up opens the macOS dictionary with the selected word or the one under the pointer. Turn off spelling takes the underlines away in that tree; Review still finds the misspellings.
- **Changes made outside Vivarium:** what is new loads by itself, with a version saved from before, and a notice at the bottom left lists the files with "See what changed". It waits until the author stops writing and never moves the caret. It is closed with the ×, and a line stays ("3 changes from outside") until it is looked at. It only asks when there are two versions of the same part: go on with the one from outside, keep theirs or see the differences.
- **Listen:** the headphones button in the header (⌥⌘L) reads the part with the macOS voices and highlights the sentence being read. A floating player moves from sentence to sentence and picks voice and speed. Editing can continue: reading resumes from whichever sentence is clicked. It uses no AI and no network.
- **Planned date:** set from the part's header ("Planned: Fri 12 Dec"). It is shown on the branch, in the library and in Deliveries, where it is changed too: it does not notify, does not count days and does not change color if it passes.
- **The work's documents:** Zeed, Tone, Outline and Where we are (in the Tree) and the Practice guide open in View: without reading time, without "Point of view" and without the card Prepare. The panel opens closed. What each one is like is in P19.
- **States:** empty work (invites creating the first branch), empty branch (offers to write or to request a draft), AI working (discreet indicator in the status bar, never blocks the editor), external changes detected, no AI (a neutral state, "You write without AI", never in red), and published part (a line with a padlock and "Edit anyway").
- **Prepare:** when an unfinished branch is opened, a collapsible card above the text shows the episode plan, who appears according to that plan and the mentions in the text (with their relationships and what each one knows), and what to practice according to the practice guide. It is folded to one line and has no tab in the panel.
- **Header image:** each part can carry one, above the title. "Add a header image" comes out when hovering over the title and is in ⋯ of the part. It is dragged, pasted or chosen; JPG, PNG, HEIC, GIF and WebP are valid. It is seen whole, never cropped, 320 px high at most. Hovering over it brings out Change, Describe (for whoever cannot see it), Show in the Finder and Remove. Changing and removing it can be undone, so they do not ask. In a published part only Show in the Finder comes out. It is not shown in focus mode and does not count for the reading time. On the iPhone, a tap opens those actions; on the iPhone and the iPad "Save to Photos" replaces the Finder, and it can be chosen from Photos, from Files, or taken with the camera.
- **States of the header image:** without an image, choose, with an image dragged over it, saving, in place, hovered, describe, changed, removed, the file is not an image, it could not be saved, and it cannot be found (Look for it or Remove; it comes out in Health too).
- **Practice guide and practice log:** they are author-space documents and open in the editor, like any other document, never as Markdown in a text box. They are reached from the menu of the author space.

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
- **In the whole window:** a button in the header of the panel, or ⇧⌘J, enlarges the chat to the whole window, with the conversation in the middle and the list of conversations on the left, which folds and remembers how it was left. "Back to the panel", ⇧⌘J or Esc return to the part that was open. It is the same conversation: neither the reading point nor what was being written is lost.
- **Conversations:** they are grouped by date, searched by name and by content, and can be renamed, pinned to the top or deleted, with an alert. What was accepted from a deleted conversation stays in the roots and in the text. The label "In: 8 (III)" says which part is being talked about; without it, the question is about the whole work.
- **States:** thinking, usage limit reached, AI disconnected (it can still be read and searched), error with retry, new conversation, search with no results, and narrow window (below 900 px the list starts folded and opens on top).

### P8 · Review and comments

- **Purpose:** go over a part in one place, with AI or without it, and discuss each proposal.
- **Review:** one button, which opens the panel with the part in view. It has two blocks. It replaces the earlier Review and Check before publishing.
- **Right away, without AI:** misspellings, norm warnings (dialogue dash, quotation marks, opening marks, ellipses and spacing), names that look like roots but are not, and possible aliases. They are fixed all at once or one by one. Below, the craft of the part: sentence rhythm, dialogue ratio and what repeats most, with a link to Metrics. It always works, whether or not an AI is connected.
- **Have the AI read it:** three readings that are checked and unchecked, over the part or a selection; Vivarium remembers the last choice. Story compares it with what has been published, the graph and "Who knows what". Writing looks at the craft, the voice and the tone. Correction, at the fine punctuation and the style the fixed rules do not see. It says when the last reading was and how much has changed since.
- **In the text:** each comment highlights its fragment. In the panel, its card.
- **The card:** label (Story, Writing, Correction or Yours), the quote, the proposal if there is one, the rationale and, in Story, the root the text contradicts, linked.
- **Actions:** Accept (applies the proposal), Reject (with an optional reason: error or style), Reply (opens a thread with the AI) and Go to root. The author also comments on their own fragments, for themselves or sending them to the AI.
- **Filters:** by label and by status (open, resolved).
- **Detached comments:** if the commented fragment disappears, the comment moves to a separate section and never points somewhere else.

### P9 · AI draft

- **Purpose:** get unstuck.
- **Requesting it:** from an empty branch or from the cursor. An optional field says what the draft has to move forward, and it comes prefilled with the Outline and the episode plan. Dictation is available.
- **What arrives:** the text appears in the branch as a draft block, visually distinct, with a note on top: what it moves forward, what it has invented and what it has decided without asking.
- **Actions:** Accept (it becomes normal text), edit it directly, Ask for another version or Discard. Every version is saved and can be restored.
- **States:** generating, usage limit reached, draft discarded.

### P10 · Mark as published

- **Purpose:** take a part as published knowing what is still open.
- **Where it opens:** from the bar, in a dialog over the part. Reviewing is no longer a step that has to come first.
- **Still open:** the misspellings and the unresolved comments, per label, and whether the text has changed since the last reading, with a button that leads to Review. Nothing blocks: the author decides when it is ready.
- **Publishing:** Mark as published opens a dialog with Copy text for publishing, which copies italics, bold and dialogue dashes ready to paste wherever the author publishes, together with the reading time. A notice confirms the copy: "Part (II) copied · about 7 min read". The working blocks and the images are not copied, and the notice says which were left out; the images are uploaded by hand where it is published.
- **HTML and PDF:** in the same dialog, "Save as HTML and PDF…", with its explanation: an HTML to paste where it is published and a PDF to read on the phone, with the same text and without the title, scene marks or notes. It asks for the folder and remembers the last one. While it saves, the button waits; at the end a notice says "HTML and PDF saved", with Show in the Finder. If one fails, it says which and offers to try again. On the iPhone and the iPad they go to Files.
- **If the part has a header image:** the dialog shows it, says to upload it where the part is published, at the start, and offers Show in the Finder (Save to Photos on the iPhone and the iPad). It goes neither in the copied text, nor in the HTML, nor in the PDF, and the notice says so: "Part (III) copied, without the header image". Without an image, that line does not come out.
- **No platform is named.** The dialog says that Vivarium does not publish for the author, who does it where they usually do and comes back to mark the part.

### P11 · Cycle close

- **Purpose:** write down what changed, so as not to lose the thread.
- **What is seen:** the AI's proposals, grouped. Roots (each one with its marked-up change), Who knows what, Where we are, Episode plan (what is still to be decided), Voice and Practice log.
- **Actions:** Accept, Reject or Edit each proposal, and Accept the whole group. Finish saves a named version ("Cycle closed: chapter 5, part II").
- **When it appears:** when a part is marked as published, or when the author asks for it.

### P12 · Maps

- **Three views:** Around, which is where it starts: a root in the middle, its relationships around it and, further out, its places and secrets. A chapter: the roots of that chapter and what each one knows at that moment. Everything: all the roots, to look for gaps. The types are filtered with chips in the bar of the map, and "Suggestions from the scenes" is a switch.
- **Detail:** a click on a root or on a line opens its detail in the right panel (label, scenes together, open the root, change one end), never something floating over the drawing.
- **Interaction:** zoom in, zoom out and pan the view. Layout is automatic.
- **States:** work with no roots, root with no relationships, chapter with no mentions. A chapter opens by default on the one of the current part.

### P13 · Metrics

- **Purpose:** see whether anyone has been lost along the way and what each part sounds like. It does not measure productivity.
- **Where it is:** in the bar, always, with the lateral in view.
- **Two tabs:** The story (who appears and when) and The writing (what a part sounds like). Each fact has beside it what it means and what can be done with it.
- **Questions, in The story:** whole sentences, not loose figures. Who has gone several parts without appearing ("June has not appeared since 5 (II). That is 8 parts now."), which object came up once and has not come back, and who have not shared a scene. They start from the fifth part. Each one has See it and "It is fine like this", which sets it aside; it only returns if the fact changes.
- **Who appears and when:** one row per root and one column per written part, grouped by episode. Darker, appears more; in outline, the part is a draft. It is filtered by type of root. Hovering over a part shows its name, its summary and who appears. Pressing a square opens how many times it appears, with "Read the sentences". Pressing a name opens its journey: first and last time, longest gap and "Decide where it returns", which leaves a note in the chosen part.
- **Does it always go at the same pace?, in The writing:** one bar per paragraph with the words each sentence has on average. High, the scene lingers; low, it runs. If six paragraphs in a row or more differ by three words or less, the stretch is marked in another colour with a sentence: if calm is what was wanted, leave it; if not, cut or join a sentence. "It is on purpose" turns it off in that part.
- **How much talk is there?:** the paragraphs with dialogue, in order, their ratio and the longest stretch in which nobody speaks.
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

- **Health:** a dot in the status bar that only appears when something asks to be put right. It opens upwards, inside the window, with each notice in plain language, with no file paths, and its fix: missing files, malformed roots, broken links, aliases repeated across roots, dropped connections and dictation model not downloaded. It does not check the social and brand folders, which stay outside Vivarium.
- **Settings:** connections (Claude and Codex, as in the welcome), which model does each task (chat, draft, Story, Writing and Correction, close and migration), second reading before approving (on when two models are connected), polishing the voice, dictation (keyboard shortcut), spelling (custom dictionary and norm rules, which can be turned off), appearance (Light, Dark or System, which is the default; font, width and size of the text) and the author-space folder.

### P16 · Notebook

- **Purpose:** the working memory of the work: what was decided, what was revised and when each part comes out.
- **What is seen:** in the lateral, Decisions, Revisions, Notes and Deliveries. Where we are is in the Tree, and Metrics in the bar.
- **Decisions:** each with its title, its state (Up to date, Still to be taken to the text, or Withdrawn), the date and the parts it affects, with a filter by state. Vivarium looks in the whole work for the sentences a decision withdrew and, if any remain, marks it "Still to be taken to the text" with a link to the sentence. A click opens it on the right (in a sheet, on the iPhone), with Go to the sentence, It is already in the text, Edit and It no longer holds, and it can be undone. A new one is written at the top; when it is saved, Vivarium looks for the parts where it shows.
- **Revisions:** what was reworked in each part and why. When a passage is reworked, Vivarium writes down the change with its date and its before and now; the author writes the reason whenever they want. They are grouped by part and filtered by published parts and without a reason. A click opens it on the right (in a sheet, on the iPhone), where the reason is written too; it links the two versions and the sentence, and can become a decision. A revision tells what was reworked; a decision, what holds from now on.
- **Notes:** loose ideas that do not have a place yet. They decide nothing; what is decided goes in Decisions. The list is on the left and the note on the right. It is filtered by All, Yours and Conversations, only when there are both kinds.
- **Writing a note:** "Write a note…" opens a blank one, with a title and a text. It is written where it is read, with no edit mode and no save button. Selecting brings out a bar with Bold, Italic, Add to a root and Ask the AI; "/", "+" and the shortcuts work as in a document, and a Markdown sign is never seen. Without a title, the first sentence acts as the title in the list. An empty note is not kept.
- **A conversation that was kept:** with "Keep as a note in the Notebook", in the menu of the conversation (⋯ or right click). A notice says "Conversation kept in Notes", with Undo. The questions go on the right, with a background and "Tú" above; the answers on the left, without a background and with the name of the AI. Never with ">". It is a copy that can be touched up message by message; the chat does not change. "Open the conversation" opens it in the chat, if it still exists. Keeping it again makes another note.
- **Removing a note:** "Remove" asks first: the note is deleted and cannot be undone, and the text and the roots do not change. If it is a conversation, it says that the conversation is still in the chat. The focus starts on Cancel.
- **Notes on the iPhone and the iPad:** they are read, written, removed and conversations are kept, as on the Mac. On the iPhone, Remove is in ⋯ inside the note and by swiping it in the list; keeping a conversation, in ⋯ beside its name. On the iPad they are where they are on the Mac.
- **Deliveries:** a calendar by month, or a list, with what is published, approved and planned. Hovering over a delivery says what it is about. A click opens its detail on the right, without leaving the calendar: summary, date, where it stands (Draft, Approved, Published) and the actions Take it as approved, Copy for publishing, Open the part and Remove the date.
- **Moving a delivery to another day:** by dragging it, with "Change" and a click on the new day, or by writing "Friday" or "22". It can always be undone. The published ones do not move. If the change alters the order of publication, it asks whether to move only that one or the ones behind it too. Pressing a free day lets a part without a date be placed there.
- **If a date passes:** nothing happens, with no notices, red or countdowns. Pressing the delivery offers to move it to today, to remove the date or to say it is already published.
- **States:** empty notebook, decision with no parts affected, filter with no results, month with no deliveries, day with more than three deliveries, approved part touched afterwards (it returns to draft and says why), and change of date that was not saved (the delivery returns to its day). In Notes: empty section, new note, without a title, loading, a note that is not being saved ("Not saved" in the list, and it tries again by itself), a conversation that could not be kept and a note that cannot be read.

### P17 · Timeline

- **Purpose:** see when each part happens inside the story and which threads are open.
- **What is seen:** an axis with the days of the story; the episodes as bands; the parts, full if published and in outline if they are drafts; and the threads from where they are planted to where they are fulfilled. It switches between "In the story" and "In the telling".
- **Where the dates come from:** from the field "When" of each part and from the events the author places, never from the AI. The parts without a date are placed by order.
- **States:** no dates yet (it explains how to fill them in), thread left open.

### P18 · Canon

- **Purpose:** have the source of a series at hand, its transcripts, to check the text against it.
- **What is seen:** the episodes on the left, with how much is attributed; the transcript with who speaks in each line; and a single search box with chips (Speaks, To, Says, Where).
- **Actions:** import a transcript and attribute a line by hand or with the AI. Once attributed, its scene counts in "Together through the story" of the relationship.
- **Where it stays:** the canon stays on the device; it is not published or copied into the work.

### P19 · The work's documents

- **Purpose:** see the work and its rules at a glance, not only read them. It holds for the Outline, the Zeed, the Tone, Where we are and the Practice guide.
- **View and Text:** the document is still text. Vivarium draws the view from what is already written: a bold at the start of a paragraph, "(decidido)" or "(propuesta)", roots, parts and dates. What it does not recognise stays in "Unclassified", at the end of the view. In Text there is a normal editor, with no Markdown symbols. Pressing a text of the view writes right there. "Prepare for the view" proposes the marks an old document lacks, and they are accepted one by one.
- **Outline:** two views. *Journey*: the episodes as stops from left to right, with "You are here"; below, lined up with each episode, the chapters with the colour of their point of view, who narrates the day before, the threads and the parts (full published, half draft, empty still to be written); at the foot, the chosen episode part by part. Hovering over an episode, a chapter, a thread or a part says what happens there; pressing an episode opens its parts below; pressing a summary lets it be changed; the "+" between two parts adds another, and each thread can be hidden. *Board*: one column per episode, to move things. What is not published is dragged and can be undone; if it breaks the chronology, it asks whether to change the date too or to leave it as a jump back. Pressing a card lets its summary and its narrator be changed. "Hide published" leaves only what is missing.
- **Threads of the Outline:** a small dot, the thread shows; a large one, it weighs; a key, a key moment. When a thread is created, the episodes where it stands are pressed: one click shows, two weighs, three is a key moment and four removes it.
- **States of the Outline:** new work (first episode, or paste an outline), episode with no parts, change that arrived from the Text or from the AI (it is marked for a moment and goes out by itself), and the explanation of the first time.
- **The Outline in each Kit:** the Kit decides the name, the levels, the axis of the journey (date of the story, reading order or pages) and which lines go below (plots, concepts or motifs). It can be renamed in the settings of the work.
- **Zeed:** the work in one sentence, the question of the season, the main characters with what they want and what they fear, and the decisions as cards: decided, proposed by the AI (Decide or Discard) and "Kept for the end", which the AI does not give away.
- **Tone:** the three layers (this work, your voice and the craft; the top one rules), four dials (distance, the said and the unsaid, rhythm and humour), a card per head with a sample sentence, and the list of yes and never with the warnings Review finds.
- **Where we are:** what today asks for, with "Go on writing", the season, the publication calendar, what was published and decided in the last days, what is pending and the note the last session closed with. What was decided at one time is grouped under a single title with its date, and each line starts with what it decides; a decision that touches several parts comes out only once.
- **Practice guide:** what is being practised now, with an example of not like this and like this and in how many of the last parts it was worked on; the list of before publishing, which comes out in Review; and what is already settled. It opens from the menu of the author space.
- **Colour:** four thread tones for the point of view and the threads. A status never goes by colour, only by shape.

### P20 · Insert a block

- **Purpose:** put more than paragraphs in the text without leaving the keyboard.
- **How it opens:** with "/" at the start of a line or after a space, or with the "+" that comes out in the margin when the pointer passes. The menu goes under the line being written, and upwards if it does not fit. On the iPhone it is the Insert button of the bar, which raises a sheet.
- **What is seen:** the blocks by group, with their icon and their shortcut, and beside them a preview of the chosen one. In a part "For the story" goes first; in the documents and the roots, what was last used and "Text".
- **Search:** by writing after "/", with accents ignored and also by similar words ("dibujo" finds Image; "base de datos", View of roots). If there is no such block, it offers to create a root with that name or to leave it as text.
- **The handle of a block:** beside the "+", to drag it and, with a click: Turn into, Add to a root, Comment, Duplicate, Move up, Move down and Delete. Turn into only offers forms that lose nothing.
- **Shortcuts:** the ones of Markdown, with one exception: in a part, the hyphen at the start of a paragraph writes the dialogue dash, not a list. In the documents it does make a list. ⌘Z gives back what was typed.
- **In a part:** every block can be used. The working ones carry the mark "Not in what is published", and Copy for publishing leaves them out and says so. Listen, the reading time and the craft metrics pass them by.
- **View of roots:** shows roots that already exist, of one type or with a filter, as a table, a board, a gallery or a calendar. A change made there changes the root.
- **Card to fill in:** the author fills it in. It does not collect answers from other people.
- **States:** no AI (only Request a draft and Ask the AI go off, with a button to connect), no results, empty image waiting for a file.

| Block | Shortcut | How it is kept | When publishing |
| --- | --- | --- | --- |
| Scene break | `***` | A line with `***` | Copied |
| Mention a root | `@` | The name as it is; the index holds the link | Copied |
| Create a root | | A new file in `roots/` | Stays |
| Link to a part | `[[` | Markdown link to the part | Stays |
| Comment for me | ⇧⌘M | Outside the text, with the comments | Stays |
| Text, headings 1 to 4, list, numbered list, quote | `#` to `####`, `*`, `1.`, `>` | Markdown | Copied |
| Task list | `[]` | `- [ ] task` | Stays |
| Toggle | | `<details>`, HTML inside Markdown | Stays |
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
- **Step 2, how to keep it:** Fact of the card (in the chosen field), Quote (the sentence as it is, linked to the part) or Alias. With one to three words Alias is proposed; with a sentence, Fact of the card. It is a fixed rule, without AI. What is kept can be summarised before adding it.
- **By type:** in a Secret, "Someone learns it here" is proposed, with who and whether they know it or suspect it, and that changes Who knows what. In a Relationship, "Scene together".
- **New root:** name, type and whether the selected word is recognised as an alias too. It is born as a draft, with the part as its source.
- **When it ends:** a notice with Open and Undo, and a discreet mark in the margin of the sentence. The text of the part never changes.
- **Firm or draft:** what comes from a draft part enters as a draft and becomes firm when the part is published. From a published part it enters as firm.
- **States:** the name does not exist yet; the card says something else (leave the card and add a comment, change it or keep both, never overwriting a fact without asking); the sentence was already kept; a whole block, which the root shows without duplicating the file.

### P22 · Who knows what

- **Purpose:** see at a glance what each character knows at a moment of the story.
- **Where it is:** in Roots, among the views.
- **What is seen:** a table with the secrets in rows and the characters in columns, at the end of the chosen part. Each crossing says whether they know it (full circle), suspect it (half) or do not (empty), and since which part. Drafts can be counted or not. On the iPhone it is read by secret or by character.
- **Detail:** when a crossing is chosen, the panel shows the sentence it comes from and what is still to happen according to the Outline.
- **Changing it:** it can be done right there, and what changes is the Secret. The view keeps nothing of its own.
- **States:** no secrets yet, secret nobody knows, fact that comes from a draft.

### P23 · Approve a part

- **Purpose:** say "I leave it like this" before publishing. A part goes from Draft to Approved, and from there to Published.
- **Where it is asked for:** in the header of the part, in its menu and in Deliveries, with "Take it as approved".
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
- **Where it looks:** in the text of the parts; in the roots, with their name and aliases; in Zeed, Tone, Outline and Where we are; in Decisions, Revisions and Notes; and in the conversations of the chat.
- **How it looks:** whole words. Several words are looked for one after another. Capitals, accents and the dieresis do not matter; the ñ is another letter. Punctuation and dashes do not count. It starts when the author stops typing, or with ↵.
- **Results:** each one says where it is and shows the sentence with the word marked. They come in groups: Branches, Roots, Tree, Notebook and Conversations, and inside Branches in reading order. Above them, one filter per place with its number; places without results do not come out.
- **Hundreds:** with more than 50 in one place they are folded, the text by the first level of the branches and the roots by type. "See more" brings 50 each time. The names of the parts and of the types come from the Kit.
- **One click** shows the result on the right, with what comes before and after. The arrows ↑ ↓ do it too. The first one is already chosen. On the iPhone a sheet comes up. Below 900 px the detail opens over the list.
- **Open:** "Open", a double click or ⌘↵ lead to the exact place with the word marked: the paragraph of the part, the field of the root, the card of the document, the entry of the Notebook or the message of the chat.
- **Coming back:** a strip at the top says "Back to the search", which result this is and out of how many, and has Previous, Next and a × to leave it. The word, the filter, the chosen result and the height of the list are as they were. ⇧⌘F and Back do the same.
- **The last searches:** the last five of each tree, only on that computer, with "Forget".
- **States:** nothing written yet, the first time, searching, few results, hundreds, the word is not there, the sentence is not there as written (it offers each word with its number), nothing in the filtered place, one file could not be looked at, the search failed, the sentence has changed, the result no longer exists, and without AI (the same).

## Design

The v1 design is in the design canvas (private), "Vivarium · v1 macOS": every screen in this document with its dropdowns and its states, on eight pages ordered by the flow. The first page has the scenario index, with links to the artboards where each one is shown.

- **Direction:** moss and paper. A single accent, moss, for selection, links, focus and mentions; ink fills the primary action. Prose is set in Literata at 18 px and the interface in the macOS system font.
- **Tokens:** `vivarium.css` defines Vivarium's own tokens (`--vv-*`) and re-assigns Kimen's (`--ki-*`), so the components are painted as Vivarium without touching their CSS. Screens carry no hand-written colors.
- **Dark mode:** the same tokens with other values and no pure black: window `#1B1C19`, paper `#161714`, moss `#88B897`. Paper is the darkest surface, and whatever floats gets lighter, with an edge of light. All text meets 4.5:1 or more. It is switched on with `class="vv-dark"`, `data-ki-theme="vivarium"` and `data-ki-color-scheme="dark"` on the window root.
- **Canvas pages:** 0 Index and foundations · 1 First launch · 2 Library and trees · 3 Write · 4 Review and publish · 5 Roots and map · 6 Voice and settings · 7 Dark mode.

## Scenarios

v1 meets 114 scenarios. The original writes them in Gherkin in Spanish so they also serve as acceptance tests; this copy has them in English Gherkin in [v1-scenarios.md](v1-scenarios.md), with the same IDs (E01–E114). In parentheses, the screen where each one happens.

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
├── index.md                      okf_version "0.3", title, kit and form; the state of the tree and the day it was archived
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
    ├── metrics-set-aside.json    the questions of the metrics the author has set aside
    ├── spelling-ignored.json     whether spelling is off in this tree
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
- **Size.** Fifteen screens, 60 scenarios and five additions from the research. To keep v1 from growing, each piece starts in its minimal version.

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
| Árbol / Ramas / Raíces / Cuaderno | Tree / Branches / Roots / Notebook (the lateral) |
| Decisiones / Revisiones / Entregas | Decisions / Revisions / Deliveries |
| Cronología / Canon | Timeline / Canon |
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
| Añadir a una raíz / Dato de la ficha / Cita | Add to a root / Fact of the card / Quote |
| No sale al publicar | Not in what is published |
| menciones por nombre y alias | mentions by name and alias |
| Claro / Oscuro / Como el sistema | Light / Dark / System |
