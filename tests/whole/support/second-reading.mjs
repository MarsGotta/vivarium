// What the checks of approving a part and of its second reading share (P23): a prepared space with one model connected, both or
// none, and readers for the card under the part's title, the notice at the foot and the group of comments in the panel.
import { mkdirSync, writeFileSync } from 'node:fs';
import path from 'node:path';
import { launchApp } from './app.mjs';
import { openPart, SETTINGS_FILE } from './appearance.mjs';
import { fakeClaude, PROPOSAL, QUOTE, RATIONALE } from './claude-review.mjs';
import { decisions, fieldsOf, withState } from './publication.mjs';
import { PART_2 } from './paths.mjs';
import { LEAVES, makeReviewSpace } from './review-comments.mjs';
import { installCodex } from './settings.mjs';
import { bytes, removeSpace, text } from './space.mjs';
import { eventually, page } from './ui.mjs';

export const FINDING = { quote: QUOTE, label: 'oficio', rationale: RATIONALE, proposal: PROPOSAL };
/** With no accepted draft in the part, the one who reads is the model of «Revisar» in Ajustes. */
const CODEX_READS = { models: { review: 'codex' } };

/**
 * An app on a space, with the part open. `codex` is the comments the fake Codex leaves (none connected when null), `orders` what else
 * it does, `claude` how the fake Claude is, `status` the state the part starts in, `day` its planned day and `settings` the space's
 * own: with Codex connected, that it is the one who reads.
 */
export async function withReading(options, run) {
  const { space = makeReviewSpace(), codex = [], orders = {}, claude = {}, status = null, day = null, settings = codex ? CODEX_READS : null, env = {}, appearance, open = openPart } = options;
  if (settings) {
    mkdirSync(path.dirname(path.join(space, SETTINGS_FILE)), { recursive: true });
    writeFileSync(path.join(space, SETTINGS_FILE), JSON.stringify(settings));
  }
  if (status) writeFileSync(path.join(space, PART_2), withState(bytes(space, PART_2), status, { planned: day }));
  const agent = fakeClaude(claude);
  const other = codex === null ? null : installCodex(agent, 'connected', codex, orders);
  let app;
  try {
    app = await launchApp(space, { appearance, env: { ...agent.env, ...env } });
    await open(app.browser);
    await run({ browser: app.browser, app, space, claude: agent, codex: other });
  } catch (error) {
    if (agent.saw('error')) throw new Error(agent.read('error'), { cause: error });
    throw error;
  } finally {
    await app?.close();
    agent.close();
    removeSpace(space);
  }
}

export const readings = (space) => decisions(space).filter((line) => line.kind === 'secondReading');

export function comments(space) {
  try {
    return JSON.parse(text(space, LEAVES)).comments;
  } catch {
    return [];
  }
}

/** What the screen says of the reading: the card, the notice, whether the header offers «Aprobar», the badge and the panel. */
export function seen(browser) {
  return browser.execute(() => {
    const shown = (node) => Boolean(node && node.getClientRects().length > 0);
    const words = (node) => node?.textContent.replace(/\s+/g, ' ').trim() ?? '';
    const card = [...document.querySelectorAll('vv-second-reading .card')].find(shown);
    const toast = [...document.querySelectorAll('ki-toast')].find(shown);
    const said = toast && [...toast.childNodes].filter((node) => node.nodeType === 3).map((node) => node.data.trim()).join('');
    const panel = document.querySelector('vv-comment-panel');
    return {
      card: card ? {
        kind: card.dataset.kind,
        title: words(card.querySelector('b')),
        body: words(card.querySelector('p')),
        phases: [...card.querySelectorAll('li')].map((phase) => `${words(phase)}:${phase.dataset.state}`),
        actions: [...card.querySelectorAll('ki-button')].map(words),
        aside: words(card.querySelector('.aside')),
        changes: [...card.querySelectorAll('.vv-cf-d')].map(words),
        focused: document.activeElement === card,
      } : null,
      toast: toast ? { text: said, action: words(toast.querySelector('ki-button')) } : null,
      offered: [...document.querySelectorAll('vv-part-meta .approve')].some(shown),
      badge: words(document.querySelector('vv-part-meta .state')),
      groups: panel && shown(panel) ? [...panel.querySelectorAll('.second-reading')].map(words) : null,
      coming: panel ? [...panel.querySelectorAll('.coming')].some(shown) : false,
      bar: words(document.querySelector('vv-status-bar')),
      stops: [...document.querySelectorAll('vv-status-bar ki-button')].some((button) => shown(button) && words(button) === 'Detener'),
    };
  });
}

/** Waits until the screen says it, and returns what it says. */
export const until = (browser, ok, message) => eventually(() => seen(browser), ok, { message });
export const cardOf = async (browser, title) => (await until(browser, ({ card }) => card?.title === title, `the card «${title}»`)).card;
export const noCard = (browser) => until(browser, ({ card }) => card === null, 'no card');
export const toastOf = (browser, said) => until(browser, ({ toast }) => toast?.text === said, `the notice «${said}»`);

/** Presses «Aprobar» at the end of the line under the title. */
export async function approve(browser) {
  await until(browser, ({ offered }) => offered, 'the header offering «Aprobar»');
  await browser.execute(() => document.querySelector('vv-part-meta .approve').click());
}

/** Presses a button of the card, or of the notice at the foot. */
export async function press(browser, label, where = 'vv-second-reading .card') {
  await eventually(() => browser.execute((words, place) => {
    const button = [...document.querySelectorAll(`${place} ki-button`)].find((item) => item.textContent.trim() === words && item.getClientRects().length > 0);
    if (!button || button.shadowRoot.querySelector('button').disabled || button.loading) return false;
    button.click();
    return true;
  }, label, where), Boolean, { message: `«${label}» pressed` });
}
export const pressToast = (browser, label) => press(browser, label, 'ki-toast');

export const statusOf = (space) => fieldsOf(space).status;
export const approved = (space) => eventually(() => statusOf(space), (status) => status === 'approved', { message: 'the part is approved' });
