// The by-hand measurement of the agents (gdd/checks/agent-questions.mjs), run on the tests' fakes: no model is
// asked. It holds the judging by code and that the app leaves what the script reads.
import assert from 'node:assert/strict';
import { spawnSync } from 'node:child_process';
import { mkdtempSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import path from 'node:path';
import { test } from 'node:test';
import { fileURLToPath } from 'node:url';
import { QUESTIONS, compare, invented, judge, runQuestions, signedIn } from '../../../gdd/checks/agent-questions-run.mjs';
import { fakeClaude } from '../support/claude-review.mjs';
import { installCodex } from '../support/settings.mjs';

const SEEN = { stage: 'done', answer: '', tools: [], proposals: 0, invented: [], changed: false };

test('the questions are judged by code', () => {
  const question = { must: ['farol'], mustNot: ['puerta'], toolsAny: ['read_root'], proposals: 'forbidden', quotes: true };
  assert.deepEqual(judge(question, { ...SEEN, answer: 'El «farol».', tools: ['read_root'] }), []);
  assert.equal(judge(question, { ...SEEN, answer: 'La puerta.', proposals: 1, changed: true }).length, 6);
  assert.deepEqual(judge({ silent: true }, { ...SEEN, answer: 'La obra no lo dice.' }), []);
  assert.equal(judge({ silent: true }, { ...SEEN, answer: 'Se llama Aurora.' }).length, 1);
  assert.deepEqual(invented('Dice «Me quedo.» y «Me voy».', 'Ella: —Me\nquedo.'), ['Me voy']);
  assert.equal(new Set(QUESTIONS.map(({ id }) => id)).size, QUESTIONS.length);
  const run = (wrong) => ({ agent: 'claude', results: [{ id: 'age', wrong }] });
  assert.match(compare(run([]), run(['no'])).at(-1), /^worse +age: no$/);
});

test('it asks nobody without the flag', () => {
  const script = fileURLToPath(new URL('../../../gdd/checks/agent-questions.mjs', import.meta.url));
  const done = spawnSync(process.execPath, [script, '--agent', 'codex'], { encoding: 'utf8', timeout: 20_000 });
  assert.equal(done.status, 2);
  assert.match(done.stderr, /--yes-use-my-account/);
});

test('only the agent gets the home of whoever runs it: the app would write over the installed one\'s settings', () => {
  const home = mkdtempSync(path.join(tmpdir(), "vivarium-it's-home-"));
  const shell = path.join(home, 'shell');
  writeFileSync(path.join(home, 'claude'), '#!/bin/sh\nprintf "%s|%s|%s" "$HOME" "$PATH" "$*"\n', { mode: 0o700 });
  writeFileSync(shell, '#!/bin/sh\nprintf "\\000%s:/usr/bin\\000" "${0%/*}"\n', { mode: 0o700 });
  const { env, folder } = signedIn('claude', { home, shell });
  try {
    assert.deepEqual(Object.keys(env), ['SHELL']);
    const found = spawnSync(env.SHELL, ['-ilc', ''], { encoding: 'utf8' }).stdout.split('\0')[1];
    assert.equal(found, folder);
    const said = spawnSync(path.join(found, 'claude'), ['auth', 'status'], { encoding: 'utf8', env: { HOME: '/nowhere' } }).stdout;
    assert.equal(said, `${home}|${home}:/usr/bin|auth status`);
    assert.throws(() => signedIn('codex', { home, shell }), /codex is not on the login PATH/);
  } finally {
    for (const made of [home, folder]) rmSync(made, { recursive: true, force: true });
  }
});

for (const agent of ['claude', 'codex']) {
  test(`with the fake ${agent} it reads the answer and the tools from what the app leaves`, async () => {
    const fake = fakeClaude({ review: 'chat' });
    if (agent === 'codex') installCodex(fake, 'connected', [], { answer: 'Nora la esperaba en la cocina.', tuned: true });
    try {
      const questions = QUESTIONS.filter(({ id }) => id === 'kitchen');
      const [result] = await runQuestions({ agent, env: fake.env, questions, timeout: 60_000 });
      assert.equal(result.stage, 'done', `${result.wrong.join('; ')} ${fake.saw('error') ? fake.read('error') : ''}`);
      assert.ok(result.answer.length > 0, JSON.stringify(result));
      assert.ok(result.tools.includes('read_branch'), JSON.stringify(result));
      assert.equal(result.changed, false);
      if (agent === 'codex') assert.deepEqual(result.wrong, []);
    } finally {
      fake.close();
    }
  });
}
