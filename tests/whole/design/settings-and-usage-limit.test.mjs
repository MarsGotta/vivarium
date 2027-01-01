// gdd:settings-1, settings-4, settings-5, settings-6, reveal-in-finder-1 — Ajustes reads as Ajustes and the cells of
// AjustesSecciones draw it, and the usage-limit notice as its cell of EstadosRevision, in light and dark.
import assert from 'node:assert/strict';
import { launchApp } from '../support/app.mjs';
import { fakeClaude, pressRead, waitForNotice } from '../support/claude-review.mjs';
import { openPart2, withConsistency } from '../support/consistency.mjs';
import { checkContrast } from '../support/contrast.mjs';
import { goToReview } from '../support/claude-review.mjs';
import { makeReviewSpace } from '../support/review-comments.mjs';
import { boards } from '../support/same-words.mjs';
import { goToSection, healthRowsSeen, installCodex, loadedModels, openSection, press } from '../support/settings.mjs';
import { removeSpace } from '../support/space.mjs';
import { eventually, waitForLibrary } from '../support/ui.mjs';

/** The cells draw each panel's heading smaller than the whole screen, Ajustes.dc.html, draws its own. */
const HEADING = 'Ajustes.dc.html, the whole screen, draws the heading of a section at the larger size';

/** AjustesSecciones sets its frames a size smaller than the newer boards of the window do, where the small size is 13px
 * (`--vv-text-sm` of Ajustes); a cell's surface says nothing either. */
const SMALLER = ['size', 'surface'];

const settings = async (appearance, work) => {
  const space = makeReviewSpace();
  const claude = fakeClaude();
  installCodex(claude);
  let app;
  try {
    app = await launchApp(space, { appearance, env: claude.env });
    await waitForLibrary(app.browser);
    await work({ app, browser: app.browser, appearance });
  } finally {
    await app?.close();
    claude.close();
    removeSpace(space);
  }
};

/** The glyph of the section that is open, which the words do not colour. */
const chosenIcon = {
  app: { icon: 'nav .vv-row[aria-current="page"] ki-icon' },
  drawn: { icon: '.vv-row[aria-current="page"] ki-icon' },
  read: ({ icon }, { css }) => ({ 'the icon of the chosen section': css(icon, 'color') }),
};

/** The row of «Pulir mi voz»: the rule above it, and its switch, small, at the end of the line. */
const polishRow = {
  app: { row: '.line:has(ki-switch)', toggle: 'ki-switch', track: 'ki-switch >>> [part="track"]' },
  drawn: { row: '.st-line:has(ki-switch)', toggle: 'ki-switch', track: 'ki-switch >>> [part="track"]' },
  read: ({ row, toggle, track }, { box, css }) => ({
    'the rule above the row': css(row, 'borderTopWidth'),
    'the height of the row': box(row).height,
    'from the switch to the end of the row': box(row).right - box(toggle).right,
    'the width of the switch': box(track).width,
  }),
};

const section = async (browser, name, sentence) => {
  await goToSection(browser, name, sentence);
};

