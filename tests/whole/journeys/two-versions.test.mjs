// The two versions of a passage, drawn where they are (P25, E124): the differences in the text, each answer, «Deshacer», what she
// writes while she decides and deciding later.
import assert from 'node:assert/strict';
import { existsSync, readFileSync, unlinkSync, writeFileSync } from 'node:fs';
import path from 'node:path';
import { test } from 'node:test';
import { PART, says, send, twoDevices, words } from '../support/cloud.mjs';
import { click } from '../support/new-tree.mjs';
import { waitForCard } from '../support/outside-files.mjs';
import { git, text } from '../support/space.mjs';
import { eventually, openWork, page, typeAtEnd } from '../support/ui.mjs';
import { chooseRow, chooseVersionsTab, panelRows, versionsPage } from '../support/versions.mjs';
import { answerNow, answersHeld, late, slow, tellNow, untold } from '../support/waits.mjs';

const FIRST = 'El muelle olía a sal y a gasóleo frío de la noche.';
/** The rest of the fixture's first paragraph, which stands after the sentence each device changes. */
const REST = ' Iris caminaba delante, con las manos hundidas en el chaquetón, y Nora contaba las barcas amarradas como quien cuenta deudas pendientes.';
const MINE = 'El muelle olía a lluvia y a madera mojada bajo las botas.';
const THEIRS = 'El muelle olía a brea. Las gaviotas no habían vuelto todavía.';

const change = (space, from, to) => writeFileSync(path.join(space, PART), readFileSync(path.join(space, PART), 'utf8').replace(from, to));

/** What the boxes show: the name over each, its text and what is marked in it. */
const boxes = (browser) => browser.execute(() => [...document.querySelectorAll('.vv-versions-box')].map((box) => ({
  name: box.querySelector('.vv-versions-head b').textContent,
  text: box.querySelector('.vv-versions-text').textContent,
  marked: [...box.querySelectorAll('.vv-add')].map((mark) => mark.textContent).join('|'),
})));
const shown = (browser) => eventually(() => boxes(browser), (found) => found.length === 2, { message: 'the two boxes' });
const gone = (browser) => eventually(() => boxes(browser), (found) => found.length === 0, { message: 'the boxes gone' });
/** A press on a button of the boxes, the first of the ones that say it unless `nth` says another. */
const press = (browser, label, nth = 0) => browser.execute((wanted, at) => {
  const found = [...document.querySelectorAll('.vv-versions ki-button, .vv-versions-acts ki-button')].filter((button) => button.textContent.trim() === wanted);
  found[at].click();
}, label, nth);
const undo = async (browser) => {
  await click(browser, 'Deshacer');
  await shown(browser);
};
const keeps = (space, said) => eventually(() => git(space, 'log', '--all', '-p', '--', PART), (log) => log.includes(said), { message: `a version with «${said}»` });

/** Presses `first` and, in the same frame its card is drawn, `then`: sooner than any hand. */
const pressAsSoonAsDrawn = (browser, first, then) => browser.executeAsync((one, other, done) => {
  const labelled = (label) => [...document.querySelectorAll('ki-button')].find((button) => button.textContent.trim() === label);
  const waiting = new MutationObserver(() => {
    const found = labelled(other);
    if (!found) return;
    waiting.disconnect();
    found.click();
    done(true);
  });
  waiting.observe(document.body, { childList: true, subtree: true });
  labelled(one).click();
}, first, then);

async function openPartTwo(browser, said) {
  const rows = await page(browser, 'rows');
  const at = rows.findLastIndex((row) => row.label.startsWith('Parte (II)'));
  await page(browser, 'clickRowAt', at);
  await eventually(() => page(browser, 'editor'), (editor) => editor.exists && editor.text.includes(said), { message: 'the part on screen' });
}

async function picture(browser, name) {
  if (process.env.SHOTS) await browser.saveScreenshot(path.join(process.env.SHOTS, `${name}.png`));
}

