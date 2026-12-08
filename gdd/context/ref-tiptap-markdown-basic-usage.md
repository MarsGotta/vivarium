---
source: https://tiptap.dev/docs/editor/markdown/getting-started/basic-usage
date: 2026-12-08
---

# TipTap docs: Markdown basic usage (excerpts, verbatim)

Copied from the docs source `content/docs/editor/markdown/getting-started/basic-usage.mdx` (ueberdosis/tiptap-docs, fetched 2026-12-08); the live URL returned HTTP 200. Page tagged `type: beta`.


Use `MarkdownManager` to [parse Markdown into Tiptap JSON without creating an editor](#parse-markdown-without-an-editor). If you already have an editor with the `Markdown` extension, use `editor.markdown` to parse Markdown or pass `contentType: 'markdown'` to a content command to insert it.

## Getting Markdown from the Editor

Use `getMarkdown()` to serialize your editor content to Markdown:

```typescript
const markdown = editor.getMarkdown()
console.log(markdown)
// # Hello
//
// This is a **test**.
```

<CodeDemo src="https://embed.tiptap.dev/preview/Markdown/Serialize" />

## Setting Content from Markdown

All content commands support the `contentType` option:

```typescript
// 1. Initial content
const editor = new Editor({
  extensions: [StarterKit, Markdown],
  content: '# Hello World\n\nThis is **markdown**!',
  contentType: 'markdown',
})

// 2. Replace all content
editor.commands.setContent('# New Content', { contentType: 'markdown' })

// 3. Insert at cursor
editor.commands.insertContent('**Bold** text', { contentType: 'markdown' })

// 4. Insert at specific position
editor.commands.insertContentAt(10, '## Heading', { contentType: 'markdown' })

// 5. Replace a range
editor.commands.insertContentAt({ from: 10, to: 20 }, '**Replace**', { contentType: 'markdown' })

[...]

## Inline Formatting

Standard Markdown formatting works automatically:

```typescript
const markdown = `
**bold text** or __bold text__
*italic text* or _italic text_
***bold and italic***
[Link Text](https://example.com)
\`inline code\`
`

editor.commands.setContent(markdown, { contentType: 'markdown' })
const result = editor.getMarkdown() // Formatting preserved
```

[...]

## Handling HTML in Markdown

The Markdown extension can parse HTML embedded in Markdown using Tiptap's existing `parseHTML` methods:

```typescript
const markdown = `
# Heading

<div class="custom">
  <p>This HTML will be parsed</p>
</div>

Regular **Markdown** continues here.
`

editor.commands.setContent(markdown, { contentType: 'markdown' })
```

In a browser, the parser uses your extensions' `parseHTML` rules to support custom HTML nodes.

## Best Practices

**Always use `contentType`** and set it to `markdown` when setting Markdown content (otherwise it's treated as HTML):

```typescript
editor.commands.setContent(markdown, { contentType: 'markdown' })
```

**Include all needed extensions** or content may be lost:

```typescript
const editor = new Editor({
  extensions: [StarterKit, Markdown], // StarterKit covers most common nodes
})
```

**Test round-trip conversion** to ensure your custom Markdown content survives parse → serialize:

```typescript
editor.commands.setContent('# Hello **World**', { contentType: 'markdown' })
const result = editor.getMarkdown() // Should match original
```

