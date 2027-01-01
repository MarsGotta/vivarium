// How everything that takes its time behaves (the author, 2026-12-24: «casi no hay estados de carga»; boards EstadosCarga and
// CargaPantallas; scenario E75 of the design's document). The engine is the real one: only its answer is held back.
import assert from 'node:assert/strict';
import { appendFileSync, chmodSync, existsSync, readFileSync } from 'node:fs';
import path from 'node:path';
import { test } from 'node:test';
import { setTimeout as sleep } from 'node:timers/promises';
import { launchApp } from '../support/app.mjs';
import { fakeClaude, waitForText } from '../support/claude-review.mjs';
import { makeChatSpace, sendChat } from '../support/chat.mjs';
import { CLOSE_FILE, authorFiles, closeWords, publish, ready, reopen, waitForExit, withClose } from '../support/cycle-close.mjs';
import { saveClipboard } from '../support/pasteboard.mjs';
import { PART_2 } from '../support/paths.mjs';
import { OUTSIDE_LINE, makePublishSpace, openDialogFromTitleBar, openPart2, publishEnv } from '../support/publish.mjs';
import { openComments } from '../support/review-comments.mjs';
import { removeSpace } from '../support/space.mjs';
import { eventually, openView, page, typeAtEnd, waitForLibrary } from '../support/ui.mjs';
import { press } from '../support/views.mjs';
import { seen, slow, watch } from '../support/waits.mjs';

const COPY_BUTTON = 'vv-publish-dialog vv-action-button ki-button';
/** What the button says at rest, and once it has copied. */
const COPY = 'Copiar el texto para publicar';
/** The last paragraph of the part. */
const LAST = -1;
const RETRY = 'Volver a intentarlo';
const near = (value, wanted, range, what) => assert.ok(Math.abs(value - wanted) <= range, `${what}: ${value}, about ${wanted}`);

async function inPublish(run, { clipboard = false } = {}) {
  const space = makePublishSpace();
  const restore = clipboard ? await saveClipboard() : null;
  let app;
  try {
    app = await launchApp(space, { env: publishEnv() });
    await openPart2(app.browser);
    await run(app.browser, space);
  } finally {
    await app?.close();
    await restore?.();
    removeSpace(space);
  }
}

/** What the copy button shows, once per frame: its words, whether it turns and its width. */
const copyButton = () => {
  const button = document.querySelector('vv-publish-dialog vv-action-button ki-button');
  return button && { words: button.textContent.trim(), turns: button.loading === true, width: Math.round(button.getBoundingClientRect().width) };
};

test('waits-1 · E75 · the copy button waits, says «Copiado», and goes back to rest without changing its width', () => inPublish(async (browser) => {
  await openDialogFromTitleBar(browser);
  await slow(browser, 'copy_for_publishing', 900);
  await watch(browser, copyButton);
  await press(browser, COPY_BUTTON);
  // Pressing it again while it turns starts nothing.
  await eventually(() => browser.execute(() => document.querySelector('vv-publish-dialog vv-action-button ki-button').loading), Boolean, { message: 'the button turning' });
  await press(browser, COPY_BUTTON);
  const steps = await eventually(() => seen(browser), (all) => all.at(-1).saw.words === COPY && all.some(({ saw }) => saw.words === 'Copiado'), {
    timeout: 8000, message: 'the button back at rest',
  });
  const [rest, turning, done, again] = steps;
  assert.deepEqual(steps.map(({ saw }) => [saw.words, saw.turns]), [
    [COPY, false], [COPY, true], ['Copiado', false], [COPY, false],
  ]);
  assert.equal(new Set(steps.map(({ saw }) => saw.width)).size, 1, `one width all along: ${JSON.stringify(steps)}`);
  assert.ok(turning.at - rest.at >= 180, `nothing below 200 ms (${turning.at - rest.at})`);
  near(again.at - done.at, 2000, 250, 'how long «Copiado» stays');
}, { clipboard: true }));

