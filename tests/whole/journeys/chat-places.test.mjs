// What an answer points at: a quote of hers opens the part at its sentence, words the work does not hold are marked,
// a link to an id opens it, and her screen moves by itself only for a question that asked for it, and only then.
import assert from 'node:assert/strict';
import { mkdirSync, readdirSync, readFileSync, writeFileSync } from 'node:fs';
import path from 'node:path';
import { test } from 'node:test';
import { launchApp } from '../support/app.mjs';
import { fakeClaude, waitForText } from '../support/claude-review.mjs';
import { openComments } from '../support/review-comments.mjs';
import { removeSpace } from '../support/space.mjs';
import { makeChatSpace, sendChat } from '../support/chat.mjs';
import { eventually, page, type, typeAtEnd } from '../support/ui.mjs';

const PART_1 = 'branches/ep3-harvest-festival/ch-05-iris/part-1.md';
const PART_2 = 'branches/ep3-harvest-festival/ch-05-iris/part-2.md';
const NORA = 'roots/characters/nora-vance.md';
const ID = '00000000-0000-4000-8000-000000000001';
const SENTENCE = 'con las manos hundidas en el chaquetón';
const PUBLISHED = 'Iris dejó el farol junto a la verja';
const INVENTED = 'Nora juró que nunca volvería al faro';
const CHANGED = 'Iris cerró la verja de un golpe';
const DELETED = 'branches/ep3-harvest-festival/ch-05-iris/part-9.md';

const branch = (id, label, quote) => ({ kind: 'branch', id, label, quote });

/** A finished conversation on disk, whose question asked to be taken somewhere: reading it must move nothing. */
const CONVERSATION = {
  version: 1,
  id: ID,
  title: 'La llave de Nora',
  updatedAt: '2026-12-12T10:00:00Z',
  turns: [{
    id: 'turn-1',
    branch: { id: PART_2, label: 'Parte (II)' },
    quote: null,
    question: 'Llévame a donde Iris camina delante',
    model: null,
    reading: ['Parte (II)', 'Nora Vance'],
    answer: `Iris camina delante «${SENTENCE}», y antes «${PUBLISHED}». [Nora](${NORA}) no dice «${INVENTED}» en ningún sitio. Tienes [más](https://example.com/fuera).`,
    stage: 'done',
    resetAt: null,
    proposals: [],
    branchProposals: [],
    selection: null,
    citations: [
      { quote: SENTENCE, place: branch(PART_2, 'Parte (II)', SENTENCE) },
      { quote: PUBLISHED, place: branch(PART_1, 'Parte (I)', PUBLISHED) },
      { quote: INVENTED, place: null },
      { quote: CHANGED, place: branch(PART_2, 'Parte (II)', CHANGED) },
      { quote: 'La marea subió', place: branch(DELETED, 'Parte (IX)', 'La marea subió') },
    ],
    opens: branch(PART_1, 'Parte (I)', PUBLISHED),
  }],
};

async function withChat(review, run, { seeded = false, env = {} } = {}) {
  const space = makeChatSpace();
  if (seeded) {
    const folder = path.join(space, 'tidewater/.vivarium/conversations');
    mkdirSync(folder, { recursive: true });
    writeFileSync(path.join(folder, `${ID}.json`), JSON.stringify(CONVERSATION));
  }
  const fake = fakeClaude({ review });
  let app;
  try {
    app = await launchApp(space, { env: { ...fake.env, ...env } });
    await openComments(app.browser);
    await page(app.browser, 'click', 'Chat', 'panel');
    await run(app.browser, space, fake);
  } catch (error) {
    if (fake.saw('error')) throw new Error(fake.read('error'), { cause: error });
    throw error;
  } finally {
    await app?.close();
    fake.close();
    removeSpace(space);
  }
}

const screen = (browser) => browser.execute(() => ({
  url: location.href,
  part: document.querySelector('vv-title-trail, vv-title-bar')?.textContent ?? '',
  root: Boolean(document.querySelector('vv-root-pane')),
  selected: String(getSelection()),
  chat: Boolean(document.querySelector('vv-chat')?.getClientRects().length),
}));

/** Presses a link of the answer, wherever Kimen draws it, by its words. */
const press = (browser, words) => browser.execute((wanted) => {
  const roots = [document.querySelector('vv-chat .conversation')];
  while (roots.length) {
    const root = roots.pop();
    for (const element of root.querySelectorAll('*')) {
      if (element.shadowRoot) roots.push(element.shadowRoot);
      if (element.localName === 'a' && (element.textContent.includes(wanted) || element.getRootNode().host?.textContent.includes(wanted))) {
        element.click();
        return true;
      }
    }
  }
  return false;
}, words);

