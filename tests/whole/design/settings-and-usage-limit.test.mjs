// gdd:settings-1, settings-4, settings-5, settings-6, reveal-in-finder-1
import assert from 'node:assert/strict';
import { test } from 'node:test';
import { launchApp } from '../support/app.mjs';
import { artboardRenderer } from '../support/artboard.mjs';
import { checkContrast } from '../support/contrast.mjs';
import { sizeViewport } from '../support/design-page.mjs';
import { fakeClaude, startReview, waitForText } from '../support/claude-review.mjs';
import { openComments, makeReviewSpace } from '../support/review-comments.mjs';
import { goToSection, installCodex, loadedModels, openSection, press } from '../support/settings.mjs';
import { removeSpace } from '../support/space.mjs';
import { eventually, page, waitForLibrary } from '../support/ui.mjs';

// Where two measured values differ, one path to each difference: what a failed comparison reports.
function differences(actual, drawn, at = '') {
  if (actual === drawn) return [];
  if (typeof actual !== 'object' || typeof drawn !== 'object' || actual === null || drawn === null) {
    return [`${at}: the app has ${JSON.stringify(actual)}, the artboard ${JSON.stringify(drawn)}`];
  }
  return [...new Set([...Object.keys(actual), ...Object.keys(drawn)])].flatMap((key) => differences(actual[key], drawn[key], `${at}.${key}`));
}

function same(actual, drawn, what) {
  assert.deepEqual(differences(actual, drawn), [], what);
}

// What a drawn element and its app twin are measured by, read the same way in the app and on the artboard.
function measures(selectors) {
  const look = (element) => {
    const css = getComputedStyle(element);
    const icon = element.querySelector('ki-icon');
    const box = element.getBoundingClientRect();
    return {
      text: element.textContent.replace(/\s+/g, ' ').trim(),
      color: css.color, background: css.backgroundColor, fontSize: css.fontSize, fontWeight: css.fontWeight,
      fontFamily: css.fontFamily, lineHeight: css.lineHeight, radius: css.borderTopLeftRadius,
      gap: [css.rowGap, css.columnGap], padding: [css.paddingTop, css.paddingRight, css.paddingBottom, css.paddingLeft],
      border: [css.borderTopWidth, css.borderTopColor], height: Math.round(box.height),
      icon: icon && [icon.getAttribute('name') ?? icon.name, getComputedStyle(icon).width, getComputedStyle(icon).color],
      variant: element.getAttribute('variant'), size: element.getAttribute('size'), tone: element.getAttribute('tone'),
      pressed: element.getAttribute('aria-pressed'),
    };
  };
  const found = (selector) => [...document.querySelectorAll(selector)];
  return Object.fromEntries(Object.entries(selectors).map(([name, selector]) => [name, found(selector).map(look)]));
}

// The rows of a panel, found by its title on the artboard (.st-frame) and in the app (.panel).
function panel(title) {
  const root = [...document.querySelectorAll('.st-frame, .panel')].find((frame) => frame.querySelector('h2')?.textContent.trim() === title);
  const look = (element) => {
    const css = getComputedStyle(element);
    return {
      text: element.textContent.replace(/\s+/g, ' ').trim(), color: css.color, fontSize: css.fontSize, fontWeight: css.fontWeight,
      fontFamily: element.localName.startsWith('ki-') ? null : css.fontFamily, background: css.backgroundColor, radius: css.borderTopLeftRadius,
      padding: [css.paddingTop, css.paddingRight, css.paddingBottom, css.paddingLeft], gap: css.columnGap,
      border: [css.borderTopWidth, css.borderTopColor], height: Math.round(element.getBoundingClientRect().height),
      variant: element.getAttribute('variant'), size: element.getAttribute('size'), tone: element.getAttribute('tone'),
      pressed: element.getAttribute('aria-pressed'), label: element.getAttribute('aria-label'),
    };
  };
  const lines = [...root.querySelectorAll('.st-line, .line')].map((line) => ({
    line: look(line),
    name: (line.querySelector('strong')?.textContent ?? '').trim(),
    label: look(line.firstElementChild.localName === 'ki-icon' ? line.children[1] : line.firstElementChild),
    segments: [...line.querySelectorAll('.st-seg, .seg')].map((group) => ({ group: look(group), buttons: [...group.querySelectorAll('button')].map(look) })),
    buttons: [...line.querySelectorAll('ki-button')].map(look),
    statuses: [...line.querySelectorAll('ki-status')].map(look),
  }));
  return { title: look(root.querySelector('h2')), frame: look(root), lines };
}

