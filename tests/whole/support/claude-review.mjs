import { existsSync, mkdtempSync, readFileSync, rmSync, symlinkSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import path from 'node:path';
import { PART_2 } from './paths.mjs';
import { eventually, page } from './ui.mjs';

export const BRANCH = PART_2.slice('tidewater/'.length);
export const QUOTE = 'El muelle olía a sal';
export const PROPOSAL = 'El muelle olía a salitre';
export const RATIONALE = 'El salitre concreta el olor.';
export const ROOT = 'roots/objects/campana.md';
export const ROOT_NAME = 'La campana';
export const MENTIONED_ROOT = 'roots/places/muelle.md';
export const INCOMING_ROOT = 'roots/events/salida.md';
export const OUTSIDE_SELECTION_ROOT = 'roots/characters/iris.md';
export const ACCOUNT = 'author@example.test';
// The moment Claude says its limit is lifted, in seconds since 1970.
export const RESETS_AT = 1796922000;

/** A PATH containing exactly the test's Claude and the system git Vivarium uses for versions. */
export function fakeClaude({ state = 'connected', review = 'success', useZsh = false } = {}) {
  const folder = mkdtempSync(path.join(tmpdir(), 'vivarium-claude-'));
  const config = path.join(folder, 'config.json');
  const set = (next, outcome, otherComment, branch = BRANCH) => writeFileSync(config, JSON.stringify({
    state: next, review: outcome, otherComment, BRANCH: branch, QUOTE, PROPOSAL, RATIONALE, ACCOUNT,
    ROOT, ROOT_NAME, MENTIONED_ROOT, INCOMING_ROOT, OUTSIDE_SELECTION_ROOT, RESETS_AT,
  }));
  set(state, review);
  symlinkSync('/usr/bin/git', path.join(folder, 'git'));
  const shell = path.join(folder, 'login-shell');
  const startup = useZsh
    ? 'export ZDOTDIR="${0%/*}"\nexec /bin/zsh "$@"\n'
    : '[ "$1" = -ilc ] && printf "\\000%s\\000" "${0%/*}"\n';
  writeFileSync(shell, `#!/bin/sh\n${startup}`, { mode: 0o700 });
  if (useZsh) writeFileSync(path.join(folder, '.zprofile'), 'export PATH="$ZDOTDIR/empty"\n');
  if (state !== 'missing') {
    const script = readFileSync(new URL('./fake-claude.mjs', import.meta.url), 'utf8');
    writeFileSync(path.join(folder, 'claude'), `#!${process.execPath}\n${script}`, { mode: 0o700 });
    writeFileSync(path.join(folder, 'package.json'), '{"type":"module"}');
  }
  return {
    env: { PATH: '/usr/bin:/bin', SHELL: shell, CLAUDE_CODE_OAUTH_TOKEN: 'ambient-fixture', ANTHROPIC_API_KEY: 'ambient-fixture', OPENAI_API_KEY: 'ambient-fixture' },
    addToShellPath: () => writeFileSync(path.join(folder, '.zshrc'), 'printf "Shell startup message\\n"\nexport PATH="$ZDOTDIR:$PATH"\n'),
    set,
    read: (name) => readFileSync(path.join(folder, name), 'utf8'),
    saw: (name) => existsSync(path.join(folder, name)),
    write: (name, text) => writeFileSync(path.join(folder, name), text),
    resume: () => writeFileSync(path.join(folder, 'resume'), ''),
    finish: () => writeFileSync(path.join(folder, 'finish'), ''),
    /** What was let finish holds again: the next reply waits as the first did. */
    hold: () => rmSync(path.join(folder, 'finish'), { force: true }),
    close() {
      const pidFile = path.join(folder, 'pid');
      if (existsSync(pidFile)) {
        try { process.kill(Number(readFileSync(pidFile, 'utf8'))); } catch (error) {
          if (error.code !== 'ESRCH') throw error;
        }
      }
      rmSync(folder, { recursive: true, force: true });
    },
  };
}

// On 24 December 2026 «Revisar» and «Comprobar» became one (documento.md, P8): the title bar opens a panel beside
// the part, not a dialog, and nothing is read by the AI until the author presses «Leer la parte» in it.

/** What the button that asks for the readings says now: «Leer la parte», «Leer la selección», or null. */
const askButton = (browser) => browser.execute(() => {
  const button = [...document.querySelectorAll('vv-review-readings ki-button')].find((item) => /^Leer /.test(item.textContent.trim()));
  return button && !button.disabled ? button.textContent.trim() : null;
});

/** Opens «Revisar» from the title bar, unless its panel is open, and waits until it can be asked to read. */
export async function goToReview(browser) {
  await eventually(async () => {
    const state = await browser.execute(() => {
      if (document.querySelector('vv-review-panel')) return 'open';
      const control = document.querySelector('vv-cycle-actions ki-button');
      const button = control?.shadowRoot?.querySelector('button');
      return control?.disabled === false && button?.disabled === false ? 'ready' : 'waiting';
    });
    if (state === 'ready') await page(browser, 'click', 'Revisar', 'titleBar');
    return askButton(browser);
  }, Boolean, { message: 'the review panel ready to read, from the toolbar action' });
}

/** Presses the button of the readings, which says whether the whole part or the selection is read. */
export async function pressRead(browser) {
  const label = await eventually(() => askButton(browser), Boolean, { message: 'the button that asks for the readings' });
  await browser.execute((text) => [...document.querySelectorAll('vv-review-readings ki-button')]
    .find((item) => item.textContent.trim() === text).click(), label);
}

export async function startReview(browser) {
  await goToReview(browser);
  await pressRead(browser);
}

/** Waits until the readings have ended well: the panel says the part is read, or shows every line done. */
export function waitForRead(browser) {
  return eventually(() => browser.execute(() => {
    const section = document.querySelector('vv-review-readings');
    if (!section || section.querySelector('ki-progress, vv-reading-notice ki-alert[tone="warning"]')) return false;
    const rows = [...section.querySelectorAll('.vv-review-line[data-state]')];
    return section.textContent.includes('No ha cambiado nada desde entonces.') || (rows.length > 0 && rows.every((row) => row.dataset.state === 'done'));
  }), Boolean, { message: 'the readings the author asked for, ended' });
}

/** Opens «Revisar», leaves only «Historia» marked and asks for the reading. */
export async function readHistory(browser) {
  await goToReview(browser);
  await browser.execute(() => {
    for (const box of document.querySelectorAll('vv-review-readings ki-checkbox')) {
      if (box.checked && box.textContent.trim() !== 'Historia') box.shadowRoot.querySelector('input').click();
    }
  });
  await pressRead(browser);
}

/** The notice of a reading: its heading, and what it says with its buttons; null when there is none. */
export const readingNotice = (browser) => browser.execute(() => {
  const alert = document.querySelector('vv-reading-notice ki-alert');
  return alert ? { heading: alert.heading ?? alert.getAttribute('heading'), says: alert.textContent.replace(/\s+/g, ' ').trim() } : null;
});

export const waitForNotice = (browser, heading) => eventually(() => readingNotice(browser), (notice) => notice?.heading === heading, { message: heading });

/** The lines of the readings under way: «Historia Codex 1 comentario», «Corrección después». */
export const readingRows = (browser) => browser.execute(() => [...document.querySelectorAll('vv-review-readings .vv-review-line[data-state]')]
  .map((row) => [...row.querySelectorAll('strong, .vv-meta')].map((part) => part.textContent.trim()).filter(Boolean).join(' ')));

/** Closes «Revisar», if it is open, and shows the comments of the part. */
export async function showComments(browser) {
  if (await browser.execute(() => Boolean(document.querySelector('vv-review-panel')))) {
    await browser.execute(() => document.querySelector('vv-review-panel .close').click());
  }
  await eventually(() => browser.execute(() => !document.querySelector('vv-review-panel')), Boolean, { message: 'the review panel closed' });
  await page(browser, 'click', 'Comentarios', 'panel');
}

export async function waitForText(browser, words, region) {
  return eventually(() => page(browser, 'shownWords', region), (shown) => shown?.some((text) => text.includes(words)), { message: words });
}
