// gdd:canon-8 — Canon is held to what the Canon artboard draws (Raíces › Canon, PropCanon): the same paper, in light and dark, the
// interface face at 14 px for a transcript's lines and the prose face for the episode's heading, no capitals on who speaks, and every
// text in it keeps the 4.5:1 contrast. Decided on 13 December: the December proposal wins over the earlier boards. The head's one action
// stands at its right edge, and a line that answers a search is drawn as the lines of the document are.
import assert from 'node:assert/strict';
import { test } from 'node:test';
import { artboardRenderer } from '../support/artboard.mjs';
import { fillField, hits, inCanon, lines, openCanon } from '../support/canon.mjs';
import { checkContrast } from '../support/contrast.mjs';
import { Differences, sizeViewport } from '../support/design-page.mjs';
import { boards } from '../support/same-words.mjs';
import { eventually } from '../support/ui.mjs';

const head = {
  app: { names: 'vv-canon-head .names', act: 'vv-canon-head ki-button:last-of-type', field: 'vv-canon-finder ki-input', line: 'vv-canon-reader .row' },
  drawn: { names: 'div:has(> h1)', act: 'ki-button', field: 'label', line: '.pk-line' },
  read: ({ names, act, field, line }, { box }) => ({
    'where the names start': box(names).left - box(line).left,
    'where the action ends': box(line).right - box(act).right,
    'where the field ends': box(line).right - box(field).right,
  }),
};

/** «Versiones» came to the head after the board: it stands before the action, and «Sin IA» beside the one thing it explains. */
const besideTheAction = async ({ browser }) => {
  const found = await browser.execute(() => {
    const box = (selector) => document.querySelector(`vv-canon-head ${selector}`).getBoundingClientRect();
    return { apart: box('.vv-ai-tag').left - box('ki-button').right, tag: box('ki-button:last-of-type').left - box('.vv-ai-tag').right };
  });
  assert.deepEqual({ apart: Math.round(found.apart), tag: Math.round(found.tag) }, { apart: 16, tag: 4 });
};

/** The lines that say «llave»: one of NORA, one of IRIS to NORA. */
const search = async ({ browser }) => {
  await fillField(browser, 'Qué dice', 'llave');
  await browser.execute(() => document.querySelector('vv-canon-finder ki-input').dispatchEvent(new KeyboardEvent('keydown', { key: 'Enter', bubbles: true })));
  await eventually(() => hits(browser), (found) => found.length === 2, { message: 'the lines that say «llave»' });
};

const found = {
  app: { line: '.hit .line', who: '.hit .who', said: '.hit .said', number: '.hit .at' },
  drawn: { line: '.pk-line', who: '.pk-line .pk-who', said: '.pk-line > span:nth-child(2)', number: '.pk-line .pk-n' },
  read: ({ line, who, said, number }, { box, words, css }) => ({
    'how high a line is': box(line).height,
    'the rule over it': `${css(line, 'borderTopWidth')} ${css(line, 'borderTopColor')}`,
    'where the name starts': words([...who.childNodes].find((node) => node.nodeType === Node.TEXT_NODE) ? who : who.lastChild).left - box(line).left,
    'where what is said starts': words(said).left - box(line).left,
    'where the number ends': box(line).right - words(number).right,
    'the name': [css(who, 'fontSize'), css(who, 'fontWeight'), css(who, 'color')].join(' '),
    'what is said': [css(said, 'fontFamily').split(',')[0].replaceAll('"', ''), css(said, 'fontSize'), css(said, 'lineHeight'), css(said, 'color')].join(' '),
    'the number': [css(number, 'fontSize'), css(number, 'color'), css(number, 'fontVariantNumeric')].join(' '),
  }),
};

boards('canon-8 · the head and what a search finds', (appearance, work) => inCanon((browser) => work({ browser }), { appearance }), [
  { go: async ({ browser }) => {
    await openCanon(browser);
    await eventually(() => lines(browser), (shown) => shown.length === 5, { message: 'the document' });
  }, board: 'Canon', within: 'vv-canon .reading', drawnWithin: 'main > div', least: 1, measures: head },
  { go: besideTheAction },
  { go: search, board: 'Canon', within: 'vv-canon .reading', drawnWithin: 'main > div', least: 1, measures: found },
]);

