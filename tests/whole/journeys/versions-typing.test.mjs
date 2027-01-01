// gdd:versions-12 — the pause before saved text becomes a version counts from the author's last keystroke. The editor
// tells the engine, lightly, that she is still typing; the rule that decides when is plain TypeScript, run as it is.
import assert from 'node:assert/strict';
import { test } from 'node:test';
import '../support/ts-source.mjs';

const { TypingSignal, TYPING_SIGNAL_MS } = await import('../../../ui/src/rules/writing/typing-signal.ts');

test('versions-12 · typing sends one light signal at the first edit and at most one in each stretch after it', () => {
  const sent = [];
  const signal = new TypingSignal(() => sent.push('typing'));
  signal.typed(0);
  for (let at = 100; at < TYPING_SIGNAL_MS; at += 100) signal.typed(at);
  assert.equal(sent.length, 1, 'many keystrokes in a stretch send a single signal');
  signal.typed(TYPING_SIGNAL_MS);
  assert.equal(sent.length, 2, 'the author still typing a stretch later sends another');
});

test('versions-12 · the stretch is shorter than the pause, so a version never comes while she keeps typing', () => {
  assert.ok(TYPING_SIGNAL_MS * 4 < 5 * 60 * 1000);
});
