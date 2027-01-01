# File format

This page is the reference of what Vivarium keeps on disk. It is for people who write a tool that reads an author's folder, and for people who work on the engine.

Everything an author writes is Markdown with a YAML header (the front matter), read as UTF-8. App data sits in `.vivarium/` folders. The examples use *Tidewater*, the invented story of the repository's `fixtures/`.

## The author space

The author space is the folder the app opens. A folder is a space when it has a file called `vivarium.yml` at its root. A new space gets:

```yaml
vivarium: 1
kind: author-space
```

Of this file, Vivarium reads one line: an optional top-level `name:`, the name shown for the space. Renaming the space changes only that line.

```text
author-space/
├── vivarium.yml
├── .git/                      versions of the whole space, if the author keeps them
├── .vivarium/                 settings and state of the space
├── AGENTS.md                  optional; the assistants read it when asked to get ready
├── voice/                     the author's voice
│   ├── index.md               type: Voice, okf_version
│   ├── current/<kind>.md      how the author writes now
│   ├── ideal/<kind>.md        how the author wants to write
│   ├── distance/<kind>.md     what separates the two
│   ├── log.md                 dated changes
│   ├── preferences.md         preferences learnt from the author's decisions
│   └── caps.md                the most a part may hold of what you name, and the dialogue dialect
├── practice/
│   ├── narrative-guide.md     the author's practice guide
│   └── practice-log.md        type: Practice
├── skills/<name>/SKILL.md     the author's own skills for the assistants
├── tidewater/                 a work
└── another-work/              a work
```

All of these except `vivarium.yml` appear when something needs them. The voice kinds come from the kits, for example `narrative` or `poetry`.

A **work** is a direct child folder of the space whose `index.md` has `okf_version` in its front matter. Names that start with a dot are skipped, and `voice/` is not a work although it has that key.

Vivarium does not use `redes/` or `marca/` at the root of a space, and the cloud copy leaves them out. It reads `escritura/` and `origen.md` as guides for the assistants and does not write them. A new tree takes its folder from its name, and never one of these or of the space's own folders (`is_the_authors_own` in `crates/engine/src/store/layout.rs`).

## A work

