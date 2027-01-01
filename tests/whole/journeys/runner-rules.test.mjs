// The runner of the tests that open no window says at its end what the gate `rules` looks for, whatever Node runs it, and a
// run that finds no test fails. It is run on a copy, in a tree of its own.
import assert from 'node:assert/strict';
import { spawnSync } from 'node:child_process';
import { cpSync, mkdirSync, mkdtempSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import path from 'node:path';
import { test } from 'node:test';

const RUNNER = path.resolve(import.meta.dirname, '../../../ui/scripts/test.mjs');

/** Runs the runner in a tree that holds these files under `tests/whole`, and the helpers that open a window. */
function run(t, files) {
  const tree = mkdtempSync(path.join(tmpdir(), 'vivarium-runner-'));
  t.after(() => rmSync(tree, { recursive: true, force: true }));
  const all = { 'support/app.mjs': '', 'support/design-page.mjs': '', ...files };
  for (const [name, text] of Object.entries(all)) {
    const file = path.join(tree, 'tests/whole', name);
    mkdirSync(path.dirname(file), { recursive: true });
    writeFileSync(file, text);
  }
  cpSync(RUNNER, path.join(tree, 'ui/scripts/test.mjs'));
  // A run that knows it is inside a test reports to it, not to its reader, and one told to use colours, as a test is whose
  // own run writes to a terminal, writes them into the line that is read here.
  const { NODE_TEST_CONTEXT, FORCE_COLOR, ...env } = process.env;
  return spawnSync(process.execPath, ['ui/scripts/test.mjs'], { cwd: tree, env, encoding: 'utf8' });
}

test('the run ends with the count the gate looks for', (t) => {
  const { status, stdout } = run(t, { 'journeys/one-rules.test.mjs': "import { test } from 'node:test';\ntest('one', () => {});\n" });
  assert.equal(status, 0);
  assert.match(stdout, /^ℹ tests 1$/m);
});

test('a run that finds no test fails and says so', (t) => {
  const { status, stderr } = run(t, {});
  assert.equal(status, 1);
  assert.match(stderr, /No test that opens no window was found/);
});
