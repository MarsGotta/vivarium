---
name: vivarium-domain
description: Use when designing, briefing, building, testing or reviewing any Vivarium feature, naming a type or field, touching the author's Markdown or OKF files, adding a check or an AI task, or writing scenarios, even when the request only mentions novels or chapters. Covers the vocabulary, the product principles, kits as data and the on-disk format.
---

# Vivarium domain

Vivarium is a desktop app for writing alongside an AI editorial team, with the author's works kept as Markdown on their own computer. v1 serves one author writing a serialized novel, but **the product is meant for any kind of document and editorial project**: novels and serials, short stories, poetry, essays, technical manuals, academic work, editorial collections. Build v1's fiction features so that the next kind of writing is a new kit, not a rewrite.

The full v1 specification is `gdd/context/v1-spec.md`; its 58 acceptance scenarios are in `gdd/context/v1-scenarios.md`. `vivarium-architecture` says where code goes.

## Principles every feature keeps

These come from the product owner. Each one protects something the author would lose trust over, so a change that bends one is a product decision for the person, never an implementation shortcut.

1. **The author's text is never overwritten.** The AI proposes; prose changes only when the author accepts a proposal or explicitly asks ("fix it", «arréglalo»), and even then the result arrives as a proposal on that branch.
2. **One source per fact.** A fact lives in one file. Everything else links to it or computes it. If you are about to copy a value into a second file, link or derive it instead.
3. **Everything belongs to the author.** Markdown in their folder, git underneath, readable without Vivarium. Nothing ties them to the app.
4. **Calm comes first.** No word counters, streaks, daily goals, scores, comparisons with other authors, or notices that pressure. A planned date never turns red or counts down. Metrics describe; they never grade. The one exception is «Dónde estamos», where the author chose to see today's words against the usual length, the week's parts, the pace forecast and the buffer.
5. **What needs no judgment is not done by a model.** The graph, mentions, spelling, norm rules, craft metrics and project health are deterministic code. AI is for judgment: conversation, review, drafts, consistency.
6. **One writes, another reviews.** With two models connected, the task that drafts and the task that reviews consistency use different models; when only one is available, the author is told.

## Vocabulary

The UI speaks in a botanical vocabulary and ships in Spanish in v1. Code, files and documentation use the internal English names.

| Internal name | UI (es) | Meaning |
|---|---|---|
| Author space | Espacio de autoría | What belongs to the author rather than to a work: their voice, practice guide and works. One folder, one git repository. |
| Tree | Árbol | A whole work: one folder inside the author space. |
| Zeed | Semilla | The idea a work grows from: premise, central problem, what it wants to say. |
| Branch | Rama | A piece of text that can contain others, at any depth. It has an optional type the author picks (episode, eve, chapter, part… for a serial); the kit only suggests types and what goes in what, and the author mixes them. |
| Root | Raíz | Anything the text names that gives context and is a source of truth. Its types come from the kit. Decisions are not roots. |
| Notebook | Cuaderno | The work's working memory, apart from its roots: decisions, dated notes on revisions and what the kit adds (narrative: who knows what). Entries are Markdown under `notebook/<kind>/`. |
| Kit | Especie | A kind of writing and everything it brings: root types and templates, branch shape, review lenses and criteria, skills. |
| Mention | Mención | Each appearance of a root's name or alias in the prose. |
| Link | Enlace | A Markdown link between roots, or a root field pointing at another root. |
| Proposal | Propuesta | A change the AI suggests to a root, a plan, the voice or a branch, which the author accepts or rejects. |
| Comment | Comentario | A note anchored to a fragment of a branch, with a label, a reason and maybe a proposal. Stored as a "leaf". |
| Voice (current, ideal) | Voz actual, ideal | How the author writes today, learned from what they accept; how they want to sound. |
| Cycle | Ciclo | One full round on a branch: resume, prepare, write, review, check, close. |
| Firm, draft | Firme, borrador | A fact is firm when it comes from a published branch, draft when it comes from an unpublished one. |

## Keeping the product general: kits are data

Vivarium ships three kits, all data in `crates/engine/kits/`: «Narrativa larga» (`long-form-narrative`, the one a work with no kit is read as), «Poemario» (`poetry`) and «Texto breve» (`short-prose`). Fiction is a kit like the others, and must stay one. The engine, the core and the UI speak in generic terms; the kit supplies the specifics. A work names its kit in `x-vivarium-kit`, and every screen asks the work's kit, never the first one.

