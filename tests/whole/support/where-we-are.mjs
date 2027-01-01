// What the «Dónde estamos» view checks (where-view-1 to where-view-4) and its design check share: Tidewater with four
// episodes, the first two out between the 9th and the 13th of December, part (I) of chapter 5 being written for today and
// the rest planned one a day until the 17th; a decision the text still contradicts, an open thread, the practice guide, a
// «where-we-are.md» in the author's shapes and a cycle close versioned on Monday the 14th at 23:40. The clock is Tuesday
// 15 December 2026 at 10:00 on the Mac's own time. Every text is invented.
import { mkdirSync, writeFileSync } from 'node:fs';
import path from 'node:path';
import { at, commitAt, launchAt, touch } from './resume.mjs';
import { git, makeSpace, snapshot } from './space.mjs';
import { eventually, openWork, page } from './ui.mjs';

export const WORK = 'tidewater';
/** Tuesday 15 December 2026 at 10:00. */
export const NOW = at(15, 10, 0);
export const TODAY_PART = 'branches/ep3-harvest-festival/ch-05-iris/part-1.md';
export const LOOSE_LINE = 'Una línea suelta que nadie ha marcado.';
export const CLOSE_NOTE = 'Falta decidir si la madre ya sabe lo de las cartas.';

const words = (count, seed) => {
  const pool = ['la', 'marea', 'subía', 'despacio', 'contra', 'el', 'muelle', 'y', 'Nora', 'contaba', 'gaviotas', 'sin', 'prisa'];
  return Array.from({ length: count }, (_, at) => pool[(at + seed) % pool.length]).join(' ');
};

const branch = (fields, text) => `---\ntype: Branch\n${fields}---\n\n${text}\n`;
const published = (order, day, extra, text) =>
  branch(`x-vivarium-level: part\nstatus: stable\nx-vivarium-order: ${order}\nx-vivarium-published: "${day}"\n${extra}`, text);
const planned = (order, day, text) => branch(`x-vivarium-level: part\nstatus: draft\nx-vivarium-order: ${order}\nx-vivarium-planned: "${day}"\n`, text);
const episode = (order, title, text) => branch(`x-vivarium-level: episode\ntitle: "${title}"\nstatus: draft\nx-vivarium-order: ${order}\nx-vivarium-number: ${order}\n`, text);
const chapter = (order, number, pov) =>
  branch(`x-vivarium-level: chapter\nstatus: draft\nx-vivarium-order: ${order}\nx-vivarium-number: ${number}\nx-vivarium-point-of-view: "/roots/characters/${pov}.md"\n`, '');

export const WHERE_FILE = `---
type: State
---

Esto se lee lo primero al volver. Última actualización: 14 de diciembre de 2026.

**Publicado.** El episodio 1 entero y tres partes del episodio 2.

**12 de diciembre, por la tarde.** Nora decide no abrir las cartas todavía.

**14 de diciembre, por la noche.** ${CLOSE_NOTE}

${LOOSE_LINE}
`;

const DECISION = `---
type: Decision
title: Nora no abre las cartas
x-vivarium-decided-on: "2026-12-12"
x-vivarium-decided-by: La autora
x-vivarium-decision: Nora guarda las cartas sin abrirlas.
x-vivarium-retired-phrases:
  - abrió la primera carta
x-vivarium-state: decidida
---

Abrirlas ahora adelanta el final.
`;

/** The files of the work, from its folder. */
function files() {
  return {
    'roots/characters/nora.md': '---\ntype: Character\ntitle: Nora\n---\n',
    'roots/characters/iris.md': '---\ntype: Character\ntitle: Iris\n---\n',
    'roots/threads/carta-sin-firmar.md': '---\ntype: Thread\ntitle: La carta sin firmar\nx-vivarium-state: abierto\n---\n',
    'notebook/decisions/nora-no-abre-las-cartas.md': DECISION,
    'outline.md': '# Escaleta\n\nCuatro episodios, uno por semana de diciembre.\n',
    'where-we-are.md': WHERE_FILE,
    'branches/ep1-first-tide/branch.md': episode(1, 'Primera marea', '## Plan del episodio\n\nNora llega al puerto.'),
    'branches/ep1-first-tide/ch-01-nora/branch.md': chapter(1, 1, 'nora'),
    'branches/ep1-first-tide/ch-01-nora/part-1.md': published(1, '2026-12-09', '', words(2_400, 1)),
    'branches/ep1-first-tide/ch-01-nora/part-2.md': published(2, '2026-12-10', '', words(2_500, 2)),
    'branches/ep2-swell/branch.md': episode(2, 'Mar de fondo', '## Plan del episodio\n\nLas cartas aparecen.'),
    'branches/ep2-swell/ch-02-nora/branch.md': chapter(1, 2, 'nora'),
    'branches/ep2-swell/ch-02-nora/part-1.md': published(1, '2026-12-11', 'x-vivarium-planned: "2026-12-12"\n', `${words(2_590, 3)} La carta sin firmar.`),
    'branches/ep2-swell/ch-02-nora/part-2.md': published(2, '2026-12-13', '', words(2_450, 4)),
    'branches/ep2-swell/ch-02-nora/part-3.md': published(3, '2026-12-13', '', words(2_550, 5)),
    'branches/ep3-harvest-festival/branch.md': episode(3, 'La fiesta', '## Plan del episodio\n\n**5 (I).** La cena en el faro se tuerce antes del postre. Nadie nombra las cartas.\n\n**5 (II).** Iris vuelve sola al muelle.'),
    'branches/ep3-harvest-festival/ch-05-iris/branch.md': chapter(5, 5, 'iris'),
    [TODAY_PART]: planned(1, '2026-12-15', `${words(1_236, 6)} abrió la primera carta.`),
    'branches/ep3-harvest-festival/ch-05-iris/part-2.md': planned(2, '2026-12-16', ''),
    'branches/ep4-low-tide/branch.md': episode(4, 'Bajamar', '## Plan del episodio\n\nEl invierno.'),
    'branches/ep4-low-tide/ch-06-nora/branch.md': chapter(1, 6, 'nora'),
    'branches/ep4-low-tide/ch-06-nora/part-1.md': planned(1, '2026-12-17', ''),
  };
}

