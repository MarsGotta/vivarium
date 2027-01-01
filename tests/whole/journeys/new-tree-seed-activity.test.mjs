// gdd:seed-1, seed-2, seed-3, seed-4, seed-5, seed-6, seed-7
import assert from 'node:assert/strict';
import { test } from 'node:test';
import { waitForText } from '../support/claude-review.mjs';
import { answer, askToClose, KEEP_WRITING, questionShown, waitForQuestion } from '../support/forms.mjs';
import { authorSession, click, sendIdea, treeDetails, typeIn } from '../support/new-tree.mjs';
import { makeSpace, removeSpace } from '../support/space.mjs';
import { eventually, waitForLibrary } from '../support/ui.mjs';

/** The lines above the replies of the thread, and the fields of the seed drawn as changed. */
const thread = (browser) => browser.execute(() => ({
  lines: [...document.querySelectorAll('vv-new-tree .activity')].map((line) => line.textContent.trim()),
  replies: [...document.querySelectorAll('vv-new-tree ki-message[messageRole="assistant"]')].map((reply) => reply.textContent.replace(/\s+/g, ' ').trim()),
  changed: [...document.querySelectorAll('vv-new-tree aside textarea.changed')].map((field) => field.closest('label').querySelector('.vv-eyebrow').textContent.trim()),
}));

const COMPOSER = 'vv-new-tree .conversation ki-prompt-input';

/** Writes a message in the composer and sends it. */
async function send(browser, message) {
  await typeIn(browser, COMPOSER, message);
  await eventually(() => browser.execute(() => {
    const send = document.querySelector('vv-new-tree ki-prompt-input')?.shadowRoot?.querySelector('[part~="send"]');
    if (!send || send.disabled) return false;
    send.click();
    return true;
  }), Boolean, { message: `sending "${message}"` });
}

async function say(browser, message, reply) {
  await send(browser, message);
  await waitForText(browser, reply);
}

async function withConversation(t, run) {
  const space = makeSpace();
  const session = authorSession('connected');
  t.after(() => { session.close(); removeSpace(space); });
  const app = await session.launch(space, space);
  t.after(() => app.close());
  await waitForLibrary(app.browser);
  await treeDetails(app.browser);
  await click(app.browser, 'Continuar a la conversación');
  await sendIdea(app.browser);
  await run(app.browser, session, space);
}

test('seed-1 · a reply that changed the seed and proposed two roots has the line, and the field stays marked until the next turn', (t) => withConversation(t, async (browser) => {
  await waitForText(browser, '¿Qué está dispuesta a dejar la nieta?');
  const first = await thread(browser);
  assert.deepEqual(first.lines, ['Semilla actualizada · 2 raíces propuestas']);
  assert.deepEqual(first.changed, ['Premisa', 'Problema central']);
  await say(browser, 'Nada nuevo, gracias', 'Entonces seguimos con lo que hay.');
  assert.deepEqual((await thread(browser)).changed, [], 'the next turn clears the marks');
}));

test('seed-2, seed-3 · a reply that only proposes a root says so, and a reply that changes nothing has no line', (t) => withConversation(t, async (browser) => {
  await say(browser, 'Solo una raíz, el faro', '¿Cómo es el faro?');
  let now = await thread(browser);
  assert.deepEqual(now.lines, ['Semilla actualizada · 2 raíces propuestas', '1 raíz propuesta']);
  assert.deepEqual(now.changed, []);
  await say(browser, 'Nada nuevo, gracias', 'Entonces seguimos con lo que hay.');
  now = await thread(browser);
  assert.equal(now.lines.length, 2, 'the third reply has no line');
  assert.equal(now.replies.length, 4);
}));

test('seed-4 · the lines are kept when the conversation is saved and taken up again', async (t) => {
  const space = makeSpace();
  const session = authorSession('connected');
  t.after(() => { session.close(); removeSpace(space); });
  let app = await session.launch(space, space);
  t.after(() => app?.close());
  await waitForLibrary(app.browser);
  await treeDetails(app.browser);
  await click(app.browser, 'Continuar a la conversación');
  await sendIdea(app.browser);
  await click(app.browser, 'Guardar y seguir luego');
  await waitForText(app.browser, 'Retomar la conversación');
  await app.close();
  app = await session.launch(space, space);
  await waitForLibrary(app.browser);
  await click(app.browser, 'Retomar la conversación');
  await waitForText(app.browser, '¿Qué está dispuesta a dejar la nieta?');
  assert.deepEqual((await thread(app.browser)).lines, ['Semilla actualizada · 2 raíces propuestas']);
});

