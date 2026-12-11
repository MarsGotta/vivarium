// Runs each kind of Claude run once against the REAL Claude Code (signed in, on the login PATH), on scratch
// copies of the tests' fixtures. Not part of any gate: it spends a little of your Claude subscription.
//
// Usage (from the repository root, after `sh gdd/checks/build-debug.sh gdd/checks/tauri.gate.json`):
//   node gdd/checks/claude-live-smoke.mjs [review] [discuss] [chat] [draft] [close] [story]   (default: all)
//
// `story` asks the chat to call read_story_state, read_voice, read_knowledge and read_timeline, then reads the debug log to see that
// the real CLI called each one and got an answer, not an error.
//
// The app opens off screen with your real HOME, so Claude Code finds its login. VIVARIUM_CLAUDE_DEBUG=1 is set,
// so the debug build logs the child's stream-json and stderr to vivarium-claude-debug.log/.err in the temp folder.
import { existsSync, readFileSync, rmSync } from 'node:fs';
import { tmpdir } from 'node:os';
import path from 'node:path';
import { launchApp } from '../../tests/whole/support/app.mjs';
import { makeChatSpace } from '../../tests/whole/support/chat.mjs';
import { openDraftRequest } from '../../tests/whole/support/ai-drafts.mjs';
import { goToReview } from '../../tests/whole/support/claude-review.mjs';
import { makePublishSpace, openDialogFromTitleBar, openPart2, pressConfirm } from '../../tests/whole/support/publish.mjs';
import { openComments } from '../../tests/whole/support/review-comments.mjs';
import { removeSpace } from '../../tests/whole/support/space.mjs';
import { eventually, page } from '../../tests/whole/support/ui.mjs';

const KINDS = ['review', 'discuss', 'chat', 'draft', 'close', 'story'];
const STORY_TOOLS = ['read_story_state', 'read_voice', 'read_knowledge', 'read_timeline'];
const DEBUG_LOG = path.join(tmpdir(), 'vivarium-claude-debug.log');
const wanted = process.argv.slice(2).length ? process.argv.slice(2) : KINDS;
const WAIT = 240_000;
const FAILED = /No llegó una respuesta de Claude|Reintentar|no está disponible|No se pudo (completar|preparar)|La respuesta se cortó/i;
const env = { HOME: process.env.HOME, SHELL: process.env.SHELL || '/bin/zsh', VIVARIUM_CLAUDE_DEBUG: '1' };
const words = async (browser, region) => (await page(browser, 'shownWords', region)) ?? [];
const joined = async (browser, region) => (await words(browser, region)).join(' | ');

async function until(browser, region, done) {
  let last = '';
  try {
    return await eventually(async () => {
      last = await joined(browser, region);
      if (FAILED.test(last)) return { failed: last };
      return done(last) ? { ok: last } : null;
    }, Boolean, { timeout: WAIT, interval: 1000, message: 'a result from the real Claude' });
  } catch {
    return { failed: `no result within ${WAIT / 1000} s; on screen: ${last.slice(-300)}` };
  }
}

async function withApp(makeSpace, prepare, run) {
  const space = makeSpace();
  const app = await launchApp(space, { env });
  try {
    await prepare(app.browser);
    return await run(app.browser, space);
  } finally {
    await app.close();
    removeSpace(space);
  }
}

/** The story tools the real CLI called in the debug log, each with whether it was answered without an error. */
function storyCalls() {
  const answered = new Map();
  const called = new Map();
  if (!existsSync(DEBUG_LOG)) return answered;
  for (const line of readFileSync(DEBUG_LOG, 'utf8').split('\n')) {
    let event;
    try { event = JSON.parse(line.slice(line.indexOf('{'))); } catch { continue; }
    for (const part of event?.message?.content ?? []) {
      const tool = part.type === 'tool_use' && STORY_TOOLS.find((name) => part.name === `mcp__vivarium__${name}`);
      if (tool) called.set(part.id, tool);
      if (part.type === 'tool_result' && called.has(part.tool_use_id)) answered.set(called.get(part.tool_use_id), part.is_error !== true);
    }
  }
  return answered;
}