| Generic (core, engine, UI) | Supplied by the kit (data) |
|---|---|
| Root, root type, fields, aliases, status | Character, Place, Object, Relationship, Secret, Event, Reference, and their templates |
| Branch, branch type | The kit's `types[]`: each with its words, how it numbers (none, among siblings, across the work) and flags (publishable, holds the plan, marks a span of days, groups, has scenes) and the types it suggests inside it. Depth comes only from nesting: code asks the type's flag (the plan is the nearest ancestor that holds one), never «second-to-last level». |
| Knowledge over time: which roots know a root, since which branch | Secrets and "who knows what" |
| Review lenses, comment labels, criteria | the craft lens and criteria, the kit's copy-editing skill for the AI pass, extra labels such as taste |
| Metrics computed from the index | dialogue ratio, sentence rhythm, "planted objects that never came back" |
| Skills handed to agents per task | the kit's craft and copy-editing skills (how they combine with the author's own is open, below) |
| Names shown to the author | root type names, branch level names and the kit's name, with their Spanish labels |

**Language is separate from kit.** The norm lens, the deterministic norm rules (Spanish orthotypography: the em dash for dialogue, «» quotes, opening ¿ and ¡, ellipsis, spacing) and the dictionary belong to the work's language, so a Spanish technical manual gets them too. v1 knows only Spanish. Where a work records its language is for the brief that adds norm rules (proposal: `x-vivarium-language` in its `index.md`); never infer it from the kit.

### What each shipped kit has, and what it leaves out

| Kit | Types (flags) | Root types | Lenses | Voice id |
|---|---|---|---|---|
| «Narrativa larga» | `episode` (holds the plan, spans days), `eve` and `part` (published, scenes), `chapter` (groups) | Character, Place, Object, Relationship, Secret, Event, Thread, Arc, Decision, Reference | Oficio, Voz, Tono, Continuidad, Norma | `narrative` |
| «Poemario» | `coleccion` (groups), `serie`, `poema` (published, `verse`, no scenes) | Motivo, Imagen, Lugar, Persona, Decisión | Ritmo y métrica, Imagen, Voz, Corrección | `poetry` |
| «Texto breve» | `seccion` (groups), `texto` (published, scenes) | Personaje, Lugar, Objeto, Relación, Decisión | Oficio, Voz, Continuidad, Corrección | `short-prose` |

- **Data a kit has no use for is left out of its file and reads as empty** (the plan, the story's time, the publish facts, the scene kinds, who knows what). No code may fail, show an empty error or say a narrative word because a kit leaves it out: the screen hides itself (the title bar offers a timeline only when the work's kit tells a story) or says calmly that there is nothing.
- **Every work has a notebook:** «Decisiones» and «Revisiones» come from the kit's `decisions` and the root type `Decision`; «Quién sabe qué» only from the kit that adds it.
- **Verse is a flag of a type** (`verse: true`). Its paragraphs keep each source line as a line of the poem and the spaces that indent it; the two spaces a poem already ends a line with are the break and show nothing, and a line the author adds is written as one newline. The core reads and writes it through `Document::parse_as(source, verse)`; the editor's Enter, Shift+Enter, Backspace, Delete and paste follow it. See `features/kits-poetry-and-short-prose.feature`.
- **Practice and voice belong to the author, not to a kit.** They live in her space: the practice guide is one file every kit reads, and the voice is kept for each kind of writing by the kit's voice id (`voice/current/<id>.md`). A work reads the voice of its own kit's kind.

Before you add a type, field, check, label or screen, ask: **would this still make sense for a technical manual or a thesis?** If yes, it is generic and its name must be generic. If no, it belongs to the kit's data. Add a kit as a JSON file in `crates/engine/kits/` and list it in `KIT_SOURCES`; leave nothing in the code that would stop the next one.

When rules collide, the order is: the work's tone, then the author's voice, then the kit's craft. Correction (spelling, norm, punctuation) comes last.

## Open decisions

The spec's "Decisions and risks" leaves these open, each with a proposal that holds until a brief decides:

- **Branch shape:** the part is a file and the chapter a folder (the alternative is one file per chapter, with parts as sections).
- **Kit skills:** the kit brings generic craft and copy-editing, and the author's own skills take precedence when they exist.
- **Order, groups and planned date on disk:** `x-vivarium-order` and `x-vivarium-planned` in each file, and root groups as subfolders of their type.
- **The form of a work:** novel in chapters or serial in installments.
- **`vivarium.yml` and the connecting layer** (product owner, 2026-12-08). A `vivarium.yml` at a space's root marks it as a Vivarium space and holds its configuration, so the app and agents can detect and configure it. A connecting layer links spaces and works so agents can find elements across them. The name of the file, what goes in it rather than in `.vivarium/`, and how spaces are linked are for the brief that fixes the on-disk format.

