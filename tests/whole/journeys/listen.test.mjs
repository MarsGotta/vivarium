// gdd:listen-1, listen-2, listen-3, listen-4, listen-5
import assert from 'node:assert/strict';
import { mkdirSync, writeFileSync } from 'node:fs';
import path from 'node:path';
import { test } from 'node:test';
import { assertSameBytes, insertAfterText } from '../support/bytes.mjs';
import {
  FIRST, LAST, PLAYER, SECOND, SETTINGS, highlight, listenApp, makeListenSpace,
  openListenPart, shortcut, speechTrace, startListening, waitForHighlight, waitForSpeech,
} from '../support/listen.mjs';
import { watchListenNetwork, watchListenWrites } from '../support/listen-network.mjs';
import { PART_2 } from '../support/paths.mjs';
import { reviewComment, seedComments } from '../support/review-comments.mjs';
import { bytes, removeSpace, snapshot, snapshotDiff, splitBranch } from '../support/space.mjs';
import { eventually, page } from '../support/ui.mjs';

async function inPart(t, options, { body, first = FIRST, comment } = {}) {
  const space = makeListenSpace(body);
  t.after(() => removeSpace(space));
  if (comment) seedComments(space, [reviewComment(splitBranch(bytes(space, PART_2)).body, comment)]);
  const app = await listenApp(space, options);
  t.after(() => app.close());
  await openListenPart(app.browser, first);
  return { ...app, space };
}

async function stop(browser) {
  await page(browser, 'click', 'Dejar de escuchar', 'editor');
  await eventually(() => browser.execute((selector) => Boolean(document.querySelector(selector)), PLAYER), (visible) => !visible);
}

test('listen-1 · the headphones and the shortcut start a controllable reading', async (t) => {
  const app = await inPart(t);
  const { browser } = app;
  await startListening(browser);
  await waitForHighlight(browser, FIRST);
  await waitForSpeech(app, ({ phase }) => phase === 'started');
  assert.deepEqual(speechTrace(app).map(({ text, voice, speed }) => ({ text, voice, speed })),
    [{ text: FIRST, voice: 'test.monica', speed: 1 }]);
  await page(browser, 'click', 'Pausar', 'editor');
  await eventually(() => page(browser, 'find', 'Reanudar', 'editor'), (hits) => hits.length > 0);
  assert.equal(await highlight(browser), FIRST);
  await page(browser, 'click', 'Frase siguiente', 'editor');
  await waitForHighlight(browser, SECOND);
  await page(browser, 'click', 'Frase anterior', 'editor');
  await waitForHighlight(browser, FIRST);
  await page(browser, 'click', 'Reanudar', 'editor');
  await waitForHighlight(browser, SECOND);
  await stop(browser);
  assert.equal(await highlight(browser), '');
  await shortcut(browser);
  await waitForHighlight(browser, FIRST);
});

test('listen-1 · macOS resumes the same paused utterance', async (t) => {
  // Keep the first utterance active across a slow WebDriver round trip in the parallel gate.
  const clause = 'las olas rompen contra los pilotes mientras Nora busca las cartas perdidas en la arena';
  const first = `La marea sube, ${Array(11).fill(clause).join(', ')} y vuelve el silencio.`;
  const second = 'Iris espera.';
  const app = await inPart(t, { env: { VIVARIUM_DEBUG_LISTEN: 'muted' } }, { body: `${first} ${second}\n`, first });
  const { browser } = app;
  await startListening(browser);
  const utterance = await waitForSpeech(app, ({ phase }) => phase === 'started');
  assert.equal(utterance.text, first);
  assert.match(utterance.voice, /^com\.apple\./);
  assert.equal(utterance.speed, 1);
  // The start callback can precede playback. Let the voice cross several word boundaries.
  const phases = () => speechTrace(app).filter(({ id }) => id === utterance.id).map(({ phase }) => phase);
  await eventually(() => phases().filter((phase) => phase === 'speaking').length,
    (count) => count >= 4, { interval: 25, message: 'the first utterance speaking' });
  // What the trace says from the click on, however many word boundaries it gets through before this process looks.
  const seenBefore = phases().length;
  await page(browser, 'click', 'Pausar', 'editor');
  // macOS sometimes pauses without calling the delegate back: the synthesizer accepting the pause counts too.
  await eventually(() => phases().slice(seenBefore), (after) => after.includes('paused') || after.includes('pause-accepted'),
    { interval: 25, message: 'macOS pausing the first utterance' });
  // The player is the one that says it is paused, whichever way macOS answered.
  await eventually(() => page(browser, 'find', 'Reanudar', 'editor'), (hits) => hits.length > 0, { message: 'the player offering to resume' });
  const pausedAt = phases().length;
  await page(browser, 'click', 'Reanudar', 'editor');
  await eventually(() => phases().slice(pausedAt), (after) => after.includes('resumed') || after.includes('resume-accepted'),
    { interval: 25, message: 'macOS resuming the same utterance' });
  await waitForSpeech(app, ({ phase, text }) => phase === 'started' && text === second,
    { timeout: 120_000, message: 'the next utterance after natural playback' });
  assert.deepEqual(speechTrace(app).filter(({ phase }) => phase === 'started').map(({ text }) => text), [first, second]);
});

