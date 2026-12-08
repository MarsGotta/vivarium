---
source: https://github.com/ueberdosis/tiptap/tree/release/v3/packages/markdown
date: 2026-12-08
---

# TipTap source code (release/v3 branch = published 3.35.2): Markdown serializer behavior (verbatim excerpts)

Fetched with `gh api repos/ueberdosis/tiptap/contents/<path>?ref=release/v3` on 2026-12-08. `packages/markdown/package.json` on release/v3 reports version 3.35.2, license MIT, dependency `marked: ^17.0.1`. (Note: the `main` branch reports 3.30.3; the npm releases are cut from `release/v3`.)

## packages/markdown/src/MarkdownManager.ts (https://github.com/ueberdosis/tiptap/blob/release/v3/packages/markdown/src/MarkdownManager.ts)

Text escaping on serialize (every non-code text node):

```ts
  /**
   * Encode HTML entities in text unless the node is inside a code context
   * (code mark or code-block parent) where literal characters should be preserved.
   * Also backslash-escape markdown-significant characters in non-code text to
   * prevent them from being misinterpreted as formatting delimiters.
   */
  private encodeTextForMarkdown(text: string, node: JSONContent, parentNode?: JSONContent): string {
    const isInsideCode =
      (parentNode?.type != null && this.codeTypes.has(parentNode.type)) ||
      (node.marks || []).some(m => this.codeTypes.has(typeof m === 'string' ? m : m.type))

    if (isInsideCode) {
      return text
    }

    return this.escapeMarkdownSyntax(encodeHtmlEntities(text))
  }

  /**
   * Backslash-escape characters that have special meaning in markdown inline
   * syntax. This prevents literal characters in text nodes from being
   * misinterpreted as formatting delimiters when the output is parsed again.
   *
   * The set covers the most common inline markdown syntax characters.
   * Characters inside code blocks/code marks are skipped by the caller
   * (`encodeTextForMarkdown`) via the existing `isInsideCode` guard.
   */
  private escapeMarkdownSyntax(text: string): string {
    return text.replace(/([\\`*_[\]~])/g, '\\$1')
  }
```

## packages/core/src/utilities/htmlEntities.ts (https://github.com/ueberdosis/tiptap/blob/release/v3/packages/core/src/utilities/htmlEntities.ts)

```ts
export function encodeHtmlEntities(text: string): string {
  return text.replace(/&/g, '&amp;').replace(/</g, '&lt;').replace(/>/g, '&gt;')
}
```

## Fixed output syntax per node/mark (renderMarkdown handlers)

packages/extension-bold/src/bold.tsx (https://github.com/ueberdosis/tiptap/blob/release/v3/packages/extension-bold/src/bold.tsx):
```ts
  renderMarkdown: (node, h) => {
    return `**${h.renderChildren(node)}**`
  },
```

packages/extension-italic/src/italic.ts (https://github.com/ueberdosis/tiptap/blob/release/v3/packages/extension-italic/src/italic.ts):
```ts
  renderMarkdown: (node, h) => {
    return `*${h.renderChildren(node)}*`
  },
```

packages/extension-hard-break/src/hard-break.ts (https://github.com/ueberdosis/tiptap/blob/release/v3/packages/extension-hard-break/src/hard-break.ts):
```ts
  renderMarkdown: () => `  \n`,
```

packages/extension-horizontal-rule/src/horizontal-rule.ts (https://github.com/ueberdosis/tiptap/blob/release/v3/packages/extension-horizontal-rule/src/horizontal-rule.ts):
```ts
  renderMarkdown: () => {
    return '---'
  },
```

packages/extension-list/src/item/list-item.ts (https://github.com/ueberdosis/tiptap/blob/release/v3/packages/extension-list/src/item/list-item.ts):
```ts
  renderMarkdown: (node, h, ctx) => {
    const getPrefix = (context: any) => {
      if (context.parentType === 'bulletList') {
        return '- '
      }
      if (context.parentType === 'orderedList') {
        const start = context.meta?.parentAttrs?.start || 1
        const type = context.meta?.parentAttrs?.type as string | undefined
        const index = start - 1 + (context.index || 0)
        return getListMarker(type, index, '. ')
      }
      // Fallback to bullet list for unknown parent types
      return '- '
    }
```

packages/extension-heading/src/heading.ts (https://github.com/ueberdosis/tiptap/blob/release/v3/packages/extension-heading/src/heading.ts):
```ts
  renderMarkdown: (node, h) => {
    const level = node.attrs?.level ? parseInt(node.attrs.level as string, 10) : 1
    const headingChars = '#'.repeat(level)

```

packages/extension-list/src/ordered-list/roman.ts (https://github.com/ueberdosis/tiptap/blob/release/v3/packages/extension-list/src/ordered-list/roman.ts) — ordered-list markers accepted on parse:
```ts
export const ORDERED_LIST_ALPHA_MARKER_PATTERN = '[a-zA-Z]{1,2}'
export const ORDERED_LIST_MARKER_PATTERN = String.raw`\d+|[ivxlcdmIVXLCDM]+|${ORDERED_LIST_ALPHA_MARKER_PATTERN}`
```

packages/extension-mention/src/mention.ts (https://github.com/ueberdosis/tiptap/blob/release/v3/packages/extension-mention/src/mention.ts) — mention serializes as a shortcode, not a Markdown link:
```ts
  ...createInlineMarkdownSpec({
    nodeName: 'mention',
    name: '@',
    selfClosing: true,
    allowedAttributes: ['id', 'label', { name: 'mentionSuggestionChar', skipIfDefault: '@' }],
    parseAttributes: (attrString: string) => {
```

packages/core/src/utilities/markdown/createInlineMarkdownSpec.ts (https://github.com/ueberdosis/tiptap/blob/release/v3/packages/core/src/utilities/markdown/createInlineMarkdownSpec.ts) doc comment:
```ts
 * - Parsing shortcode syntax with `[nodeName attributes]content[/nodeName]` format
 * - Self-closing shortcodes like `[emoji name=party_popper]`
 * // Self-closing mention: [mention id="madonna" label="Madonna"]
```

## Fallback parsing of unknown tokens (MarkdownManager.ts, release/v3)
```ts
        // Unknown token type - try to parse children if they exist
        if (token.tokens) {
          return this.parseTokens(token.tokens, parseImplicitEmptyParagraphs)
        }
        return null
    }
  }
```