Build on the proposal, report it as a `decision:` line, and never build both alternatives.

## On disk

Everything the author creates is Markdown readable without Vivarium. The format is OKF 0.3 (Open Knowledge Format); the spec copy is in `gdd/sources/ref-okf-spec-0.3.md`, and the points that bite are in `gdd/context/integrations-findings.md` §1.

- **Every space is an OKF graph by nature.** Each author space and each work that Vivarium creates or brings in is an OKF package. Its roots and branches are concepts, and their links and fields are edges. Never build a store or structure that only Vivarium understands.
- **Each root is an OKF concept:** a Markdown file with YAML front matter and a non-empty `type`. The whole work is an OKF package.
- **The work's `index.md`** holds `okf_version: "0.3"` (quoted), `title`, and `x-vivarium-kit` and `x-vivarium-form`. The state the author gives the tree and the day they archived it are there too, as `x-vivarium-state` and `x-vivarium-archived`.
- **Branches are generic on disk.** Every branch has `type: Branch` and, optionally, its type in `x-vivarium-level`; the kit (or the work's `.vivarium/types.json`) names the types and gives their labels. A type the kit does not know, or none, still shows: a group when it holds others, a text when it does not. Never write a kit word as an OKF `type`. A branch that contains others is a folder with its own `branch.md` (a single file becomes one when something is added inside it), and a new branch is named `<type>-<n>.md`. Sibling order is `x-vivarium-order` across all siblings. The title shown is `x-vivarium-name`, then a `title:` that is not just the generated label, then `x-vivarium-label`; where the type numbers, the number is derived from where the branch stands and a published branch freezes it in `x-vivarium-number`. Never parse a label back into a number; type ids are `[a-z0-9-]{1,40}` and are the only thing of a type that becomes part of a file name.
- **Reserved names:** OKF reserves `index.md` and `log.md` at every level, which is why a branch container keeps its text in `branch.md`. A `log.md` (such as `voice/log.md`) has no front matter and uses `## YYYY-MM-DD` headings, newest first.
- **Links are ordinary Markdown links.** OKF does not count `[[wikilinks]]` as links. Nothing outside the package is read.
- **Vivarium's own fields use the `x-vivarium-` prefix:** aliases, former names, relationship label and members, who knows a secret and since which branch, publication date. Order and planned date are still open (above).
- **Keep what you do not know.** Changing front matter keeps unknown keys, other tools' `x-` keys and every untouched byte; `vivarium-engine` says how.
- **Status maps to OKF:** firm → `stable`, draft → `draft`, replaced → `deprecated` with `superseded_by` pointing at the replacement.
- **Authorship maps to OKF `generated` and `verified`.** What the AI proposes and the author accepts is verified by the author.
- **Provenance:** `sources` and footnotes point at the branch where a fact happens. If that branch is a draft, so is the fact.
- **Renaming a root** (E25) changes its `title` and adds the old name to `x-vivarium-former-names`. The file stays where it is unless a brief decides otherwise. Moving a root's file rewrites every inbound link through the `store`, or leaves a `deprecated` stub with `superseded_by`.
- **Branch files hold prose only:** no links, no tool marks and no comments inside the text.
- **The formatter is deterministic.** The same content always serializes to the same bytes, so versions record only real changes. If you change how Markdown is written, prove it with a round-trip over the fixture corpus.
- **`.vivarium/` holds the app's own data,** outside the OKF package:
  - plain files, versioned with git: comments (`leaves/`), conversations, the append-only decision log, and the facts below;
  - the SQLite index (`index.sqlite` and its companion files), the only thing outside git, rebuildable from the files at any time.
- **These facts live in files, never only in SQLite:** dismissed mentions, the custom dictionary, tracked crutch words, pending proposals and drafts, comment status and threads, migration progress, the last branch opened, the questions of Métricas the author set aside (`metrics-set-aside.json`), whether a tree's spelling is off (`spelling-ignored.json`), and what «Añadir a una raíz» added and can still take back (`additions/`). Deleting the index loses none of them.

The full layout, with examples of a character, a relationship, a secret and a part, is in `gdd/context/v1-spec.md` under "On-disk format".

## The notebook (Cuaderno)

- **Decisions, revisions and what a kit adds are not roots** (owner decision 2026-12-12). They are entries of the work's notebook: one Markdown file with front matter under `notebook/<kind>/` (`decisions`, `revisions`, and the folders the kit declares under `notebook` in its JSON), written through the `store`.
- **Two places, one reading.** A decision recorded as a root under `roots/decisions/` is read as a notebook decision and stays where it is; never move it on open. Any entry that keeps retired phrases is watched by Comprobar, whichever its kind and place.
- **Not in the roots' views.** A root type the kit marks `notebook` is left out of the catalogue: the Raíces list and its counts, the metrics table, the relation pickers, the root search and the mentions. The map hides it by default.
- **Who knows what** stays declared on the roots that the text names (secrets); the Cuaderno shows it and opens each root to edit it there. Free notes about it are `knowledge` entries.
- **Bringing in a list of retired phrases** makes one entry per reason: an explicit `tipo` (`decisión`, `saber`, `revisión`, or the English words) wins; otherwise the kit's words in the reason tell a revision or what someone knows; the rest are decisions. The kit holds those words as data.
- **Bringing in the whole space** shows a plan before anything is written: each work of the folder with its kit and name, the name of the space, and the pairs of files that may be the same text. A folder of texts under `obras/` is a work of its own; a single file is one only when it says `vivarium.obra`. The kit comes from the author's `tipo_de_obra`, else from the kit's `bringInWords`, else she is asked. `output/` and `.remember/` are never touched or read, and the link targets of `marca/`, `redes/` and `AGENTS.md` follow what a bring-in moves, nothing else of them changing; `escritura/*.md` and `origen.md` stay where they are and are read by the chat as guides.
- **The author's labels** are a `vivarium:` block in a file's front matter (`tipo`, `entre`, `lo_saben`, `no_lo_saben`, `alias`, `obra`, `tipo_de_obra`, `vinculos`: a list of `"<Name>: <label>"` that becomes the root's `x-vivarium-links` to the root each name stands for by title, first name or alias, and a name nothing answers to is listed in the report, never invented), a comment under a heading (`<!-- vivarium: personajes -->`, `relación entre=A, B`, `referencia`, `ignorar`, `punto de vista = X`, `<!-- nota: … -->`) and the `tipo`, `quien` and `hasta` of an entry of the retired list. A label always wins over a rule that reads names, and the author's choice in the proposal wins over both. A label never makes a path.
- **Agents:** `read_notebook(kind?)` is read-only; `read_decisions` and `propose_decision` go on working, and a proposed decision becomes a notebook entry only when the author accepts it.

## Comments detach rather than move

A comment is anchored by its exact quote plus a few words before and after it. If that is not found exactly once, the comment moves to the detached section with its original quote; it is never re-attached to a similar fragment (E40). During a session, anchors follow edits through ProseMirror's mapping, and a deleted range detaches. A detached comment is better than a misplaced one.

## The AI's place

- **Agents read and propose; they never write.** `vivarium-architecture` rule 4 says why; `vivarium-engine` has the spawn and MCP rules.
- **An AI draft is a proposal, not prose.** It lives in `.vivarium/` with its note and its versions until the author accepts it. The author's edits inside it change the proposal, not the branch file. Accepting writes it through the `store` and logs which paragraphs the AI drafted and which the author rewrote (E43). Discarding it, or asking for another version, never touches the branch file.
- **Fitted context.** Give an agent the roots that appear in the branch plus their neighbours in the graph. It asks for more through the tools.
- **A model per task:** chat, draft, review, consistency, close, migration. All go to Claude by default, except consistency, which goes to Codex when it is connected.
- **The decision log records decisions and authorship:** every acceptance, every rejection with its reason, every draft and every rewrite. For each fragment it says whether the author wrote it, the AI proposed it and the author accepted it, or the AI drafted it and the author rewrote it. It never leaves the computer.
- **Claude credentials stay out of Vivarium's hands.** Vivarium never reads, copies or stores them; sign-in happens in Claude Code through Anthropic's own flow.
- **Codex is different, and its route is still open.** On the "Sign in with ChatGPT" route Vivarium itself holds the OAuth tokens (`gdd/context/integrations-findings.md` §4). Until a brief records the route, do not build Codex sign-in. When it is built:
  - tokens live only in the Keychain or in a `0600` file outside the author space;
  - refresh is single-flight, and sign-out revokes them;
  - they never reach logs, git or an agent's config;
  - the UI shows the labels and errors that §4 requires.

## Writing scenarios and examples

Use the fictional sample work *Tidewater* from the spec for fixtures and scenarios. Never use real people or real works, and never the author's own folder, prose or pen name. When a scenario is about a generic mechanism (mentions, links, versions, comments), consider adding one example from the test-only non-fiction sample in `vivarium-testing`, so that the mechanism is not shaped around fiction by accident.
