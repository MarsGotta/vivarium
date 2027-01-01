//! The slips against the norm in a text, and their correction.

use vivarium_core::{Document, Slip as CoreSlip, check as norm_check};

use crate::base::error::EngineError;
use crate::text::payload::{NormKind, NormPiece, NormSlip};

/// The passages the fixed norm check marks, with a few words around each, so that the copy-editing
/// pass does not comment on them twice.
pub(crate) fn norm_passages(document: &Document) -> Vec<String> {
    const AROUND: usize = 24;
    let source = document.source();
    let mut seen = Vec::new();
    for slip in vivarium_core::check(document)
        .into_iter()
        .filter(|slip| !slip.rich)
    {
        for piece in &slip.pieces {
            let start = (piece.source.start.saturating_sub(AROUND)..=piece.source.start)
                .find(|at| source.is_char_boundary(*at));
            let end = (piece.source.end..=(piece.source.end + AROUND).min(source.len()))
                .rev()
                .find(|at| source.is_char_boundary(*at));
            if let (Some(start), Some(end)) = (start, end) {
                let text = source[start..end].replace('\n', " ");
                if !seen.contains(&text) {
                    seen.push(text);
                }
            }
        }
    }
    seen.truncate(60);
    seen
}

/// The slips of the rules the author left on.
pub(crate) fn enabled_slips(document: &Document, disabled: &[NormKind]) -> Vec<CoreSlip> {
    let mut slips = norm_check(document);
    slips.retain(|slip| !disabled.contains(&norm_kind(slip)));
    slips
}

pub(crate) fn norm_kind(slip: &CoreSlip) -> NormKind {
    match slip.kind {
        vivarium_core::SlipKind::Dash => NormKind::Dash,
        vivarium_core::SlipKind::Quotes => NormKind::Quotes,
        vivarium_core::SlipKind::Opening => NormKind::Opening,
        vivarium_core::SlipKind::Dots => NormKind::Dots,
        vivarium_core::SlipKind::Space => NormKind::Space,
    }
}

pub(crate) fn norm_slip(slip: &CoreSlip) -> NormSlip {
    NormSlip {
        block_id: slip.block_id.clone(),
        kind: norm_kind(slip),
        mark_start: unit(slip.mark.start),
        mark_end: unit(slip.mark.end),
        pieces: slip
            .pieces
            .iter()
            .map(|piece| NormPiece {
                start: unit(piece.plain.start),
                end: unit(piece.plain.end),
                replacement: piece.replacement.clone(),
            })
            .collect(),
    }
}

pub(crate) fn unit(offset: usize) -> u32 {
    u32::try_from(offset).unwrap_or(u32::MAX)
}

/// The source with every slip's pieces spliced in, last first, so each offset stays valid and every
/// byte outside the slips keeps its value.
fn splice_slips(source: &str, slips: &[CoreSlip]) -> String {
    let mut pieces: Vec<&vivarium_core::Piece> = slips
        .iter()
        .filter(|slip| !slip.rich)
        .flat_map(|slip| &slip.pieces)
        .collect();
    pieces.sort_by_key(|piece| std::cmp::Reverse(piece.source.start));
    let mut out = source.to_owned();
    for piece in pieces {
        out.replace_range(piece.source.clone(), &piece.replacement);
    }
    out
}

/// The text with its slips put right, or only the ones of `only`. The editor keeps the ids it holds: a fresh parse would
/// renumber every block and the next save or undo would name the wrong one.
pub(crate) fn norm_fixed(
    document: &Document,
    disabled: &[NormKind],
    only: Option<&[NormSlip]>,
) -> Result<Document, EngineError> {
    let mut slips = enabled_slips(document, disabled);
    if let Some(chosen) = only {
        // Each found by what it is and not by its place in a list that the rules may have changed since the check: the
        // others stay as the author wrote them, and a slip that is no longer there is not replaced by another.
        slips.retain(|slip| chosen.contains(&norm_slip(slip)));
        if slips.len() != chosen.len() {
            return Err(EngineError::ExternalEditConflict);
        }
    }
    let fixed = document.resplice(splice_slips(document.source(), &slips));
    // The words of headings, lists, quotes and tables are fixed the way the editor writes them.
    Ok(vivarium_core::fix_rich(&fixed, &slips)?)
}
