// What the scene checks share: the prepared Tidewater space whose part 2 holds four scenes that disagree about
// the story's time and about who knows what (fixtures/scene-story), and what the author sees of them in Comprobar.
//
// Part 2 (the draft): scene 1 on the 16th at 20:30, where Nora asks about the cartas before the scene where she
// learns of them and Iris asks for the fajo though the author says she does not know it, and Mara says «Ris», a
// nickname only Nora and Theo use; scene 2 told after it and happening at 18:00; scene 3 opening «Al día siguiente»
// with a date before scene 1's; scene 4 on the 30th, outside the week the work says an episode covers.
import { readFileSync, readdirSync, statSync } from 'node:fs';
import path from 'node:path';
import { FIXTURES, PART_2 } from './paths.mjs';
import { languageApp, languageSpace } from './language.mjs';
import { pressComprobar, waitForResult } from './norm.mjs';
import { eventually, openBranch, openWork } from './ui.mjs';

export { PART_2 };
const STORY = path.join(FIXTURES, 'scene-story');

/** The files of fixtures/scene-story/tidewater as `[path inside the space, text]`. */
function overlay(folder = path.join(STORY, 'tidewater'), prefix = 'tidewater') {
  return readdirSync(folder).flatMap((name) => {
    const file = path.join(folder, name);
    return statSync(file).isDirectory() ? overlay(file, `${prefix}/${name}`) : [[`${prefix}/${name}`, readFileSync(file, 'utf8')]];
  });
}

export const SCENES = readFileSync(path.join(STORY, 'part-2-scenes.md'), 'utf8');

/** A prepared space whose part 2 holds `body` (the four scenes by default), with the work's roots and index. */
export function storySpace(t, { body = SCENES, extra = [] } = {}) {
  return languageSpace(t, `\n${body}`, { extra: [...overlay(), ...extra] });
}

export async function storyApp(t, space, options, word = 'Nora llegó al muelle') {
  const app = await languageApp(t, space, options);
  await openWork(app.browser);
  await openBranch(app.browser, 'Parte (II)');
  // The part's words in their own order (scene-timeline-8 and the scene journeys only need the part open): the shown-text
  // walk reads a paragraph's own words before the words its marks wrap («Nora», a root's name), so a phrase across a mark
  // was found only while the marks were still loading, and the setup failed whenever they came first.
  await eventually(
    () => app.browser.execute(() => [...document.querySelectorAll('main .ProseMirror')].map((editor) => editor.textContent).join('\n')),
    (text) => text.includes(word),
    { message: `the words «${word}» of Parte (II)` },
  );
  return app;
}

/** Presses «Comprobar» and waits until the cards of the scenes have been read. */
export async function checked(browser) {
  await pressComprobar(browser);
  await waitForResult(browser);
  return eventually(() => cards(browser), (list) => list.length > 0, { message: 'the cards of the scenes' });
}

/** What each card of the scenes' warnings shows. */
export function cards(browser) {
  return browser.execute(() => [...document.querySelectorAll('vv-story-warning-card')].map((card) => {
    const text = (selector) => card.querySelector(selector)?.textContent.replace(/\s+/g, ' ').trim();
    return {
      kind: card.querySelector('.card').dataset.kind,
      badge: text('ki-badge'),
      place: text('.heading .vv-meta'),
      quote: text('.quote'),
      said: text('.card > span:not(.vv-meta)'),
      fix: text('.card > .vv-meta'),
      buttons: [...card.querySelectorAll('ki-button')].map((button) => button.textContent.trim()),
    };
  }));
}

export const byKind = (list, kind) => list.filter((card) => card.kind === kind);