/** Both changed the first paragraph; the Mac, on the part, has just been told. */
async function asked(t, appearance = process.env.LOOK) {
  const devices = await twoDevices(t, { appearance });
  const { copy, mac, phone } = devices;
  await click(mac.browser, path.basename(mac.space));
  await openWork(mac.browser);
  await eventually(() => page(mac.browser, 'rows'), (rows) => rows.length > 0);
  await openPartTwo(mac.browser, FIRST);
  // The phone's goes up first: the Mac is the one that finds both.
  change(phone.space, FIRST, THEIRS);
  await send(phone, copy);
  change(mac.space, FIRST, MINE);
  await mac.browser.execute(() => window.__TAURI_INTERNALS__.invoke('catch_up_cloud'));
  await says(mac.browser, 'Hay dos versiones de un pasaje de 5 (II)');
  return devices;
}

test('E124 · «Ver diferencias» draws the two in the text, each answer can be taken back and the other stays in Versiones', async (t) => {
  const { mac } = await asked(t);
  const { browser } = mac;
  await picture(browser, 'card');
  const card = await browser.execute(() => [...document.querySelectorAll('vv-cloud-foot ki-button')].map((button) => button.textContent.trim()));
  assert.deepEqual(card, ['Seguir con la del iPhone', 'Mantener la de este Mac', 'Ver diferencias']);
  await click(browser, 'Ver diferencias');
  await shown(browser);
  const [own, other] = await boxes(browser);
  assert.deepEqual([own.name, own.text, other.name, other.text], ['Este Mac', MINE + REST, 'iPhone', THEIRS + REST]);
  assert.match(own.marked, /lluvia y a madera/);
  assert.match(other.marked, /Las gaviotas no habían vuelto/);
  await picture(browser, 'differences');
  const before = text(mac.space, PART);

  await press(browser, 'Seguir con esta', 1);
  await says(browser, 'Sigues con la del iPhone. La otra está en Versiones');
  await gone(browser);
  await eventually(() => text(mac.space, PART), (now) => now.includes(THEIRS) && !now.includes(MINE), { message: 'the other version' });
  await eventually(() => page(browser, 'editor'), (editor) => editor.text.includes('gaviotas'), { message: 'and the editor shows it' });
  await keeps(mac.space, MINE);
  await picture(browser, 'notice');
  await undo(browser);
  assert.equal(text(mac.space, PART), before);

  await press(browser, 'Seguir con esta', 0);
  await says(browser, 'Sigues con la de este Mac. La otra está en Versiones');
  await gone(browser);
  assert.equal(text(mac.space, PART), before);
  await keeps(mac.space, THEIRS);
  await undo(browser);

  await press(browser, 'Dejar las dos, una detrás de otra');
  await says(browser, 'Están las dos, una detrás de otra');
  await eventually(() => text(mac.space, PART), (now) => now.includes(`${MINE}${REST}\n\n${THEIRS}${REST}`), { message: 'both, one after the other' });
});

/** Reads version after version in the panel until one holds what was left out. */
async function opensInVersions(browser, said) {
  await chooseVersionsTab(browser);
  const rows = await eventually(() => panelRows(browser), (found) => found.length > 1, { message: 'the versions listed' });
  for (let at = 1; at < rows.length; at += 1) {
    await chooseRow(browser, at);
    const read = await eventually(() => versionsPage(browser, 'reading'), (now) => now !== null && now.paragraphs.length > 0, { message: 'a version on screen' });
    await new Promise((resolve) => setTimeout(resolve, 300));
    if ((await versionsPage(browser, 'reading') ?? read).paragraphs.some((paragraph) => paragraph.includes(said))) return;
  }
  assert.fail(`no version of the panel reads «${said}»`);
}

