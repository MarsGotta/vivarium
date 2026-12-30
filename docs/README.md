# Vivarium documentation

What Vivarium does, how it is made and how to work on it. Start from what you want to do.

## I write, and want to use the app

| I want to… | Read |
|---|---|
| Install it and write the first lines | [Getting started](guide/getting-started.md) |
| Write, move parts, leave notes, go back to an earlier text | [Writing](guide/writing.md) |
| Keep characters, places and ideas, and see how they connect | [Roots, documents and views](guide/roots-and-views.md) |
| Ask Claude or Codex for help and decide what stays | [The assistants](guide/assistants.md) |
| Take a text, or the whole work, out of the app | [Publishing](guide/publishing.md) |
| Keep a copy, or write on another device | [Copies and devices](guide/copies-and-devices.md) |
| Find a setting or a shortcut, or solve a problem | [Settings and help](guide/settings-and-help.md) |

The app is in Spanish and this guide quotes its words in «».

## I work on the code

| I want to… | Read |
|---|---|
| Run it, change it and prove the change | [Development](development.md) |
| Know what each part does and where code goes | [Architecture](architecture.md) |
| Know what a run of Claude or Codex can read and do | [Assistants](assistants.md) |
| Know how a save, a version, the cloud copy and the sync work | [Copies and sync](sync-and-copies.md) |
| Build or change the iPhone and iPad app | [Mobile](mobile.md) |
| Publish a version | [`release/README.md`](../release/README.md) |

## I want to read or write the files from another program

[File format](file-format.md) describes every file of an author's folder.

## Where each fact is kept

Two documents that say the same thing end up disagreeing. Each question has one place that answers it.

| Question | Place |
|---|---|
| What does the app do today, and how? | These pages, and the code |
| What must be true, screen by screen? | [`gdd/context/v1-spec.md`](../gdd/context/v1-spec.md) and [`v1-scenarios.md`](../gdd/context/v1-scenarios.md) |
| Why is it like this? | [`gdd/context/owner-decisions.md`](../gdd/context/owner-decisions.md), by date. The latest decision wins |
| How should each screen look? | [`design/`](../design/README.md) |
| Which rules never bend? | [`gdd/constitution.md`](../gdd/constitution.md) |
| What does an agent have to know before it changes the code? | [`AGENTS.md`](../AGENTS.md) and `.agents/skills/` |
| What changed in each version? | `release/notes/` |
| Which version of each tool and library? | `package.json`, `rust-toolchain.toml` and the lock files |

The documents under `gdd/context/` whose name ends in `-findings` or `-report` are research from before the code was written. They explain what was known then and are not kept up to date.

## Keeping these pages true

- A change that alters what a page says changes the page in the same pull request.
- A page says what the code does, not what it should do. What is missing is said as missing.
- Numbers that grow, line numbers and versions stay out: the reader looks at the file that has them.
- Everything is in English except the app's words, quoted as they are on the screen.
- Examples come from the invented stories in `fixtures/`, never from somebody's work.
