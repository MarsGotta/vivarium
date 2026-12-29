// The rule by which the templates are read again (E144), read from the product's own module.
import assert from 'node:assert/strict';
import { test } from 'node:test';
import '../support/ts-source.mjs';

const { lastAnswer } = await import('../../../ui/src/rules/latest.ts');

const held = () => {
  let answer;
  let fail;
  const said = new Promise((done, refused) => {
    answer = done;
    fail = refused;
  });
  return { ask: () => said, answer, fail };
};

test('E144 · only the answer to the last question is kept, however late an older one arrives', async () => {
  const ask = lastAnswer();
  const before = held();
  const after = held();
  const older = ask(before.ask);
  const newer = ask(after.ask);
  after.answer('the new order');
  assert.equal(await newer, 'the new order');
  before.answer('the old order');
  assert.equal(await older, null);
});

test('E144 · a question asked while another waits is asked all the same, and a failed one changes nothing', async () => {
  const ask = lastAnswer();
  const waiting = held();
  const older = ask(waiting.ask);
  const asked = held();
  const newer = ask(asked.ask);
  waiting.answer('stale');
  asked.fail(new Error('refused'));
  assert.equal(await older, null);
  assert.equal(await newer, null);
  assert.equal(await ask(() => Promise.resolve('read again')), 'read again');
});