/** The panel of the app and the artboard's, line by line: each line the app draws is as drawn. */
function samePanel(actual, drawn, title, { extra = [], stateful = [] } = {}) {
  same(actual.title, drawn.title, `${title}: the title`);
  for (const line of actual.lines) {
    // A line the artboard does not draw (the local dictation model beside the connections) is checked by its own feature.
    if (extra.includes(line.label.text)) continue;
    // A connection is named by its bold name: the rest of its label (its size, its state) comes from the data of each side.
    const twin = drawn.lines.find((candidate) => (line.name ? candidate.name === line.name : candidate.label.text === line.label.text));
    assert.ok(twin, `${title}: the artboard draws "${line.label.text}"`);
    same({ ...line.line, text: '', height: 0 }, { ...twin.line, text: '', height: 0 }, `${title}: the line "${line.label.text}"`);
    same({ ...line.label, text: '', height: 0 }, { ...twin.label, text: '', height: 0 }, `${title}: its label`);
    // The artboard draws Codex with its session expired; the app, connected: only its frame and label are compared.
    if (stateful.includes(line.label.text) || stateful.includes(line.name)) continue;
    same(line.segments, twin.segments, `${title}: its choices`);
    same(line.buttons, twin.buttons.slice(0, line.buttons.length), `${title}: its buttons`);
    same(line.statuses, twin.statuses.slice(0, line.statuses.length), `${title}: its status`);
  }
}