test('listen-edges · the system voice speaks the next sentence with the voice and the speed the author chose', async (t) => {
  const first = 'La marea sube despacio.';
  const second = 'Iris espera.';
  const app = await inPart(t, { env: { VIVARIUM_DEBUG_LISTEN: 'muted' } }, { body: `${first} ${second}\n`, first });
  const { browser, space } = app;
  await startListening(browser);
  const opening = await waitForSpeech(app, ({ phase }) => phase === 'started');
  assert.equal(opening.text, first);
  await page(browser, 'click', 'Pausar', 'editor');
  // The voice the author picks: another one when the system has more than one in Spanish, the same otherwise.
  const other = await browser.execute((current) => {
    const items = [...document.querySelectorAll('ki-menu[anchor="listen-voice"] ki-menu-item[type="radio"]')];
    const choice = items.find((item) => item.value !== current) ?? items[0];
    return choice ? { id: choice.value, name: choice.textContent.trim() } : null;
  }, opening.voice);
  assert.ok(other, 'the player lists the voices of the system');
  await page(browser, 'click', await browser.execute(() => document.querySelector('#listen-voice').textContent.trim()), 'editor');
  await page(browser, 'click', other.name, 'editor');
  await eventually(() => page(browser, 'find', other.name, 'editor'), (hits) => hits.length > 0);
  await eventually(() => browser.execute(() => !document.querySelector('#listen-speed').hasAttribute('disabled')), Boolean);
  await page(browser, 'click', '1×', 'editor');
  await page(browser, 'click', '0,9×', 'editor');
  const saved = await eventually(() => JSON.parse(bytes(space, SETTINGS)), (value) => value.listen?.speed === 0.9 && value.listen?.voice === other.id);
  assert.deepEqual(saved.listen, { voice: other.id, speed: 0.9 });
  await page(browser, 'click', 'Frase siguiente', 'editor');
  await page(browser, 'click', 'Reanudar', 'editor');
  const next = await waitForSpeech(app, ({ phase, text }) => phase === 'started' && text === second);
  assert.equal(next.voice, other.id, 'the next sentence is spoken with the voice that was chosen');
  // The system synthesizer holds the rate in single precision: 0.9 comes back as 0.89999….
  assert.ok(Math.abs(next.speed - 0.9) < 0.001, `the next sentence is spoken at ${next.speed}, not at the speed that was chosen`);
});

test('listen-1 · using the shortcut preserves an unfinished personal comment', async (t) => {
  const { browser } = await inPart(t);
  await page(browser, 'selectBetween', FIRST, 0, FIRST, 8);
  await eventually(() => page(browser, 'find', 'Comentar', 'editor'), (hits) => hits.length > 0);
  await page(browser, 'click', 'Comentar', 'editor');
  const note = 'Revisar el ritmo mañana.';
  assert.equal(await browser.execute((draft) => {
    const textarea = document.querySelector('textarea[aria-label="Comentario tuyo"]');
    textarea.focus();
    window.originalDraftField = textarea;
    return document.execCommand('insertText', false, draft);
  }, note), true);
  await shortcut(browser, 'textarea[aria-label="Comentario tuyo"]');
  await waitForHighlight(browser, FIRST);
  await stop(browser);
  assert.deepEqual(await browser.execute(() => {
    const textarea = document.querySelector('textarea[aria-label="Comentario tuyo"]');
    return { sameField: textarea === window.originalDraftField, text: textarea?.value };
  }), { sameField: true, text: note });
});

