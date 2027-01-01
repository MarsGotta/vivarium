// How a view listens to what the engine tells for as long as it is on screen, read from the product's own module.
import assert from 'node:assert/strict';
import { test } from 'node:test';
import '../support/ts-source.mjs';

const { listenTo } = await import('../../../ui/src/rules/listen-to.ts');

/** A view, as Angular tells it with its `DestroyRef`: once it has gone, it refuses to be told of it again. */
function view() {
  const last = [];
  return {
    destroyed: false,
    onDestroy(callback) {
      if (this.destroyed) throw new Error('the view has gone');
      last.push(callback);
    },
    goes() {
      this.destroyed = true;
      last.forEach((callback) => callback());
    },
  };
}

/** An event of the engine: whoever listens to it is told, and it is ready to be listened to when the test says. */
function event() {
  const listening = new Set();
  let ready;
  const until = new Promise((done) => (ready = done));
  return {
    ready,
    listening,
    subscribe: async (handler) => {
      await until;
      listening.add(handler);
      return () => listening.delete(handler);
    },
    tell: (...told) => listening.forEach((handler) => handler(...told)),
  };
}

test('a view hears what the engine tells until it goes, and leaves nobody listening', async () => {
  const [page, changed, heard] = [view(), event(), []];
  changed.ready();
  await listenTo(page, changed.subscribe, (work) => heard.push(work));
  changed.tell('tidewater');
  page.goes();
  changed.tell('northbound');
  assert.deepEqual(heard, ['tidewater']);
  assert.equal(changed.listening.size, 0);
});

test('a view that went before it could listen leaves nobody listening either', async () => {
  const [page, changed, heard] = [view(), event(), []];
  const listening = listenTo(page, changed.subscribe, (work) => heard.push(work));
  page.goes();
  changed.ready();
  await listening;
  changed.tell('tidewater');
  assert.deepEqual(heard, []);
  assert.equal(changed.listening.size, 0);
});

test('a view that cannot listen goes on without its news', async () => {
  const page = view();
  await listenTo(page, () => Promise.reject(new Error('refused')), () => assert.fail('nothing was told'));
  page.goes();
});
