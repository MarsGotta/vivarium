---
source: https://github.com/ueberdosis/tiptap/issues?q=is%3Aissue+is%3Aopen+markdown
date: 2026-12-08
---

# TipTap GitHub issues on Markdown round-trip fidelity (as of 2026-12-08)

Retrieved with `gh search issues --repo ueberdosis/tiptap --state open "markdown"` and `gh issue view <n>` on 2026-12-08. Each issue URL is https://github.com/ueberdosis/tiptap/issues/<number>. Titles and quoted passages are verbatim from the issue bodies (third-party reports; maintainers have not necessarily confirmed them). State is as returned on 2026-12-08.

## Open issues whose title mentions Markdown round-trip, escaping or data loss (number, created, title)

- #8841 2026-11-30 "bug(core,markdown): decode standard HTML5 named character references in Markdown text"
- #8787 2026-11-17 "[Bug]: @tiptap/markdown drops the backslash from \\$"
- #8720 2026-11-08 "tiptap/markdown: link mark is dropped on inline images"
- #8829 2026-11-27 "Markdown task indentation compares tab characters as one column but dedents them as four"
- #8519 2026-10-15 "@tiptap/markdown 3.32.0: escapeMarkdownSyntax breaks roundtrip stability" (labels: area: markdown, complexity: medium, impact: high)
- #8471 2026-10-11 "[Markdown] serialize() over-escapes plain text: intraword _ gets a backslash, & < > become entities"
- #8884 2026-12-03 "Markdown parsing: sibling bullet items under an ordered list item become a staircase when indented with 4 spaces"
- #8719 2026-11-08 "[Bug]: @tiptap/markdown adds an empty paragraph between two tables on every round trip"
- #8478 2026-10-13 "[Bug]: Consecutive hard breaks are lost in a Markdown round trip"
- #8779 2026-11-14 "[Markdown] In Node, one parse and serialize turns Tiptap's own `<em>` and `<br>` output into visible text"
- #8445 2026-10-07 "[Markdown]: Ordered list drops items indented less than the first item"
- #8592 2026-10-25 "[Markdown] Option to not create empty paragraphs from extra blank lines (CommonMark parity)"
- #8134 2026-07-28 "Markdown serialization does not preserve escaped blocks after round-trip"
- #8568 2026-10-22 "[Bug]: Markdown serializer writes other marks inside inline code when code ranks before them"
- #8623 2026-10-27 "[Markdown] Unknown hyphenated tag in text (e.g. <pod-name>) is silently dropped on parse"
- #8460 2026-10-09 "[Markdown] Fenced code block indented by 1-3 spaces is dropped on parse" (labels include impact: critical)
- #8718 2026-11-08 "[Bug]: @tiptap/markdown does not escape block markers at the start of a paragraph ("1.", "-", "#", "---") or closing "#" in headings" (impact: high)
- #8511 2026-10-14 "@tiptap/markdown: serialize() loses inline code that has whitespace next to an edge backtick"
- #8395 2026-09-25 "[Bug]: @tiptap/markdown parses "Hi. there" as an ordered list and deletes the word; lists starting at 0 are renumbered"
- #8510 2026-10-14 "[Bug]: Markdown: a hard break in a heading doesn't round-trip, the rest of the heading becomes a paragraph"
- #8637 2026-10-29 "Markdown with inline code inside bold or a link breaks the schema, and partial marks are written inside the code span"
- #8468 2026-10-10 "[Markdown] Link hrefs keep HTML entities, so a URL with & breaks after a round trip"
- #8432 2026-10-03 "@tiptap/extension-mention: label containing a double quote is cut off after a Markdown round-trip"
- #8341 2026-09-15 "[Bug] @tiptap/markdown: code blocks containing backticks serialize with an unsafe fence and break on round trip"
- #8374 2026-09-23 "Markdown: links and images with spaces in the path lose their angle brackets and become plain text"
- #7728 2026-04-08 "Markdown serializer produces invalid nesting when strikethrough is combined with bold/italic"
- #8136 2026-07-28 "Markdown: CommonMark soft line breaks become literal \\n in text nodes and render as visible line breaks"
- #8314 2026-09-04 "Markdown: marks are dropped on inline atom nodes, so emphasis around them is lost on round trip"
- #8316 2026-09-05 "MarkdownManager registers tokenizers on the global marked singleton, so editors corrupt each other" (impact: high)
- #7495 2026-02-03 "getMarkdown returns `&nbsp;` when editor is empty"
- Performance: #8458 2026-10-09 "[Markdown] Table and TaskList tokenizers make parsing quadratic in document length"; #8820 2026-11-26 "Atomic Markdown block tokenizers repeatedly scan the remaining document"; #8836 2026-11-27 "@tiptap/markdown: allow marked 18 (unclosed emphasis lexes in quadratic time on marked 17)"

## Verbatim excerpts

### #8471 (open, 3.31.4): over-escaping of plain text

> `serialize()` escapes characters in plain text that do not need escaping. Every save changes the stored Markdown, even when the user did not touch that text.

```ts
roundTrip('Ask @olivia_rhye about it') // 'Ask @olivia\\_rhye about it'
roundTrip('R&D team')                  // 'R&amp;D team'
roundTrip('a < b > c')                 // 'a &lt; b &gt; c'
```

### #8519 (open, 3.32.0): "escapeMarkdownSyntax breaks roundtrip stability"

