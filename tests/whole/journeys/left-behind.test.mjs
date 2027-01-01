// What the app keeps of a work while it is open is let go with it: another work never shows it, and neither does the same one
// when its tree changes as it opens. Invented works only: Saltmarsh is a copy of Tidewater.
import assert from 'node:assert/strict';
import { cpSync, writeFileSync } from 'node:fs';
import path from 'node:path';
import { test } from 'node:test';
import { openTrayFromChat, put, trayCards, waitForCards } from '../support/agent-memory.mjs';
import { launchApp } from '../support/app.mjs';
import { makeChatSpace, sendChat } from '../support/chat.mjs';
import { fakeClaude, waitForText } from '../support/claude-review.mjs';
import { languageApp, languageSpace, openPart } from '../support/language.mjs';
import { panelControls, panelWords, pressInPanel, pressReview } from '../support/norm.mjs';
import { refuseNext } from '../support/refusals.mjs';
import { unfoldRootTypes } from '../support/roots.mjs';
import { bytes, removeSpace } from '../support/space.mjs';
import { waitForMarks } from '../support/spelling.mjs';
import { addPartToChapter5, closeWork, eventually, openBranch, openWork, page, typeAtEnd, waitForLibrary } from '../support/ui.mjs';
import { answersHeld, slow } from '../support/waits.mjs';

const THEO = 'roots/characters/theo.md';
const RHYTHM = {
  id: 'ritmo', kind: 'memory', target: 'work', operation: 'add', title: 'Ritmo de los cierres', label: 'work', text: 'Cierra con un gesto.',
  source: 'chat', by: 'ai:claude', fromArchive: false, created: '2026-12-09', base: null,
};

/** Tidewater and Saltmarsh, with the same root in the same place, and a connected fake Claude. */
async function inTwoWorks(run, review = 'ok') {
  const space = makeChatSpace();
  put(space, `tidewater/${THEO}`, '---\ntype: Character\ntitle: Theo\nstatus: draft\n---\n\nTheo cerró el cuaderno.\n');
  cpSync(path.join(space, 'tidewater'), path.join(space, 'saltmarsh'), { recursive: true });
  writeFileSync(path.join(space, 'saltmarsh/index.md'), bytes(space, 'tidewater/index.md').toString().replace('title: Tidewater', 'title: Saltmarsh'));
  put(space, 'tidewater/.vivarium/agent/tray.json', JSON.stringify({ version: 1, items: [RHYTHM] }));
  const claude = fakeClaude({ state: 'connected', review });
  let app;
  try {
    app = await launchApp(space, { env: claude.env });
    await waitForLibrary(app.browser);
    await run(app.browser, space, claude);
  } finally {
    await app?.close();
    claude.close();
    removeSpace(space);
  }
}

const chat = async (browser) => {
  await openBranch(browser, 'Parte (II)');
  await page(browser, 'click', 'Chat', 'panel');
};

test('left-behind-1 · the chat has its work though the tree changed while it was opening', () => inTwoWorks(async (browser) => {
  await slow(browser, 'serve_work', 3_000);
  await openWork(browser);
  assert.equal(await answersHeld(browser), 1, 'the work is on screen and not served yet');
  await addPartToChapter5(browser);
  await eventually(() => answersHeld(browser), (held) => held === 0, { message: 'the work served' });
  await chat(browser);
  await waitForText(browser, 'La IA sabe en qué rama estás', 'panel');
}));

test('left-behind-2 · what waits in «Por revisar» of a work is not shown in another, not even while its own is read', () => inTwoWorks(async (browser) => {
  await openWork(browser);
  await chat(browser);
  await openTrayFromChat(browser);
  assert.deepEqual((await waitForCards(browser, 1))[0].blocks, [RHYTHM.text]);
  // From before she leaves: the tray of the space alone, which the library reads, would empty it otherwise.
  await slow(browser, 'tray', 15_000);
  await closeWork(browser);
  await openWork(browser, 'Saltmarsh');
  await chat(browser);
  await openTrayFromChat(browser);
  assert.ok(await answersHeld(browser) > 0, 'the tray of Saltmarsh is not read yet');
  assert.deepEqual(await trayCards(browser), []);
}));

