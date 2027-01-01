// What the checks of the plot decisions share: the prepared space with a decision and four places that still tell what it
// replaced, and the page of that decision as the author reaches it.
import { launchApp } from './app.mjs';
import { fakeClaude } from './claude-review.mjs';
import { snapshot } from './space.mjs';
import { makeSpace, removeSpace } from './space.mjs';
import { eventually, openWork, page } from './ui.mjs';
import { openEntry } from './notebook.mjs';

export const WORK = 'tidewater';
export const DECISION = `${WORK}/roots/decisions/nora-espera-sola.md`;
export const PART_1 = `${WORK}/branches/ep3-harvest-festival/ch-05-iris/part-1.md`;
export const PART_2 = `${WORK}/branches/ep3-harvest-festival/ch-05-iris/part-2.md`;
export const OUTLINE = `${WORK}/outline.md`;
export const IRIS = `${WORK}/roots/characters/iris.md`;
export const FIRST = 'Iris esperaba con Nora, sin decir nada.';

export const decisionSpace = () => makeSpace({ additions: [['plot-decisions/tidewater', WORK]] });

/** The author's files: everything but what the app keeps in `.vivarium/`. */
export const authorFiles = (space) => Object.fromEntries(Object.entries(snapshot(space)).filter(([name]) => !name.includes('.vivarium/')));

/** Runs `run` with the space open in the app and the fake agent that proposes the changes installed. */
export async function inDecisions(run, { review = 'propagate', appearance, state = 'connected' } = {}) {
  const space = decisionSpace();
  const claude = fakeClaude({ state, review });
  let app;
  try {
    app = await launchApp(space, { appearance, env: claude.env });
    await openWork(app.browser);
    return await run({ browser: app.browser, space, claude });
  } finally {
    try {
      await app?.close();
    } finally {
      claude.close();
      removeSpace(space);
    }
  }
}

/** Opens the decision's entry in the Cuaderno, where its page shows where the old version is still told. */
export async function openDecision(browser) {
  await page(browser, 'click', 'Cuaderno', 'navigator');
  await page(browser, 'click', 'Decisiones', 'navigator');
  // E114: a row shows its decision at the right, and «Editar» there shows its form with the places.
  await openEntry(browser, 'Nora espera sola');
  await eventually(() => decisionText(browser), (shown) => shown.includes('Dónde sigue contándose lo anterior'), { message: "the decision's page" });
  // The page of the places is below the entry's fields: scroll to it, as the author does.
  await browser.execute(() => document.querySelector('vv-root-decision')?.scrollIntoView({ block: 'start' }));
}

export const decisionText = (browser) => browser.execute(() => document.querySelector('vv-root-decision')?.innerText ?? '');

/** The places listed on the decision's page: their names and sentences. */
export const listedPlaces = (browser) => browser.execute(() => [...document.querySelectorAll('vv-root-decision .place')].map((place) => ({
  name: place.querySelector('.place-name').textContent.trim(),
  published: place.textContent.includes('Publicada'),
  quotes: [...place.querySelectorAll('.quote')].map((quote) => quote.textContent.replace(/\s+/g, ' ').trim()),
})));

/** Presses a button of the change that names `target`. */
export function pressChange(browser, label, target) {
  return browser.execute((label, target) => {
    const card = [...document.querySelectorAll('vv-root-decision .vv-prop')].find((item) => item.textContent.includes(target));
    const button = [...(card?.querySelectorAll('ki-button') ?? [])].find((item) => item.textContent.trim() === label);
    if (!button) throw new Error(`Missing ${label} for ${target}`);
    button.shadowRoot.querySelector('button').click();
  }, label, target);
}

export const changeCount = (browser) => browser.execute(() => document.querySelectorAll('vv-root-decision vv-decision-change').length);

/** Asks for the changes of the decision, once its button can be pressed: it waits for the check that Claude answers. */
export async function askForChanges(browser) {
  const ready = () => browser.execute(() => {
    const button = document.querySelector('vv-root-decision .propose ki-button');
    return Boolean(button) && !button.disabled;
  });
  await eventually(ready, Boolean, { message: 'the button that asks for the changes' });
  await page(browser, 'click', 'Proponer los cambios', 'editor');
}
