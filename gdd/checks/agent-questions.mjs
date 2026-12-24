// Asks the questions of agent-questions.json to the REAL Claude Code or Codex (signed in, on the login PATH)
// in the app's chat, on scratch copies of the invented Tidewater story, and judges every answer by code. Not
// part of any gate: it spends your subscription, so it does nothing without --yes-use-my-account.
//
// Usage (from the repository root, after `sh gdd/checks/build-debug.sh gdd/checks/tauri.gate.json`):
//   node gdd/checks/agent-questions.mjs --yes-use-my-account [--agent claude|codex] [--only id,id] [--out run.json]
//   node gdd/checks/agent-questions.mjs --compare before.json after.json      (asks nobody)
import { readFileSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import path from 'node:path';
import { parseArgs } from 'node:util';

const { values, positionals } = parseArgs({
  options: {
    'yes-use-my-account': { type: 'boolean' }, agent: { type: 'string', default: 'claude' }, only: { type: 'string' },
    out: { type: 'string' }, compare: { type: 'boolean' },
  },
  allowPositionals: true,
});

if (values.compare && positionals.length === 2) {
  const { compare } = await import('./agent-questions-run.mjs');
  const [before, after] = positionals.map((file) => JSON.parse(readFileSync(file, 'utf8')));
  console.log(compare(before, after).join('\n'));
} else if (!values['yes-use-my-account'] || !['claude', 'codex'].includes(values.agent)) {
  console.error('This asks a real agent and spends your subscription. Run it with --yes-use-my-account and --agent claude or codex.');
  process.exitCode = 2;
} else {
  const { QUESTIONS, row, runQuestions, signedIn } = await import('./agent-questions-run.mjs');
  const wanted = values.only?.split(',');
  const questions = QUESTIONS.filter((question) => !wanted || wanted.includes(question.id));
  const agent = signedIn(values.agent);
  const results = await runQuestions({ agent: values.agent, env: agent.env, questions, told: (result) => console.log(row(result)) })
    .finally(() => rmSync(agent.folder, { recursive: true, force: true }));
  const passed = results.filter((result) => !result.wrong.length).length;
  const out = values.out ?? path.join(tmpdir(), `vivarium-questions-${values.agent}-${new Date().toISOString().replaceAll(':', '-')}.json`);
  writeFileSync(out, `${JSON.stringify({ agent: values.agent, at: new Date().toISOString(), results }, null, 2)}\n`);
  console.log(`${passed}/${results.length} passed. Saved: ${out}`);
  process.exitCode = passed === results.length ? 0 : 1;
}
