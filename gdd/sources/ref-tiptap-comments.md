---
source: https://tiptap.dev/docs/comments/getting-started/overview
date: 2026-12-08
---

# TipTap Comments: overview and install requirements (verbatim excerpts)

Copied from the docs sources `content/docs/comments/getting-started/overview.mdx` and `content/docs/comments/getting-started/install.mdx` (ueberdosis/tiptap-docs, fetched 2026-12-08). Live URLs https://tiptap.dev/docs/comments/getting-started/overview and https://tiptap.dev/docs/comments/getting-started/install returned HTTP 200.

## Overview page front matter (verbatim)

```
tags:
  - type: beginStart
    tooltip: Comments work on the Start plan. Webhooks and REST API require the Team plan.
extension:
  name: Comments
  package: '@tiptap-pro/extension-comments'
```

## Overview body (verbatim)


The `Comments` extension lets users create threads and comments in the editor. Threads can be used to discuss specific parts of the document, while individual comments can be added to particular sections.

Comments can be accessed and manipulated through the [Comments REST API](/docs/comments/integrate/rest-api) or received via [webhooks](/docs/comments/integrate/webhook), enabling the creation of notification systems and the ability to add comments from outside the Editor.

## Requirements

<Accordions>
    <Accordion title="1. Activate trial or subscribe">
        Start a [free trial](https://cloud.tiptap.dev/v2?trial=true) or [subscribe to the Start plan](https://cloud.tiptap.dev/v2/billing) in your account.
    </Accordion>
    <Accordion title="2. Start Document server">
        To store Comments [Add an Environment](https://cloud.tiptap.dev/v2/configuration/document-server) in your dashboard and configure your [Document server](https://cloud.tiptap.dev/v2/configuration/document-server).
    </Accordion>
    <Accordion title="3. Install from private registry">
        To install this extension, authenticate to Tiptap’s private npm registry by following the [setup guide](/docs/guides/pro-extensions).
    </Accordion>
</Accordions>

<CodeDemo isPro path="/Extensions/Comments?inline=false&hideSource=false" />
For simpler use cases, start with the [install](/docs/comments/getting-started/install) section.

## Comments features

- Add inline, document, or sidebar comments
- Comments on text, nodes, custom nodes, or across a selection of nodes
- Rich text support within comments (e.g., bold, emojis)
- Resolve, edit, or delete comments
- Offline commenting support
- Handle overlapping comments

## Install page (verbatim excerpt)

## Access the private registry
The Comments extension is published in Tiptap’s private npm registry. Integrate the extension by following the [private registry guide](/docs/guides/pro-extensions).


```bash
npm install @tiptap-pro/extension-comments
```

## Integrating the Comments extension

After installing the `comments` extension via npm or any other package manager, you can use it in your editor by registering the extension in the `extensions` property of your editor instance.

The Comments extension consists of multiple components, including nodes and plugins. To include all the required features, use the `CommentsKit` extension.

```js
import { CommentsKit } from '@tiptap-pro/extension-comments'

const editor = new Editor({
  ...
  extensions: [
    ...,
    CommentsKit,
  ]
})
```

This will add all required extensions to your editor. Since Threads are a **cloud** or **on premises** feature you will need to also pass through a `TiptapCollabProvider` instance to your comments extension.

```js
const collabProvider = new TiptapCollabProvider({
```

## Markdown limitation (from https://tiptap.dev/docs/editor/markdown, verbatim)

- **Comments are not supported yet**: Some advanced features like comments are not supported in Markdown. Be **cautious** when parsing Markdown content into a document that contains comments as they may be lost if replaced by Markdown content.
