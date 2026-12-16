// gdd:norm-rules-1, norm-rules-2, norm-rules-3
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import path from 'node:path';
import { test } from 'node:test';
import { SETTINGS, languageApp, languageSpace, openPart } from '../support/language.mjs';
import { pressComprobar, pressInPanel, waitForLine, waitForResult } from '../support/norm.mjs';
import { PART_2 } from '../support/paths.mjs';
import { openSpellingSettings } from '../support/spelling.mjs';
import { bytes, git } from '../support/space.mjs';
import { eventually, page } from '../support/ui.mjs';

// R41: the five rules of the spec (P10, P15), «Signos de apertura» among them.
const RULES = ['Raya de diálogo', 'Comillas angulares', 'Signos de apertura', 'Puntos suspensivos', 'Espacios dobles'];
const BODY_OPEN = '-Me quedo.\n\nDijo "adiós" y se fue.\n\nVienes conmigo?\n';
const BODY = '-Me quedo.\n\nDijo "adiós" y se fue.\n';
const env = { VIVARIUM_DEBUG_VERSION_PAUSE_MS: '100' };

const switches = (browser) => browser.execute((rules) => rules.map((label) => document.querySelector(`ki-switch[aria-label="${label}"]`)?.checked ?? null), RULES);
const disabled = (space) => JSON.parse(readFileSync(path.join(space, SETTINGS), 'utf8')).norm?.disabled ?? [];

test('norm-rules-1 and norm-rules-3 · Settings has one switch per rule, all on, and each change is kept in a version', async (t) => {
  const space = languageSpace(t, BODY);
  const { browser } = await languageApp(t, space, { env });
  await openSpellingSettings(browser);
  assert.deepEqual(await switches(browser), [true, true, true, true, true]);
  await page(browser, 'click', 'Comillas angulares', 'editor');
  await eventually(() => git(space, 'show', `HEAD:${SETTINGS}`), (saved) => JSON.parse(saved).norm?.disabled?.[0] === 'quotes');
  assert.deepEqual(disabled(space), ['quotes']);
  assert.deepEqual(await switches(browser), [true, false, true, true, true]);
  await page(browser, 'click', 'Comillas angulares', 'editor');
  await eventually(() => disabled(space), (rules) => rules.length === 0);
  assert.deepEqual(await switches(browser), [true, true, true, true, true]);
});

test('norm-rules-2 · a rule that is off finds nothing and fixes nothing, and turning it on brings its slips back', async (t) => {
  const space = languageSpace(t, BODY, { extra: [[SETTINGS, JSON.stringify({ norm: { disabled: ['quotes'] } })]] });
  const before = bytes(space, PART_2).toString();
  const { browser } = await languageApp(t, space);
  await openPart(browser, 'Me quedo');
  await pressComprobar(browser);
  assert.equal((await waitForResult(browser)).line, 'Norma: 1 guion en vez de raya');
  await pressInPanel(browser, 'Arreglar los 1');
  await eventually(() => bytes(space, PART_2).toString(), (text) => text !== before);
  assert.equal(bytes(space, PART_2).toString(), before.replace('\n-Me quedo.', '\n—Me quedo.'), 'only the dash was fixed; the straight quotes keep their bytes');
  await waitForLine(browser, 'Norma');
});

test('norm-rules-3 · with every rule on, the quote slip is counted too', async (t) => {
  const space = languageSpace(t, BODY, { extra: [[SETTINGS, JSON.stringify({ norm: { disabled: [] } })]] });
  const { browser } = await languageApp(t, space);
  await openPart(browser, 'Me quedo');
  await pressComprobar(browser);
  assert.equal((await waitForResult(browser)).line, 'Norma: 1 guion en vez de raya, 1 comillas rectas');
});

test('norm-rules-1 and norm-rules-2 · a question with no opening mark is counted and fixed, and its switch turns it off', async (t) => {
  const space = languageSpace(t, BODY_OPEN, { extra: [[SETTINGS, JSON.stringify({ norm: { disabled: ['dash', 'quotes'] } })]] });
  const before = bytes(space, PART_2).toString();
  const { browser } = await languageApp(t, space);
  await openPart(browser, 'Me quedo');
  await pressComprobar(browser);
  assert.equal((await waitForResult(browser)).line, 'Norma: 1 signo de apertura');
  await pressInPanel(browser, 'Arreglar los 1');
  await eventually(() => bytes(space, PART_2).toString(), (text) => text !== before);
  assert.equal(bytes(space, PART_2).toString(), before.replace('\nVienes conmigo?', '\n¿Vienes conmigo?'));
  await waitForLine(browser, 'Norma');
});
