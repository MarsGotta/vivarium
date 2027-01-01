// The Tidewater work as Métricas needs it: seven written parts, two still to be written and a cast to ask about.
import { launchApp } from './app.mjs';
import { git, makeSpace, removeSpace } from './space.mjs';
import { write } from './maps.mjs';
import { eventually, openView, openWork } from './ui.mjs';

export const CHAPTER = 'tidewater/branches/ep3-harvest-festival/ch-05-iris';
export const ASIDE = 'tidewater/.vivarium/metrics-set-aside.json';
export const partFile = (order) => `${CHAPTER}/part-${order}.md`;

const HARBOUR = [
  'Nora bajó al muelle antes de que abrieran la lonja y contó las barcas amarradas.',
  'El farol seguía encendido junto a la verja, igual que la noche anterior.',
  'La marea había dejado algas sobre los tres primeros escalones del embarcadero.',
  'Desde la ventana se veía el puesto de bombas con la puerta entornada.',
  'Nadie había tocado las redes que se secaban al sol junto al muro.',
  'El reloj de la iglesia marcó las siete sin que se moviera una sola barca.',
  'Nora esperó un rato largo mirando el agua oscura del canal grande.',
];

const PARTS = {
  1: 'Nora miró el agua. Nora volvió a mirar.\n\n—Mira el agua —dijo Nora—. Mira.',
  2: 'Ada y Nora vieron La boya roja en el canal.\n\n—No la toques —dijo Ada.\n\nNora no la tocó.',
  3: HARBOUR.join('\n\n'),
  4: 'Nora contaba las barcas. Las barcas no volvían.\n\n—Faltan dos barcas —dijo Nora.',
  5: 'Nora cerró la puerta. Esperó.\n\n—Mañana —dijo Nora.',
  6: 'Nora escribió una carta larga, la leyó dos veces y la guardó bajo la radio sin firmarla.',
  7: `Theo llegó tarde al muelle.\n\n—Llegas tarde —dijo Nora.\n\nTheo miró el farol y no contestó.`,
};

const ROOTS = {
  'roots/characters/nora.md': 'type: Character\ntitle: Nora',
  'roots/characters/ada.md': 'type: Character\ntitle: Ada',
  'roots/characters/theo.md': 'type: Character\ntitle: Theo',
  'roots/objects/buoy.md': 'type: Object\ntitle: La boya roja',
};

export function writePart(space, order, body, status = 'stable') {
  write(space, partFile(order), `type: Branch\nx-vivarium-level: part\nstatus: ${status}\nx-vivarium-order: ${order}`, body);
}

export function metricasSpace({ parts = 7, roots = ROOTS } = {}) {
  const space = makeSpace();
  for (const [file, header] of Object.entries(roots)) write(space, `tidewater/${file}`, header);
  for (const order of [1, 2, 3, 4, 5, 6, 7]) writePart(space, order, order <= parts ? PARTS[order] : '', order === 7 ? 'draft' : 'stable');
  writePart(space, 8, '', 'draft');
  writePart(space, 9, '', 'draft');
  git(space, 'add', '-A');
  git(space, 'commit', '-q', '-m', 'Seed the parts Métricas counts');
  return space;
}

/** Opens the app on the space, on Métricas, and closes both when the test ends. */
export async function openMetricas(t, options = {}, appOptions) {
  const space = metricasSpace(options);
  options.seed?.(space);
  let app;
  t.after(async () => {
    try {
      await app?.close();
    } finally {
      removeSpace(space);
    }
  });
  app = await launchApp(space, appOptions);
  await openWork(app.browser);
  await openView(app.browser, 'Métricas');
  await eventually(() => app.browser.execute(() => Boolean(document.querySelector('vv-metrics-pane h1'))), Boolean, { message: 'Métricas counted' });
  return { space, browser: app.browser };
}

export const shown = (browser, selector = 'vv-metrics-pane') => browser.execute((selector) => document.querySelector(selector)?.innerText ?? null, selector);

export function until(browser, ok, message, selector) {
  return eventually(() => shown(browser, selector), (text) => text !== null && ok(text), { message });
}

export async function click(browser, selector, text) {
  await eventually(() => browser.execute((selector, text) => {
    const found = [...document.querySelectorAll(selector)].find((item) => !text || item.textContent.trim() === text || item.getAttribute('aria-label') === text);
    (found?.localName === 'ki-segment' ? found.shadowRoot.querySelector('button') : found)?.click();
    return Boolean(found);
  }, selector, text ?? null), Boolean, { message: `pressing ${text ?? selector}` });
}