for (const [label, nth, left] of [['the one of this Mac', 1, MINE], ['the one of the other device', 0, THEIRS]]) {
  test(`E124 · what is left out, ${label}, can be opened in Versiones on the Mac`, async (t) => {
    const { mac } = await asked(t);
    const { browser } = mac;
    await click(browser, 'Ver diferencias');
    await shown(browser);
    await press(browser, 'Seguir con esta', nth);
    await gone(browser);
    await eventually(() => text(mac.space, PART), (now) => !now.includes(left), { message: 'left out of the text' });
    await opensInVersions(browser, left);
    await picture(browser, 'versions');
  });
}

test('E124 · she goes on writing with the boxes there, what they stand for cannot be touched, and later they wait in the bar', async (t) => {
  const { mac } = await asked(t);
  const { browser } = mac;
  await click(browser, 'Ver diferencias');
  await shown(browser);
  await typeAtEnd(browser, -1, ' Y siguió escribiendo.');
  await eventually(() => text(mac.space, PART), (now) => now.includes('Y siguió escribiendo.'), { message: 'saved' });
  assert.ok(text(mac.space, PART).includes(MINE + REST), 'the passage is untouched');
  assert.ok(!text(mac.space, PART).includes('Seguir con esta'), 'no box is saved');
  // Everything selected and written over: what she cannot see stays.
  await browser.execute(() => {
    const editor = document.querySelector('.vv-versions-open');
    editor.focus();
    document.execCommand('selectAll');
    document.execCommand('insertText', false, 'x');
  });
  assert.ok((await page(browser, 'editor')).text.includes('Este Mac'));
  await new Promise((resolve) => setTimeout(resolve, 2500));
  assert.ok(text(mac.space, PART).includes(MINE), 'the passage is still there');

  await press(browser, 'Decidirlo después');
  await gone(browser);
  await eventually(() => words(browser), (all) => !all.includes('Seguir con la del iPhone'), { message: 'put off' });
  await says(browser, 'Dos versiones por decidir');
  await click(browser, 'Dos versiones por decidir');
  await shown(browser);
});

test('E124 · what she wrote in that very passage is in her box, and taking the other leaves both', async (t) => {
  const { mac } = await asked(t);
  const { browser } = mac;
  const rows = await page(browser, 'editor');
  const at = rows.blocks.findIndex((block) => block.text === MINE + REST);
  await typeAtEnd(browser, at, ' Nora lo notó.');
  await eventually(() => text(mac.space, PART), (now) => now.includes('Nora lo notó.'), { message: 'saved' });
  await click(browser, 'Ver diferencias');
  await shown(browser);
  assert.equal((await boxes(browser))[0].text, `${MINE}${REST} Nora lo notó.`);
  await press(browser, 'Seguir con esta', 1);
  await says(browser, 'Están las dos, una detrás de otra');
  await eventually(() => text(mac.space, PART), (now) => now.includes(`${MINE}${REST} Nora lo notó.\n\n${THEIRS}${REST}`), { message: 'both' });
});

test('E125 · a part eliminated in the question says so, waits in «Borrados» with what she had changed, and «Deshacer» brings it back', async (t) => {
  const { copy, mac, phone } = await twoDevices(t);
  const { browser } = mac;
  await click(browser, path.basename(mac.space));
  await openWork(browser);
  unlinkSync(path.join(phone.space, PART));
  await send(phone, copy);
  change(mac.space, FIRST, MINE);
  await browser.execute(() => window.__TAURI_INTERNALS__.invoke('catch_up_cloud'));
  await says(browser, '¿Te quedas con');
  await click(browser, 'Eliminarla también aquí');
  await says(browser, 'Parte (II) eliminada');
  await eventually(() => words(browser), (all) => all.includes('Borrados'), { message: 'listed among what was deleted' });
  assert.ok(!existsSync(path.join(mac.space, PART)));
  const listed = async () => (await page(browser, 'rows')).some((row) => row.label.startsWith('Parte (II)'));
  await eventually(listed, (there) => !there, { message: 'out of the tree' });
  await eventually(() => page(browser, 'editor'), (editor) => !editor.text.includes('madera'), { message: 'and out of the editor' });
  await picture(browser, 'eliminated');
  await click(browser, 'Deshacer');
  await eventually(() => existsSync(path.join(mac.space, PART)) && text(mac.space, PART), (now) => String(now).includes(MINE), { message: 'back, as she had changed it' });
  await says(browser, '¿Te quedas con');
  await eventually(listed, Boolean, { message: 'in the tree again' });

  await click(browser, 'Eliminarla también aquí');
  await says(browser, 'Parte (II) eliminada');
  await eventually(() => browser.execute(() => {
    const head = document.querySelector('.deleted-head');
    const open = head?.getAttribute('aria-expanded') === 'true';
    if (!open) head?.click();
    return open;
  }), Boolean, { message: '«Borrados» is open' });
  await eventually(() => browser.execute(() => {
    const restore = document.querySelector('.deleted-restore:not([disabled])');
    restore?.click();
    return restore !== null;
  }), Boolean, { message: 'the row of the part' });
  await eventually(() => existsSync(path.join(mac.space, PART)) && text(mac.space, PART), (now) => String(now).includes(MINE), { message: 'recovered from «Borrados»' });
});