> This breaks the documented roundtrip idempotency contract: `md1 = rt(md0)` then `md2 = rt(md1)` should yield `md1 === md2`. With the current implementation, `md1 !== md2` for any content containing bold, italic, code blocks, links, or task lists.

(Reviewer note, not from the issue: the reproduction in this issue passes Markdown as `content` without `contentType: 'markdown'`, which the docs say is treated as HTML; the growth of escapes may follow from that. Treat this report with caution.)

### #8718 (open, 3.33.0): block markers at paragraph start not escaped

> When a paragraph **starts** with a character that has block meaning in Markdown, `serialize` writes it without an escape. On the next `parse`, the text turns into a different block. Sometimes the text is lost.

| Source | After one round trip, parsed again |
| --- | --- |
| `1\. January is the deadline` | ordered list "January is the deadline" |
| `\- not a list item` | bullet list |
| `\#` | empty heading, the `#` is gone |
| `\---` | horizontal rule, the text is gone |

### #8134 (open, 3.29.1): escaped blocks

> Escaped block syntax is parsed correctly as paragraph text, but loses the required escape on serialization.
> The same round-trip issue also affects other escaped blocks, including `\-`, `\+`, `\---`, Setext Headings and GFM table pipes.

### #8395 (open, 3.31.3): sentences parsed as ordered lists

> Any paragraph starting with a 1-2 letter word (or a roman-numeral-looking word) followed by `.` or `)` is parsed as an ordered list. The word is treated as the marker and dropped, so the text is lost on the first `getMarkdown()`.

| Input | `getMarkdown()` |
|---|---|
| `Hi. there` | `1. there` |
| `Ok. Next step.` | `1. Next step.` |

Comment by jaro-sagan, 2026-10-14: "the "Hi. there" part of this still happens on 3.32.0. I see it was fixed on main in #8377, but it looks like that never got backported to release/v3, so it's not in any 3.x release yet."
Comment by jasonkuhrt, 2026-11-21: "#8377 keeps `Ms.` and `Hi.` out of lists on `main`, but intentional `a.` and `i.` lists still become typed lists, while CommonMark and GFM readers show the same lines as text."
PR #8377 "fix(extension-list): keep courtesy titles out of ordered lists": MERGED 2026-09-24 into base `main`.

### #8136 (open, 3.29.x): soft line breaks

> A hard-wrapped paragraph parses into text nodes containing literal `\n`, which the editor renders as visible line breaks. Every CommonMark renderer displays the same source as one flowing paragraph.

### #8478 (open, 3.31.4): consecutive hard breaks

> Two or more hard breaks in a row (Shift+Enter twice) don't survive a markdown round trip. The empty line between them turns into a paragraph break, and the extra break is lost.
> A hard break is rendered as two trailing spaces (`  \n`). With two of them in a row, the middle line is only spaces, and markdown treats a whitespace-only line as blank, so it ends the paragraph.

### #8623 (open, 3.32.0): content loss for hyphenated tags

> Plain text that looks like a hyphenated tag, for example `<pod-name>`, is silently removed when Markdown is parsed. This is content loss: the text is gone from the document, and the next save writes the shorter text.

### #8460 (open, 3.31.4, impact: critical): indented fenced code dropped

> A fenced code block indented by 1 to 3 spaces is dropped when Markdown is parsed. [...] The content is lost silently, and the next save writes it back without the block.

### #8719 (open, 3.33.0): empty paragraph added between tables

> When a document has **two tables in a row**, every round trip (`parse` then `serialize`) adds an empty paragraph between them. The blank lines grow each time, and after a few passes a `&nbsp;` appears. No text is lost, but a diff between two saved versions shows changes that nobody made.

### #8341 (open, 3.30.5): code fence length

> Code blocks are always serialized with exactly three backticks, even when their content contains a triple-backtick fence.

### #8432 (open, 3.30.3): mention label with a double quote

> The mention is written as `label="..."` with the value put in as is, and the parser stops at the first closing `"`.
> `[@ id="u1" label="Bob "The Builder" Smith"]`

### #8316 (open, 3.30.3, impact: high): global marked singleton

> `MarkdownManager` registers its extensions' markdown tokenizers onto the **global `marked` singleton** and never removes them [...] every manager lexes with the tokenizers of **every manager ever constructed in the process**.
> **1. One editor silently destroys another editor's content.**

### #8836 (open, 3.35.1): quadratic lexing on marked 17

> @tiptap/markdown 3.35.1 depends on marked ^17.0.1. marked 17 lexes unclosed emphasis in quadratic time. [...] Pasting text like `*a *a` [many times]... into an editor freezes the tab. [...] marked 18.3.0 fixed this.

### #8820 (open, 3.35.0): atomic block tokenizers

> On Node 24.22.2 (macOS arm64), 4,000, 8,000, 16,000 and 32,000 blank-line-separated paragraphs took 19, 64, 223 and 799 ms, respectively, with an atom at the end.

## Closed issue: YAML front matter (#7152)

#7152 "YAML Frontmatter in Markdown" (3.9.1), state CLOSED (reason COMPLETED). Maintainer comment (bdbch):

> Currently we don't play to support YAML parsing or Frontmatter. Feel free to post a feature request to https://github.com/ueberdosis/tiptap/discussions/categories/feature-requests
