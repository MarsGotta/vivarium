//! The author's style caps and the work's dialogue dialect, checked without a model.
//!
//! The caps live in a Markdown file the author can edit (one section for everything they write and
//! one per work); this module parses and rewrites it, and measures a part against it. Every finding
//! carries a quote and a place, and nothing here blocks anything: the author decides.

mod across;
mod caps;
mod dialect;
mod findings;
mod sentences;

pub use across::{Motif, PartText, TraitHit, repeated_motifs, trait_hits};
pub(crate) use caps::sections;
pub use caps::{
    Caps, EVERYWHERE, TraitSpec, caps_in, new_caps_file, parse_caps, scope_text, with_scope,
};
pub use dialect::{Dialect, DialectKind, DialectSlip, dialect_slips};
pub use findings::{StyleFinding, StyleKind, style_findings};

#[cfg(test)]
mod tests;
