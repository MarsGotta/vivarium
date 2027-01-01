// mentions-edges (editor part): the links a name draws when names overlap, what a typing pause looks at again, and when a
// preview counts the draft. The rules are plain TypeScript with no framework, so they are run as they are.
import assert from 'node:assert/strict';
import { test } from 'node:test';
import '../support/ts-source.mjs';

const { groupMentions } = await import('../../../ui/src/rules/writing/mention-groups.ts');
const { MentionLedger } = await import('../../../ui/src/rules/writing/mention-ledger.ts');
const { SaveScheduler } = await import('../../../ui/src/rules/writing/autosave.ts');

const mark = (rootId, blockId, start, end) => ({ rootId, blockId, start, end });
const shape = (groups) => groups.map((g) => [g.blockId, g.start, g.end, g.marks.map((m) => m.rootId)]);

test('mentions-edges · «Río» inside «Río Grande»: the longest name wins its words and each root has its own link', () => {
  // "Cruzó el Río Grande." — Río 9..12, Río Grande 9..21 (a root of each).
  const groups = groupMentions([mark('rio', 'b1', 9, 12), mark('grande', 'b1', 9, 21)]);
  assert.deepEqual(shape(groups), [['b1', 9, 21, ['grande']]]);
});

test('mentions-edges · names that overlap only in part keep their own words, and a shared alias stays one link with both roots', () => {
  const partial = groupMentions([mark('a', 'b1', 0, 10), mark('b', 'b1', 6, 14)]);
  assert.deepEqual(shape(partial), [['b1', 0, 10, ['a']], ['b1', 10, 14, ['b']]]);
  const shared = groupMentions([mark('a', 'b1', 3, 11), mark('b', 'b1', 3, 11)]);
  assert.deepEqual(shape(shared), [['b1', 3, 11, ['a', 'b']]]);
});

test('mentions-edges · a shorter name beside the long one keeps its own link', () => {
  const groups = groupMentions([mark('rio', 'b1', 0, 3), mark('grande', 'b1', 9, 21), mark('rio', 'b1', 30, 33)]);
  assert.deepEqual(shape(groups), [['b1', 0, 3, ['rio']], ['b1', 9, 21, ['grande']], ['b1', 30, 33, ['rio']]]);
});

const paragraphs = (count, edit = null) =>
  Array.from({ length: count }, (_, index) => ({ blockId: `b${index}`, index, text: edit?.index === index ? edit.text : `Párrafo ${index}` }));

test('mentions-edges · a typing pause asks about the blocks whose text changed and draws only those again', () => {
  const ledger = new MentionLedger();
  const first = ledger.plan(paragraphs(1000));
  assert.equal(first.changed.length, 1000, 'a branch not yet seen is read whole, once');
  ledger.apply(first, [mark('r', 'b7', 0, 4), mark('r', 'b500', 0, 4)]);

  const quiet = ledger.plan(paragraphs(1000));
  assert.equal(quiet.changed.length, 0, 'no edit: nothing is asked');

  const edited = ledger.plan(paragraphs(1000, { index: 500, text: 'Párrafo 500, otra vez' }));
  assert.deepEqual(edited.changed.map((item) => item.blockId), ['b500']);
  const update = ledger.apply(edited, [mark('r', 'b500', 0, 4)]);
  assert.deepEqual([...update.blocks], ['b500'], 'only the edited block is drawn again');
  assert.deepEqual(update.groups.map((g) => g.blockId), ['b500']);
  assert.deepEqual(ledger.all().map((g) => g.blockId).sort(), ['b500', 'b7'], 'the links of the other blocks are kept');
});

test('mentions-edges · a block that is gone is forgotten, and a dismissed one is asked about again', () => {
  const ledger = new MentionLedger();
  ledger.apply(ledger.plan(paragraphs(3)), [mark('r', 'b0', 0, 4), mark('r', 'b2', 0, 4)]);
  const plan = ledger.plan(paragraphs(2));
  assert.deepEqual(plan.removed, ['b2']);
  assert.deepEqual([...ledger.apply(plan, []).blocks], ['b2']);
  assert.deepEqual(ledger.all().map((g) => g.blockId), ['b0']);
  ledger.forget('b0');
  assert.deepEqual(ledger.plan(paragraphs(2)).changed.map((item) => item.blockId), ['b0']);
});

test('mentions-edges · a preview waits for the save on its way before it counts the draft', async () => {
  let finish;
  const timers = { set: () => 1, clear: () => undefined };
  const scheduler = new SaveScheduler(() => new Promise((resolve) => { finish = () => resolve('saved'); }), timers);
  scheduler.edited();
  const flushing = scheduler.flush();
  let idle = false;
  const waiting = scheduler.idle().then(() => { idle = true; });
  await new Promise((resolve) => setTimeout(resolve, 20));
  assert.equal(idle, false, 'the save is still on its way');
  finish();
  await flushing;
  await waiting;
  assert.equal(idle, true);
  await scheduler.idle();
});

test('mentions-edges · a block whose links the editor dropped is drawn again from what is known, even with the same text', () => {
  const ledger = new MentionLedger();
  ledger.apply(ledger.plan(paragraphs(3)), [mark('r', 'b0', 0, 4), mark('r', 'b2', 0, 4)]);
  assert.deepEqual([...ledger.linked()].sort(), ['b0', 'b2']);
  // A letter typed and taken back: the text is as it was checked, the links are gone.
  const plan = ledger.plan(paragraphs(3));
  assert.equal(plan.changed.length, 0);
  const update = ledger.apply(plan, [], new Set(['b2']));
  assert.deepEqual([...update.blocks], ['b2']);
  assert.deepEqual(update.groups.map((g) => [g.blockId, g.start, g.end]), [['b2', 0, 4]]);
});
