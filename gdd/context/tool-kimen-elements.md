---
source: https://github.com/kimen-dev/kimen/blob/main/packages/elements/README.md
date: 2026-12-08
---

# @kimen/elements README (Stencil, registration)

Retrieved 2026-12-08 by raw file download (curl) of the maintainer-published source. Excerpts below are verbatim; only the headings and the line references are added.

## Intro

(lines 1-12 of the source file)

~~~~~
# @kimen/elements

Kimen web components (`ki-*`): standards-first [Stencil](https://stenciljs.com)
components with tokens-only styling and machine-readable contracts (Custom
Elements Manifest + `llms.txt`). Part of
[Kimen](https://github.com/kimen-dev/kimen), an AI-first Web Components
foundation for generative UI.

**Status**: pre-v1, published on npm. Before 1.0.0 a minor release may break
the public API. The instructions below are validated in CI against the
packed tarballs of every release run, dry runs included.
~~~~~

## Register components

(lines 35-84 of the source file)

~~~~~
## Register components

With a bundler that handles CSS imports, put the token imports and direct
registrations for the tags you use in one module. The bundler can tree-shake
unused components.

```ts
// src/kimen.ts
import '@kimen/tokens/css/core';
import '@kimen/tokens/css/base';
import '@kimen/tokens/css/ki-button';
import '@kimen/tokens/css/ki-input';
import { defineCustomElement as defineKiButton } from '@kimen/elements/ki-button';
import { defineCustomElement as defineKiInput } from '@kimen/elements/ki-input';

defineKiButton();
defineKiInput();
```

Import the module once from your app's client entry point:

```ts
// src/main.ts
import './kimen';
```

Importing `@kimen/elements/ki-*` leaves custom element definitions to the
caller. The exported `defineCustomElement()` defines the tag and the
dependencies Stencil found at compile time. A component can also import the
built-in glyphs it uses.

The lazy loader downloads and defines each `ki-*` tag when it first appears.
Use it when the page renders tags it cannot list in advance:

```ts
import { defineCustomElements } from '@kimen/elements/loader';
import '@kimen/tokens/css'; // every token: the page does not list its tags
import '@kimen/tokens/css/base';

defineCustomElements();
```

Append the element before awaiting `customElements.whenDefined(tag)`. To load
elements inside a shadow root your application owns, call `observeRoot(root)`
from the loader. It also accepts an element and keeps watching the supplied root.

Imports from the package root (`import { KiButton } from '@kimen/elements'`)
are a deprecated compatibility facade; see the
[root-imports migration guide](https://github.com/kimen-dev/kimen/blob/main/docs/migrations/root-imports.md).
~~~~~

## Server code note

(lines 165-168 of the source file)

~~~~~
side-effect-free and safe in server code, but `defineCustomElement()` and the
loader touch `customElements`, so call them only in code that runs in the
browser (a client entry point, a framework `onMounted`/`useEffect` hook, or a
plain `<script type="module">`). Static and server-rendered HTML containing
~~~~~
