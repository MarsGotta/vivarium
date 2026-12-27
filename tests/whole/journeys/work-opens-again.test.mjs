// gdd:resume-1, gdd:roots-9 — A work always opens: after its notes came back from the archive, with a note an older version left
// behind, and with a text that cannot be read. When it cannot open, the library says so. Invented notes only.
import assert from 'node:assert/strict';
import { chmodSync, existsSync, readdirSync, writeFileSync } from 'node:fs';
import path from 'node:path';
import { test } from 'node:test';
import { inMaps, write } from '../support/maps.mjs';
import { openHealth } from '../support/metrics.mjs';
import { closeWork, eventually, openWork, page } from '../support/ui.mjs';

const WORK = 'tidewater';
const GROUP = `${WORK}/archive/grafo/grupos/las-gaviotas.md`;
const FOLLOWED = `${WORK}/branches/ep3-harvest-festival/ch-05-iris/part-2.md`;
const LEFT = '[{"path":"archive/grafo/grupos/las-gaviotas.md","temp":null,"backup":".las-gaviotas.md.vivarium-old-1-2","original":"00","replacement":null}]';

const seed = (space) => write(space, GROUP, 'type: Grupo\ntitle: Las gaviotas', 'Siempre llegan antes que la marea.');
const journals = (space) => readdirSync(path.join(space, WORK, '.vivarium')).filter((name) => name.startsWith('.reorder'));

const press = (browser, label) => browser.execute((label) => {
  const button = [...document.querySelectorAll('footer [role=region] ki-button')].find((item) => item.textContent.trim() === label);
  button?.click();
  return Boolean(button);
}, label);

const said = (browser) => browser.execute(() => [...document.querySelectorAll('vv-library ki-alert')].map((alert) => alert.textContent.trim()));

test('roots-9 · after «Traer a Raíces» the work closes and opens again', () =>
  inMaps(async (browser, space) => {
    await openHealth(browser);
    await eventually(() => press(browser, 'Ver'), Boolean, { message: 'the proposal opened' });
    await eventually(() => press(browser, 'Traer a Raíces'), Boolean, { message: 'the button' });
    await eventually(() => existsSync(path.join(space, WORK, 'roots/groups/las-gaviotas.md')), Boolean, { message: 'the group a root' });
    await eventually(() => !existsSync(path.join(space, GROUP)), Boolean, { message: 'the note gone from the archive' });
    await closeWork(browser);
    assert.deepEqual(journals(space), [], 'nothing of the change is left behind');
    await openWork(browser);
    assert.ok(!existsSync(path.join(space, GROUP)), 'the archive keeps nothing of the note that came back');
  }, undefined, seed));

test('resume-1 · a note an older version left behind does not keep the work closed', () =>
  inMaps(async (browser, space) => {
    await closeWork(browser);
    writeFileSync(path.join(space, WORK, '.vivarium/.reorder-complete.json'), LEFT);
    await openWork(browser);
    assert.deepEqual(journals(space), []);
    assert.deepEqual(await said(browser), []);
  }));

test('resume-1 · the work opens when the text she was at cannot be read', () =>
  inMaps(async (browser, space) => {
    await closeWork(browser);
    writeFileSync(path.join(space, FOLLOWED), Buffer.from([0x23, 0x20, 0xff, 0xfe, 0xc3]));
    await openWork(browser);
  }));

test('resume-1 · a work that cannot open says so in the library, and opens once it can', () =>
  inMaps(async (browser, space) => {
    await closeWork(browser);
    const folder = path.join(space, WORK);
    chmodSync(folder, 0o311);
    try {
      await page(browser, 'click', 'Tidewater', 'library');
      await eventually(() => said(browser), (now) => now.some((text) => /^No se ha podido abrir «Tidewater»\./.test(text)), { message: 'the library saying it' });
    } finally {
      chmodSync(folder, 0o755);
    }
    await openWork(browser);
    await closeWork(browser);
    assert.deepEqual(await said(browser), [], 'said once, and no more once it opened');
  }));
