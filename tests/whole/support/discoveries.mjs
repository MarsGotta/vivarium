// A Tidewater with a fourth episode to come and a secret told in the new format, for «Descubrimientos».
import { mkdirSync, rmSync, utimesSync, writeFileSync } from 'node:fs';
import path from 'node:path';
import { launchApp } from './app.mjs';
import { git, makeSpace, removeSpace } from './space.mjs';
import { eventually, openView, openWork } from './ui.mjs';

export const WORK = 'tidewater';
export const KEY = `${WORK}/roots/secrets/key.md`;
export const PART = {
  one: 'branches/ep3-harvest-festival/ch-05-iris/part-1.md',
  two: 'branches/ep3-harvest-festival/ch-05-iris/part-2.md',
  three: 'branches/ep4-low-tide/ch-06-nora/part-1.md',
  four: 'branches/ep4-low-tide/ch-06-nora/part-2.md',
};

export function write(space, file, text) {
  const full = path.join(space, file);
  mkdirSync(path.dirname(full), { recursive: true });
  writeFileSync(full, text);
}

const branch = (level, order, number, text) =>
  `---\ntype: Branch\nx-vivarium-level: ${level}\nstatus: draft\nx-vivarium-order: ${order}\n${number ? `x-vivarium-number: ${number}\n` : ''}---\n\n${text}\n`;

export const root = (type, title, values) =>
  `---\ntype: ${type}\ntitle: ${title}\n${values ? `x-vivarium-properties:\n  - name: Quién lo sabe\n    holds: who-knows\n    values:\n${values}` : ''}---\n\nTexto.\n`;

const at = (part) => `../../${part}`;

/** The reader and Nora know the key; Theo suspects it and learns it later; Lena waits with no place. */
export const KEY_VALUES = `      - { who: reader, value: knows, since: ${at(PART.one)} }
      - { who: ../characters/nora-vance.md, value: knows, since: ${at(PART.one)} }
      - { who: ../characters/theo.md, value: suspects, since: ${at(PART.two)}, planned: { value: knows, in: ${at(PART.four)} } }
      - { who: ../characters/lena.md, value: not-yet }
`;

export function story(space, values = KEY_VALUES) {
  write(space, `${WORK}/branches/ep4-low-tide/branch.md`, branch('episode', 4, 4, 'Baja la marea.'));
  write(space, `${WORK}/branches/ep4-low-tide/ch-06-nora/branch.md`, branch('chapter', 6, 6, 'Nora abre el cajón.'));
  write(space, `${WORK}/${PART.three}`, branch('part', 1, null, 'La playa estaba vacía.'));
  write(space, `${WORK}/${PART.four}`, branch('part', 2, null, 'El cajón seguía cerrado.'));
  write(space, `${WORK}/roots/characters/nora-vance.md`, root('Character', 'Nora Vance'));
  write(space, `${WORK}/roots/characters/theo.md`, root('Character', 'Theo'));
  write(space, `${WORK}/roots/characters/lena.md`, root('Character', 'Lena'));
  write(space, KEY, root('Secret', 'La llave', values));
  // She is writing «5 (II)»: the newest text, so that the two parts of chapter 6 are still to come.
  const later = new Date(Date.now() + 60_000);
  utimesSync(path.join(space, WORK, PART.two), later, later);
}

/** Runs `body` on «Descubrimientos» of a space that `build` filled. */
export async function inDiscoveries(body, build = story) {
  const space = makeSpace();
  build(space);
  git(space, 'add', '-A');
  git(space, 'commit', '-q', '-m', 'Story');
  let app;
  try {
    app = await launchApp(space);
    await openWork(app.browser);
    await openView(app.browser, 'Descubrimientos');
    await eventually(() => said(app.browser), (text) => text.includes('Momentos'), { message: 'the view' });
    await body(app.browser, space);
  } finally {
    await app?.close();
    removeSpace(space);
  }
}

const textOf = (browser, selector) => browser.execute((selector) => document.querySelector(selector)?.innerText.replace(/\s+/g, ' ').trim() ?? '', selector);
export const said = (browser) => textOf(browser, 'vv-who-knows main');
export const group = (browser, id) => textOf(browser, `vv-who-knows [data-group="${id}"]`);
export const panel = (browser) => textOf(browser, 'vv-who-knows aside');
export const toast = (browser) => textOf(browser, 'vv-notices ki-toast');

export const press = (browser, selector, words) => eventually(() => browser.execute((selector, words) => {
  const found = [...document.querySelectorAll(selector)].find((item) => !words || item.textContent.replace(/\s+/g, ' ').includes(words) || item.getAttribute('aria-label')?.includes(words));
  (found?.localName === 'ki-segment' ? found.shadowRoot.querySelector('button') : found)?.click();
  return Boolean(found);
}, selector, words ?? null), Boolean, { message: `${words ?? selector} to press` });

export const until = (read, words) => eventually(read, (text) => text.includes(words), { message: words });

/** A guide of one who reads alone: «Hilván» is named in 5 (I) and explained in 5 (II). */
export function guide(space) {
  story(space, '      - { who: reader, value: not-yet }\n');
  rmSync(path.join(space, KEY));
  write(space, `${WORK}/species.md`, '---\ntype: Species\ntitle: Libre\nx-vivarium-species: free\n---\n');
  write(space, `${WORK}/roots/concepts/knot.md`, root('Root', 'Remate', '      - { who: reader, value: not-yet }\n'));
  write(space, `${WORK}/roots/concepts/basting.md`, root('Root', 'Hilván', `      - { who: reader, value: knows, since: ../../${PART.two} }\n`));
  write(space, `${WORK}/${PART.one}`, '---\ntype: Branch\nx-vivarium-level: part\nstatus: draft\nx-vivarium-order: 1\n---\n\nSin el hilván la tela baila.\n');
}

const since = (who, know, part) => `      - { who: ../characters/${who}.md, value: ${know}, since: ${at(part)} }\n`;

/** «5 (II)» with two or three people named in it, each holding something else. */
export function scene(people) {
  return (space) => {
    const cast = [['iris-calloway', 'Iris Calloway', 'Iris'], ['nora-vance', 'Nora Vance', 'Nora'], ['theo', 'Theo', 'Teo']].slice(0, people);
    story(space, `      - { who: reader, value: knows, since: ${at(PART.one)} }\n${since('iris-calloway', 'knows', PART.one)}`
      + `      - { who: ../characters/nora-vance.md, value: not-yet, believes: La llave está perdida }\n${people > 2 ? since('theo', 'suspects', PART.one) : ''}`);
    write(space, `${WORK}/roots/secrets/boat.md`, root('Secret', 'La barca', `${since('iris-calloway', 'knows', PART.one)}${since('nora-vance', 'knows', PART.one)}${people > 2 ? since('theo', 'knows', PART.one) : ''}`));
    write(space, `${WORK}/roots/secrets/note.md`, root('Secret', 'La nota', `      - { who: ../characters/theo.md, value: not-yet, planned: { value: suspects, in: ${at(PART.two)} } }\n`));
    for (const [file, name, alias] of cast) {
      write(space, `${WORK}/roots/characters/${file}.md`, root('Character', name).replace(`title: ${name}\n`, `title: ${name}\nx-vivarium-alias: [${alias}]\n`));
    }
    const names = cast.map(([, , alias]) => alias);
    write(space, `${WORK}/${PART.two}`, branch('part', 2, null, `${names.join(', ')} esperaban en el muelle.`));
    const later = new Date(Date.now() + 60_000);
    utimesSync(path.join(space, WORK, PART.two), later, later);
  };
}