test('left-behind-3 · «Siempre» said of a root in one work is not said of the root at the same place in another', () => inTwoWorks(async (browser, space) => {
  const contexts = async () => {
    await page(browser, 'click', 'Raíces', 'navigator');
    await unfoldRootTypes(browser);
    await eventually(() => browser.execute(() => {
      const row = [...document.querySelectorAll('.root-row')].find((item) => item.querySelector('.root-row-name').textContent.trim() === 'Theo');
      row?.dispatchEvent(new MouseEvent('contextmenu', { bubbles: true, cancelable: true }));
      return Boolean(row);
    }), Boolean, { message: 'the row of Theo' });
    return eventually(() => browser.execute(() => [...document.querySelectorAll('.root-context [role="menuitemradio"]')]
      .filter((item) => item.getAttribute('aria-checked') === 'true').map((item) => item.textContent.trim())), (items) => items.length === 1, { message: 'the way it goes' });
  };
  const escape = () => browser.execute(() => document.querySelector('.root-context').dispatchEvent(new KeyboardEvent('keydown', { key: 'Escape', bubbles: true })));
  await openWork(browser);
  assert.match((await contexts())[0], /^Cuando se menciona/);
  await browser.execute(() => [...document.querySelectorAll('.root-context [role="menuitemradio"]')].find((item) => item.textContent.startsWith('Siempre')).click());
  await eventually(() => bytes(space, `tidewater/${THEO}`).toString(), (text) => /always/.test(text), { message: '«Siempre» written' });
  await closeWork(browser);
  await openWork(browser, 'Saltmarsh');
  assert.match((await contexts())[0], /^Cuando se menciona/, 'nobody said anything of the Theo of Saltmarsh');
  await escape();
  await closeWork(browser, 'Saltmarsh');
  await openWork(browser);
  assert.match((await contexts())[0], /^Siempre/, 'what she said of the Theo of Tidewater is remembered');
}));

test('left-behind-4 · «Propuesta aplicada en …» does not pass to another work, where it could not be taken back', () => inTwoWorks(async (browser, space, claude) => {
  const notice = () => browser.execute(() => document.querySelector('vv-notices ki-toast')?.textContent.replace(/\s+/g, ' ').trim() ?? '');
  await openWork(browser);
  await chat(browser);
  await sendChat(browser, '¿Cómo podría Theo descubrir el plan?');
  claude.finish();
  await eventually(() => browser.execute(() => {
    const accept = [...document.querySelectorAll('vv-chat-proposal')[1]?.querySelectorAll('ki-button') ?? []].find((button) => button.textContent.trim() === 'Aceptar');
    accept?.shadowRoot.querySelector('button').click();
    return Boolean(accept);
  }), Boolean, { message: 'the second card of the answer' });
  await eventually(notice, (text) => text.startsWith('Propuesta aplicada en'), { message: 'the notice in Tidewater' });
  await closeWork(browser);
  await openWork(browser, 'Saltmarsh');
  assert.equal(await notice(), '');
}, 'chat-documents'));

test('left-behind-5 · a correction the checker could not give is asked for again at the next reading', async (t) => {
  const space = languageSpace(t, 'con una tristesa que no era suya.\n');
  const { browser } = await languageApp(t, space);
  const oneByOne = async () => (await panelControls(browser)).some((control) => control.text === 'Uno a uno');
  const inPanel = (words) => eventually(() => panelWords(browser), (shown) => shown.some((text) => text.includes(words)), { message: `«${words}» in the panel` });
  await openPart(browser, 'tristesa');
  await waitForMarks(browser, ['tristesa']);
  await refuseNext(browser, 'spelling_suggestions');
  await pressReview(browser);
  await inPanel('Ortografía');
  assert.equal(await oneByOne(), false, 'with no correction there is nothing to go through');
  await typeAtEnd(browser, 0, ' Me quedo.');
  await eventually(oneByOne, Boolean, { message: 'the misspelling, once the checker answers' });
  await pressInPanel(browser, 'Uno a uno');
  await inPanel('tristeza');
});
