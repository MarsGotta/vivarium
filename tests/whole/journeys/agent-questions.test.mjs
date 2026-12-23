// The by-hand measurement of the agents (gdd/checks/agent-questions.mjs), run on the tests' fakes: no model is
// asked. It holds the judging by code and that the app leaves what the script reads.
import assert from 'node:assert/strict';
import { spawnSync } from 'node:child_process';
import { test } from 'node:test';
import { fileURLToPath } from 'node:url';
import { QUESTIONS, compare, invented, judge, runQuestions } from '../../../gdd/checks/agent-questions-run.mjs';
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
