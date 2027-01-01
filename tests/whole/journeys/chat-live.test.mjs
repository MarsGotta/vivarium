// A conversation with Claude is one live process: its second message does not start another, a process that
// dies is replaced from Vivarium's own transcript, a reply the author stops lets the next message go on, and a
// quiet conversation and a closed app end the process. The chat itself is the one of chat.test.mjs.
import assert from 'node:assert/strict';
import { readdirSync, readFileSync } from 'node:fs';
import { test } from 'node:test';
import { launchApp } from '../support/app.mjs';
import { fakeClaude, waitForText } from '../support/claude-review.mjs';
import { openComments } from '../support/review-comments.mjs';
import { removeSpace } from '../support/space.mjs';
import { makeChatSpace, sendChat } from '../support/chat.mjs';
import { eventually, page } from '../support/ui.mjs';

const conversations = 'tidewater/.vivarium/conversations';
const ANSWER = 'La campana marca la salida.';

async function withChat(state, run, { env = {} } = {}) {
  const space = makeChatSpace();
  const fake = fakeClaude({ review: state });
  let app;
  try {
    app = await launchApp(space, { env: { ...fake.env, ...env } });
    await openComments(app.browser);
    await page(app.browser, 'click', 'Chat', 'panel');
    await waitForText(app.browser, 'Nueva conversación', 'panel');
    await run(app.browser, space, fake, () => app.quit());
  } catch (error) {
    if (fake.saw('error')) throw new Error(fake.read('error'), { cause: error });
    throw error;
  } finally {
    await app?.close();
    fake.close();
    removeSpace(space);
  }
}

const pids = (fake) => fake.read('pids').split('\n').filter(Boolean).map(Number);
const asked = (fake) => fake.read('stdin-log').split('\n').filter(Boolean).map((line) => JSON.parse(line));
const questions = (fake) => asked(fake).filter(({ type }) => type === 'user').map(({ message }) => message.content);
const running = (pid) => {
  try { process.kill(pid, 0); return true; } catch (error) {
    if (error.code === 'ESRCH') return false;
    throw error;
  }
};
const saved = (space) => {
  const [name] = readdirSync(`${space}/${conversations}`);
  return JSON.parse(readFileSync(`${space}/${conversations}/${name}`, 'utf8'));
};

test('the second message of a conversation goes to the same process, with only the question, and quitting ends it', async () => {
  await withChat('chat-reply', async (browser, space, fake, quit) => {
    await sendChat(browser, '¿Qué falla en la parte?');
    await waitForText(browser, ANSWER, 'panel');
    await sendChat(browser, '¿Y qué hago con la campana?');
    await eventually(() => saved(space).turns.map(({ stage }) => stage).join(), (stages) => stages === 'done,done', { message: 'two answers saved' });
    assert.equal(pids(fake).length, 1, 'one process for the whole conversation');
    const [first, second] = questions(fake);
    assert.equal(questions(fake).length, 2);
    assert.match(first, /editorial conversation partner/);
    assert.match(first, /¿Qué falla en la parte\?/);
    assert.doesNotMatch(second, /editorial conversation partner/);
    assert.match(second, /¿Y qué hago con la campana\?/);
    // The launch keeps every restriction of a turn-by-turn run and adds the live input.
    const argv = JSON.parse(fake.read('argv'));
    for (const flag of ['-p', '--strict-mcp-config', '--setting-sources=', '--no-session-persistence', '--include-partial-messages', '--verbose']) assert.ok(argv.includes(flag), flag);
    assert.equal(argv[argv.indexOf('--input-format') + 1], 'stream-json');
    assert.equal(argv[argv.indexOf('--output-format') + 1], 'stream-json');
    assert.equal(argv[argv.indexOf('--tools') + 1], '');
    assert.equal(argv[argv.indexOf('--allowedTools') + 1], 'mcp__vivarium__*');
    assert.equal(argv[argv.indexOf('--permission-mode') + 1], 'dontAsk');
    assert.ok(!argv.includes('--bare') && !argv.includes('--resume') && !argv.includes('--session-id'));
    assert.ok(running(pids(fake)[0]), 'the process waits for the next question');
    await quit();
    await eventually(() => !running(pids(fake)[0]), Boolean, { message: 'the process ends with the app' });
  });
});

test('a process that dies mid-reply is replaced by one that starts from the transcript, and the reply is not doubled', async () => {
  await withChat('chat-reply', async (browser, space, fake) => {
    await sendChat(browser, '¿Qué falla en la parte?');
    await waitForText(browser, ANSWER, 'panel');
    fake.set('connected', 'chat-live-crash');
    await sendChat(browser, '¿Y qué hago con la campana?');
    await eventually(() => saved(space).turns[1]?.stage, (stage) => stage === 'done', { message: 'the second turn is saved done' });
    assert.equal(pids(fake).length, 2, 'a new process answered');
    const [, second, third] = questions(fake);
    assert.doesNotMatch(second, /editorial conversation partner/);
    assert.match(third, /editorial conversation partner/);
    assert.ok(third.includes('¿Qué falla en la parte?') && third.includes(ANSWER) && third.includes('¿Y qué hago con la campana?'));
    assert.equal(questions(fake).length, 3);
    assert.equal(saved(space).turns[1].answer, ANSWER);
  });
});