const checks = {
  // One space for review and discuss: the discussion answers the comment the review left.
  async review_and_discuss() {
    return withApp(makeChatSpace, openComments, async (browser) => {
      await goToReview(browser);
      await page(browser, 'click', 'Revisar', 'dialog');
      const review = await eventually(async () => {
        const shown = await joined(browser, 'sidePanel');
        if (FAILED.test(shown)) return { failed: shown };
        return (await browser.execute(() => document.querySelector('vv-comment-card') !== null)) ? { ok: 'a comment card' } : null;
      }, Boolean, { timeout: WAIT, interval: 1000, message: 'the review to leave a comment' });
      const results = [['review', review]];
      if (review.failed || !wanted.includes('discuss')) return results;
      // The card may still be settling after the review: press again until the reply box is there.
      await eventually(async () => {
        if (!(await browser.$('textarea[aria-label="Responder"]').isExisting())) await page(browser, 'click', 'Responder', 'panel');
        return browser.$('textarea[aria-label="Responder"]').isExisting();
      }, Boolean, { timeout: 20_000, message: 'the reply box' });
      await (await browser.$('textarea[aria-label="Responder"]')).setValue('¿Cómo lo arreglarías, en una frase?');
      await page(browser, 'click', 'Enviar', 'panel');
      results.push(['discuss', await until(browser, 'panel', (shown) => shown.includes('Claude:'))]);
      return results;
    });
  },
  chat: () => withApp(makeChatSpace, async (browser) => {
    await openComments(browser);
    await page(browser, 'click', 'Chat', 'panel');
  }, async (browser) => {
    await (await browser.$('vv-chat textarea')).setValue('En una frase: ¿de qué trata esta parte?');
    await page(browser, 'click', 'Enviar', 'panel');
    return [['chat', await until(browser, 'panel', (shown) => /Leyó:/.test(shown))]];
  }),
  draft: () => withApp(makeChatSpace, openComments, async (browser) => {
    await openDraftRequest(browser);
    await page(browser, 'click', 'Pedir borrador', 'dialog');
    return [['draft', await until(browser, null, (shown) => shown.includes('Con el borrador sin aceptar'))]];
  }),
  // The real CLI is asked for the four tools by name and the debug log says whether each answered.
  story: () => withApp(makeChatSpace, async (browser) => {
    rmSync(DEBUG_LOG, { force: true });
    await openComments(browser);
    await page(browser, 'click', 'Chat', 'panel');
  }, async (browser) => {
    await (await browser.$('vv-chat textarea')).setValue(
      'Antes de contestar, llama a read_story_state, a read_voice, a read_timeline y a read_knowledge con la rama activa. Luego dime en una frase dónde estamos.');
    await page(browser, 'click', 'Enviar', 'panel');
    const chat = await until(browser, 'panel', (shown) => /Leyó:/.test(shown) && !/Leyendo:/.test(shown));
    if (chat.failed) return [['story', chat]];
    const answered = storyCalls();
    const missing = STORY_TOOLS.filter((name) => answered.get(name) !== true);
    return [['story', missing.length ? { failed: `the real CLI did not get an answer from: ${missing.join(', ')}` } : { ok: `answered: ${STORY_TOOLS.join(', ')}` }]];
  }),
  close: () => withApp(makePublishSpace, openPart2, async (browser) => {
    await openDialogFromTitleBar(browser);
    await pressConfirm(browser);
    return [['close', await until(browser, null, (shown) => shown.includes('Claude · listo'))]];
  }),
};

const todo = [];
if (wanted.some((kind) => ['review', 'discuss'].includes(kind))) todo.push('review_and_discuss');
for (const kind of ['chat', 'draft', 'close', 'story']) if (wanted.includes(kind)) todo.push(kind);

let failures = 0;
for (const name of todo) {
  try {
    for (const [kind, result] of await checks[name]()) {
      if (result.failed) failures += 1;
      console.log(`${result.failed ? 'FAIL' : 'ok  '} ${kind}: ${(result.failed ?? result.ok).slice(0, 400)}`);
    }
  } catch (error) {
    failures += 1;
    console.log(`FAIL ${name}: ${String(error.message ?? error).split('\n')[0]}`);
  }
}
console.log(`Debug log: ${DEBUG_LOG}`);
process.exitCode = failures ? 1 : 0;
