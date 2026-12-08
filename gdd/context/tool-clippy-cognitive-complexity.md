---
source: https://github.com/rust-lang/rust-clippy/blob/rust-1.100.0/clippy_lints/src/cognitive_complexity.rs
date: 2026-12-08
---

# Clippy lint cognitive_complexity (group and known problems)

Retrieved 2026-12-08 by raw file download (curl) of the maintainer-published source. Excerpts below are verbatim; only the headings and the line references are added.

## Lint declaration

(lines 15-42 of the source file)

~~~~~
declare_clippy_lint! {
    /// ### What it does
    /// We used to think it measured how hard a method is to understand.
    ///
    /// ### Why is this bad?
    /// Ideally, we would like to be able to measure how hard a function is
    /// to understand given its context (what we call its Cognitive Complexity).
    /// But that's not what this lint does. See "Known problems"
    ///
    /// ### Known problems
    /// The true Cognitive Complexity of a method is not something we can
    /// calculate using modern technology. This lint has been left in
    /// `restriction` so as to not mislead users into using this lint as a
    /// measurement tool.
    ///
    /// For more detailed information, see [rust-clippy#3793](https://github.com/rust-lang/rust-clippy/issues/3793)
    ///
    /// ### Lints to consider instead of this
    ///
    /// * [`excessive_nesting`](https://rust-lang.github.io/rust-clippy/master/index.html#excessive_nesting)
    /// * [`too_many_lines`](https://rust-lang.github.io/rust-clippy/master/index.html#too_many_lines)
    #[clippy::version = "1.35.0"]
    pub COGNITIVE_COMPLEXITY,
    restriction,
    "functions that should be split up into multiple functions",
    @eval_always = true
}
~~~~~
