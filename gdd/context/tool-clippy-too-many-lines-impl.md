---
source: https://github.com/rust-lang/rust-clippy/blob/rust-1.100.0/clippy_lints/src/functions/too_many_lines.rs
date: 2026-12-08
---

# Clippy too_many_lines: how lines are counted

Retrieved 2026-12-08 by raw file download (curl) of the maintainer-published source. Excerpts below are verbatim; only the headings and the line references are added.

Reading of the code (own summary, not the source): closures are skipped, the function body braces are removed, blank lines and comment-only lines are not counted, and the lint fires when the count is greater than the threshold.

## Counting logic

(lines 12-80 of the source file)

~~~~~
pub(super) fn check_fn(
    cx: &LateContext<'_>,
    kind: FnKind<'_>,
    body: &hir::Body<'_>,
    span: Span,
    def_id: LocalDefId,
    too_many_lines_threshold: u64,
) {
    // Closures must be contained in a parent body, which will be checked for `too_many_lines`.
    // Don't check closures for `too_many_lines` to avoid duplicated lints.
    if matches!(kind, FnKind::Closure) || (span.from_expansion() && span.in_external_macro(cx.sess().source_map())) {
        return;
    }

    if is_lint_allowed(cx, TOO_MANY_LINES, cx.tcx.local_def_id_to_hir_id(def_id)) {
        return;
    }

    let mut line_count: u64 = 0;
    let too_many = body.value.span.check_text(cx, |src| {
        let mut in_comment = false;
        let mut code_in_line;

        let function_lines = if matches!(body.value.kind, hir::ExprKind::Block(..))
            && src.as_bytes().first().copied() == Some(b'{')
            && src.as_bytes().last().copied() == Some(b'}')
        {
            // Removing the braces from the enclosing block
            &src[1..src.len() - 1]
        } else {
            src
        }
        .trim() // Remove leading and trailing blank lines
        .lines();

        for mut line in function_lines {
            code_in_line = false;
            loop {
                line = line.trim_start();
                if line.is_empty() {
                    break;
                }
                if in_comment {
                    if let Some(i) = line.find("*/") {
                        line = &line[i + 2..];
                        in_comment = false;
                        continue;
                    }
                } else {
                    let multi_idx = line.find("/*").unwrap_or(line.len());
                    let single_idx = line.find("//").unwrap_or(line.len());
                    code_in_line |= multi_idx > 0 && single_idx > 0;
                    // Implies multi_idx is below line.len()
                    if multi_idx < single_idx {
                        line = &line[multi_idx + 2..];
                        in_comment = true;
                        continue;
                    }
                }
                break;
            }
            if code_in_line {
                line_count += 1;
            }
        }
        line_count > too_many_lines_threshold
    });

    if too_many {
~~~~~