test('E125 · a part eliminated in the question gives its place to the one beside it, also when a notice of the change is heard before the answer', async (t) => {
  const { copy, mac, phone } = await twoDevices(t);
  const { browser } = mac;
  await click(browser, path.basename(mac.space));
  await openWork(browser);
  unlinkSync(path.join(phone.space, PART));
  await send(phone, copy);
  // The notice of what she changed and the answer to hers wait in the page: it hears the one once the file is gone, and before the other.
  await late(browser, 'outside-files', 60_000);
  change(mac.space, FIRST, MINE);
  await browser.execute(() => window.__TAURI_INTERNALS__.invoke('catch_up_cloud'));
  await says(browser, '¿Te quedas con');
  await eventually(() => untold(browser), Boolean, { message: 'the notice of her change, on its way' });
  await slow(browser, 'answer_cloud_question', 60_000);
  await click(browser, 'Eliminarla también aquí');
  await eventually(() => answersHeld(browser), (held) => held === 1, { message: 'answered, and not yet heard' });
  assert.ok(!existsSync(path.join(mac.space, PART)));
  await tellNow(browser);
  await waitForCard(browser);
  await answerNow(browser);
  await says(browser, 'Parte (II) eliminada');
  await eventually(async () => (await page(browser, 'rows')).some((row) => row.label.startsWith('Parte (II)')), (there) => !there, { message: 'out of the tree' });
  await eventually(() => page(browser, 'editor'), (editor) => editor.title === 'Parte (I)' && editor.text.includes('Iris dejó el farol'), { message: 'the part beside it in front' });
});

test('E125 · an answer given the moment the question is back waits for the part to open, and is not dropped', async (t) => {
  const { copy, mac, phone } = await twoDevices(t);
  const { browser } = mac;
  await click(browser, path.basename(mac.space));
  await openWork(browser);
  unlinkSync(path.join(phone.space, PART));
  await send(phone, copy);
  change(mac.space, FIRST, MINE);
  await browser.execute(() => window.__TAURI_INTERNALS__.invoke('catch_up_cloud'));
  await says(browser, '¿Te quedas con');
  await click(browser, 'Eliminarla también aquí');
  for (let again = 0; again < 3; again += 1) {
    await says(browser, 'Parte (II) eliminada');
    await eventually(() => existsSync(path.join(mac.space, PART)), (there) => !there, { message: `eliminated, ${again}` });
    await pressAsSoonAsDrawn(browser, 'Deshacer', 'Eliminarla también aquí');
  }
  await says(browser, 'Parte (II) eliminada');
  await eventually(() => existsSync(path.join(mac.space, PART)), (there) => !there, { message: 'eliminated in the end' });
  const rows = await page(browser, 'rows');
  assert.ok(!rows.some((row) => row.label.startsWith('Parte (II)')), 'out of the tree');
});
