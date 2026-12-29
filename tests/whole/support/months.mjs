// A guide of the invented «Pan de casa», with dates that name no year: what LibreCrono draws.
import { mkdirSync, writeFileSync } from 'node:fs';
import path from 'node:path';
import { launchApp } from './app.mjs';
import { makeSpace, removeSpace } from './space.mjs';
import { eventually, openView, openWork } from './ui.mjs';

/** Mid-November, so that the month is the same in every time zone. */
export const NOVEMBER = { VIVARIUM_DEBUG_NOW: '2026-11-15T12:00:00+01:00' };

const moment = (name, words) => `  - name: ${name}\n    holds: moment\n${words ? `    values:\n      - value: ${words}\n` : ''}`;
const root = (type, title, dates, text) => `---\ntype: ${type}\ntitle: ${title}\nstatus: stable\nx-vivarium-properties:\n${dates}---\n\n${text}\n`;
const template = (title, id, plural, icon) => `---\ntype: Template\ntitle: ${title}\nx-vivarium-id: ${id}\nx-vivarium-group: ${plural}\nx-vivarium-icon: ${icon}\nx-vivarium-properties:\n  - { name: Desde cuándo, holds: moment, shown-at-creation: true }\n---\n`;
const level = (id, singular, plural) => `{ id: ${id}, singular: ${singular}, plural: ${plural}, gender: masculine, numbered: true }`;

const FILES = {
  'index.md': '---\nokf_version: "0.3"\ntitle: "Pan de casa"\nx-vivarium-kit: "free"\nx-vivarium-form: "together"\n---\n',
  'species.md': `---\ntype: Species\ntitle: Libre\nx-vivarium-species: free\nx-vivarium-levels: [${level('n1', 'Bloque', 'Bloques')}, ${level('n2', 'Tema', 'Temas')}]\nx-vivarium-numbers: "3.2"\n---\n`,
  'templates/ingrediente.md': template('Ingrediente', 'Ingrediente', 'Ingredientes', 'wheat'),
  'templates/tecnica.md': template('Técnica', 'Tecnica', 'Técnicas', 'hand'),
  'roots/ingrediente/centeno.md': root('Ingrediente', 'Centeno', moment('Siembra', 'de octubre a noviembre') + moment('Siega', 'de julio a agosto'), 'Da miga oscura.'),
  'roots/ingrediente/higos.md': root('Ingrediente', 'Higos', moment('Siembra', 'de noviembre a febrero'), 'Para la hogaza dulce.'),
  'roots/ingrediente/pasas.md': root('Ingrediente', 'Pasas', moment('Siega'), 'En remojo media hora.'),
  'roots/tecnica/autolisis.md': root('Tecnica', 'Autólisis', moment('Temporada', 'hacia marzo'), 'Dejar reposar la harina.'),
  'branches/n1-1/branch.md': '---\ntype: Branch\nx-vivarium-level: n1\nx-vivarium-order: 1\nx-vivarium-name: "La despensa"\n---\n',
  'branches/n1-1/n2-1.md': '---\ntype: Branch\nx-vivarium-level: n2\nx-vivarium-order: 1\nx-vivarium-name: "Harinas"\n---\n\nLos Higos, mejor secos.\n',
  'branches/n1-1/n2-2.md': '---\ntype: Branch\nx-vivarium-level: n2\nx-vivarium-order: 2\nx-vivarium-name: "Otras harinas"\n---\n\nEl Centeno pide más agua.\n',
};

/** A family history: what it dates names years, centuries and one month of every year. */
export const YEARS = {
  ...Object.fromEntries(Object.entries(FILES).filter(([file]) => !file.startsWith('roots/'))),
  'roots/ingrediente/harina.md': root('Ingrediente', 'Harina', moment('Desde cuándo', 'siglo XVI'), 'La del molino.'),
  'roots/ingrediente/higos.md': root('Ingrediente', 'Higos', moment('Siembra', 'de noviembre a febrero'), 'Del patio.'),
  'roots/ingrediente/molino.md': root('Ingrediente', 'Molino', moment('Desde cuándo', 'hacia 1789'), 'Junto al río.'),
  'roots/ingrediente/sal.md': root('Ingrediente', 'Sal', moment('Desde cuándo', '2026-11-03'), 'De la salina.'),
};

export async function inGuide(run, { files = FILES, ...options } = {}) {
  const space = makeSpace();
  for (const [file, source] of Object.entries(files)) {
    mkdirSync(path.dirname(path.join(space, 'pan-de-casa', file)), { recursive: true });
    writeFileSync(path.join(space, 'pan-de-casa', file), source);
  }
  let app;
  try {
    app = await launchApp(space, { env: NOVEMBER, ...options });
    await openWork(app.browser, 'Pan de casa');
    return await run(app.browser, space);
  } finally {
    try {
      await app?.close();
    } finally {
      removeSpace(space);
    }
  }
}

export const ticks = (browser) => browser.execute(() => [...document.querySelectorAll('vv-timeline-months .tick')].map((tick) => tick.textContent.trim()));

/** Each row's name and its bars, by the months they cover on the axis of the twelve. */
export const rows = (browser) => browser.execute(() => [...document.querySelectorAll('vv-timeline-months .row')].map((row) => ({
  name: row.querySelector('b').textContent.trim(),
  bars: [...row.querySelectorAll('.bar')].map((bar) => {
      // The style says where it starts and how wide it is, as shares of the axis.
      const share = (words) => Number(words.match(/[\d.]+(?=%)/)[0]) / 100;
      const from = Math.round(share(bar.style.marginLeft) * 12) + 1;
      return `${bar.textContent.trim()} ${from}-${from + Math.round(share(bar.style.width) * 12) - 1}`;
    }),
})));

export async function openMonths(browser) {
  await openView(browser, 'Cronología', { days: true });
  await eventually(() => rows(browser), (found) => found.length > 0, { message: 'the months of Cronología' });
}