test('listen-2 · a live edit saves and is read in its new sentence', async (t) => {
  const { browser, space } = await inPart(t);
  const original = bytes(space, PART_2);
  await startListening(browser);
  await waitForHighlight(browser, FIRST);
  // The highlight splits the paragraph's DOM text, so place the caret at the end of the
  // marked sentence itself before typing the next one.
  assert.equal(await browser.execute(() => {
    const current = document.querySelector('.vv-reading');
    current.closest('[contenteditable]').focus();
    const caret = document.createRange();
    caret.selectNodeContents(current);
    caret.collapse(false);
    getSelection().removeAllRanges();
    getSelection().addRange(caret);
    return document.execCommand('insertText', false, ' Ahora cambia la marea.');
  }), true);
  assert.ok((await page(browser, 'editor')).blocks[0].text.includes(`${FIRST} Ahora cambia la marea. ${SECOND}`));
  assert.equal(await highlight(browser), FIRST, 'typing did not restart playback');
  await waitForHighlight(browser, 'Ahora cambia la marea.');
  const expected = insertAfterText(original, FIRST, ' Ahora cambia la marea.');
  await eventually(() => bytes(space, PART_2), (saved) => saved.equals(expected), { message: 'the normal autosave' });
  assertSameBytes(bytes(space, PART_2), expected, 'only the typed sentence was added');
  await browser.execute((sentence) => {
    const paragraph = [...document.querySelectorAll('.vv-prose > p')].find((node) => node.textContent.includes(sentence));
    const text = [...paragraph.childNodes].find((node) => node.nodeType === Node.TEXT_NODE && node.textContent.includes(sentence));
    const range = document.createRange();
    range.setStart(text, text.textContent.indexOf(sentence) + 2);
    range.setEnd(text, text.textContent.indexOf(sentence) + 3);
    const { x, y } = range.getBoundingClientRect();
    paragraph.dispatchEvent(new MouseEvent('click', { bubbles: true, clientX: x, clientY: y }));
  }, LAST);
  await waitForHighlight(browser, LAST);
});

test('listen-2 · a replacement is not highlighted until the synthesizer reads it', async (t) => {
  const first = 'Nora espera.';
  const replacement = 'Nora mira la marea.';
  const app = await inPart(t, {}, { body: `${first} Iris llega.\n`, first });
  const { browser } = app;
  await startListening(browser);
  await waitForHighlight(browser, first);
  await page(browser, 'click', 'Pausar', 'editor');
  await page(browser, 'selectBetween', first, 0, first, first.length);
  assert.equal(await browser.execute(() => document.execCommand('delete')), true);
  await eventually(() => page(browser, 'editor'), (editor) => !editor.blocks[0].text.includes(first));
  assert.equal(await browser.execute((text) => document.execCommand('insertText', false, text), replacement), true);
  assert.equal(await highlight(browser), '');
  assert.deepEqual(speechTrace(app).map(({ text }) => text), [first]);
  await page(browser, 'click', 'Reanudar', 'editor');
  await waitForHighlight(browser, replacement);
  await waitForSpeech(app, ({ text }) => text === replacement);
});

test('listen-2 · deleting the boundary rereads the joined sentence', async (t) => {
  const first = 'Nora espera.';
  const joined = 'Nora espera Iris llega.';
  const app = await inPart(t, {}, { body: `${first} Iris llega. La puerta cae.\n`, first });
  const { browser } = app;
  await startListening(browser);
  await waitForHighlight(browser, first);
  await page(browser, 'selectBetween', first, first.length - 1, first, first.length);
  assert.equal(await browser.execute(() => document.execCommand('delete')), true);
  await waitForHighlight(browser, joined);
  await waitForSpeech(app, ({ text }) => text === joined);
  assert.deepEqual(speechTrace(app).slice(0, 2).map(({ text }) => text), [first, joined]);
});