test('stopping a reply keeps the process, and the next message goes on in the same conversation', async () => {
  await withChat('chat-live-hold', async (browser, space, fake) => {
    await sendChat(browser, '¿Qué falla en la parte?');
    await waitForText(browser, 'Empiezo por la campana', 'panel');
    await eventually(() => fake.saw('holding'), Boolean, { message: 'the reply is under way' });
    await page(browser, 'click', 'Detener', 'panel');
    await waitForText(browser, 'Respuesta detenida.', 'panel');
    fake.set('connected', 'chat-reply');
    await sendChat(browser, 'Mejor dime qué pasa con la campana');
    await waitForText(browser, ANSWER, 'panel');
    assert.equal(pids(fake).length, 1, 'the interruption kept the process');
    assert.ok(asked(fake).some(({ type, request }) => type === 'control_request' && request.subtype === 'interrupt'));
    const [, second] = questions(fake);
    assert.doesNotMatch(second, /editorial conversation partner/);
    assert.match(second, /Mejor dime qué pasa con la campana/);
    const conversation = saved(space);
    assert.deepEqual(conversation.turns.map(({ stage }) => stage), ['stopped', 'done']);
    assert.equal(conversation.turns[0].answer, 'Empiezo por la campana');
  });
});

test('a quiet conversation loses its process, and the next message starts a new one from the transcript', async () => {
  await withChat('chat-reply', async (browser, space, fake) => {
    await sendChat(browser, '¿Qué falla en la parte?');
    await waitForText(browser, ANSWER, 'panel');
    const [first] = pids(fake);
    await eventually(() => running(first), (still) => !still, { message: 'the quiet process ended', timeout: 20000 });
    await sendChat(browser, '¿Y qué hago con la campana?');
    await eventually(() => saved(space).turns.map(({ stage }) => stage).join(), (stages) => stages === 'done,done', { message: 'two answers saved' });
    assert.equal(pids(fake).length, 2);
    const [, second] = questions(fake);
    assert.match(second, /editorial conversation partner/);
    assert.ok(second.includes(ANSWER), 'the transcript carries the first answer');
    assert.match(second, /¿Y qué hago con la campana\?/);
  }, { env: { VIVARIUM_CHAT_IDLE_SECS: '2' } });
});

const COMPOSER = 'vv-panel vv-chat-composer';

/** Puts the keys on «Detener», as Tab does, once it is drawn. */
const onStop = (browser) => eventually(() => browser.execute((at) => {
  const stop = [...document.querySelectorAll(`${at} ki-button`)].find((button) => button.textContent.trim() === 'Detener');
  stop?.focus();
  return Boolean(stop) && document.activeElement === stop;
}, COMPOSER), Boolean, { message: 'the keys on «Detener»' });

/** What of the window has the keys: the field of the composer, the text of the part, or neither. */
const keys = (browser) => browser.execute((at) => {
  const box = document.querySelector(`${at} ki-prompt-input`)?.shadowRoot;
  if (box?.activeElement?.localName === 'textarea') return 'field';
  return document.querySelector('.tiptap')?.contains(document.activeElement) ? 'text' : document.activeElement.localName;
}, COMPOSER);

for (const [state, button] of [['chat-thinking', 'of the short composer, which goes when the answer begins'], ['chat-live-hold', 'of the box, which goes when the reply ends']]) {
  test(`with the keys on the «Detener» ${button}, the field takes them`, async () => {
    await withChat(state, async (browser, space, fake) => {
      await sendChat(browser, '¿Qué falla en la parte?');
      if (state === 'chat-live-hold') await eventually(() => fake.saw('holding'), Boolean, { message: 'the reply is under way' });
      await onStop(browser);
      fake.finish();
      await waitForText(browser, ANSWER, 'panel');
      await eventually(() => keys(browser), (has) => has === 'field', { message: 'the keys in the field' });
    });
  });
}

test('a reply that ends while she is in the text of the part leaves her there', async () => {
  await withChat('chat-live-hold', async (browser, space, fake) => {
    await sendChat(browser, '¿Qué falla en la parte?');
    await eventually(() => fake.saw('holding'), Boolean, { message: 'the reply is under way' });
    await onStop(browser);
    await page(browser, 'caret', -1, 'end');
    assert.equal(await keys(browser), 'text');
    fake.finish();
    await waitForText(browser, ANSWER, 'panel');
    await eventually(() => page(browser, 'find', 'Detener', 'panel'), (hits) => hits.length === 0, { message: 'the button gone' });
    assert.equal(await keys(browser), 'text');
  });
});
