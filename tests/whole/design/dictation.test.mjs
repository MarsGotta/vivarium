// gdd:dictate-6 — Dictation as the artboards draw it, in both appearances: the dictation card (offered, in
// progress, interrupted), the bottom bar's button, the notice while dictating, the notice for the missing
// model and the dictation settings, each compared with the drawing, without anything that does not work.
import assert from 'node:assert/strict';
import { test } from 'node:test';
import { artboardRenderer } from '../support/artboard.mjs';
import { sizeViewport } from '../support/design-page.mjs';
import { BUTTON, MISSING, PILL, STOP_BUTTON, dictationApp, makePartSpace, modelFolder, openConnections, openPart, serveModel } from '../support/dictation.mjs';
import { openSettings } from '../support/appearance.mjs';
import { removeSpace } from '../support/space.mjs';
import { closeWork, eventually, page, waitForLibrary } from '../support/ui.mjs';

// What is drawn, read the same way in the drawing and in the app. Numbers of megabytes are not compared: the
// drawing says 610 MB and the checks serve a model of 3 MB.
function leaves(root, { skip = [] } = {}) {
  const flat = (text) => text.replace(/\s+/g, ' ').trim().replace(/\d+(?= de \d+ MB)/g, 'N').replace(/\d+ MB/g, 'N MB');
  const pick = (element, keys) => keys.map((key) => getComputedStyle(element)[key]);
  const box = (element) => {
    const { width, height } = element.getBoundingClientRect();
    return [Math.round(width * 10) / 10, Math.round(height * 10) / 10];
  };
  const own = (element) => flat([...element.childNodes].filter((node) => node.nodeType === 3).map((node) => node.data).join(' '));
  const found = [];
  const visit = (element) => {
    const isKimen = element.localName.startsWith('ki-');
    const text = isKimen ? flat(element.textContent) : own(element);
    const marked = element.getAttribute('aria-hidden') === 'true' && element.localName !== 'ki-icon' || element.classList.contains('vv-kbd');
    if ((isKimen || text || marked) && !skip.includes(text)) {
      found.push({
        tag: isKimen ? element.localName : 'text',
        text: element.localName === 'ki-icon' || element.localName === 'ki-progress' || element.localName === 'ki-status' ? '' : text,
        attributes: ['variant', 'size', 'tone', 'label', 'value', 'name'].map((name) => element.getAttribute(name)),
        box: box(element),
        style: pick(element, ['color', 'fontSize', 'fontWeight', 'lineHeight', 'backgroundColor', 'borderRadius', 'boxShadow', 'columnGap', 'rowGap', 'paddingTop', 'paddingLeft']),
      });
    }
    if (!isKimen) for (const child of element.children) visit(child);
  };
  visit(root);
  return found;
}

function cardOf(name) {
  return [...document.querySelectorAll('ki-card')].find((card) => card.textContent.includes(name));
}

const measureCard = (name, skip) => {
  const card = cardOf(name);
  const { width, height } = card.getBoundingClientRect();
  return { card: [width, Math.round(height)], variant: card.getAttribute('variant'), leaves: leaves(card.firstElementChild, { skip }) };
};

function measureBar() {
  const bar = document.querySelector('footer');
  const button = bar.querySelector('ki-icon-button[label="Dictar"], ki-icon-button[label="Detener el dictado"]');
  const group = button.parentElement;
  const end = (element) => Math.round((bar.getBoundingClientRect().right - element.getBoundingClientRect().right) * 10) / 10;
  const { height } = bar.getBoundingClientRect();
  return { bar: Math.round(height), fromEnd: end(group), group: leaves(group), icon: button.querySelector('ki-icon').getAttribute('name') };
}

function measurePill(text) {
  const pill = [...document.querySelectorAll('.vv-pop[role="status"]')].find((item) => item.textContent.includes(text));
  const { width, height } = pill.getBoundingClientRect();
  const css = getComputedStyle(pill);
  return {
    box: [Math.round(width), Math.round(height)],
    style: [css.display, css.alignItems, css.columnGap, css.paddingTop, css.paddingRight, css.paddingBottom, css.paddingLeft,
      css.borderRadius, css.backgroundColor, css.boxShadow],
    leaves: leaves(pill),
  };
}

function measureMissing() {
  const status = [...document.querySelectorAll('ki-status')].find((item) => item.parentElement.textContent.includes('Modelo de dictado sin descargar'));
  const row = status.parentElement;
  const pop = row.parentElement;
  const css = getComputedStyle(pop);
  const rowCss = getComputedStyle(row);
  return {
    pop: [css.width, css.paddingTop, css.paddingLeft, css.borderRadius, css.backgroundColor, css.boxShadow],
    row: [rowCss.display, rowCss.alignItems, rowCss.columnGap, rowCss.paddingTop, rowCss.paddingLeft, rowCss.fontSize, rowCss.lineHeight, row.getBoundingClientRect().height],
    leaves: leaves(row),
  };
}