test('listen-2 · clicking a comment mark jumps to its sentence', async (t) => {
  const app = await inPart(t, {}, { comment: 'manos hundidas' });
  const { browser } = app;
  await startListening(browser);
  await waitForHighlight(browser, FIRST);
  await page(browser, 'click', 'Pausar', 'editor');
  assert.equal(await browser.execute(() => {
    const mark = document.querySelector('.vv-leaf');
    const { left, top, width, height } = mark.getBoundingClientRect();
    return mark.dispatchEvent(new MouseEvent('click', {
      bubbles: true, clientX: left + width / 2, clientY: top + height / 2,
    }));
  }), true);
  await waitForHighlight(browser, SECOND);
  await page(browser, 'click', 'Reanudar', 'editor');
  await waitForSpeech(app, ({ text }) => text === SECOND);
});

test('listen-2 · appending while paused updates progress and enables Next', async (t) => {
  const first = 'Nora espera.';
  const second = 'Iris llega.';
  const { browser } = await inPart(t, {}, { body: `${first}\n`, first });
  await startListening(browser);
  await waitForHighlight(browser, first);
  await page(browser, 'click', 'Pausar', 'editor');
  await page(browser, 'selectBetween', first, first.length, first, first.length);
  assert.equal(await browser.execute((text) => document.execCommand('insertText', false, text), ` ${second}`), true);
  await eventually(() => page(browser, 'shownText', 'editor'), (text) => text.includes('En pausa · frase 1 de 2'));
  await page(browser, 'click', 'Frase siguiente', 'editor');
  await waitForHighlight(browser, second);
});

test('listen-1 · the unfocused editor keeps the playing sentence clear of the player', async (t) => {
  const first = 'Nora espera.';
  const sentences = Array.from({ length: 50 }, (_, index) => `Iris cruza el muelle ${index + 1}.`);
  const { browser } = await inPart(t, {}, { body: [first, ...sentences].join('\n\n') + '\n', first });
  await startListening(browser);
  await waitForHighlight(browser, first);
  await page(browser, 'click', 'Pausar', 'editor');
  const [previous, next] = await browser.execute((selector) => {
    const player = document.querySelector(selector);
    const paragraphs = [...document.querySelectorAll('.vv-prose > p')];
    const index = paragraphs.findIndex((node) => node.getBoundingClientRect().bottom > player.getBoundingClientRect().top);
    const target = paragraphs[index - 1];
    const range = document.createRange();
    range.setStart(target.firstChild, 2);
    range.setEnd(target.firstChild, 3);
    const { x, y } = range.getBoundingClientRect();
    target.dispatchEvent(new MouseEvent('click', { bubbles: true, clientX: x, clientY: y }));
    return [target.textContent, paragraphs[index].textContent];
  }, PLAYER);
  await waitForHighlight(browser, previous);
  await page(browser, 'click', 'Frase siguiente', 'editor');
  await waitForHighlight(browser, next);
  assert.equal(await browser.execute((selector) => {
    const player = document.querySelector(selector).getBoundingClientRect();
    return document.querySelector('.vv-reading').getBoundingClientRect().bottom <= player.top;
  }, PLAYER), true);
});

test('listen-3 · the selection action only reads the selected fragment', async (t) => {
  const app = await inPart(t);
  const { browser } = app;
  const selected = 'olía a sal';
  await page(browser, 'selectBetween', FIRST, FIRST.indexOf(selected), FIRST, FIRST.indexOf(selected) + selected.length);
  await eventually(() => page(browser, 'find', 'Escuchar', 'editor'), (hits) => hits.length > 0);
  await page(browser, 'click', 'Escuchar', 'editor');
  await waitForHighlight(browser, selected);
  await eventually(() => browser.execute((selector) => Boolean(document.querySelector(selector)), PLAYER), (visible) => !visible);
  assert.equal(await highlight(browser), '');
  assert.deepEqual(speechTrace(app).map(({ text }) => text), [selected]);
});

