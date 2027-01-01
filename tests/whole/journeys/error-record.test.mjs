// The record of what goes wrong: a save that fails leaves its line, with nothing she wrote; the start after a crash says the
// run before did not close; a second copy of the app does not write in it; and «Ayuda» shows the file in the Finder.
import assert from 'node:assert/strict';
import { chmodSync, existsSync, mkdtempSync, readdirSync, readFileSync, rmSync } from 'node:fs';
import { tmpdir } from 'node:os';
import path from 'node:path';
import { test } from 'node:test';
import { launchApp } from '../support/app.mjs';
import { CHAPTER_5 } from '../support/paths.mjs';
import { makeSpace, removeSpace } from '../support/space.mjs';
import { eventually, expandAll, openBranch, openWork, typeAtEnd } from '../support/ui.mjs';

const WRITTEN = 'Nora guarda la llave ZAFIRO.';

const recordOf = (folder) => {
  if (!existsSync(folder)) return '';
  return readdirSync(folder)
    .filter((name) => name.endsWith('.log'))
    .sort()
    .map((name) => readFileSync(path.join(folder, name), 'utf8'))
    .join('');
};

const recorded = (folder, pattern, message) =>
  eventually(() => recordOf(folder), (text) => pattern.test(text), { timeout: 15_000, message });

const helpMenu = (browser, choose) =>
  browser.execute((chosen) => window.__TAURI_INTERNALS__.invoke('debug_help_menu', { choose: chosen }), choose);

test('a save that fails leaves its line, the start after a crash says so, and «Ayuda» shows the file', async () => {
  const space = makeSpace();
  const logs = mkdtempSync(path.join(tmpdir(), 'vivarium-record-'));
  const opened = path.join(logs, 'opened.txt');
  const env = { VIVARIUM_DEBUG_LOG_DIR: logs, VIVARIUM_DEBUG_OPENER_LOG: opened };
  const chapter = path.join(space, CHAPTER_5);
  let app;
  try {
    app = await launchApp(space, { env });
    await openWork(app.browser);
    await expandAll(app.browser);
    await openBranch(app.browser, 'Parte (II)');
    chmodSync(chapter, 0o555);
    await typeAtEnd(app.browser, -1, ` ${WRITTEN}`, { gap: 30 });
    await recorded(logs, /ERROR command save_branch · /, 'the line of the save that failed');
    chmodSync(chapter, 0o755);
    await app.crash();

    app = await launchApp(space, { env });
    await recorded(logs, /WARN app last-run-did-not-close/, 'the line saying the run before did not close');
    assert.deepEqual(await helpMenu(app.browser, true), ['Mostrar el registro de errores en el Finder']);
    await eventually(() => (existsSync(opened) ? readFileSync(opened, 'utf8') : ''), (text) => text.includes(logs), {
      timeout: 5000,
      message: 'the Finder asked to show the record',
    });
    await app.close();
    app = undefined;

    const text = recordOf(logs);
    assert.match(text, /INFO app start · version=/);
    assert.match(text, /INFO space opened/);
    assert.ok(!text.includes('ZAFIRO'), `what she wrote is in the record:\n${text}`);
    if (process.env.VIVARIUM_SHOW_RECORD) process.stdout.write(text);
  } finally {
    chmodSync(chapter, 0o755);
    await app?.close();
    removeSpace(space);
    rmSync(logs, { recursive: true, force: true });
  }
});

test('a second copy of the app ends by itself, and the first goes on as the one that runs', async () => {
  const space = makeSpace();
  const logs = mkdtempSync(path.join(tmpdir(), 'vivarium-record-'));
  const env = { VIVARIUM_DEBUG_LOG_DIR: logs };
  let first;
  let second;
  try {
    first = await launchApp(space, { env });
    second = await launchApp(space, { env }).catch((error) => error);
    assert.match(String(second), /the app exited \(0\)/, 'the second copy ends without having opened');
    const text = recordOf(logs);
    assert.equal(text.match(/INFO app start · /g).length, 1, `one run in the record:\n${text}`);
    assert.ok(!text.includes('last-run-did-not-close'), `the first is not said to have failed:\n${text}`);
    assert.ok(existsSync(path.join(logs, 'running')), 'a crash of the first would still be known the next time');
  } finally {
    await second?.close?.();
    await first?.close();
    removeSpace(space);
    rmSync(logs, { recursive: true, force: true });
  }
});
