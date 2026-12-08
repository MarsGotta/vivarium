---
source: https://tiptap.dev/docs/editor/markdown/getting-started/installation
date: 2026-12-08
---

# TipTap docs: Install and set up the Markdown package (excerpts, verbatim)

Copied from the docs source `content/docs/editor/markdown/getting-started/installation.mdx` (ueberdosis/tiptap-docs, fetched 2026-12-08); the live URL returned HTTP 200. Page tagged `type: beta`.


Install the Markdown extension using your preferred package manager:

```bash
npm install @tiptap/markdown
```

## Basic Setup

Add the Markdown extension to your editor:

```typescript
import { Editor } from '@tiptap/core'
import StarterKit from '@tiptap/starter-kit'
import { Markdown } from '@tiptap/markdown'

const editor = new Editor({
  element: document.querySelector('#editor'),
  extensions: [StarterKit, Markdown],
  content: '<p>Hello World!</p>',
})
```

That's it! Your editor now supports Markdown parsing and serialization.

### Initial Content as Markdown

To load Markdown content when creating the editor:

```typescript
const editor = new Editor({
  extensions: [StarterKit, Markdown],
  content: '# Hello World\n\nThis is **Markdown**!',
  contentType: 'markdown',
})
```

## Configuration Options

The Markdown extension accepts several configuration options:

### Indentation Style

Configure how nested structures (lists, code blocks) are indented in the serialized Markdown:

```typescript
Markdown.configure({
  indentation: {
    style: 'space', // 'space' or 'tab'
    size: 2, // Number of spaces or tabs
  },
})
```

**Examples:**

```typescript
// Use 4 spaces for indentation (default: 2 spaces)
Markdown.configure({
  indentation: { style: 'space', size: 4 },
})

// Use tabs for indentation
Markdown.configure({
  indentation: { style: 'tab', size: 1 },
})
```

### Custom Marked Instance

If you need to use a custom version of marked or pre-configure it:

```typescript
import { marked } from 'marked'

// Configure marked
marked.setOptions({
  gfm: true,
  breaks: true,
})

// Use custom marked instance
Markdown.configure({
  marked: marked,
})
```

### Marked Options

You can also pass marked options directly to the extension:

```typescript
Markdown.configure({
  markedOptions: {
    gfm: true, // GitHub Flavored Markdown
    breaks: false, // Convert \n to <br>
    pedantic: false, // Strict Markdown mode
  },
})
