// gdd:E128 — Bringing a space from its copy says what the cells «Traer tu espacio» and «En otro sitio» of CopiaEstados.dc.html draw: an
// account with no copy, an address that lets nobody in and a download that is cut, in light and dark.
import { rmSync } from 'node:fs';
import path from 'node:path';
import { launchApp } from '../support/app.mjs';
import { bareCopy, cleanups, folderFor, refusing, says, typeAddress } from '../support/cloud.mjs';
import { CODE, fakeGithub } from '../support/fake-github.mjs';
import { click, welcome } from '../support/new-tree.mjs';
import { boards } from '../support/same-words.mjs';
import { git, makeSpace, removeSpace } from '../support/space.mjs';

/** A copy that no longer has one of the texts it lists: what comes after it never arrives, as when the connection is cut. */
function cutCopy(t) {
  const copy = bareCopy(t);
  const space = makeSpace();
  t.after(() => removeSpace(space));
  git(space, 'push', '-q', copy, 'main');
  // The texts are asked for after their names, one tree after another.
  git(copy, 'config', 'uploadpack.allowFilter', 'true');
  const id = git(copy, 'rev-parse', 'main:tidewater/branches/ep3-harvest-festival/ch-05-iris/part-2.md').trim();
  // A push this small leaves each object in a file of its own.
  rmSync(path.join(copy, 'objects', id.slice(0, 2), id.slice(2)));
  return copy;
}

const bringing = async (appearance, work) => {
  const { t, run } = cleanups();
  try {
    const github = await fakeGithub(t);
    const refused = await refusing(t);
    const folder = folderFor(t, 'brought');
    const app = await launchApp(undefined, { appearance, env: { VIVARIUM_DEBUG_DEVICE: 'iPhone', VIVARIUM_DEBUG_PICK_FOLDER: folder, VIVARIUM_DEBUG_CLOUD_CA: refused.cert, ...github.env } });
    t.after(() => app.close());
    await welcome(app.browser);
    await click(app.browser, 'Traer mi espacio');
    await says(app.browser, CODE);
    await work({ t, github, refused, folder, browser: app.browser });
  } finally {
    await run();
  }
};

const noCopy = {
  app: { title: 'b', why: 'b + p', first: 'ki-button', second: 'ki-button + ki-button' },
  drawn: { title: 'b', why: 'b + p', first: 'ki-button', second: 'ki-button + ki-button' },
  read: ({ title, why, first, second }, { box, words }) => ({
    'from the title to the words': words(why).top - words(title).bottom,
    'from the words to the ways out': box(first).top - box(why).bottom,
    'between one way and the other': box(second).left - box(first).right,
  }),
};

const refusal = {
  app: { field: '.fields ki-input', said: '.fields [role="status"]', icon: '.fields [role="status"] ki-icon' },
  drawn: { field: 'ki-input', said: '[role="status"]', icon: '[role="status"] ki-icon' },
  read: ({ field, said, icon }, { box, css }) => ({
    'the field': field.shadowRoot.querySelector('input').getAttribute('aria-invalid') ?? 'false',
    'under the field': box(said).top - box(field).bottom,
    'the icon': `${icon.name} ${box(icon).width}`, 'its ink': css(icon, 'color'),
  }),
};

const cut = {
  app: { title: '.cut b', why: '.cut p', bar: '.cut ki-progress' },
  drawn: { title: 'b', why: 'b + p', bar: 'ki-progress' },
  read: ({ title, why, bar }, { box, words }) => ({
    'from the title to the words': words(why).top - words(title).bottom,
    'from the words to the bar': box(bar).top - box(why).bottom,
    'how thick the bar is': box(bar).height,
  }),
};

boards('E128 · bringing a space from its copy', bringing, [
  { go: async ({ github, browser }) => {
    github.answer('granted');
    await says(browser, 'No hay ninguna copia en esta cuenta');
  }, board: 'CopiaEstados', cell: 'Traer tu espacio: no hay ninguna copia', within: 'vv-cloud-bring-github', least: 4, measures: noCopy },
  { go: async ({ refused, browser }) => {
    await click(browser, 'En otro sitio');
    await typeAddress(browser, refused.address);
    await click(browser, 'Seguir');
    await says(browser, 'No hemos podido entrar.');
  }, board: 'CopiaEstados', cell: 'En otro sitio: no se puede entrar', within: 'vv-cloud-bring', least: 2, measures: refusal },
  { go: async ({ t, folder, browser }) => {
    await typeAddress(browser, cutCopy(t));
    await click(browser, 'Seguir');
    await says(browser, 'Tu copia');
    await click(browser, 'Cambiar…');
    await says(browser, path.basename(folder));
    await click(browser, 'Traer mi espacio');
    await says(browser, 'Se ha cortado la conexión');
  }, board: 'CopiaEstados', cell: 'Traer tu espacio: se corta', within: 'vv-cloud-bring', least: 1, measures: cut },
]);
