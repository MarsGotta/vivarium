// The rules of the waits the journeys share: a wait is for a fact and never for a speed, and what is asked of the page with a
// gesture is asked again when the page was not listening yet.
import assert from 'node:assert/strict';
import { test } from 'node:test';
import { menuOn } from '../support/text-menu.mjs';
import { dismissCycleClose, eventually } from '../support/ui.mjs';

test('a wait gives up only on a hang, however short the limit asked of it: a busy Mac takes its time', async () => {
  const asked = Date.now();
  const taken = await eventually(() => Date.now() - asked, (ms) => ms > 600, { timeout: 100, interval: 20 });
  assert.ok(taken > 600);
});

/** A page that hears no right click before the one numbered `from`, and draws the menu some reads after the one it hears. */
function lateToListen(from) {
  let clicks = 0;
  let reads = 0;
  return {
    presses: () => clicks,
    execute: async (_script, ...args) => {
      if (args.length) return ++clicks >= from;
      reads += 1;
      return clicks < from || reads < 4 ? [] : [[{ text: 'Cortar' }]];
    },
  };
}

test('a right click the page does not hear yet is made again, and one it heard is not, however long the menu takes', async () => {
  for (const from of [1, 2]) {
    const page = lateToListen(from);
    assert.deepEqual(await menuOn(page, 'farol'), [[{ text: 'Cortar' }]]);
    assert.equal(page.presses(), from);
  }
});

/** The close of a cycle that has still to come on screen. */
function closeThatComesLate() {
  let asked = 0;
  let presses = 0;
  const shown = () => asked > 3 && presses < 1;
  return {
    presses: () => presses,
    execute: async (script) => {
      asked += 1;
      if (typeof script === 'function') return !shown();
      if (!shown()) throw new Error('nothing on screen reads «Ahora no»');
      presses += 1;
      return true;
    },
  };
}

test('«Ahora no» waits for a close still to come, and is pressed once', async () => {
  const close = closeThatComesLate();
  await dismissCycleClose(close);
  assert.equal(close.presses(), 1);
});
