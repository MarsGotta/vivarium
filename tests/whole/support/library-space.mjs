// A library with trees of several kinds and in every state, two of them put away: the one the boards of the Biblioteca draw.
import { mkdirSync, utimesSync, writeFileSync } from 'node:fs';
import path from 'node:path';
import { makeSpace, git } from './space.mjs';

const at = (day) => Date.parse(`${day}T10:00:00Z`) / 1000;

/** The folders of the sample, besides Tidewater: what each is, what its `index.md` says it is at and when it was last used. */
export const TREES = [
  { id: 'prosa-poetica', title: 'Prosa poética', kit: 'short-prose', state: 'en-revision', day: '2026-12-08', texts: ['Los hilos', 'La cesta', 'La marea', 'La niña de las redes azules'] },
  { id: 'poemas', title: 'Poemas', kit: 'poetry', state: 'en-curso', day: '2026-12-05', texts: ['Sal', 'Faro', 'Invierno', 'Red', 'Muelle', 'Noche', 'Al caer la marea'] },
  { id: 'las-noches-largas', title: 'Las noches largas', kit: 'long-form-narrative', form: 'novel', state: 'idea', day: '2026-12-02', texts: [] },
  { id: 'cuentos', title: 'Cuentos', kit: 'short-prose', state: 'en-pausa', day: '2026-11-21', texts: ['Niebla', 'Gaviota'] },
  { id: 'cartas-del-puerto', title: 'Cartas del puerto', kit: 'short-prose', state: 'terminado', day: '2026-11-08', texts: ['Tinta', 'Sal y ceniza'] },
  { id: 'relatos-de-invierno', title: 'Relatos de invierno', kit: 'short-prose', state: 'en-pausa', archived: '2026-12-02', day: '2026-10-20', texts: ['Uno', 'Dos', 'Tres'] },
  { id: 'el-mapa-de-sal', title: 'El mapa de sal', kit: 'short-prose', archived: '2026-10-14', day: '2026-10-10', texts: ['Principio'] },
];

/** Writes a tree in `space`: its `index.md`, its Zeed and one branch for each text, last saved on `day`. */
export function writeTree(space, { id, title, kit, form, state, archived, day, texts }) {
  const folder = path.join(space, id);
  mkdirSync(path.join(folder, 'branches'), { recursive: true });
  const head = [['okf_version', '"0.3"'], ['title', title], ['x-vivarium-kit', kit], ['x-vivarium-form', form], ['x-vivarium-state', state], ['x-vivarium-archived', archived && `"${archived}"`]];
  writeFileSync(path.join(folder, 'index.md'), `---\n${head.filter(([, value]) => value).map(([key, value]) => `${key}: ${value}\n`).join('')}---\n`);
  writeFileSync(path.join(folder, 'zeed.md'), `---\ntype: Zeed\ntitle: Semilla\n---\n\nUna idea junto al mar.\n`);
  texts.forEach((text, index) => {
    const file = path.join(folder, 'branches', `${String(index + 1)}.md`);
    writeFileSync(file, `---\ntype: Branch\ntitle: ${text}\nx-vivarium-level: ${kit === 'poetry' ? 'poema' : 'texto'}\nx-vivarium-order: ${String(index + 1)}\n---\n\nLa marea llegó tarde.\n`);
    if (day) utimesSync(file, at(day), at(day) + index);
  });
  return folder;
}

/** An author space with Tidewater, what `state` it is at, and the trees above. */
export function makeLibrary({ trees = TREES, state = 'en-curso', ...options } = {}) {
  const space = makeSpace(options);
  if (state) {
    const index = path.join(space, 'tidewater', 'index.md');
    writeFileSync(index, `---\nokf_version: "0.3"\ntitle: Tidewater\nx-vivarium-kit: long-form-narrative\nx-vivarium-form: serial\nx-vivarium-state: ${state}\n---\n`);
  }
  for (const tree of trees) writeTree(space, tree);
  git(space, 'add', '-A');
  git(space, 'commit', '-q', '-m', 'A library');
  return space;
}