A work is one [OKF](https://github.com/open-knowledge-format/open-knowledge-format) package. Git, when the space keeps versions, is one repository at the root of the space, not one per work.

```text
tidewater/
├── index.md              title, kit and form of the work
├── zeed.md               type: Zeed, the idea
├── tone.md               type: Tone
├── outline.md            type: Outline, in kits that plan
├── where-we-are.md       type: State
├── species.md            type: Species, the settings of this work
├── templates/<name>.md   type: Template
├── branches/             the text
├── roots/                characters, places, secrets and the rest
├── notebook/             decisions, revisions, notes
├── material/             source material, one file per thing
├── canon/                documents the work is built on
├── archive/              originals kept when a folder was brought in
└── .vivarium/            app data, outside the package
```

All of this goes into versions, except parts of `.vivarium/` (see [.vivarium](#vivarium)). A new work has only some of it. `index.md` of a new work:

```yaml
---
okf_version: "0.3"
title: "Tidewater"
x-vivarium-kit: "long-form-narrative"
x-vivarium-form: "serial"
---
```

The **kit** says what kind of writing the work is, as data: `long-form-narrative`, `free`, `poetry` or `short-prose` (`crates/engine/kits/`). Its file also says the few things the app asks of it, so that a new kit that says one gets what comes with it: `ownLevels` (the author names the levels of the work herself, in its `species.md`), `narrative` (it tells a story, so the app speaks of one and its roots take the templates of a story), `shortTexts` (its works are short texts, so what is read of them is called stories and it is the kit offered for a folder brought in that says nothing of its kind) and `openToAny` (a work started as another kit may be changed into it).

A file attached to a Markdown file `x.md` lives beside it, in `x.assets/`. The folder moves with its file.

## Front matter

Vivarium edits front matter line by line and does not serialise it again, so comments, key order, quoting and unknown keys stay (`crates/core/src/front/front_data.rs`). A few keys have no `x-vivarium-` prefix: `okf_version`, `type`, `title`, `description`, `status`, `sources`, `generated`, `verified` and `superseded_by`.

In the tables, the prefix `x-vivarium-` is written `x-`. **A branch path** and **a root path** are file paths, relative to the file that holds them.

### Any file

| Key | Values | Meaning |
|---|---|---|
| `type` | text | What the file is |
| `title` | text | Its name |

### `index.md` of a work

| Key | Values | Meaning |
|---|---|---|
| `okf_version` | `"0.3"` | Marks the folder as a work |
| `x-kit` | a kit id | Kind of writing |
| `x-form` | for narrative `novel` or `serial`; each kit has its own | Form of the work |
| `x-state` | `idea`, `en-curso`, `en-revision`, `en-pausa`, `terminado` | Where the work stands |
| `x-archived` | a day, or `true` | The work is archived |
| `x-episode-span-days` | whole number, 1 to 3660 | Days of story time one episode covers |

### `branch.md` and parts

| Key | Values | Meaning |
|---|---|---|
| `type` | `Branch` | Required |
| `x-level` | a level id | Which level of the species it is |
| `x-name` | text | A name the author gave it |
| `x-label` | text | Its own label, shown for it |
| `x-number` | number | A number written by hand |
| `x-order` | number | Order among its siblings |
| `status` | `draft`, `approved`, `scheduled`, `stable`, `deprecated` | State. See [Branches](#branches) |
| `x-planned` | `YYYY-MM-DD` | Planned day |
| `x-approved` | day | When it was approved, in works that come out together |
| `x-reopened` | day | An approval was undone because the text changed |
| `x-published` | day | When it was published |
| `x-published-link` | link | Where it was published |
| `x-archived` | day | When it was archived |
| `x-point-of-view` | root path | Whose eyes tell it; a part takes its chapter's |
| `x-cover`, `x-cover-alt` | path under `<name>.assets/`; text | Cover picture of a part |
| `x-moves` | list of `who > arc: what` or `who: what` | What the branch changes in the story |
| `x-starts` | a story day | When an episode starts in story time |

### Roots

| Key | Values | Meaning |
|---|---|---|
| `type` | a template id, such as `Character`; `Root` for a blank one | Required |
| `description` | text | One line |
| `status` | absent or `stable`, `draft`, `deprecated` | Firm, draft or retired |
| `x-previous-status` | a status, or `absent` | What to go back to after retiring |
| `superseded_by` | path | The root that replaces this one |
| `generated`, `verified` | `{ by, at }` | Who wrote it; who confirmed it |
| `sources` | list with `resource` and optionally `id` | Where the facts come from |
| `x-alias` | list | Other names |
| `x-former-names` | list | Names it had before a rename |
| `x-context` | `always`, `never`; absent means detected | Whether assistants get it; `never` withholds it |
| `x-order` | number | Order in its list |
| `x-story-order` | whole number | Place of an event when arranged by hand |
| `x-properties` | list | See [Properties](#properties) |
| `x-connections` | list | Connections to other roots |
| `x-label` | list of `{ value, since }` | Labels of a relationship; a plain string is one label |
| `x-links` | list of `{ to, label }` | Older labelled links, still read |
| `x-hidden-links`, `x-dismissed-links` | list of paths | Links not to show or suggest |
| `x-picture`, `x-picture-alt` | path; text | Picture of the root |
| `x-cover` | path | Cover picture |
| `x-media` | list of `file`, `caption` | Attached media |
| `x-relation` | path | Links a brought-in reference to its relationship |

### Templates and species

| Key | Where | Meaning |
|---|---|---|
| `x-id` | template | The `type` of the roots made from it |
| `x-group`, `x-icon` | template | Group and icon in the list of templates |
| `x-properties` | template | The properties it proposes |
| `x-species` | `species.md` | Species id |
| `x-levels`, `x-numbers`, `x-outline-name`, `x-material-name`, `x-released`, `x-firm-at`, `x-goes-out`, `x-dash`, `x-zeed`, `x-tone`, `x-readings` | `species.md` | See [Species](#species) |

### Notebook, material, voice, practice

| Key | Where | Meaning |
|---|---|---|
| `x-date` | entry | Its day |
| `x-about` | entry | The branch it is about |
| `x-origin` | entry, material | Where it came from: a file name or a link |
| `x-who`, `x-until` | entry | Who it is about; until when it holds |
| `x-conversation` | note | The chat conversation it was saved from |
| `x-edited` | entry | When it was last edited |
| `x-before`, `x-after` | revision | The passage before and after |
| `x-decided-on`, `x-decided-by`, `x-decision`, `x-replaces` | decision | When, who, what holds now, what it replaced |
| `x-retired-phrases` | decision | List of old wordings to look for |
| `x-state` | decision | `decidida` when new; `retirada` or `retirado` stops the check |
| `x-kept` | decision | Places the author said are already right, as `file#phrase` |
| `x-kind` | material | `interview`, `transcript`, `document`, `web`, `image` |
| `x-added` | material | Day it was added |
| `x-media`, `x-pages` | material | Its file and its pages |
| `x-underlined` | material | Anchors of underlined lines, space separated |
| `x-voice` | files in `voice/` | Role of the file, such as `log` |
| `x-practice` | `practice-log.md` | `log` |

### Read from older formats

A root written this way is still read. When the author saves it, these keys become the new form. Keys that cannot be turned stay as they are. Notebook entries are not converted.

| Old key | Becomes |
|---|---|
| `x-fields` (`label`, `value`) | text properties |
| `x-links` (`to`, `label`) | `x-connections` |
| `x-label` as a string | a list of labels |
| `x-known-by` | a `who-knows` property: `knows` or `suspects` |
| `x-unknown-by` | the same property: `not-yet` |
| `x-between` | the property «Entre», which holds roots |
| `x-alias-used-by` | a `text-per-root` property |
| fixed kit fields: `x-age`, `x-role`, `x-appearance`, `x-desire`, `x-hides`, `x-location`, `x-atmosphere`, `x-visitors`, `x-events-here`, `x-owner`, `x-state` (of a root), `x-opened`, `x-planted`, `x-closes`, `x-announced`, `x-members`, `x-binds`, `x-meaning`, `x-returns`, `x-when`, `x-where`, `x-origin` (of a reference), `x-relevance`, `x-sense`, `x-feeling`, `x-poems`, `x-address` | a property named after the field's Spanish label, which each kit defines |

## Branches

A branch is a piece of the text with a place in the tree. A leaf is a file, `part-1.md`. A branch that holds others is a folder with its own text in `branch.md`.

```text
branches/
└── ep3-harvest-festival/
    ├── branch.md
    └── ch-05-iris/
        ├── branch.md
        ├── part-1.md
        └── part-2.md
```

```markdown
---
type: Branch
x-vivarium-level: part
status: stable
x-vivarium-order: 1
---

Iris dejó el farol junto a la verja y no lo apagó.
```

A branch is identified by its path, for example `branches/ep3-harvest-festival/ch-05-iris/part-1.md`. When a leaf becomes a folder, or a branch moves to another one, `.vivarium/branch-locations.json` maps the old path to the new one, so a `since` or another link a root has to a branch still resolves. A deleted branch stays in the map as itself, and a new branch takes another name, so that it does not open with what the old one had. A branch that moves takes every Markdown file of its folder, archived texts and `notes.md` included, and the folder it leaves empty goes away. What Vivarium keeps of that one branch under `.vivarium/` (comments and their places and decisions, drafts, a close in progress) moves with it, and the files that name branches (`publication.json`, `mention-dismissals.json` and the rest) are rewritten. `decisions.jsonl`, `additions/` and `conversations/` keep the path of their time and are read through the same map: a card of changes accepted after its part moved is made where the part is now, and a question asked again is asked about it there. A branch that moves never writes over a record kept of another one, nor takes it up: it takes another name. One that goes back where it was takes up its own again. Hidden names and `*.assets` folders are not branches, and `index.md` and `log.md` are not leaves. A folder without `branch.md` shows as a plain group.

**Levels** come from the species. Nesting is folders. Siblings sort by `x-order`, then by file name; those without an order go last.

**Numbers** are mostly computed, not stored. A level may number across the whole work, among siblings, or not at all. A written `x-number` wins, and the count goes on from it.

**State.** `draft` is open text. `approved`, `scheduled`, `stable` and `deprecated` are locked. `scheduled` carries its day in `x-planned` and counts as approved without one. `stable` means published (`published` is read the same way). `deprecated` means archived; bringing it back makes it `draft`.

## Roots

A root is one thing the work knows about: a character, a place, a secret. It is one file, `roots/<folder of the type>/<name>.md`, such as `roots/characters/nora-vance.md`. A group is a subfolder whose `index.md` has `type: RootGroup` and a `title`.

The body is free text. A new root looks like this, before anyone fills it in (kit fields left out):

```yaml
---
type: "Character"
title: "Nora Vance"
x-vivarium-alias: []
status: draft
generated: { by: "human:author", at: "2026-12-10" }
x-vivarium-properties: []
---
```

### Properties

`x-vivarium-properties` is a list. Each entry has `name`, `holds`, `values` and, for a choice, `options`. Names compare without case or accents; `ñ` stays distinct.

| `holds` | A value is |
|---|---|
| `text` (default) | text |
| `list` | several things |
| `option` | one of `options` |
| `root` | one root path or several |
| `moment` | a branch path, or words for a time |
| `who-knows` | `who` plus `knows`, `suspects` or `not-yet` |
| `text-per-root` | `of` (a root) plus text |

An unknown `holds` is shown as text and written back unchanged.

| Key of a value | Meaning |
|---|---|
| `value` | The value |
| `since` | Branch path from which it holds; absent means always |
| `source` | `id` of one of the file's `sources` |
| `who` | Root path, or `reader` |
| `of` | Root path the text is about |
| `planned` | `{ value, in, was }`: what is to come, and in which branch |
| `believes` | What that person thinks until then |
| `understood` | What was understood of a moment written in words |

A new value does not erase an earlier one. At a given branch, the value that holds is the last one whose `since` is that branch or an earlier one in the telling. Keys Vivarium does not know inside a value stay.

```yaml
x-vivarium-properties:
  - name: Color
    holds: option
    options: [azul, gris]
    values:
      - value: azul
      - value: gris
        since: ../../branches/ep3-harvest-festival/ch-05-iris/part-2.md
  - name: Quién lo sabe
    holds: who-knows
    values:
      - who: reader
        value: not-yet
        planned:
          value: knows
          in: ../../branches/ep3-harvest-festival/ch-05-iris/part-2.md
        believes: que se hundió
  - name: Trato
    holds: text-per-root
    values:
      - of: ../characters/nora-vance.md
        value: la pinta
```

### Connections and relationships

A connection is written in one of the two roots:

```yaml
x-vivarium-connections:
  - with: ./iris-calloway.md
    labels:
      - value: se evitan
```

Each label may have a `since`. A connection can become a root of type `Relationship`. Then the labels live in its `x-vivarium-label`, and the property «Entre» holds the two roots.

## Templates

A template proposes properties for a type of root. It never binds: a root may have more or fewer. A work with no `templates/` folder uses the kit's.

```markdown
---
type: Template
title: Personaje
x-vivarium-id: Character
x-vivarium-properties:
  - name: Qué quiere
    holds: text
    help: Lo que persigue, y por qué
    shown-at-creation: true
  - name: Qué esconde
    holds: root
    accepts: [Secret]
    how-many: many
    shown-at-creation: true
---
```

A property of a template has `name` and `holds`, and optionally `help`, `accepts` (root types), `options`, `how-many` (`one`, `two` or `many`) and `shown-at-creation`.

## Species

`species.md` holds the settings that shape one work. A work without it uses the species shipped for its kit (`crates/engine/kits/species/`), or the free one when the kit ships none. A key that is missing takes the value of the free species, except `released`, `goes-out` and `dash`, which then follow the work's kit and form. Reading never changes the file.

| Key (after `x-vivarium-`) | Decides | Values |
|---|---|---|
| `levels` | The levels, outermost first | list of `{ id, singular, plural, gender, numbered }`; `gender` is `masculine` or `feminine` |
| `numbers` | Numbering style | `"3.2"` or `none` |
| `outline-name` | Name of the outline | `Escaleta`, `Índice` |
| `material-name` | Name of the material section | `Material` |
| `released` | How the work comes out | `installments`, `together` |
| `firm-at` | When a text counts as firm | `publish`, `approve`; follows `released` |
| `goes-out` | What leaves with a published text | `text`, `all` |
| `dash` | What a leading dash means | `dialogue`, `list` |
| `zeed` | The questions of the idea document | three texts |
| `tone` | The headings of the tone | list |
| `readings` | The names of the assistants' readings | list |

```markdown
---
type: Species
title: Narrativa larga
x-vivarium-species: long-form-narrative
x-vivarium-outline-name: Escaleta
x-vivarium-released: installments
x-vivarium-firm-at: publish
x-vivarium-goes-out: text
x-vivarium-dash: dialogue
x-vivarium-zeed: [La pregunta, Quién la lleva, Lo que se guarda para el final]
x-vivarium-tone: [Distancia, Lo dicho y lo callado, Ritmo, Humor]
x-vivarium-readings: [Historia, Escritura, Corrección]
---
```

## The body

Blocks are separated by blank lines, except inside fenced code, a fold and an item of a list: what is indented under an item belongs to it, blank lines included. A blank line between two items parts two lists. The editor understands `#` headings, bullet, numbered and task lists, quotes, tables, fenced code, `> [!NOTE]` notices and `<details>` folds. A block it does not model, such as other HTML or a setext heading, is kept byte for byte and not edited as rich text. A block the author does not change keeps its bytes. What Markdown cannot write as the editor shows it, such as a space at the end of an item or an italic that ends on a space, is written in the nearest way it can, with every word. Fenced code a file never closes runs to its end; writing something after it closes it.

A line alone that starts with a hyphen (`- Ven`) is a line of dialogue, so a list of one item is written with an asterisk (`* El muelle`). When what follows a list is indented and is not part of it, a line with `<!-- -->` keeps them apart: the app does not show it, and it never goes out.

In verse (a level or kit marked as verse), line breaks and indentation are kept.

**Scenes.** A row of asterisks (`* * *` or `***`) changes scene. A row of dashes only divides the text, unless a named scene starts there. In a text brought in from outside, a row of dashes did change scene, so the prose of a type with scenes comes in with a scene's comment under each row, but none under a row at the end of the text or inside a comment of the author's. A scene may carry its data in a comment under the row:

```markdown
* * *
<!-- scene: k7x2q9f1
when: 2026-11-15 20:30
place: El puerto
present: Iris, Theo
kind: conversation
-->
```

**What goes out.** A comment on the line before a block marks it: `<!-- vivarium: only-me -->` keeps it back, `<!-- vivarium: goes-out -->` sends it. «Only me» keeps back the whole block after it, and every line under the mark up to the first blank one. When a block is taken out, moved or added and that would part such a line from its mark, the line gets a mark of its own. A mark on a line of its own is a mark, whatever comment or code was left open above it. HTML comments never go out. Task lists, views of roots and forms stay back even when `x-vivarium-goes-out` is `all`.

**Media** are ordinary links on a line of their own. Two or more picture lines with no blank line between them are a gallery.

```markdown
![La lonja](part-1.assets/lonja.png)

[La campana](part-1.assets/campana.m4a)
```

**Views, charts, diagrams and forms** are fenced blocks. The first word after the fence says which.

| Fence | Content |
|---|---|
| `vista` | `raices:` a type, by its name; `forma:` `tabla`, `tablero`, `galeria` or `calendario` |
| `grafica` | `tipo:` `barras`, `horizontal`, `lineas` or `anillo`, with `titulo:` and `datos:`; or `tipo: cifra` with `valor:` and `texto:` |
| `mermaid` | a Mermaid diagram |
| `ficha` | a form: one `question: answer` per line |

````markdown
```vista
raices: secretos
forma: tabla
```

```grafica
tipo: barras
datos:
  Nora: 41
```
````

In a chart, a row of `datos:` with no name or no value yet is left out, and `datos:` ends at the next of the chart's own lines on the left edge. A number may be under zero, though a ring cannot draw it. A fence with a line or a value that no chart can show is printed as its words in the HTML and the PDF.

## Notebook

Each entry is a file in `notebook/<folder of its kind>/`. The kinds are decisions (`type: Decision`), revisions (`type: Revision`), notes (`type: Note`) and any a kit adds, such as `Knowledge` in long-form narrative. A decision filed as a root in `roots/decisions/` is read as a notebook decision and stays there.

```markdown
---
type: Decision
title: Nora ya no cuenta barcas
x-vivarium-decided-on: "2026-12-11"
x-vivarium-decided-by: La autora
x-vivarium-decision: Nora mira el mar.
x-vivarium-replaces: Nora contaba las barcas.
x-vivarium-retired-phrases:
  - contaba las barcas amarradas
x-vivarium-state: decidida
---

Contar barcas era un tic de otra versión.
```

A kept chat is a note with `x-vivarium-conversation`. Its body writes each message under its speaker in bold (`**Tú**`, `**Claude**`, `**Codex**`). The chats themselves are `.vivarium/conversations/<id>.json`.

## Material and canon

Each piece of material is one Markdown file in `material/`, with `type: Material`; its files are in `<name>.assets/`. The name is the day it was added and a number. Removed material waits in `.vivarium/removed/`, and its name is not given to anything else while it waits there or a text of the work links to it.

`canon/` holds documents the work is built on, as Markdown with a stable anchor on each line, next to their originals.

## Comments

Comments are not written into the text. Each branch has one file, `.vivarium/leaves/<branch path>.json`:

```json
{ "version": 1, "comments": [ ... ] }
```

A comment has `id`, `author`, `label`, `root`, `quote`, `prefix`, `suffix`, `rationale`, `proposal`, `status` (`open`, `accepted`, `rejected`, `resolved`), `reason`, `createdAt` and `thread`. The quote with its surroundings anchors it. Vivarium refuses a file with another `version`.

## .vivarium

`.vivarium/` is not part of the OKF package. Much of it is the only copy of something the author did, so do not delete it as a cache.

"Cache" means Vivarium can rebuild it. "Versions" means git may record it. "Cloud" means the cloud copy takes it; see [Sync and copies](sync-and-copies.md).

### In a work

| Path | Holds | Cache | Versions | Cloud |
|---|---|---|---|---|
| `index.sqlite` and its `-wal`, `-shm`, `-journal` | index of roots and mentions | yes | no | no |
| `cache/` | thumbnails and other derived data | yes | no | no |
| `tmp/` | work in progress of a write | no | no | no |
| `*.lock` | locks | no | no | no |
| `leaves/` | comments | no | yes | yes |
| `comment-anchors/` | where comments moved to | no | yes | yes |
| `comment-decisions/` | a comment decision not finished yet | no | no | no |
| `conversations/` | chats | no | yes | yes |
| `decisions.jsonl` | log of accepted and rejected proposals | no | yes | yes |
| `drafts/` | draft history of a branch | no | yes | yes |
| `close/` | a part's close, prepared | no | yes | yes |
| `agent/` | the assistants' notes, memory, journal, settings and skills | no | yes | yes |
| `presence.json`, `archived-roots-dismissed.json` | pending proposals; dismissed archived roots | no | yes | yes |
| `proposals/` | in `undo/`, the text before an accepted proposal | no | yes | yes |
| `paragraph-proposals.json` | proposals on paragraphs | no | yes | yes |
| `additions/` | facts added to roots, and how to undo them | no | yes | yes |
| `canon/` | who the assistant thinks speaks, not yet confirmed | no | only with a cloud copy | yes |
| `branch-locations.json` | old branch paths | no | yes | yes |
| `publication.json` | what was last marked as published | no | yes | yes |
| `types.json`, `map-pins.json`, `metrics-set-aside.json` | level names, map positions, dismissed questions | no | yes | yes |
| `spelling-ignored.json`, `kept-aliases.json`, `mention-dismissals.json` | things the author waved off | no | yes | yes |
| `removed/` | removed material | no | yes | no |
| `migration/`, `phone/` | state of a bring-in; state of a phone | no | no | no |

Files named `.reorder-*.json` are the journal of a move in progress. Do not delete them.

### In the space

| Path | Holds | Versions | Cloud |
|---|---|---|---|
| `space.json` | settings of the space: appearance, text, dictation and others | yes | yes |
| `agent/` | the assistants' model settings, identity and memory for the space | yes | yes |
| `preferences-proposals.md` | proposed preferences not yet decided | yes | yes |
| `voice.json` | earlier versions of the voice's traits, and what the author waved off | yes | yes |
| `questions/` | questions left by joining two copies | yes | yes |
| `space/id` | an id for this folder on this computer | no | no |

Vivarium keeps the index and `cache/` out of git with two lines in `.git/info/exclude`. A `.gitignore` at the root is written only when an existing folder is brought in. The cloud copy also leaves out other hidden files, files over 100 MiB and links.

Syncing with a phone is a different list: of the hidden files, it carries only `types.json`, `map-pins.json`, `metrics-set-aside.json`, `publication.json` of a work and `voice.json`. See [Mobile](mobile.md).

## Outside the author's folder

The app's identifier is `app.vivarium.desktop`. On the Mac:

| Place | Holds |
|---|---|
| `~/Library/Application Support/app.vivarium.desktop/author-space.json` | which space is open |
| same folder, `cloud-copies.json` | the cloud copies it knows |
| same folder, `recent-searches.json` | recent searches |
| same folder, `new-trees/` | paused conversations for starting a work |
| same folder, `dictation/` | the downloaded speech model |
| same folder, `hub/` | pairing with a phone: keys, state, incoming files |
| `~/Library/Caches/app.vivarium.desktop/` | prompt files that exist only while an assistant runs |
| `~/Library/Logs/Vivarium/` | the error log, one file per day, and `open`, which the open app keeps locked so that a second copy does not start |

The key of a cloud copy is kept in the macOS Keychain.

## What Vivarium promises about files

- **Untouched text keeps its bytes.** An edit rewrites the lines and blocks that change.
- **Unknown data stays.** Unknown keys, unknown `holds` and unknown keys of a value are written back.
- **Old formats are read and converted late.** Opening and reading convert nothing. A root is converted when it is saved. In a space with versions, a version named `Antes de convertir al formato nuevo` is recorded before the first root of a work is converted; if that fails, nothing is converted.
- **Writes are careful.** The engine writes a temporary neighbour, moves the target aside, checks it is what it expected, and installs the new file without replacing. For an instant the path is empty; a file left aside is put back on the next open. A new file never replaces one whose name differs only in case or accents. On a file system without the needed operations, nothing is saved.
- **Outside changes are not overwritten.** A save is refused when the file changed since it was read. In a space with versions, what another program wrote is recorded as a version named `Cambio hecho fuera de Vivarium`, and unsaved typed text as one named `Tu texto sin guardar`.

Editors and scripts can change the files. They should write whole files and keep the keys they do not understand. How the engine writes is in [Architecture](architecture.md).
