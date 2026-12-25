// «Revisar» (documento.md, P8; Revisar.dc.html and EstadosRevision.dc.html). On 24 December 2026 «Revisar» and
// «Comprobar» became one: one panel beside the part, with what needs no AI at once and the readings the author asks for.
import assert from 'node:assert/strict';
import { test } from 'node:test';
import { launchApp } from '../support/app.mjs';
import { fakeClaude, goToReview, pressRead, readingRows as rows, showComments, startReview, waitForNotice, waitForRead } from '../support/claude-review.mjs';
import { openPart2, withConsistency } from '../support/consistency.mjs';
import { makeNormSpace, panelWords, pressInPanel, pressReview, waitForResult } from '../support/norm.mjs';
import { PART_2 } from '../support/paths.mjs';
import { LEAVES } from '../support/review-comments.mjs';
import { removeSpace, text } from '../support/space.mjs';
import { eventually, page, typeAtEnd, waitForLibrary } from '../support/ui.mjs';

/** Everything the panel beside the part says, as one line. */
const panel = (browser) => browser.execute(() => (document.querySelector('aside.panel')?.textContent ?? '').replace(/\s+/g, ' '));
const says = (browser, words) => eventually(() => panel(browser), (all) => all.includes(words), { message: words, timeout: 20_000 });

/** The checkboxes of the readings, each with its name and whether it is marked. */
const choices = (browser) => browser.execute(() => [...document.querySelectorAll('vv-review-readings ki-checkbox')]
  .map((box) => [box.textContent.trim(), box.checked]));
const toggle = (browser, name) => browser.execute((wanted) => [...document.querySelectorAll('vv-review-readings ki-checkbox')]
  .find((box) => box.textContent.trim() === wanted).shadowRoot.querySelector('input').click(), name);

/** The comment cards, each with its badge and everything it says. */
const cards = (browser) => browser.execute(() => [...document.querySelectorAll('vv-comment-card')].map((card) => ({
  label: card.querySelector('ki-badge')?.textContent.trim(),
  says: card.textContent.replace(/\s+/g, ' ').trim(),
})));
const comments = (space) => JSON.parse(text(space, LEAVES)).comments;

async function reviewPart(browser) {
  await openPart2(browser);
  await goToReview(browser);
}

test('E35 · Historia and Escritura are read one after another and arrive as comments with label, quote, reason and proposal', () => withConsistency(
  { failure: 'hold-craft' },
  async (browser, fake) => {
    await reviewPart(browser);
    assert.deepEqual(await choices(browser), [['Historia', true], ['Escritura', true], ['Corrección', false]]);
    assert.ok(!fake.saw('codex-run') && !fake.saw('claude-run'), 'nothing is read until the author asks');
    await pressRead(browser);
    await eventually(() => rows(browser), (lines) => /Historia Codex 1 comentario/.test(lines[0]) && /Escritura Claude leyendo…/.test(lines[1]), { message: 'one reading done, the next under way' });
    await says(browser, 'Puedes seguir escribiendo mientras lee.');
    fake.release();
    await waitForRead(browser);
    await says(browser, 'Historia y Escritura');
    await says(browser, 'No ha cambiado nada desde entonces.');
    await showComments(browser);
    const list = await eventually(() => cards(browser), (all) => all.length === 2, { message: 'the two comments' });
    const history = list.find(({ label }) => label === 'Historia');
    for (const words of [fake.story.quote, fake.story.rationale]) assert.ok(history.says.includes(words), words);
    const writing = list.find(({ label }) => label === 'Escritura');
    for (const words of ['era culpa suya', 'El imperfecto se repite en el párrafo.', 'fue culpa suya']) assert.ok(writing.says.includes(words), words);
    // Historia links the root it contradicts.
    assert.equal(comments(fake.space).find(({ label }) => label === 'continuidad').root, fake.story.root);
    await page(browser, 'click', fake.story.name, 'panel');
    await eventually(() => browser.execute(() => document.body.textContent), (all) => all.includes(fake.story.evidence), { message: 'the root it links' });
  },
));

test('E50 · with Codex signed out Claude reads Historia and the notice says the same model writes and reviews', () => withConsistency(
  { codex: 'signedOut', failure: 'hold' },
  async (browser, fake) => {
    await reviewPart(browser);
    await pressRead(browser);
    await waitForNotice(browser, 'Esta vez redacta y revisa el mismo modelo');
    await says(browser, 'Codex está desconectado, así que Historia la lee Claude.');
    await eventually(() => rows(browser), (lines) => /Historia Claude leyendo…/.test(lines[0]), { message: 'Claude reading Historia' });
    fake.release();
    await waitForRead(browser);
    assert.ok(!fake.saw('codex-run'), 'Codex was not run');
  },
));