test('listen-edges · starting on a selection far down the part leaves the selection where it is on screen', async (t) => {
  const paragraphs = Array.from({ length: 40 }, (_, index) => `Párrafo ${index + 1}. Iris cuenta las barcas del puerto una por una y no se equivoca.`);
  const target = paragraphs[24];
  const app = await inPart(t, {}, { body: `${paragraphs.join('\n\n')}\n`, first: paragraphs[0] });
  const { browser } = app;
  const top = () => browser.execute((text) => {
    const block = [...document.querySelectorAll('.vv-prose > p')].find((node) => node.textContent.includes(text));
    return Math.round(block.getBoundingClientRect().top);
  }, 'Párrafo 25.');
  await browser.execute(() => {
    const block = [...document.querySelectorAll('.vv-prose > p')].find((node) => node.textContent.includes('Párrafo 25.'));
    const pane = document.querySelector('main.pane');
    pane.scrollTo({ top: pane.scrollTop + block.getBoundingClientRect().top - pane.getBoundingClientRect().top - 300, behavior: 'instant' });
  });
  // Select as the mouse does: the editor is focused without scrolling it, then the words are marked.
  await browser.execute((text) => {
    const editor = document.querySelector('.vv-prose[contenteditable]');
    const block = [...editor.children].find((node) => node.textContent.includes(text));
    const node = [...block.childNodes].find((child) => child.nodeType === Node.TEXT_NODE && child.data.includes(text));
    editor.focus({ preventScroll: true });
    const range = document.createRange();
    range.setStart(node, node.data.indexOf(text) + 12);
    range.setEnd(node, node.data.indexOf(text) + 30);
    getSelection().removeAllRanges();
    getSelection().addRange(range);
    document.dispatchEvent(new Event('selectionchange'));
  }, target);
  await eventually(() => page(browser, 'find', 'Escuchar', 'editor'), (hits) => hits.length > 0);
  const before = await top();
  // Pressed as a click that scrolls nothing: the helper that presses buttons centres them first.
  await browser.execute(() => {
    const bar = document.querySelector('vv-selection-bar');
    const button = [...bar.querySelectorAll('ki-button')].find((item) => item.textContent.trim() === 'Escuchar');
    button.click();
  });
  await new Promise((r) => setTimeout(r, 300));
  const after = await top();
  await waitForHighlight(browser, target.slice(12, 30));
  assert.ok(Math.abs(after - before) <= 2, `the selected paragraph moved from ${before} to ${after} when the reading started`);
});

test('listen-7 · when the reading is stopped far down a long part, the text stays where the reading was', async (t) => {
  const paragraphs = Array.from({ length: 60 }, (_, index) => `Párrafo ${index + 1}. Iris cuenta las barcas del puerto una por una y no se equivoca.`);
  const { browser } = await inPart(t, {}, { body: `${paragraphs.join('\n\n')}\n`, first: paragraphs[0] });
  await startListening(browser);
  await waitForHighlight(browser, 'Párrafo 1.');
  await page(browser, 'click', 'Pausar', 'editor');
  // The player's own box scrolls while the text is read: take the reading far down it, and read from there.
  await browser.execute(() => {
    const box = document.querySelector('.listen-scroll');
    const block = [...document.querySelectorAll('.vv-prose > p')].find((node) => node.textContent.startsWith('Párrafo 40.'));
    box.scrollTop += block.getBoundingClientRect().top - box.getBoundingClientRect().top - 200;
  });
  await new Promise((resolve) => setTimeout(resolve, 300));
  await browser.execute(() => {
    const block = [...document.querySelectorAll('.vv-prose > p')].find((node) => node.textContent.startsWith('Párrafo 40.'));
    const range = document.createRange();
    range.setStart(block.firstChild, 2);
    range.setEnd(block.firstChild, 3);
    const { x, y } = range.getBoundingClientRect();
    block.dispatchEvent(new MouseEvent('click', { bubbles: true, clientX: x, clientY: y }));
  });
  await waitForHighlight(browser, 'Párrafo 40.');
  await stop(browser);
  await new Promise((resolve) => setTimeout(resolve, 400));
  const place = await browser.execute(() => {
    const pane = document.querySelector('main.pane');
    const block = [...document.querySelectorAll('.vv-prose > p')].find((node) => node.textContent.startsWith('Párrafo 40.'));
    const view = pane.getBoundingClientRect();
    const box = block.getBoundingClientRect();
    return { top: Math.round(box.top - view.top), bottom: Math.round(box.bottom - view.top), height: Math.round(view.height), scrolled: pane.scrollTop };
  });
  assert.ok(place.scrolled > 0, `the pane did not go back to the top: ${JSON.stringify(place)}`);
  assert.ok(place.bottom > 0 && place.top < place.height, `the paragraph read last is in view: ${JSON.stringify(place)}`);
});