const pressed = (browser, words) => eventually(() => press(browser, words), Boolean, { message: `the link ${words}` });
const shows = (browser, label, ready) => eventually(() => screen(browser), ready, { message: label });

test('places · an old conversation moves nothing, marks the invented words and opens each quote at its sentence', async () => {
  await withChat('chat-reply', async (browser) => {
    await waitForText(browser, 'Vivarium no encuentra estas palabras en la obra:', 'panel');
    await waitForText(browser, `«${INVENTED}»`, 'panel');
    await waitForText(browser, 'Ir a Parte (I)', 'panel');
    const start = await shows(browser, 'the part she was in', (now) => now.part.includes('Parte (II)'));
    assert.equal(start.selected, '');

    await pressed(browser, 'La marea subió');
    await waitForText(browser, '«Parte (IX)» ya no está en la obra.', 'panel');
    await pressed(browser, CHANGED);
    await waitForText(browser, 'Esas palabras ya no están en «Parte (II)».', 'panel');
    assert.equal((await screen(browser)).selected, '');

    await pressed(browser, SENTENCE);
    await shows(browser, 'her sentence selected', (now) => now.selected === SENTENCE);

    await pressed(browser, PUBLISHED);
    await shows(browser, 'the published part at its sentence', (now) => now.part.includes('Parte (I)') && now.selected === PUBLISHED && now.chat);

    await pressed(browser, 'Nora');
    await shows(browser, 'the root a link names, with the chat beside it', (now) => now.root && now.chat);

    await pressed(browser, 'más');
    assert.equal((await screen(browser)).url, start.url, 'a link that names nothing of the work leaves the window where it is');
  }, { seeded: true });
});

test('places · she is taken there only when her question asked for it', async () => {
  await withChat('chat-open', async (browser, space) => {
    await sendChat(browser, '¿Qué sabe Nora de la llave?');
    await waitForText(browser, 'Ir a Nora Vance', 'panel');
    assert.equal((await screen(browser)).root, false, 'she did not ask: the place is only offered');

    await sendChat(browser, 'Ábreme la raíz de Nora');
    await shows(browser, 'the root, asked for', (now) => now.root && now.chat);

    const folder = path.join(space, 'tidewater/.vivarium/conversations');
    const [first] = JSON.parse(readFileSync(path.join(folder, readdirSync(folder)[0]), 'utf8')).turns;
    assert.equal(first.opens.id, NORA);
  });
});

/** What is marked in the text without being selected, and whether the text would take her next key. */
const mark = (browser) => browser.execute(() => ({
  words: [...document.querySelectorAll('vv-editor-pane .vv-select')].map((element) => element.textContent).join(''),
  typing: Boolean(document.querySelector('vv-editor-pane .ProseMirror')?.contains(document.activeElement)),
}));

test('places · the sentence she asked for is marked and never left selected for her next key', async () => {
  await withChat('chat-open-quote', async (browser, _space, fake) => {
    await sendChat(browser, 'Llévame a donde Iris dejó el farol');
    fake.write('finish', '');
    await shows(browser, 'the published part, asked for', (now) => now.part.includes('Parte (I)') && now.chat);
    const marked = await eventually(() => mark(browser), ({ words }) => words !== '', { message: 'the sentence marked' });
    assert.deepEqual(marked, { words: PUBLISHED, typing: false });
    assert.equal((await screen(browser)).selected, '');
  });
});

test('places · if she goes on writing while it answers, her screen stays and the place is offered', async () => {
  await withChat('chat-open-quote', async (browser, _space, fake) => {
    await sendChat(browser, 'Llévame a donde Iris dejó el farol');
    await typeAtEnd(browser, 1, ' Nora sigue aquí.');
    fake.write('finish', '');
    await waitForText(browser, 'Ir a Parte (I)', 'panel');
    const now = await screen(browser);
    assert.ok(now.part.includes('Parte (II)'), now.part);
    await type(browser, ' Y no se mueve.');
    await eventually(() => page(browser, 'editor'), ({ text }) => text?.includes('Nora sigue aquí. Y no se mueve.'), { message: 'her words, one after the other' });
  });
});

test('screen · what she has in front of her goes with the question', async () => {
  await withChat('chat-reply', async (browser, _space, fake) => {
    assert.ok(await page(browser, 'selectBetween', 'gasóleo', 0, 'gasóleo', 'gasóleo'.length));
    await sendChat(browser, '¿Qué te parece?');
    await waitForText(browser, 'La campana marca la salida.', 'panel');
    const message = fake.read('chat-message');
    assert.match(message, /- On her screen: editor, with branches\/ep3-harvest-festival\/ch-05-iris\/part-2\.md open/);
    assert.match(message, /- She has selected: «gasóleo»/);
    assert.match(message, /- She is looking near: «El muelle olía a sal/);
  });
});