function measureSystem() {
  const main = document.querySelector('vv-canon main') ?? document.querySelector('main');
  const style = getComputedStyle(main);
  return { paper: style.backgroundColor };
}

function measureSearch() {
  const input = document.querySelector('vv-canon-finder ki-input').shadowRoot.querySelector('input');
  const count = document.querySelector('vv-canon-finder .count');
  const rect = (element) => element.getBoundingClientRect();
  const rule = document.querySelector('vv-canon-reader .row');
  return {
    placeholder: input.placeholder, ink: getComputedStyle(input, '::placeholder').color, count: getComputedStyle(count).color,
    fieldEnd: Math.round(rect(document.querySelector('vv-canon-finder ki-input')).right), ruleEnd: Math.round(rect(rule).right),
  };
}

const channels = (color) => color.match(/[\d.]+/g).slice(0, 3).map(Number);
const luminance = (color) => channels(color).reduce((sum, value, at) => sum + value * [0.2126, 0.7152, 0.0722][at], 0);

function measureType() {
  const own = (element) => getComputedStyle(element);
  const said = own(document.querySelector('vv-canon-reader .said'));
  const who = own(document.querySelector('vv-canon-reader .who'));
  const heading = own(document.querySelector('vv-canon h1'));
  return {
    saidFont: said.fontFamily.split(',')[0], saidSize: said.fontSize,
    whoFont: who.fontFamily.split(',')[0], whoWeight: who.fontWeight, whoTransform: who.textTransform,
    headingFont: heading.fontFamily.split(',')[0], headingSize: heading.fontSize,
  };
}

for (const [appearance, prefix] of [['light', ''], ['dark', 'Oscuro']]) {
  test(`canon-8 · Canon uses the canvas's paper and type in ${appearance}, and every text is readable`, async () => {
    const renderer = await artboardRenderer();
    try {
      const drawn = await (await renderer.render(`${prefix}Canon`)).page.evaluate(measureSystem);
      await inCanon(async (browser) => {
        await sizeViewport(browser, 1440, 900);
        await openCanon(browser);
        await eventually(() => lines(browser), (shown) => shown.length === 5, { message: 'the document' });
        const scheme = await browser.execute(() => matchMedia('(prefers-color-scheme: dark)').matches);
        assert.equal(scheme, appearance === 'dark', 'the web view is in the asked appearance');
        const app = await browser.execute(measureSystem);
        const differences = new Differences(`Canon in ${appearance}`);
        for (const [name, expected] of Object.entries(drawn)) differences.equal(name, app[name], expected);
        differences.assertNone();
        const type = await browser.execute(measureType);
        assert.notEqual(type.saidFont, type.headingFont, 'a transcript is read in the interface face, the heading in the prose face');
        assert.equal(type.saidFont, type.whoFont, 'what is said and who says it share the interface face');
        assert.equal(type.saidSize, '14px');
        assert.equal(type.whoTransform, 'none', 'who speaks is no longer in capitals');
        // T30 (polish 5): the field asks in one «…», in an ink quieter than the count beside it, and the rules end where it ends.
        const search = await browser.execute(measureSearch);
        assert.equal(search.placeholder, 'Qué dice…', 'one ellipsis character, never three dots');
        assert.ok(Math.abs(luminance(search.ink) - luminance(app.paper)) < Math.abs(luminance(search.count) - luminance(app.paper)), `the placeholder (${search.ink}) is quieter than the count (${search.count}), so it never reads as typed text`);
        assert.equal(search.ruleEnd, search.fieldEnd, 'the rules of the lines end where the field ends');
        await checkContrast(browser, 'Canon', ['La noche de las luces', 'Documentos', 'Te dejé la llave en el muelle.', 'Episodio 1', 'Añadir material']);
      }, { appearance });
    } finally {
      await renderer.close();
    }
  });
}
