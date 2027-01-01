// gdd:decisions-11 — Comprobar's card for a decision has the surface, type and button of the «Ris» card that
// design/canvas/Comprobar.dc.html (light) and OscuroComprobar.dc.html (dark) draw, since it is one more card of the same phase;
// the decision's page holds that card's surface and line for its places, and every text keeps 4.5:1 contrast.
import assert from 'node:assert/strict';
import { test } from 'node:test';
import { artboardRenderer } from '../support/artboard.mjs';
import { checkContrast } from '../support/contrast.mjs';
import { sizeViewport } from '../support/design-page.mjs';
import { pressReview, waitForResult } from '../support/norm.mjs';
import { decisionText, inDecisions, openDecision } from '../support/plot-decisions.mjs';
import { brokenWords } from '../support/same-measures.mjs';
import { eventually, openBranch, page } from '../support/ui.mjs';

/** The look of the card whose first line `selector` finds, as the card of «Ris» is measured on the canvas. */
function measureCard(match) {
  const label = [...document.querySelectorAll('span')].find((item) => item.textContent.includes(match));
  const card = label.closest('div');
  const look = getComputedStyle(card);
  const text = getComputedStyle(label);
  const button = card.querySelector('ki-button');
  return {
    surface: [look.backgroundColor, look.borderTopColor, look.borderTopWidth, look.borderRadius, look.padding, look.gap, look.display, look.flexDirection],
    text: [text.fontSize, text.lineHeight, text.color],
    button: [button.getAttribute('variant'), button.getAttribute('size')],
  };
}

/** The lines under the names and under the values of the open entry, and those of the fields vivarium.css draws: one for each field. */
function measureFields() {
  const under = (name) => [...new Set([...document.querySelectorAll(`main .vv-side .fields ${name}`)].filter((item) => item.checkVisibility()).map((item) => getComputedStyle(item).borderBottomWidth))];
  return { names: under('dt'), values: under('dd') };
}

function measurePlace() {
  const place = document.querySelector('vv-root-decision .place');
  const look = getComputedStyle(place);
  return [look.backgroundColor, look.borderTopColor, look.borderTopWidth, look.borderRadius, look.padding];
}

for (const [appearance, artboard] of [['light', 'Comprobar'], ['dark', 'OscuroComprobar']]) {
  test(`decisions-11 · the decision's card and page keep the canvas's system in ${appearance}`, async (t) => {
    const renderer = await artboardRenderer();
    t.after(() => renderer.close());
    const drawing = (await renderer.render(artboard)).page;
    const drawn = await drawing.evaluate(measureCard, 'parece el nombre de una raíz');
    await inDecisions(async ({ browser }) => {
      await sizeViewport(browser, 1440, 900);
      await openBranch(browser, 'Parte (II)');
      await eventually(() => page(browser, 'shownText', 'editor'), (shown) => shown.includes('El muelle olía a sal'), { message: 'part 2' });
      await pressReview(browser);
      await waitForResult(browser);
      await eventually(() => browser.execute(() => document.querySelectorAll('vv-retired-cards .card').length), (count) => count === 1, { message: 'the card' });
      assert.equal(await browser.execute('return matchMedia("(prefers-color-scheme: dark)").matches'), appearance === 'dark');
      const shown = await browser.execute(measureCard, 'sigue contando lo que cambiaste');
      assert.deepEqual(shown, drawn);
      await checkContrast(browser, 'Comprobar con una decisión', ['sigue contando lo que cambiaste', 'Ver la decisión']);
      await page(browser, 'click', 'Ver la decisión', null);
      await eventually(() => decisionText(browser), (words) => words.includes('Dónde sigue contándose'), { message: "the decision's page" });
      const [surface, line, width, radius] = await browser.execute(measurePlace);
      assert.deepEqual([surface, line, width, radius], [drawn.surface[0], drawn.surface[1], drawn.surface[2], drawn.surface[3]]);
      assert.deepEqual(await browser.execute(measureFields), { names: ['0px'], values: ['1px', '0px'] }, 'no line stands between a name and its value, and the last has that of the section that follows');
      await checkContrast(browser, 'Decisión', ['Dónde sigue contándose lo anterior', 'Hay 4 lugares que siguen contando lo anterior.', 'Escaleta']);
    }, { appearance });
  });

  test(`decisions-11 · with no AI the form of a decision has no empty band before where it is still told, and nothing there is broken in two lines, in ${appearance}`, () =>
    inDecisions(async ({ browser }) => {
      await sizeViewport(browser, 1440, 900);
      await openDecision(browser);
      await eventually(() => browser.execute(() => document.querySelector('vv-root-decision .vv-ai-tag') !== null), Boolean, { message: '«Sin IA» beside the button' });
      const apart = await browser.execute(() => {
        const [fields, section] = ['.fields', 'vv-root-decision .decision'].map((selector) => document.querySelector(`main .vv-side ${selector}`).getBoundingClientRect());
        return Math.round(section.top - fields.bottom);
      });
      assert.equal(apart, 36);
      assert.deepEqual(await browser.execute(brokenWords, 'vv-root-decision :is(h2, .propose ki-button, .propose .vv-ai-tag)'), []);
    }, { appearance, state: 'missing' }));
}