boards('settings-1, settings-4, settings-5 · Ajustes', settings, [
  { go: async ({ browser }) => {
    await openSection(browser, 'Modelos y salud', 'Qué modelo hace cada tarea');
    await loadedModels(browser);
    // Every section row draws its glyph: an icon that is not registered stays an empty element.
    assert.deepEqual(await browser.execute(() => [...document.querySelectorAll('nav[aria-label] ki-icon')]
      .filter((icon) => !icon.shadowRoot?.querySelector('svg')).map((icon) => icon.getAttribute('name'))), [], 'every settings row shows its glyph');
    // Salud del proyecto is a ki-list of ki-list-item rows, as Ajustes.dc.html draws it.
    await eventually(() => browser.execute(() => Boolean(document.querySelector('vv-health-settings ki-list ki-list-item ki-status[slot="start"]'))),
      Boolean, { message: 'the health checks as list items with a leading status' });
    await browser.execute(() => document.querySelector('vv-health-settings').scrollIntoView({ block: 'start' }));
    await healthRowsSeen(browser);
    await eventually(() => browser.execute(() => document.getAnimations().every((animation) => animation.playState !== 'running' || animation.effect.getTiming().iterations === Infinity)),
      Boolean, { message: 'the rows faded in' });
    await checkContrast(browser, 'Modelos y salud', ['Ajustes', 'Modelos y salud', 'Qué modelo hace cada tarea', 'Chat', 'Claude',
      'Salud del proyecto', 'Se mira sin IA. Nunca impide escribir.']);
    }, board: 'Ajustes', within: 'body', least: 6, measures: chosenIcon,
    // The board draws one select for each task, labelled with its name; the app, a row for each with its model and its effort.
    // The selects and the rows are left to their journeys; the rest of the window is compared.
    without: '.task', drawnWithout: 'ki-select',
    // The dark twin of the board does not give Kimen's own face to the Kimen pieces, as the light one does.
    ignoring: ['family'],
    but: { 'Se mira sin IA. Nunca impide escribir.': 'this board keeps the small size at 12px; the newer ones of the window, and settings-9, read it at 13' } },
  { go: async ({ browser }) => {
    await section(browser, 'Conexiones', 'Vivarium nunca lee ni guarda las credenciales');
    await eventually(() => browser.execute(() => document.querySelectorAll('.panel .status').length >= 3 && !document.querySelector('.panel ki-status[tone="info"]')), Boolean, { message: 'Claude, Codex and the dictation shown' });
    await checkContrast(browser, 'Conexiones', ['Conexiones', 'Claude', 'Codex', 'Conectada', 'Desconectar']);
  }, board: 'AjustesSecciones', cell: 'Conexiones', within: 'vv-connections-settings', drawnWithout: '.vv-eyebrow', ignoring: SMALLER, but: { 'Conexiones': HEADING }, least: 5 },
  { go: async ({ browser, appearance }) => {
    await section(browser, 'Apariencia', 'Letra del texto');
    // The artboard draws the theme that matches its own appearance.
    const theme = appearance === 'dark' ? 'Oscuro' : 'Claro';
    await press(browser, 'Tema', theme);
    await eventually(() => browser.execute((name) => document.querySelector('ki-segmented-control[label="Tema"] .chosen')?.textContent.trim() === name, theme),
      Boolean, { message: 'the theme chosen' });
    await checkContrast(browser, 'Apariencia', ['Apariencia', 'Tema', 'Letra del texto', 'Ancho del texto', 'Tamaño', 'Literata', 'Estrecho']);
  // The board draws three sizes; since 27 December the author moves a slider in their place, which since 29 December moves the whole app.
  }, board: 'AjustesSecciones', cell: 'Apariencia', within: 'vv-appearance-settings', without: 'ki-slider', drawnWithout: '.vv-eyebrow', ignoring: SMALLER, but: { 'Apariencia': HEADING }, least: 10 },
  { go: async ({ browser }) => {
    await section(browser, 'Espacio de autoría', 'Elegir otra carpeta…');
    assert.ok(await browser.execute(() => [...document.querySelectorAll('vv-space-settings .line')].some((line) =>
      line.textContent.includes('Versiones') && line.textContent.includes('Se guardan en esta carpeta') && line.querySelector('ki-status[tone="success"]'))),
    'the Versiones row with its green status is drawn');
    // reveal-in-finder-1: the Carpeta line carries the quiet button the artboard draws.
    assert.ok(await browser.execute(() => [...document.querySelectorAll('vv-space-settings .line')].some((line) =>
      line.textContent.includes('Carpeta') && line.querySelector('ki-button[variant="quaternary"]')?.textContent.trim() === 'Mostrar en el Finder')),
    'the Carpeta line shows «Mostrar en el Finder»');
    await checkContrast(browser, 'Espacio de autoría', ['Carpeta', 'Mostrar en el Finder', 'Cambiar de espacio', 'Elegir otra carpeta…', 'Todo es Markdown']);
  }, board: 'AjustesSecciones', cell: 'Espacio de autoría', within: 'vv-space-settings', drawnWithout: '.vv-eyebrow', ignoring: SMALLER, but: { 'Espacio de autoría': HEADING }, least: 7 },
  { go: ({ browser }) => section(browser, 'Voz', 'Pulir mi voz'),
    board: 'AjustesSecciones', cell: 'Voz', within: 'vv-voice-settings', drawnWithout: '.vv-eyebrow', ignoring: SMALLER, but: { 'Voz': HEADING }, least: 4, measures: polishRow,
    must: ['Al cerrar un ciclo, la IA propone acercar tu voz actual a la ideal, siempre con pasajes tuyos. Tú decides cada cambio.',
      'Tu voz se edita en su propia página', 'Abrir Tu voz'] },
]);

boards('settings-6 · the usage-limit notice', (appearance, work) => withConsistency({ appearance, failure: 'limit-craft' }, (browser) => work({ browser })), [
  { go: async ({ browser }) => {
    await openPart2(browser);
    await goToReview(browser);
    await pressRead(browser);
    await waitForNotice(browser, 'La lectura se detuvo en Escritura');
    assert.equal(await browser.execute(() => document.querySelector('vv-reading-notice ki-alert').getAttribute('tone')), 'warning');
  }, board: 'EstadosRevision', cell: 'E06 · Límite de uso mientras lee', within: 'vv-reading-notice > *', least: 2, ignoring: ['family', 'surface'] },
  // Measured once the notice has finished fading in.
  { go: ({ browser }) => checkContrast(browser, 'the usage-limit notice', ['La lectura se detuvo', 'Claude llegó a su límite de uso.', 'Seguir con Codex', 'Más tarde']) },
]);