test('listen-4 · voice and speed survive reopening the space and preserve other settings', async (t) => {
  const space = makeListenSpace();
  t.after(() => removeSpace(space));
  mkdirSync(path.join(space, '.vivarium'), { recursive: true });
  const unrelated = { futureSetting: { value: 'keep' } };
  writeFileSync(path.join(space, SETTINGS), JSON.stringify(unrelated));
  const app = await listenApp(space);
  try {
    const { browser } = app;
    await openListenPart(browser);
    await startListening(browser);
    await waitForHighlight(browser, FIRST);
    await page(browser, 'click', 'Pausar', 'editor');
    await page(browser, 'click', 'Mónica', 'editor');
    await page(browser, 'click', 'Jorge', 'editor');
    await eventually(() => page(browser, 'find', 'Jorge', 'editor'), (hits) => hits.length > 0);
    await page(browser, 'click', '1×', 'editor');
    await page(browser, 'click', '0,9×', 'editor');
    await eventually(() => JSON.parse(bytes(space, SETTINGS)), (value) => value.listen?.speed === 0.9);
    const saved = JSON.parse(bytes(space, SETTINGS));
    assert.deepEqual(saved.futureSetting, unrelated.futureSetting);
    assert.deepEqual(saved.listen, { voice: 'test.jorge', speed: 0.9 });
  } finally {
    await app.close();
  }
  const reopened = await listenApp(space);
  t.after(() => reopened.close());
  await openListenPart(reopened.browser);
  await startListening(reopened.browser);
  await waitForHighlight(reopened.browser, FIRST);
  const spoken = await waitForSpeech(reopened, ({ phase }) => phase === 'started');
  assert.deepEqual({ text: spoken.text, voice: spoken.voice, speed: spoken.speed }, { text: FIRST, voice: 'test.jorge', speed: 0.9 });
  assert.equal((await page(reopened.browser, 'find', 'Jorge', 'editor')).length, 1);
  assert.equal((await page(reopened.browser, 'find', '0,9×', 'editor')).length, 1);
});

test('listen-5 · complete playback leaves every file byte-identical and makes no outgoing request', async (t) => {
  const first = 'Hola, mundo.';
  const last = 'Ahora sube la marea.';
  const network = watchListenNetwork(t);
  // Use a space without versioning so background git reads do not share the playback window.
  const space = makeListenSpace(`${first} ${last}\n`, { gitRepo: false });
  const app = await listenApp(space, { sandbox: network.sandbox, env: { ...network.env, VIVARIUM_DEBUG_LISTEN: 'muted' } });
  try {
    const { browser } = app;
    await openListenPart(browser, first);
    await network.start(browser);
    const before = snapshot(space, { skipGit: false });
    const noWrites = watchListenWrites(t, space, ['', ...Object.keys(before)]);
    await startListening(browser);
    await waitForHighlight(browser, first);
    await waitForHighlight(browser, last);
    await eventually(() => browser.execute((selector) => Boolean(document.querySelector(selector)), PLAYER), (visible) => !visible);
    assert.equal(snapshotDiff(before, snapshot(space, { skipGit: false })), '');
    await network.assertQuiet(browser);
    noWrites();
  } finally {
    await app.close();
    removeSpace(space);
  }
});