test('E60 · with no AI «Al momento» works, and the readings say what is missing and offer «Conectar»', async () => {
  const space = makeNormSpace();
  const claude = fakeClaude({ state: 'missing' });
  let app;
  try {
    app = await launchApp(space, { env: claude.env });
    const { browser } = app;
    await waitForLibrary(browser);
    await openPart2(browser);
    await pressReview(browser);
    assert.equal((await waitForResult(browser)).slips, 3);
    await says(browser, 'Para que la lea la IA, conecta Claude o Codex. Lo de arriba funciona siempre.');
    assert.ok((await panelWords(browser)).includes('Conectar'));
    assert.deepEqual(await choices(browser), []);
    assert.equal((await panel(browser)).includes('Leer la parte'), false);
    await pressInPanel(browser, 'Arreglar los 3');
    await says(browser, 'en orden');
  } finally {
    await app?.close();
    claude.close();
    removeSpace(space);
  }
});

test('E64 · the readings chosen are remembered, and the panel says the last reading and how much has changed since', () => withConsistency(
  {},
  async (browser, fake) => {
    await reviewPart(browser);
    await toggle(browser, 'Escritura');
    await toggle(browser, 'Corrección');
    await pressRead(browser);
    await waitForRead(browser);
    const again = await fake.restart();
    await openPart2(again);
    await pressReview(again);
    await waitForResult(again);
    await says(again, 'Historia y Corrección');
    await says(again, 'No ha cambiado nada desde entonces.');
    await pressInPanel(again, 'Volver a leer');
    await eventually(() => choices(again), (now) => now.join() === 'Historia,true,Escritura,false,Corrección,true', { message: 'the choice kept' });
    await typeAtEnd(again, -1, ' Fin.');
    await eventually(() => text(fake.space, PART_2), (now) => now.includes(' Fin.'), { message: 'the edit saved' });
    await eventually(() => panel(again), (all) => /Última lectura: hoy, \d{1,2}:\d{2}\. Desde entonces has cambiado 1 párrafo\./.test(all), { message: 'the last reading and what changed' });
  },
));

test('E46, E54 · a usage limit in the second reading keeps what was left and goes on with Codex', () => withConsistency(
  { failure: 'limit-craft' },
  async (browser, fake) => {
    await reviewPart(browser);
    await pressRead(browser);
    await waitForNotice(browser, 'La lectura se detuvo en Escritura');
    await says(browser, 'Claude llegó a su límite de uso. Los 2 comentarios ya creados se quedan.');
    for (const words of ['Historia 1', 'Escritura 1 · sin terminar', 'Más tarde']) await says(browser, words);
    assert.equal(comments(fake.space).length, 2);
    assert.ok(!fake.ran('codex-craft'), 'Codex is not asked until the author says so');
    await pressInPanel(browser, 'Seguir con Codex');
    await waitForRead(browser).catch(async (error) => { console.log(await panel(browser)); throw error; });
    assert.ok(fake.ran('codex-craft'));
    assert.equal(comments(fake.space).length, 2, 'the quote commented before is not commented twice');
  },
));

test('E45 · «Detener» ends the reading under way; what was left stays and nothing else is read', () => withConsistency(
  { failure: 'hold-craft' },
  async (browser, fake) => {
    await reviewPart(browser);
    await toggle(browser, 'Corrección');
    await pressRead(browser);
    await eventually(() => rows(browser), (lines) => /Escritura Claude leyendo…/.test(lines[1]) && /Corrección después/.test(lines[2]), { message: 'the second reading under way' });
    await eventually(() => fake.ran('claude-craft'), Boolean, { message: 'its run started' });
    await pressInPanel(browser, 'Detener');
    await eventually(() => choices(browser), (now) => now.length === 3, { message: 'the readings offered again' });
    fake.release();
    assert.equal(comments(fake.space).length, 1);
    assert.ok(!fake.saw('claude-norm'), 'the reading after the stopped one was not made');
  },
));

test('E45 · she writes while it reads, and nothing she types is lost', () => withConsistency(
  { failure: 'hold-craft' },
  async (browser, fake) => {
    await openPart2(browser);
    const before = text(fake.space, PART_2);
    await startReview(browser);
    await eventually(() => rows(browser), (lines) => /Escritura Claude leyendo…/.test(lines[1]), { message: 'reading' });
    const typed = ' Iris escribió esto mientras leían.';
    await typeAtEnd(browser, -1, typed);
    const expected = `${before.replace(/\n+$/, '')}${typed}\n`;
    await eventually(() => text(fake.space, PART_2), (now) => now === expected, { message: 'what she typed, saved' });
    fake.release();
    await waitForRead(browser).catch(() => says(browser, 'Desde entonces'));
    await eventually(() => comments(fake.space), (all) => all.length === 2, { message: 'both comments' });
    assert.equal(text(fake.space, PART_2), expected, 'the reading wrote nothing in her text');
    assert.ok((await browser.execute(() => document.querySelector('main .ProseMirror').textContent)).includes(typed.trim()));
  },
));