test('waits-2 · E75 · a copy that fails says why at its side, and the same button tries again', () => inPublish(async (browser, space) => {
  await openDialogFromTitleBar(browser);
  await slow(browser, 'copy_for_publishing', 400);
  appendFileSync(path.join(space, PART_2), `\n\n${OUTSIDE_LINE}\n`);
  await press(browser, COPY_BUTTON);
  const said = await eventually(() => browser.execute(() => {
    const host = document.querySelector('vv-publish-dialog vv-action-button');
    const why = host?.querySelector('.why');
    const button = host?.querySelector('ki-button');
    return why && { why: why.textContent.trim(), button: button.textContent.trim(), beside: why.getBoundingClientRect().left >= button.getBoundingClientRect().right };
  }), Boolean, { message: 'why the copy failed' });
  assert.equal(said.button, RETRY);
  assert.match(said.why, /ha cambiado fuera de Vivarium/);
  assert.ok(said.beside, 'the reason stands beside the button');
}));

test('waits-3 · a view that takes its time has the shape of what comes, and one that does not shows nothing', () => inPublish(async (browser) => {
  const pieces = () => ({ gaps: document.querySelectorAll('vv-metrics-pane .vv-sk').length > 0, view: document.querySelector('vv-metrics-pane h1') !== null });
  await watch(browser, pieces);
  await openView(browser, 'Métricas');
  await eventually(() => seen(browser), (all) => all.at(-1).saw.view, { message: 'Métricas' });
  // On a busy Mac the view may itself take more than the 200 ms it is given before its shape is drawn.
  assert.ok((await seen(browser)).every(({ saw, at }) => !saw.gaps || (at >= 180 && !saw.view)), 'no gap for what comes at once');
  await page(browser, 'click', 'Atrás', 'titleBar');
  await slow(browser, 'work_metrics', 1200);
  await watch(browser, pieces);
  await openView(browser, 'Métricas');
  const steps = await eventually(() => seen(browser), (all) => all.some(({ saw }) => saw.gaps) && !all.at(-1).saw.gaps, { timeout: 8000, message: 'the gap and then the view' });
  const gap = steps.find(({ saw }) => saw.gaps);
  assert.ok(gap.at >= 180, `nothing below 200 ms (${gap.at})`);
}));

test('waits-4 · opening a work that takes its time shows its frame at once, and the author can go back', async () => {
  const space = makePublishSpace();
  let app;
  try {
    app = await launchApp(space, { env: publishEnv() });
    const { browser } = app;
    await waitForLibrary(browser, 'Tidewater');
    await slow(browser, 'open_work', 2500);
    await page(browser, 'click', 'Tidewater', 'library');
    const words = await eventually(() => browser.execute(() => {
      const frame = document.querySelector('vv-opening-work');
      return frame && frame.querySelectorAll('.vv-sk').length > 3 ? frame.textContent.trim() : null;
    }), Boolean, { message: 'the frame of the work' });
    assert.match(words, /Abriendo «Tidewater»…/);
    await eventually(() => page(browser, 'rows'), (rows) => rows.length > 0, { timeout: 10_000, message: 'the work open' });
  } finally {
    await app?.close();
    removeSpace(space);
  }
});

const saveWords = (browser) => browser.execute(() => document.querySelector('vv-save-state').textContent.replace(/\s+/g, ' ').trim());

test('waits-5 · «Guardando…» only past a second, and a save that fails stays said until it is tried again', () => inPublish(async (browser, space) => {
  const file = path.join(space, PART_2);
  await watch(browser, () => document.querySelector('vv-save-state').textContent.replace(/\s+/g, ' ').trim());
  await typeAtEnd(browser, LAST, ' Una.');
  await eventually(() => readFileSync(file, 'utf8').includes('Una.'), Boolean, { timeout: 8000, message: 'the first save' });
  await slow(browser, 'save_branch', 2200);
  await typeAtEnd(browser, LAST, ' Dos.');
  await eventually(() => seen(browser), (all) => all.some(({ saw }) => saw === 'Guardando…') && all.at(-1).saw === 'Guardado', { timeout: 10_000, message: 'a save that takes its time' });
  assert.deepEqual((await seen(browser)).map(({ saw }) => saw), ['Guardado', 'Guardando…', 'Guardado'], 'a quick save says nothing');
  await slow(browser, 'save_branch', 0);
  chmodSync(path.dirname(file), 0o555);
  try {
    await typeAtEnd(browser, LAST, ' Tres.');
    await eventually(() => saveWords(browser), (words) => words === `Sin guardar ·${RETRY}`, { timeout: 8000, message: 'the save that failed' });
  } finally {
    chmodSync(path.dirname(file), 0o755);
  }
  await press(browser, 'vv-save-state ki-button');
  await eventually(() => saveWords(browser), (words) => words === 'Guardado', { timeout: 8000, message: 'the text saved' });
  assert.match(readFileSync(file, 'utf8'), /Una\. Dos\. Tres\./);
}));

