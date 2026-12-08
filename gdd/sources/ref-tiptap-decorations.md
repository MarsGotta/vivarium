---
source: https://tiptap.dev/docs/editor/core-concepts/decorations
date: 2026-12-08
---

# TipTap docs: Decorations (verbatim excerpts)

Copied from the docs source `content/docs/editor/core-concepts/decorations.mdx` (ueberdosis/tiptap-docs, fetched 2026-12-08); the live URL returned HTTP 200.


Decorations change how content looks inside the editor. They do not change the document itself. They are not included when you save the editor as JSON or HTML.

Extensions add decorations with `addDecorations()`. Use the `Decoration` class to create them. Tiptap takes care of adding them to the editor.

<CodeDemo path="/Examples/Decorations?inline=false&hideSource=false" />

## When to use decorations vs. node views

Reach for decorations when the marker is purely visual and lives outside the document. Reach for a [node view](/docs/editor/extensions/custom-extensions/node-views) when the content is part of the document itself.

<Callout title="Decorations vs. node views" type="info">
  Use **decorations** for highlights, search results, comments, annotations, and temporary UI
  markers that don't change the document. Use **[node
  views](/docs/editor/extensions/custom-extensions/node-views)** when you need persisted custom document
  content, editable custom blocks, or complex embedded UI that owns document structure.
</Callout>

## The three kinds of decoration

There are three kinds of decoration, all created through the `Decoration` class:

- **node** adds attributes, such as a CSS class, to one node.
- **inline** styles a range of text or other inline content.
- **widget** adds a DOM element or framework component at one document position.

## Declaring decorations

Extensions declare decorations through the `addDecorations()` lifecycle hook, which returns a `DecorationSpec` (or `null` for none). Build the decorations themselves with the `Decoration` class imported from `@tiptap/core`.

```ts
import { Decoration, Extension } from '@tiptap/core'

const MyExtension = Extension.create({
  name: 'myExtension',

  addDecorations() {
    return {
      create: ({ editor, state, view }) => [Decoration.Inline(1, 5, { class: 'highlight' })],
    }
  },
})
```

Like other extension hooks, `addDecorations()` is bound to `this` (`{ name, options, storage, editor, type, parent }`), so you can read options and storage while declaring decorations.

<Callout title="Read state from the state argument, not editor.state" type="warning">
  Inside `create()` and `createInRange()`, always read the document from the `state` argument, not
  `editor.state`. During a transaction, the editor's view state has not been updated yet, so
  `editor.state` points at the pre-transaction document. The `state` argument is the correct state
  being built.
</Callout>

### The `Decoration` class

The `Decoration` class has static methods that return decoration instances describing what Tiptap should show. Import it from `@tiptap/core`:

```ts
import { Decoration } from '@tiptap/core'

// Decorate a single node (attrs go on the node's DOM wrapper)
Decoration.Node(from, to, attrs, spec)

// Decorate a range of inline content (wraps it in a styled span)
Decoration.Inline(from, to, attrs, spec)

// Insert a widget (a DOM node) at a position; `key` is REQUIRED
Decoration.Widget(pos, render, options)
```

`attrs` accepts `class`, `style`, `nodeName`, and any other HTML attribute (ProseMirror's `DecorationAttrs`).

