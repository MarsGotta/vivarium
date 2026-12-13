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

export async function goToReview(browser) {
  await eventually(async () => {
    const state = await browser.execute(() => {
      const asked = document.querySelector('ki-dialog[open]');
      if (asked?.getAttribute('heading')?.startsWith('Revisar') || asked?.heading?.startsWith('Revisar')) return 'open';
      const control = document.querySelector('vv-cycle-actions ki-button');
      const button = control?.shadowRoot?.querySelector('button');
      return control?.disabled === false && button?.disabled === false ? 'ready' : 'waiting';
    });
    if (state === 'ready') await page(browser, 'click', 'Revisar', 'titleBar');
    return state;
  }, (state) => state === 'open', { message: 'the review dialog from the enabled toolbar action' });
}

export async function startReview(browser) {
  await goToReview(browser);
  await page(browser, 'click', 'Revisar', 'dialog');
}

export async function waitForText(browser, words, region) {
  return eventually(() => page(browser, 'shownWords', region), (shown) => shown?.some((text) => text.includes(words)), { message: words });
}