/** The words of the button that stops the wait at `selector`. */
const stopsUnder = (selector) => document.querySelector(`${selector} ki-button.under`)?.textContent.trim() ?? '';

test('waits-6 · while the AI thinks the mark breathes over the shape of an answer, and it can always be stopped', async () => {
  const space = makeChatSpace();
  const fake = fakeClaude({ review: 'chat-thinking' });
  let app;
  try {
    app = await launchApp(space, { env: fake.env });
    const { browser } = app;
    await openComments(browser);
    await page(browser, 'click', 'Chat', 'panel');
    await waitForText(browser, 'Nueva conversación', 'panel');
    await sendChat(browser, '¿Qué falla en la parte?');
    const wait = await eventually(() => browser.execute(() => {
      const thinking = document.querySelector('vv-chat vv-thinking');
      return thinking && {
        says: thinking.querySelector('.says').textContent.trim(), mark: thinking.querySelector('.vv-copa')?.dataset.st ?? null,
        gaps: thinking.querySelectorAll('.vv-sk').length, busy: thinking.getAttribute('aria-busy'),
      };
    }), Boolean, { message: 'the AI at work' });
    assert.equal(wait.mark, 'ia');
    assert.ok(wait.says.length > 0);
    assert.equal(wait.gaps, 2);
    assert.equal(wait.busy, 'true');
    const stops = await browser.execute(() => [...document.querySelectorAll('vv-panel ki-button')].map((one) => one.textContent.trim())
      .filter((words) => words === 'Parar' || words === 'Detener'));
    assert.deepEqual(stops, ['Detener'], 'the composer under it has the one stop, as Chat draws it');
    await page(browser, 'click', 'Detener', 'panel');
    await eventually(() => browser.execute(() => document.querySelector('vv-chat vv-thinking') === null), Boolean, { message: 'the reply stopped' });
  } finally {
    await app?.close();
    fake.close();
    removeSpace(space);
  }
});

/** Moves on what the waits take for the time, as if that long had gone by. */
const later = (browser, ms) => browser.execute((more) => {
  const now = performance.now.bind(performance);
  performance.now = () => now() + more;
}, ms);
const closing = (browser) => browser.execute(() => {
  const thinking = document.querySelector('vv-cycle-close vv-thinking');
  return thinking && { since: thinking.querySelector('.since')?.textContent.trim() ?? '', stuck: thinking.querySelector('.stuck')?.textContent.replace(/\s+/g, ' ').trim() ?? '' };
});

// The author, 2026-12-27: a close that was going well said «Claude no contesta desde hace 37 segundos».
test('waits-7 · a close says that Claude does not answer only when nothing comes from it, not while it thinks', () => withClose({ review: 'close-thinks' }, async ({ browser, claude }) => {
  await publish(browser);
  await closeWords(browser);
  await eventually(() => claude.saw('thinking'), Boolean, { message: 'Claude halfway through an answer' });
  await later(browser, 40_000);
  await eventually(() => closing(browser), (saw) => saw?.since.includes('segundos') && !saw.stuck, { timeout: 12_000, message: 'a long wait that is not a silence' });
  claude.resume();
  await eventually(() => claude.saw('said'), Boolean, { message: 'the answer ended' });
  // The last sign is on its way to the window: the silence begins after it.
  await sleep(1_000);
  await later(browser, 40_000);
  const silent = await eventually(() => closing(browser), (saw) => saw?.stuck, { timeout: 12_000, message: 'the silence said' });
  assert.match(silent.stuck, /^Tarda más de lo normal *Claude no contesta desde hace \d+ segundos\./);
  await later(browser, 1_000);
  assert.ok((await closing(browser)).stuck, 'nothing came, so it is still said');
  claude.finish();
  await ready(browser);
}));

