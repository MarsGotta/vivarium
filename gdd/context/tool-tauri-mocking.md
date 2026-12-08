---
source: https://github.com/tauri-apps/tauri-docs/blob/v2/src/content/docs/develop/Tests/mocking.mdx
date: 2026-12-08
---

# Tauri v2 docs: Mock Tauri APIs (@tauri-apps/api/mocks)

Retrieved 2026-12-08 by raw file download (curl) of the maintainer-published source. Excerpts below are verbatim; only the headings and the line references are added.

## Intro and IPC requests

(lines 10-33 of the source file)

~~~~~
When writing your frontend tests, having a "fake" Tauri environment to simulate windows or intercept IPC calls is common, so-called _mocking_.
The [`@tauri-apps/api/mocks`] module provides some helpful tools to make this easier for you:

:::caution

Remember to clear mocks after each test run to undo mock state changes between runs! See [`clearMocks()`] docs for more info.

:::

## IPC Requests

Most commonly, you want to intercept IPC requests; this can be helpful in a variety of situations:

- Ensure the correct backend calls are made
- Simulate different results from backend functions

Tauri provides the mockIPC function to intercept IPC requests. You can find more about the specific API in detail [here][`mockipc()`].

:::note

The following examples use [Vitest], but you can use any other frontend testing library such as jest.

:::
~~~~~

## Mocking commands for invoke (first example)

(lines 34-65 of the source file)

~~~~~
### Mocking Commands for `invoke`

```typescript
import { beforeAll, expect, test } from 'vitest';
import { randomFillSync } from 'crypto';

import { mockIPC } from '@tauri-apps/api/mocks';
import { invoke } from '@tauri-apps/api/core';

// jsdom doesn't come with a WebCrypto implementation
beforeAll(() => {
  Object.defineProperty(window, 'crypto', {
    value: {
      // @ts-ignore
      getRandomValues: (buffer) => {
        return randomFillSync(buffer);
      },
    },
  });
});

test('invoke simple', async () => {
  mockIPC((cmd, args) => {
    // simulated rust command called "add" that just adds two numbers
    if (cmd === 'add') {
      const { a, b } = args as { a: number; b: number };
      return a + b;
    }
  });
});
```
~~~~~

## See also: end-to-end mocking

(lines 146-151 of the source file)

~~~~~
:::note[See also]

`mockIPC` fakes `invoke` under the mock runtime — no real webview or Rust backend runs. To mock the same commands in
**end-to-end** tests, against a running app or your frontend in a browser, [`@wdio/tauri-service`] provides an equivalent
`browser.tauri.mock()`. See [WebDriver testing].
~~~~~

## Mocking events

(lines 154-180 of the source file)

~~~~~
### Mocking Events

<SinceVersion version="2.7.0" />

There is partial support of the [Event System] to simulate events emitted by your Rust code via the `shouldMockEvents` option:

```javascript
import { mockIPC, clearMocks } from '@tauri-apps/api/mocks';
import { emit, listen } from '@tauri-apps/api/event';
import { afterEach, expect, test, vi } from 'vitest';

test('mocked event', () => {
  mockIPC(() => {}, { shouldMockEvents: true }); // enable event mocking

  const eventHandler = vi.fn();
  listen('test-event', eventHandler);

  emit('test-event', { foo: 'bar' });
  expect(eventHandler).toHaveBeenCalledWith({
    event: 'test-event',
    payload: { foo: 'bar' },
  });
});
```

`emitTo` and `emit_filter` are **not** supported yet.
~~~~~
