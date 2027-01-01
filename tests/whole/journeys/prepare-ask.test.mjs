// Round 7 (bug review, app 6): Ajustes › «Preparar el equipo» waits for the main window without claiming what it does not know. A slow
// main window leaves the row with no line, never a false «blocked», and a late answer is told as it is. This is the waiting alone,
// driven with the page's own code and a stand-in for the main window.
import assert from 'node:assert/strict';
import { test } from 'node:test';
import { setTimeout as sleep } from 'node:timers/promises';
import { PrepareAsk } from '../../../ui/src/features/team/memory/prepare-ask.ts';

/** A main window that answers when the test says so. */
function mainWindow() {
  const handlers = new Set();
  return {
    listeners: () => handlers.size,
    answer: (value) => [...handlers].forEach((handler) => handler(value)),
    channel: {
      listen: async (handler) => {
        handlers.add(handler);
        return () => handlers.delete(handler);
      },
      ask: async () => {},
    },
  };
}

const shown = () => {
  const states = [];
  return { states, show: (state) => states.push(state) };
};

test('a slow main window leaves the row with no line, and a late answer is told as it is', async () => {
  const main = mainWindow();
  const row = shown();
  const ask = new PrepareAsk(main.channel, row.show, 30);
  await ask.start();
  await sleep(80);
  assert.deepEqual(row.states, ['asking', null], 'the wait ends without claiming «blocked»');
  assert.equal(main.listeners(), 1, 'it still listens');
  main.answer('started');
  assert.deepEqual(row.states, ['asking', null, 'started']);
  assert.equal(main.listeners(), 0, 'and stops listening once it was told');
});

test('an answer in time is shown once and the timer says nothing after it', async () => {
  const main = mainWindow();
  const row = shown();
  const ask = new PrepareAsk(main.channel, row.show, 30);
  await ask.start();
  main.answer('noWork');
  await sleep(80);
  assert.deepEqual(row.states, ['asking', 'noWork']);
});

test('a window closed before it could listen leaves no listener behind', async () => {
  const main = mainWindow();
  const ask = new PrepareAsk(
    { ...main.channel, listen: async (handler) => { ask.close(); return main.channel.listen(handler); } },
    () => {},
    30,
  );
  await ask.start();
  assert.equal(main.listeners(), 0);
});

test('a request that cannot be sent says «blocked», and asking again lets the first wait go', async () => {
  const main = mainWindow();
  const row = shown();
  const failing = new PrepareAsk({ listen: main.channel.listen, ask: async () => { throw new Error('no'); } }, row.show, 30);
  await failing.start();
  assert.deepEqual(row.states, ['asking', 'blocked']);
  assert.equal(main.listeners(), 0);

  const again = shown();
  const ask = new PrepareAsk(main.channel, again.show, 1000);
  await ask.start();
  await ask.start();
  assert.equal(main.listeners(), 1, 'one listener, not two');
  ask.close();
});