for (const [appearance, prefix] of [['light', ''], ['dark', 'Oscuro']]) {
  test(`settings-1, settings-4, settings-5 · Settings matches the ${appearance} artboards and keeps its contrast`, async (t) => {
    const space = makeReviewSpace();
    const claude = fakeClaude();
    installCodex(claude);
    const renderer = await artboardRenderer();
    const app = await launchApp(space, { appearance, env: claude.env });
    t.after(async () => {
      await app.close();
      await renderer.close();
      claude.close();
      removeSpace(space);
    });
    const { browser } = app;
    await sizeViewport(browser, 1440, 900);
    await waitForLibrary(browser);

    const frame = (await renderer.render(`${prefix}Ajustes`)).page;
    const sectionsBoard = (await renderer.render(`${prefix}AjustesSecciones`, { height: 1500 })).page;
    const drawnFrame = await frame.evaluate(measures, {
      header: 'header', title: 'header > span', main: 'main', row: 'nav .vv-row', heading: 'main h1', section: 'main h2',
      hint: 'main section > div > .vv-meta', task: 'main .aj-task', name: 'main .aj-about > span:first-child',
      about: 'main .aj-about > .vv-meta', select: 'main ki-select',
    });

    await openSection(browser, 'Modelos y salud', 'Qué modelo hace cada tarea');
    await loadedModels(browser);
    const actualFrame = await browser.execute(measures, {
      header: 'header', title: 'header > span', main: 'main', row: 'nav .vv-row', heading: 'main h1', section: 'main h2',
      hint: 'main .head .vv-meta', task: 'main .task', name: 'main .about > .name', about: 'main .about > .vv-meta', select: 'main ki-select',
    });
    for (const part of ['header', 'title', 'main', 'heading', 'section', 'hint', 'name', 'about']) {
      const bare = (item) => ({ ...item, height: 0, text: part === 'main' ? '' : item.text });
      same(actualFrame[part].map(bare), drawnFrame[part].slice(0, actualFrame[part].length).map(bare), `Ajustes: ${part}`);
    }
    // Kimen's dark theme names a typeface of its own for its controls, which the app's styles replace.
    const control = ({ text, fontFamily, ...rest }) => rest;
    // P15 and «Una sola fuente»: one row per task, with its model and its effort; presence-7: «Comprobar quién está» is one.
    same(actualFrame.select.map(control), drawnFrame.select.map(control), 'Ajustes: the selects of every task');
    same(actualFrame.task.map((row) => ({ ...row, text: '' })), drawnFrame.task.map((row) => ({ ...row, text: '' })), 'Ajustes: the rows of the tasks');
    assert.equal(actualFrame.task.length, 8);
    // The window lists the sections that work, as drawn: each row is as its twin on the artboard.
    for (const row of actualFrame.row) {
      const twin = drawnFrame.row.find((candidate) => candidate.text === row.text);
      assert.ok(twin, `the artboard draws the section "${row.text}"`);
      same({ ...row, color: '', icon: row.icon && row.icon.slice(0, 2) }, { ...twin, color: '', icon: twin.icon && twin.icon.slice(0, 2) }, `the section "${row.text}"`);
    }
    // Every section row draws its glyph: an icon that is not registered stays an empty element.
    const emptyIcons = await browser.execute(() => [...document.querySelectorAll('nav[aria-label] ki-icon')]
      .filter((icon) => !icon.shadowRoot?.querySelector('svg')).map((icon) => icon.getAttribute('name')));
    assert.deepEqual(emptyIcons, [], 'every settings row shows its glyph');
    // Salud del proyecto is a ki-list of ki-list-item rows, as Ajustes.dc.html draws it.
    await eventually(() => browser.execute(() => Boolean(document.querySelector('vv-health-settings ki-list ki-list-item ki-status[slot="start"]'))),
      Boolean, { message: 'the health checks as list items with a leading status' });
    // Corrected for the live checks (project-health-live-2, owner decision of 2026-12-11): the rows for the connections and the
    // dictation arrive a moment after the first ones, and a row that has just come in is still fading in until it is looked at.
    // The one list of the tasks (P15) is longer than the window: the health is read where the section scrolls to it.
    await browser.execute(() => document.querySelector('vv-health-settings').scrollIntoView({ block: 'start' }));
    await eventually(() => page(browser, 'shownText', null), (shown) => /Modelo (sin descargar|descargado)\./.test(shown), { message: 'the live health rows' });
    await checkContrast(browser, 'Modelos y salud', ['Ajustes', 'Modelos y salud', 'Qué modelo hace cada tarea', 'Chat', 'Consistencia', 'Claude',
      'Salud del proyecto', 'Comprobaciones sin IA. Nunca impiden escribir.']);

    await goToSection(browser, 'Conexiones', 'Vivarium nunca lee ni guarda tus credenciales');
    await eventually(() => browser.execute(() => document.querySelectorAll('.panel .status').length >= 3 && !document.querySelector('.panel ki-status[tone="info"]')), Boolean, { message: 'Claude, Codex and the dictation shown' });
    // PropEstados cell 8: the three connections are always there, each with its state; the artboard draws them as they stand when
    // nothing is installed, so the lines are compared by their frame and label and the state of each by its own journey.
    samePanel(await browser.execute(panel, 'Conexiones'), await sectionsBoard.evaluate(panel, 'Conexiones'), 'Conexiones',
      { stateful: ['Claude', 'Codex', 'Dictado local'] });
    await checkContrast(browser, 'Conexiones', ['Conexiones', 'Claude', 'Codex', 'Conectada', 'Desconectar']);

    await goToSection(browser, 'Apariencia', 'Letra del texto');
    // The artboard draws the theme that matches its own appearance.
    await press(browser, 'Tema', appearance === 'dark' ? 'Oscuro' : 'Claro');
    await eventually(() => browser.execute((name) => document.querySelector('[aria-label="Tema"] [aria-pressed="true"]').textContent.trim() === name,
      appearance === 'dark' ? 'Oscuro' : 'Claro'), Boolean, { message: 'the theme chosen' });
    samePanel(await browser.execute(panel, 'Apariencia'), await sectionsBoard.evaluate(panel, 'Apariencia'), 'Apariencia');
    await checkContrast(browser, 'Apariencia', ['Apariencia', 'Tema', 'Letra del texto', 'Ancho del texto', 'Tamaño', 'Literata', 'Estrecho', '18']);

    await goToSection(browser, 'Espacio de autoría', 'Elegir otra carpeta…');
    samePanel(await browser.execute(panel, 'Espacio de autoría'), await sectionsBoard.evaluate(panel, 'Espacio de autoría'), 'Espacio de autoría');
    assert.ok(await browser.execute(() => [...document.querySelectorAll('vv-space-settings .line')].some((line) =>
      line.textContent.includes('Versiones') && line.textContent.includes('Se guardan en esta carpeta') && line.querySelector('ki-status[tone="success"]'))),
    'the Versiones row with its green status is drawn');
    // reveal-in-finder-1: the Carpeta line carries the quiet button the artboard draws (its look is compared line by line above).
    assert.ok(await browser.execute(() => [...document.querySelectorAll('vv-space-settings .line')].some((line) =>
      line.textContent.includes('Carpeta') && line.querySelector('ki-button[variant="quaternary"]')?.textContent.trim() === 'Mostrar en el Finder')),
    'the Carpeta line shows «Mostrar en el Finder»');
    await checkContrast(browser, 'Espacio de autoría', ['Carpeta', 'Mostrar en el Finder', 'Cambiar de espacio', 'Elegir otra carpeta…', 'Todo es Markdown']);
  });

  test(`settings-6 · the usage-limit notice matches the ${appearance} artboard and keeps its contrast`, async (t) => {
    const space = makeReviewSpace();
    const claude = fakeClaude({ review: 'limit' });
    installCodex(claude);
    const renderer = await artboardRenderer();
    const app = await launchApp(space, { appearance, env: claude.env });
    t.after(async () => {
      await app.close();
      await renderer.close();
      claude.close();
      removeSpace(space);
    });
    const { browser } = app;
    await sizeViewport(browser, 1440, 900);
    const drawn = (await renderer.render(`${prefix}EstadosRevision`, { height: 2200 })).page;
    const notice = (root) => {
      const alert = document.querySelector(root);
      const buttons = [...alert.querySelectorAll('ki-button')].map((button) => [button.textContent.trim(), button.getAttribute('variant'), button.getAttribute('size'), button.getAttribute('slot')]);
      return [alert.getAttribute('tone'), buttons, getComputedStyle(alert).gap];
    };
    const expected = await drawn.evaluate(notice, 'ki-alert[heading="La revisión se detuvo en la lente Voz"]');
    await openComments(browser);
    await startReview(browser);
    await waitForText(browser, 'Seguir con Codex');
    assert.deepEqual(await browser.execute(notice, 'vv-review-notice ki-alert'), expected);
    await checkContrast(browser, 'the usage-limit notice', ['La revisión se detuvo', 'Claude llegó a su límite de uso.', 'Seguir con Codex', 'Más tarde']);
  });
}