test('seed-5 · the words the author wrote in a field are not replaced, and are not marked as changed', async (t) => {
  const space = makeSpace();
  const session = authorSession('connected');
  t.after(() => { session.close(); removeSpace(space); });
  const app = await session.launch(space, space);
  t.after(() => app.close());
  const { browser } = app;
  await waitForLibrary(browser);
  await treeDetails(browser);
  await click(browser, 'Continuar a la conversación');
  await eventually(() => browser.execute(() => {
    const field = [...document.querySelectorAll('vv-new-tree aside textarea')][1];
    if (!field) return false;
    field.value = 'Lo que yo digo.';
    field.dispatchEvent(new Event('input', { bubbles: true }));
    return true;
  }), Boolean, { message: 'writing the central problem' });
  await sendIdea(browser);
  await waitForText(browser, '¿Qué está dispuesta a dejar la nieta?');
  const now = await thread(browser);
  assert.deepEqual(now.changed, ['Premisa']);
  assert.equal(await browser.execute(() => [...document.querySelectorAll('vv-new-tree aside textarea')][1].value), 'Lo que yo digo.');
});

/** The last message of hers in the thread, what the field holds, what is said to have gone wrong and whether the whole wait is in sight. */
const waiting = (browser) => browser.execute(() => {
  const place = (selector) => document.querySelector(`vv-new-tree ${selector}`)?.getBoundingClientRect();
  const [thread, wait] = [place('.thread'), place('vv-thinking')];
  return {
    said: [...document.querySelectorAll('vv-new-tree ki-message[messageRole="user"]')].at(-1)?.textContent.trim(),
    written: document.querySelector('vv-new-tree ki-prompt-input').value,
    alerts: [...document.querySelectorAll('vv-new-tree .turns ki-alert')].map((one) => one.textContent.trim()),
    wait: wait === undefined ? 'over' : wait.top >= thread.top && wait.bottom <= thread.bottom ? 'in sight' : 'out of sight',
  };
});
const waitUnder = (browser, message) => eventually(() => waiting(browser), ({ said, wait }) => said === message && wait === 'in sight', { message: `the wait under "${message}"` });
const waitOver = (browser) => eventually(() => waiting(browser), ({ wait }) => wait === 'over', { message: 'the end of the wait' });

test('seed-6 · she stops a reply that is taking long: the wait ends, what she wrote is in the field again and nothing is said to have failed', (t) => withConversation(t, async (browser) => {
  await waitForText(browser, '¿Qué está dispuesta a dejar la nieta?');
  // It fills the thread: the wait of the next message and its «Parar» come under it, and are seen all the same.
  await say(browser, `Nada nuevo. ${'El faro sigue encendido toda la noche. '.repeat(60)}`, 'Entonces seguimos con lo que hay.');
  await send(browser, 'Espera un momento');
  await waitUnder(browser, 'Espera un momento');
  await click(browser, 'Parar');
  const now = await waitOver(browser);
  assert.equal(now.written, 'Espera un momento');
  assert.deepEqual(now.alerts, []);
}));

test('seed-7 · nothing she writes while a reply comes is lost: not when it comes, nor when it is cut, nor by closing the app', (t) => withConversation(t, async (browser, session) => {
  await waitForText(browser, '¿Qué está dispuesta a dejar la nieta?');
  await send(browser, 'Se corta la luz');
  await waitUnder(browser, 'Se corta la luz');
  await typeIn(browser, COMPOSER, 'Y el faro sigue encendido');
  session.resume();
  let now = await waitOver(browser);
  assert.deepEqual(now.alerts, ['La respuesta se cortó. Puedes volver a enviarla.']);
  assert.equal(now.written, 'Se corta la luz\n\nY el faro sigue encendido');
  await send(browser, 'Espera a que amanezca');
  await waitUnder(browser, 'Espera a que amanezca');
  await askToClose(browser);
  assert.equal((await waitForQuestion(browser)).body, 'Lo que has escrito en un árbol nuevo se perderá si cierras Vivarium ahora.', 'closing would lose the message too');
  await answer(browser, KEEP_WRITING);
  await eventually(() => questionShown(browser), (shown) => shown === null, { message: 'the question gone' });
  await typeIn(browser, COMPOSER, 'Y la nieta se queda');
  session.finish();
  now = await waitOver(browser);
  assert.deepEqual(now.alerts, []);
  assert.equal(now.written, 'Y la nieta se queda');
}));