test('waits-8 · «Parar» stops the close and leaves it, with nothing prepared, and it can be asked again', () => withClose({ review: 'close-hold' }, async ({ browser, space, claude }) => {
  await publish(browser);
  await closeWords(browser);
  await eventually(() => browser.execute(stopsUnder, 'vv-cycle-close vv-thinking'), (words) => words === 'Parar', { message: '«Parar» under the gaps of the close' });
  const before = authorFiles(space);
  await browser.execute(() => document.querySelector('vv-cycle-close vv-thinking ki-button.under').click());
  await waitForExit(browser);
  assert.deepEqual(authorFiles(space), before, 'stopping writes nothing of hers');
  const record = existsSync(path.join(space, CLOSE_FILE)) ? JSON.parse(readFileSync(path.join(space, CLOSE_FILE), 'utf8')) : null;
  assert.equal(record?.prepared ?? false, false, 'a stopped close is not taken for a prepared one');
  // Nothing of the stopped run is left in the way of the next one.
  claude.resume();
  claude.finish();
  await reopen(browser);
  await ready(browser);
}));

test('waits-9 · a reply that goes silent halfway offers «Parar» beside «Seguir esperando», and its line has no second button', async () => {
  const space = makeChatSpace();
  const fake = fakeClaude({ review: 'chat-live-hold' });
  let app;
  try {
    app = await launchApp(space, { env: fake.env });
    const { browser } = app;
    await openComments(browser);
    await page(browser, 'click', 'Chat', 'panel');
    await waitForText(browser, 'Nueva conversación', 'panel');
    await sendChat(browser, '¿Qué falla en la parte?');
    await waitForText(browser, 'Empiezo por la campana', 'panel');
    const buttons = () => browser.execute(() => [...document.querySelectorAll('vv-chat vv-thinking ki-button')].map((one) => one.textContent.trim()));
    assert.deepEqual(await buttons(), [], 'while the answer comes, «Detener» of the composer is the one way');
    await later(browser, 40_000);
    await eventually(buttons, (words) => words.join() === 'Seguir esperando,Parar', { timeout: 12_000, message: 'the silence, with both ways out' });
  } finally {
    await app?.close();
    fake.close();
    removeSpace(space);
  }
});

/** A list of what is read that no line of the panel holds. */
const LONG_READING = 'Leyendo: Parte (II) · Theo · Las cartas · Quién sabe qué · Capítulo 7 · El faro · La campana · Contexto de la tarea';

/** Where the time of the wait stands beside a long list: what the line leaves empty at its side, and how far under its last line. */
const beside = (words) => {
  const thinking = document.querySelector('vv-chat vv-thinking');
  const since = thinking?.querySelector('.since');
  if (!since) return null;
  const says = thinking.querySelector('.says');
  says.firstChild.data = words;
  const line = thinking.querySelector('.line');
  const mark = line.firstElementChild;
  const width = (one) => one.getBoundingClientRect().width;
  const list = document.createRange();
  list.selectNodeContents(says);
  return {
    spare: width(line) - width(mark) - parseFloat(getComputedStyle(line).columnGap) - width(mark.nextElementSibling),
    under: since.getClientRects()[0].top - Math.max(...[...list.getClientRects()].map((one) => one.top)),
  };
};

test('waits-10 · past ten seconds the time ends the list of what is read, which takes the whole line', async () => {
  const space = makeChatSpace();
  const fake = fakeClaude({ review: 'chat-thinking' });
  let app;
  try {
    app = await launchApp(space, { env: fake.env });
    const { browser } = app;
    await openComments(browser);
    await page(browser, 'click', 'Chat', 'panel');
    await waitForText(browser, 'Nueva conversación', 'panel');
    await sendChat(browser, '¿Qué falla en la parte?');
    await waitForText(browser, 'Leyendo', 'panel');
    await later(browser, 12_000);
    const { spare, under } = await eventually(() => browser.execute(beside, LONG_READING), Boolean, { timeout: 12_000, message: 'the time of a long wait' });
    assert.ok(Math.abs(spare) <= 1, `the list takes the line beside the mark: ${spare} short`);
    assert.ok(under >= -2 && under <= 22, `the time starts on the last line of the list or on the next: ${under} from its top`);
  } finally {
    await app?.close();
    fake.close();
    removeSpace(space);
  }
});
