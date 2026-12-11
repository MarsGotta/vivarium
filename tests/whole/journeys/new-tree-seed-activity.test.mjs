// gdd:seed-1, seed-2, seed-3, seed-4, seed-5
import assert from 'node:assert/strict';
import { test } from 'node:test';
import { waitForText } from '../support/claude-review.mjs';
import { authorSession, click, sendIdea, treeDetails, typeIn } from '../support/new-tree.mjs';
import { makeSpace, removeSpace } from '../support/space.mjs';
import { eventually, waitForLibrary } from '../support/ui.mjs';

/** The lines above the replies of the thread, and the fields of the seed drawn as changed. */
const thread = (browser) => browser.execute(() => ({
  lines: [...document.querySelectorAll('vv-new-tree .activity')].map((line) => line.textContent.trim()),
  replies: [...document.querySelectorAll('vv-new-tree ki-message[messageRole="assistant"]')].map((reply) => reply.textContent.replace(/\s+/g, ' ').trim()),
  changed: [...document.querySelectorAll('vv-new-tree aside textarea.changed')].map((field) => field.closest('label').querySelector('.vv-eyebrow').textContent.trim()),
}));

async function say(browser, message, reply) {
  await typeIn(browser, 'vv-new-tree .conversation ki-prompt-input', message);
  await eventually(() => browser.execute(() => {
    const send = document.querySelector('vv-new-tree ki-prompt-input')?.shadowRoot?.querySelector('[part~="send"]');
    if (!send || send.disabled) return false;
    send.click();
    return true;
  }), Boolean, { message: `sending "${message}"` });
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
