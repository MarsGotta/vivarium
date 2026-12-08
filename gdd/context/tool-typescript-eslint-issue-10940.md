---
source: https://github.com/typescript-eslint/typescript-eslint/issues/10940
date: 2026-12-08
---

# typescript-eslint #10940: Use TS 7 for type information (pinned)

Retrieved 2026-12-08 by GitHub REST API (`gh api`), issue body and comments as stored. Excerpts below are verbatim; only the headings and the line references are added.

## Issue

~~~~~
#10940 Enhancement: Use TS 7 (tsgo / typescript-go) for type information
state: open (None), created 2025-03-11T19:04:36Z, closed None

### Before You File a Proposal Please Confirm You Have Done The Following...

- [x] I have [searched for related issues](https://github.com/typescript-eslint/typescript-eslint/issues?q=is%3Aissue+label%3A%22enhancement%3A+plugin+rule+option%22) and found none that match my proposal.
- [x] I have searched the [current rule list](https://typescript-eslint.io/rules/#rules) and found no rules that match my proposal.
- [x] I have [read the FAQ](https://typescript-eslint.io/linting/troubleshooting) and my problem is not listed.

### Relevant Package

typescript-estree

### My proposal is suitable for this project

- [x] I believe my proposal would be useful to the broader TypeScript community (meaning it is not a niche proposal).

### Description

TypeScript is getting ported to Go! It's going to be 10x faster! Blazing fast! Speed! 🔥 ⚡

https://devblogs.microsoft.com/typescript/typescript-native-port/

If we could use this to power typed linting, that'd be great for users. Type checking performance is _the_ bottleneck for the vast majority of correctly configured lint rules that use typescript-eslint.

We believe there are currently _at least_ three major difficulties with typescript-eslint using tsgo in 2025:

1. ESLint does not yet support asynchronous parsers: https://github.com/eslint/eslint/issues/15475
    * ~~It's very likely that tsgo will be consumed via native binding APIs (WASM), and so will almost certainly be asynchronous~~
    * ~~typescript-eslint could in theory use something like [`synckit`](https://www.npmjs.com/package/synckit) but that presents data serialization difficulties~~
    * Edit: per https://github.com/typescript-eslint/typescript-eslint/issues/10940#issuecomment-2715502934 and https://github.com/typescript-eslint/typescript-eslint/issues/10940#issuecomment-2715587307, this might not be a blocker for long (thanks @jakebailey and @nicolo-ribaudo for the notes!)
2. tsgo is not stable and is many months away from being stable. It won't likely be the primary stable version of TypeScript within the next ~1-2 major versions of typescript-eslint.
3. ESLint rules in and out of typescript-eslint still rely on the JS-land AST, so even if we had a stable async parser, there's design work to be done communicating AST nodes _and_ type information back from Go/WASM land to JS-land

So, although we'd very much like to be 10x faster (!!), it will take a lot of design exploration and work.

**If you'd like to work on this, please go ahead.** Seeing your experimentation will help inform how typescript-eslint can adopt faster typed linting in the fu
~~~~~

## Comments

~~~~~
bradzacher (2026-04-24T02:31:46Z):
There's nothing to bump here -- we're still waiting for the API to release.
We can't integrate without an API.

---

bradzacher (2026-07-09T07:45:54Z):
For **now** - there is nothing we can do to support tsgo / TSv7. As mentioned in the blog post and highlighted above - there is currently no stable JS API.

The blog post and thread contains information on how to set things up for both v6 and v7.

Until we have more information or things in the work, I'm going to lock this thread to keep noise to a minimum for everyone subscribed and waiting.

If you require support - consider reaching out on discord.

---

JoshuaKGoldberg (2026-09-11T16:27:10Z):
I'm working on this. I don't know how long it will take.

---

JoshuaKGoldberg (2026-09-29T23:01:08Z):
Status update: typescript-eslint's WIP TypeScript 7.1 support is looking more and more stable. The TypeScript team has been graciously working with us to fill in the APIs we need - thanks in particular to @andrewbranch as our point of contact recently.

I've gotten #12803 ready for internal team review. Most of the time it's measuring slightly faster than the baseline of TypeScript 6, but then we keep finding performance improvements for TS6 that push its performance back the other way. Also a long trail of small semi-related tweaks that need to happen to make the TS7 changes less jarring.

I'm going to clear the current round of filed TS6 performance issues so we can get one last clear baseline:

* #12746 -> #12748
* #12922 -> #12923
* #12936 -> #12934

...then do a last round of performance investigations & improvements for #12803 before marking it as ready for review. This is difficult because a lot of the APIs we might want for optimizing (e.g. pre-querying many files' types at once) are not available in ESLint right now - #11677. So we're not expecting performance to be significantly better with TS7 than TS6 at least for this initial IPC-based version.
~~~~~
