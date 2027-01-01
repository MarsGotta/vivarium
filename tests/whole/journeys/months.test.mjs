// E162 · LibreCrono on the Mac: a work that tells no time of its own draws what its roots say of the months.
import assert from 'node:assert/strict';
import { test } from 'node:test';
import { inGuide, openMonths, rows, ticks, YEARS } from '../support/months.mjs';
import { eventually } from '../support/ui.mjs';

const said = (browser, selector) => browser.execute((selector) => [...document.querySelectorAll(selector)]
  .map((found) => found.textContent.replace(/\s+/g, ' ').trim()), selector);
const press = (browser, selector, words) => browser.execute((selector, words) => [...document.querySelectorAll(selector)]
  .map((found) => (found.localName === 'ki-segment' ? { textContent: found.textContent, click: () => found.shadowRoot.querySelector('button').click() } : found))
  .find((found) => found.textContent.trim() === words).click(), selector, words);

test('E162 · a guide draws its months, filters by kind, names the undated and says what November opens and closes', () => inGuide(async (browser) => {
  await openMonths(browser);
  assert.deepEqual(await rows(browser), [
    { name: 'Autólisis', bars: ['Temporada 3-3'] },
    { name: 'Centeno', bars: ['Siembra 10-11', 'Siega 7-8'] },
    { name: 'Higos', bars: ['Siembra 1-2', 'Siembra 11-12'] },
  ]);
  assert.deepEqual(await said(browser, 'vv-timeline-months .tick[data-now]'), ['nov']);
  assert.deepEqual(await said(browser, 'vv-timeline-months .undated p'), ['1 ingrediente sin fecha: Pasas']);
  assert.deepEqual(await said(browser, 'vv-timeline-months .this-month p:not(.vv-eyebrow)'),
    ['Noviembre: último mes de «Siembra» en Centeno.', 'Noviembre: primer mes de «Siembra» en Higos.']);
  assert.deepEqual(await said(browser, 'vv-timeline-months .kind'), ['Ingredientes', 'Técnicas']);

  await press(browser, 'vv-timeline-months .kind', 'Ingredientes');
  await eventually(() => rows(browser), (found) => found.length === 1 && found[0].name === 'Autólisis', { message: 'only the techniques' });
  assert.deepEqual(await said(browser, 'vv-timeline-months .this-month:not([hidden]), vv-timeline-months .undated p'), []);
  await press(browser, 'vv-timeline-months .kind', 'Ingredientes');

  await press(browser, 'vv-timeline-months .order ki-segment', 'Por orden de lectura');
  await eventually(() => rows(browser), (found) => found.map((row) => row.name).join() === 'Higos,Centeno,Autólisis', { message: 'the order of reading' });
}));

test('E162 · a row opens its root at the right, with the passages that name it, and the undated one does too', () => inGuide(async (browser) => {
  await openMonths(browser);
  await press(browser, 'vv-timeline-months .undated button', 'Pasas');
  await eventually(() => said(browser, 'vv-timeline-months vv-side h2'), (found) => found[0] === 'Pasas', { message: 'the undated root' });
  // With no date that says a month, there is nothing a text could say otherwise.
  assert.deepEqual(await said(browser, 'vv-timeline-months vv-side .differs'), []);
  await browser.execute(() => document.querySelector('vv-timeline-months .row[data-root="Centeno"]').click());
  const passage = await eventually(() => said(browser, 'vv-timeline-months vv-side .quote'), (found) => found.length === 1, { message: 'the passage that names it' });
  assert.match(passage[0], /^El Centeno pide más agua\. Ir a 1\.2$/);
  assert.deepEqual(await said(browser, 'vv-timeline-months vv-side dt, vv-timeline-months vv-side dd'),
    ['Siembra', 'de octubre a noviembre', 'Siega', 'de julio a agosto']);
  assert.deepEqual(await said(browser, 'vv-timeline-months vv-side .differs'), ['Si un tema dice otro mes, Revisar te lo enseña al lado de este.']);
  await browser.execute(() => document.querySelector('vv-timeline-months vv-side .quote a').click());
  await eventually(() => browser.execute(() => Boolean(document.querySelector('vv-timeline-months')?.offsetParent)), (shown) => !shown, { message: 'the text it names' });
}));

const scales = (browser) => said(browser, 'vv-timeline-months ki-menu-item');
const chooseScale = (browser, words) => browser.execute((words) => {
  const menu = document.querySelector('vv-timeline-months ki-menu');
  menu.open = true;
  [...menu.querySelectorAll('ki-menu-item')].find((item) => item.textContent.trim() === words).shadowRoot.querySelector('[part~=item]').click();
}, words);

test('E162 · dates that name years open an axis of them, and «Meses ⌄» offers what the work can show', () => inGuide(async (browser) => {
  await openMonths(browser);
  assert.deepEqual(await said(browser, 'vv-timeline-months .scale'), ['Siglos']);
  assert.deepEqual(await scales(browser), ['Meses', 'Años', 'Siglos']);
  assert.equal((await ticks(browser))[0], 'siglo XVI');
  const found = await rows(browser);
  assert.deepEqual(found.map((row) => row.name), ['Harina', 'Higos', 'Molino', 'Sal']);
  assert.deepEqual(found.map((row) => row.bars.length), [1, 0, 1, 1]);
  assert.match((await said(browser, 'vv-timeline-months .said'))[0], /^Siembra: de noviembre a febrero$/);
  assert.equal(await browser.execute(() => document.querySelector('vv-timeline-months .row[data-root="Molino"] .bar').classList.contains('about')), true);

  await chooseScale(browser, 'Años');
  await eventually(() => ticks(browser), (marks) => marks.includes('1700'), { message: 'the axis in years' });
  await chooseScale(browser, 'Meses');
  await eventually(() => rows(browser), (now) => now.find((row) => row.name === 'Higos').bars.length === 2, { message: 'the months of any year' });
  await browser.execute(() => document.querySelector('vv-timeline-months .row[data-root="Sal"]').click());
  await eventually(() => said(browser, 'vv-timeline-months vv-side dd'), (dates) => dates[0] === '3 de noviembre de 2026', { message: 'the written date in words' });
}, { files: YEARS }));