/**
 * Tidewater as the view's checks read it, with every change versioned and the last version a cycle close on Monday 14
 * at 23:40. Today's part is the file the author changed last (Monday at 23:50); every other branch long before.
 */
export function whereSpace() {
  const space = makeSpace();
  git(space, 'config', 'user.name', 'Lía Montero');
  git(space, 'config', 'user.email', 'lia@example.invalid');
  for (const [file, source] of Object.entries(files())) {
    const target = path.join(space, WORK, file);
    mkdirSync(path.dirname(target), { recursive: true });
    writeFileSync(target, source);
  }
  mkdirSync(path.join(space, 'practice'), { recursive: true });
  writeFileSync(path.join(space, 'practice', 'narrative-guide.md'), '# Guía de práctica\n\n## Ahora\n\nSubtexto en el diálogo.\n');
  for (const file of Object.keys(files()).filter((name) => name.startsWith('branches/'))) touch(space, `${WORK}/${file}`, at(1, 9, 0));
  touch(space, `${WORK}/${TODAY_PART}`, at(14, 23, 50));
  commitAt(space, 'Ciclo cerrado: capítulo 2, parte III', at(14, 23, 40));
  return space;
}

/** Opens the app on the space at NOW, runs `run`, and closes the app. */
export async function inWhere(space, run, options = {}) {
  const app = await launchAt(space, NOW, options);
  try {
    return await run(app);
  } finally {
    await app.close();
  }
}

/** The author's files: everything but what the app keeps in `.vivarium/`. */
export const authorFiles = (space) => Object.fromEntries(Object.entries(snapshot(space)).filter(([name]) => !name.includes('.vivarium/')));

/** Opens the work, then «Dónde estamos» at the top of the lateral, and waits for the view to show its day. */
export async function openWhere(browser) {
  await openWork(browser);
  await page(browser, 'click', 'Dónde estamos', 'navigator');
  return waitForView(browser);
}

/** What the view shows, as plain data: each line the board draws, by where it is. */
export const readView = (browser) => browser.execute(() => {
  const root = document.querySelector('vv-where-we-are-view');
  if (!root || root.hidden || !root.querySelector('.day')) return null;
  const words = (el) => el?.textContent.replace(/\s+/g, ' ').trim() ?? null;
  const all = (selector) => [...root.querySelectorAll(selector)].filter((el) => !el.closest('[hidden]'));
  const one = (selector) => all(selector)[0] ?? null;
  return {
    bar: words(one('.bar')),
    last: words(one('.bar .last')),
    day: words(one('.day')),
    next: words(one('.dw-next h2')),
    nextLine: words(one('.dw-next p')),
    words: words(one('.dw-next .words')),
    actions: all('.dw-next ki-button').map(words),
    season: words(one('vv-where-season h2')),
    stops: all('.dw-stop i').map((stop) => `${stop.textContent.trim()}:${stop.getAttribute('data-st')}`),
    published: words(one('.season-line span')),
    outline: words(one('.season-line a')),
    figures: all('.figures dt').map((dt) => `${words(dt)}: ${words(dt.nextElementSibling)}`),
    plan: words(one('vv-where-calendar h2')),
    buffer: words(one('.buffer')),
    days: all('.dw-day').map((day) => `${day.querySelector('.dw-n')?.textContent}:${day.getAttribute('data-st')}`),
    titles: all('.dw-day').map((day) => day.getAttribute('aria-label')),
    since: words(one('vv-where-since h2')),
    feed: all('.dw-feed > li').map((li) => `${words(li.querySelector('.dw-d'))} ${li.querySelector('.dw-b')?.getAttribute('data-k') ?? 'pub'} ${words(li.querySelector('b'))}${li.querySelector('.m') ? ` ${words(li.querySelector('.m'))}` : ''}`),
    pending: all('.dw-item').map((item) => `${words(item.querySelector('b'))} | ${words(item.querySelector('b + span'))} | ${words(item.querySelector('.vv-count')) ?? ''}`),
    note: words(one('.dw-note')),
    // What is told at the right of the view, and which day or row it is of.
    detail: one('.vv-side') && {
      where: words(one('.vv-side header .vv-meta')),
      title: words(one('.vv-side h2')),
      says: all('.vv-side > p').map(words),
      ways: all('.vv-side .ways ki-button').map(words),
    },
    pressed: all('[aria-pressed="true"]').map((el) => el.dataset.pending ?? words(el.querySelector('.dw-n'))),
    // «Sin clasificar» is the shared one of every view (vv-doc-notes): its heading's own words, before its hint.
    notesHeading: words(one('vv-doc-notes h2')?.firstChild ?? null),
    notes: all('vv-doc-notes .note').map(words),
  };
});

/** Waits for the view to show its day. */
export const waitForView = (browser) => eventually(() => readView(browser), Boolean, { timeout: 15_000, message: 'the view of «Dónde estamos»' });
