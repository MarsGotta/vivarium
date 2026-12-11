// Bringing in a folder shaped like a real author's: the fixture "legacy-serial-space" (invented text), a plain
// folder with no repository and no vivarium.yml, and what the author presses to say what each file is.
import { existsSync } from 'node:fs';
import path from 'node:path';
import { launchApp } from './app.mjs';
import { fakeClaude, waitForText } from './claude-review.mjs';
import { iso, NOW } from './resume.mjs';
import { makeSpace, removeSpace } from './space.mjs';
import { eventually } from './ui.mjs';
import { libraryReady } from './bring-in.mjs';

export const FOLDER = 'faro';
export const WORK = 'Las luces del muelle';

/** A copy of the fixture as the author has it: no repository, no vivarium.yml. */
export const plainFolder = () => makeSpace({ from: 'legacy-serial-space', gitRepo: false });

/** Runs `run` with the plain folder open in the app and the fake agent that proposes for it installed. */
export async function withPlainFolder(run) {
  const space = plainFolder();
  const claude = fakeClaude({ state: 'connected', review: 'migration-real' });
  const env = { ...claude.env, VIVARIUM_DEBUG_NOW: iso(NOW) };
  const app = await launchApp(space, { env });
  try {
    await run({ app, browser: app.browser, space, claude, ready: () => libraryReady(app.browser) });
  } finally {
    await app.close();
    claude.close();
    removeSpace(space);
  }
}

/** Chooses what a file of the bible, a section or a type of graph notes is, in its card. */
export async function chooseKind(browser, card, label) {
  await eventually(
    () => browser.execute((name, text) => {
      const found = [...document.querySelectorAll('.card')].find((c) => c.textContent.includes(name));
      const select = found?.querySelector('ki-select');
      const option = [...(select?.querySelectorAll('ki-option') ?? [])].find((o) => o.textContent.trim() === text);
      if (!select || !option) return false;
      select.value = option.getAttribute('value') ?? option.value;
      select.dispatchEvent(new Event('change', { bubbles: true, composed: true }));
      return true;
    }, card, label),
    Boolean,
    { message: `choosing "${label}" in the card of "${card}"` },
  );
}

/** What the card of an item says, as a line. */
export const cardText = (browser, card) => browser.execute((name) => {
  const found = [...document.querySelectorAll('.card')].find((c) => c.textContent.includes(name));
  return found ? found.textContent.replace(/\s+/g, ' ').trim() : null;
}, card);

export const exists = (space, ...parts) => existsSync(path.join(space, ...parts));
export { waitForText };