function measureSettings() {
  const heading = [...document.querySelectorAll('h2')].find((item) => item.textContent.trim() === 'Dictado');
  const frame = heading.parentElement;
  const css = (element) => [getComputedStyle(element).fontSize, getComputedStyle(element).fontWeight, getComputedStyle(element).lineHeight];
  // The rows of the shortcut and of the language are components of their own, laid out as if they were the panel's own children.
  const children = [...frame.children].flatMap((child) => (child.localName.startsWith('vv-') ? [...child.children] : [child]));
  const lines = children.filter((child) => child !== heading && child.localName !== 'span');
  return {
    heading: [heading.textContent.trim(), ...css(heading)],
    lines: lines.map((line) => ({ height: Math.round(line.getBoundingClientRect().height * 10) / 10, border: getComputedStyle(line).borderTopWidth, leaves: leaves(line) })),
    note: children.filter((child) => child.localName === 'span').map((child) => [child.textContent.trim(), ...css(child)]),
  };
}

// Corrected for the owner decision of 2026-12-11 (S1, S2: dictation-settings-1 and dictation-settings-4): «Cambiar» and the
// «Idioma» row now work, so they are compared with the drawing like the rest. The drawn «Español» is plain text and ours is
// the select of the languages the model understands (24 px tall), so that row's value and height are not compared: its label is.
// The window of Ajustes sets its small text a size larger than the cell does, and its heading as large as
// Ajustes.dc.html draws it (settings-and-usage-limit), so of the heading and the note only the words are held.
const settingsLines = (measured) => ({
  ...measured,
  heading: measured.heading.slice(0, 1),
  note: measured.note.map(([words]) => words),
  lines: measured.lines.map((line) => {
    const language = line.leaves.some((leaf) => leaf.text === 'Idioma');
    return { height: language ? null : line.height, border: line.border, texts: language ? ['Idioma'] : line.leaves.map((leaf) => leaf.text) };
  }),
});

/** Every place two measures differ, as `path: actual, drawn`. */
function differences(actual, drawn, at = '') {
  if (actual && drawn && typeof actual === 'object' && typeof drawn === 'object') {
    const keys = new Set([...Object.keys(actual), ...Object.keys(drawn)]);
    return [...keys].flatMap((key) => differences(actual[key], drawn[key], `${at}.${key}`));
  }
  return actual === drawn ? [] : [`${at}: ${JSON.stringify(actual)}, drawn ${JSON.stringify(drawn)}`];
}

const same = (name, actual, drawn) => assert.deepEqual(differences(actual, drawn), [], `${name} differs from the drawing`);

// The functions run in the page, so each one is sent with the helpers it uses, as source.
const HELPERS = [leaves, cardOf].map((helper) => helper.toString()).join('\n');
const inPage = (fn) => `${HELPERS}\nreturn (${fn.toString()}).apply(null, arguments);`;
const inDrawing = (fn, args) => `(function () { ${inPage(fn)} }).apply(null, ${JSON.stringify(args)})`;

