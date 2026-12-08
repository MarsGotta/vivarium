---
source: https://github.com/helix-editor/spellbook
date: 2026-12-08
---
# Spellbook (pure-Rust Hunspell-format spellchecker, Helix project)

Sources read on 2026-12-08: README (GitHub API), repo metadata, https://crates.io/api/v1/crates/spellbook.
- crates.io 0.4.2 (2026-06-03), license MPL-2.0, ~655k downloads. GitHub: not archived, last push 2026-07-11, ~150 stars.

Verbatim README excerpts:
> Spellbook is a Rust spellchecking library compatible with the Hunspell dictionary format.
> Spellbook aims to be minimal: it is `no_std` and only requires `hashbrown` as a dependency.
> Spellbook is a work in progress and might see breaking changes to any part of the API as well as updates to the MSRV and dependencies.
> Currently the `check` API works well for `en_US` - a relatively simple dictionary - though it should work reasonably well for most other dictionaries. Some dictionaries which use complex compounding directives may work less well.
> The `suggest` API was added in v0.2.0 and should behave the same as Nuspell's `suggest`. (Meaning that phonetic suggestions are not implemented.)
> Spellbook should be considered to be in _alpha_. Almost all of the Hunspell test corpus tested by Nuspell is passing.

API shape: `Dictionary::new(&aff, &dic)`, `dict.check(&word) -> bool`, `dict.suggest(&word, &mut suggestions)`.

Other Rust options checked the same day (crates.io API):
- zspell 0.5.5 (2024-06-13), license reported "non-standard"; repo pluots/zspell last push 2024-09-03 (no activity for ~27 months).
- hunspell-rs 0.4.0 (2022-09-18), Apache-2.0 wrapper; hunspell-sys 0.3.1 (2022-10-24). Both bind the C++ Hunspell library and have not been released for ~4 years.
