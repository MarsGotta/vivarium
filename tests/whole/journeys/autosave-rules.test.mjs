// When the text is saved: plain rules (ui/src/rules/writing/autosave.ts), with a clock the test turns by hand.
import assert from 'node:assert/strict';
import { test } from 'node:test';
import '../support/ts-source.mjs';
import { handClock, turn } from '../support/hand-clock.mjs';

const { AUTOSAVE_MS, SaveScheduler } = await import('../../../ui/src/rules/writing/autosave.ts');

test('autosave-rules-1 · words typed while a save is refused wait for her answer with the others: nothing is saved until then', async () => {
  const clock = handClock();
  const saves = [];
  const scheduler = new SaveScheduler(() => new Promise((resolve) => { saves.push(resolve); }), clock.timers);
  scheduler.edited();
  await clock.advance(AUTOSAVE_MS);
  assert.equal(saves.length, 1, 'the save on its way');
  scheduler.edited();
  saves[0]('conflict');
  await turn();
  await clock.advance(10 * AUTOSAVE_MS);
  assert.equal(saves.length, 1, 'the file changed outside: she is asked first');
  assert.equal(scheduler.unsaved, true);
  scheduler.resume();
  const saved = scheduler.flush();
  saves[1]('saved');
  await saved;
  assert.equal(scheduler.unsaved, false);
});

test('autosave-rules-2 · what else writes the file waits for the words typed during a save too, when they go right after it', async () => {
  const saves = [];
  const scheduler = new SaveScheduler(() => new Promise((resolve) => { saves.push(resolve); }), handClock().timers);
  scheduler.edited();
  const flushed = scheduler.flush();
  scheduler.edited();
  let alone = null;
  void scheduler.hold().then((result) => { alone = result; });
  saves[0]('saved');
  await turn();
  assert.equal(saves.length, 2, 'what she typed meanwhile is being saved');
  assert.equal(alone, null, 'nothing else writes the file yet');
  saves[1]('failed');
  await turn();
  assert.equal(alone, 'failed', 'the last save says how it went');
  await flushed;
});