for (const [appearance, prefix] of [['light', ''], ['dark', 'Oscuro']]) {
  test(`dictate-6 · the dictation card, bar button, notices and settings match the ${appearance} artboards`, async (t) => {
    const renderer = await artboardRenderer();
    t.after(() => renderer.close());
    // The drawing says 610 MB and the checks serve 3 MB; the drawing is read with the sizes of the served model so that
    // its lines wrap where ours do. Nothing else of it changes.
    const named = async (artboard, fn, ...args) => {
      const { page: drawing } = await renderer.render(`${prefix}${artboard}`, { height: 2200 });
      await drawing.evaluate(() => {
        const texts = document.createTreeWalker(document.body, NodeFilter.SHOW_TEXT);
        for (let node = texts.nextNode(); node; node = texts.nextNode()) {
          node.data = node.data.replace('380 de 610 MB', '1 de 3 MB').replace(/610 MB/g, '3 MB').replace('Dictando en la parte (III)', 'Dictando en la parte (II)');
        }
      });
      return drawing.evaluate(inDrawing(fn, args));
    };
    const offered = await named('ConexionesVacia', measureCard, 'Dictado local');
    const progress = await named('Bienvenida', measureCard, 'Dictado local');
    const interrupted = await named('EstadosConexiones', measureCard, 'Dictado local');
    // The bar is the piece every screen of the redesign imports, drawn on its own board, BarraEstado. That board has no
    // dark twin, and the bars of the dark screens draw no button: in the dark its colours are left to the contrast checks.
    const { page: barDrawing } = await renderer.render('BarraEstado', { height: 2200 });
    const bar = await barDrawing.evaluate(inDrawing(measureBar, []));
    const colourless = (measured) => (appearance === 'light' ? measured
      : { ...measured, group: measured.group.map(({ style, ...leaf }) => leaf) });
    const pill = await named('MenusEscribir', measurePill, 'Dictando en');
    const missing = await named('EstadosEditor', measureMissing);
    const settings = settingsLines(await named('AjustesSecciones', measureSettings));

    const server = await serveModel({ slow: true });
    const model = modelFolder(server.manifest());
    const space = makePartSpace();
    const app = await dictationApp(space, model, { appearance });
    t.after(async () => { await app.close(); await server.close(); model.remove(); removeSpace(space); });
    const { browser } = app;
    await sizeViewport(browser, 1440, 900);
    await waitForLibrary(browser);

    // The card offered, in progress and interrupted.
    await openConnections(browser);
    const shown = (...args) => browser.execute(inPage(measureCard), ...args);
    same('the offered card', await shown('Dictado local'), offered);
    await page(browser, 'click', 'Descargar');
    await eventually(() => shown('Dictado local'), (card) => card.leaves.some((leaf) => leaf.text === 'Pausar'), { message: 'the card in progress' });
    await eventually(() => browser.execute(() => document.querySelector('vv-dictation-card ki-progress').getAttribute('value')), (value) => Number(value) >= 30);
    // The drawing shows 62 %: only what is drawn is compared, which is its shape and not the percentage.
    const going = await shown('Dictado local');
    going.leaves.forEach((leaf) => { if (leaf.tag === 'ki-progress') leaf.attributes[4] = 'v'; });
    progress.leaves.forEach((leaf) => { if (leaf.tag === 'ki-progress') leaf.attributes[4] = 'v'; });
    same('the card in progress', going, progress);
    await page(browser, 'click', 'Pausar');
    await eventually(() => shown('Dictado local'), (card) => card.leaves.some((leaf) => leaf.text === 'Reanudar'), { message: 'the interrupted card' });
    const stopped = await shown('Dictado local');
    // The drawing's cell is a third of the page wide, the card in the app is the column's: only the heights are compared.
    for (const card of [stopped, interrupted]) {
      card.leaves.forEach((leaf) => { if (leaf.tag === 'ki-progress') leaf.attributes[4] = 'v'; leaf.box[0] = 0; });
      card.card[0] = 0;
    }
    same('the interrupted card', stopped, interrupted);
    await page(browser, 'click', 'Reanudar');
    await eventually(() => browser.execute(() => document.querySelector('vv-dictation-card').innerText), (text) => /Descargado/.test(text), { timeout: 30_000 });
    await page(browser, 'click', 'Seguir sin IA');

    // The bottom bar's button and the notice while dictating.
    await openPart(browser);
    same('the bottom bar', colourless(await browser.execute(inPage(measureBar))), colourless(bar));
    await page(browser, 'caret', -1, 'end');
    await page(browser, 'click', BUTTON, 'statusBar');
    await eventually(() => page(browser, 'find', PILL), (hits) => hits.length > 0);
    same('the notice while dictating', await browser.execute(inPage(measurePill), 'Dictando en'), pill);
    assert.equal((await page(browser, 'find', STOP_BUTTON, 'statusBar')).length, 1);
    await page(browser, 'click', STOP_BUTTON, 'statusBar');
    await eventually(() => page(browser, 'find', PILL), (hits) => hits.length === 0);

    // The settings, and the notice once the model is deleted there.
    await closeWork(browser);
    const main = (await browser.getWindowHandle());
    await openSettings(browser, 'Apariencia');
    await page(browser, 'click', 'Dictado');
    await eventually(() => page(browser, 'find', 'Borrar'), (hits) => hits.length > 0);
    same('the settings', settingsLines(await browser.execute(inPage(measureSettings))), settings);
    await page(browser, 'click', 'Borrar');
    await eventually(() => page(browser, 'find', 'Descargar'), (hits) => hits.length > 0);
    await browser.switchToWindow(main);
    await openPart(browser);
    await page(browser, 'click', BUTTON, 'statusBar');
    await eventually(() => page(browser, 'shownWords', null), (words) => words.includes(MISSING));
    same('the missing-model notice', await browser.execute(inPage(measureMissing)), missing);
  });
}
