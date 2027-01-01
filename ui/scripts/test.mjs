// `pnpm test` for the interface: every test of tests/whole that opens no window, run by Node alone. The ones that open the
// app, or the browser that draws a board, need a build and are the gates'.
import { spawnSync } from 'node:child_process';
import { readdirSync, readFileSync, statSync } from 'node:fs';
import { dirname, join, resolve } from 'node:path';

const whole = resolve(import.meta.dirname, '../../tests/whole');

/** The helpers that open a window: a test opens one when it imports them, by itself or through another file. */
const WINDOWS = ['support/app.mjs', 'support/design-page.mjs'].map((file) => join(whole, file));
const IMPORT = /(?:from\s*|import\s*\(?\s*)['"](\.{1,2}\/[^'"]+)['"]/g;

function opensAWindow(file, seen = new Set()) {
  if (WINDOWS.includes(file)) return true;
  if (seen.has(file)) return false;
  seen.add(file);
  const imports = [...readFileSync(file, 'utf8').matchAll(IMPORT)].map(([, path]) => join(dirname(file), path));
  return imports.some((path) => statSync(path, { throwIfNoEntry: false })?.isFile() && opensAWindow(path, seen));
}

// A helper that moved would leave this run starting the app.
WINDOWS.forEach((file) => statSync(file));
const tests = readdirSync(whole, { recursive: true })
  .filter((name) => name.endsWith('.test.mjs'))
  .map((name) => join(whole, name))
  .filter((file) => !opensAWindow(file))
  .sort();
// With no file, Node would look for tests by itself, those that open a window among them.
if (tests.length === 0) {
  console.error(`No test that opens no window was found in ${whole}.`);
  process.exit(1);
}
// The reporter is named: the gate looks for its count, and the one Node picks by itself changes with its version.
const run = spawnSync(process.execPath, ['--test', '--test-reporter=spec', ...tests], { stdio: 'inherit' });
process.exit(run.status ?? 1);
