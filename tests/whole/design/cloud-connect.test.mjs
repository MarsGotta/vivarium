// gdd:E116, E117, E118, E130 — The dialogs over «Copia en la nube» read as Copia.dc.html draws them: the steps of connecting, «Qué se
// sube» and leaving the copy; and what may go wrong in them as its cells of CopiaEstados.dc.html, in light and dark.
import { launchApp } from '../support/app.mjs';
import { bareCopy, chooseAnotherPlace, cleanups, openPage, otherPlace, refusing, says, slowCopy, submit, typeAddress } from '../support/cloud.mjs';
import { CODE, fakeGithub } from '../support/fake-github.mjs';
import { click } from '../support/new-tree.mjs';
import { boards } from '../support/same-words.mjs';
import { git, makeSpace, removeSpace } from '../support/space.mjs';
import { eventually, page } from '../support/ui.mjs';

/** A copy that already holds a space, or other things that are not of Vivarium. */
function takenCopy(t, { withASpace }) {
  const copy = bareCopy(t);
  const held = makeSpace();
  t.after(() => removeSpace(held));
  if (!withASpace) git(held, 'rm', '-q', 'vivarium.yml');
  git(held, 'commit', '-q', '--allow-empty', '-m', 'What is there');
  git(held, 'push', '-q', copy, 'main');
  return copy;
}

const asked = async (appearance, work) => {
  const { t, run } = cleanups();
  try {
    const github = await fakeGithub(t);
    const refused = await refusing(t);
    const space = makeSpace();
    t.after(() => removeSpace(space));
    const mac = await launchApp(space, { appearance, env: { VIVARIUM_DEBUG_DEVICE: 'Mac', VIVARIUM_DEBUG_CLOUD_CA: refused.cert, ...github.env } });
    t.after(() => mac.close());
    await openPage(mac.browser);
    await work({ t, github, refused, browser: mac.browser });
  } finally {
    await run();
  }
};

const CONNECT = 'ki-dialog.connect';

/**
 * What every step has: its number over its title, its words, and its foot under the last of them (`body`). A line is told by its middle: the
 * board has no serif face of its own here, and each face gives a line another height.
 */
const frame = (body, drawnBody) => ({
  app: { dialog: `${CONNECT} >>> [part~="dialog"]`, eyebrow: `${CONNECT} .vv-eyebrow`, title: `${CONNECT} >>> [part~="heading"]`, first: `${CONNECT} p:not(.vv-eyebrow)`, last: `${CONNECT} ${body}`, foot: `${CONNECT} > .vv-dlg-f` },
  drawn: { dialog: '[role="dialog"]', eyebrow: '.vv-eyebrow', title: 'h2', first: 'h2 + p', last: drawnBody, foot: '.cn-f' },
  read: ({ dialog, eyebrow, title, first, last, foot }, { box, words }) => {
    const middle = (el) => (words(el).top + words(el).bottom) / 2;
    return {
      'how wide it is': box(dialog).width,
      'over the number': middle(eyebrow) - box(dialog).top,
      'from the number to the title': middle(title) - middle(eyebrow),
      'from the title to the words': words(first).top - middle(title),
      'over the foot': box(foot).top - box(last).bottom,
      'under the foot': box(dialog).bottom - box(foot).bottom,
    };
  },
});

/** A dialog the board draws: its words on their own, and then each thing its words do not say, asked from the page because Kimen keeps the title in its own tree. */
const drawn = (d, go, least, ...measures) => [
  { go, board: 'Copia', state: { d }, within: 'ki-dialog', drawnWithin: '.vv-dlg', least },
  ...measures.map((each) => ({ board: 'Copia', state: { d }, within: 'vv-cloud-page', drawnWithin: '.vv-dlg', least: 0, measures: each })),
];

const places = {
  app: { list: '.options', chosen: '.option[aria-pressed="true"]', other: '.option[aria-pressed="false"]', icon: '.option[aria-pressed="false"] ki-icon' },
  drawn: { list: '[role="radiogroup"]', chosen: '.cn-o[aria-pressed="true"]', other: '.cn-o[aria-pressed="false"]', icon: '.cn-o[aria-pressed="false"] ki-icon' },
  read: ({ list, chosen, other, icon }, { box, css }) => ({
    'over the two': box(list).top - box(list.previousElementSibling).bottom,
    'between the two': box(other).top - box(chosen).bottom,
    'how high one is': box(other).height,
    'the paper of the one she did not choose': css(other, 'backgroundColor'),
    'the ink of its icon': css(icon, 'color'),
  }),
};

const sends = {
  app: { dialog: 'ki-dialog.sends >>> [part~="dialog"]', title: 'ki-dialog.sends >>> [part~="heading"]', first: '.group', second: '.line + .group', policy: '.policy' },
  drawn: { dialog: '[role="dialog"]', title: 'h2', first: 'h2 + p', second: 'div + p', policy: 'p:has(+ .vv-dlg-f)' },
  read: ({ dialog, title, first, second, policy }, { box, words }) => ({
    'how wide it is': box(dialog).width,
    'from the title to what goes': words(first).top - (words(title).top + words(title).bottom) / 2,
    'over what stays': box(second).top - box(second.previousElementSibling).bottom,
    'over what GitHub does with it': box(policy).top - box(policy.previousElementSibling).bottom,
  }),
};

const fields = {
  app: { first: '.fields ki-input', second: '.fields ki-input:nth-of-type(2)' },
  drawn: { first: 'ki-input', second: 'ki-input + ki-input' },
  read: ({ first, second }, { box }) => ({
    'over the first': box(first).top - box(first.parentElement.previousElementSibling).bottom,
    'between one and the next': box(second).top - box(first).bottom,
  }),
};

/** The words of a refusal under the address, which stays as plain as it was. */
const refusal = {
  app: { field: '.fields ki-input', said: '.fields [role="status"]', icon: '.fields [role="status"] ki-icon' },
  drawn: { field: 'ki-input', said: '[role="status"]', icon: '[role="status"] ki-icon' },
  read: ({ field, said, icon }, { box, css }) => ({
    'the field': field.shadowRoot.querySelector('input').getAttribute('aria-invalid') ?? 'false',
    'under the field': box(said).top - box(field).bottom,
    'the icon': `${icon.name} ${box(icon).width}`, 'its ink': css(icon, 'color'),
    'from the icon to the words': box(icon).left - box(said).left,
  }),
};

const code = {
  app: { first: '.code', letters: '.code strong', copy: '.code ki-button', line: 'ol li', next: 'ol li + li', unseen: '.unseen' },
  drawn: { first: '.cn-k', letters: '.cn-k b', copy: '.cn-k ki-button', line: '.cn-p li', next: '.cn-p li + li', unseen: '.cn-p + p' },
  read: ({ first, letters, copy, line, next, unseen }, { box, words, css }) => ({
    'the paper of the code': css(first, 'backgroundColor'), 'how high': box(first).height, 'its corners': css(first, 'borderTopLeftRadius'),
    'over the code': box(first).top - box(first.previousElementSibling).bottom, 'under the code': box(line).top - box(first).bottom,
    'from the edge to the letters': words(letters).left - box(first).left, 'from «Copiar» to the edge': box(first).right - box(copy).right,
    'the face of the letters': [css(letters, 'fontFamily').split(',')[0].replaceAll('"', ''), css(letters, 'fontSize'), css(letters, 'lineHeight'), css(letters, 'fontWeight'), css(letters, 'letterSpacing'), css(letters, 'color')].join(' '),
    'the icon of «Copiar»': copy.querySelector('ki-icon')?.name ?? 'none',
    'from one line to the next': box(next).top - box(line).top,
    'from the edge to the first line': words(line).left - box(first).left,
    'under the lines': box(unseen).top - box(line.parentElement).bottom,
  }),
};

const waits = {
  app: { foot: `${CONNECT} > .vv-dlg-f`, spinner: '.waiting ki-spinner', words: '.waiting [role="status"]' },
  drawn: { foot: '.cn-f', spinner: '.cn-f ki-spinner', words: '.cn-f > span:first-child' },
  read: ({ foot, spinner, words: waiting }, { box, words }) => ({
    'at the left of the foot': box(spinner).left - box(foot).left, 'how big': box(spinner).width,
    'from it to the words': words(waiting).left - box(spinner).right,
  }),
};

const upload = {
  app: { said: `${CONNECT} p:not(.vv-eyebrow)`, bar: `${CONNECT} ki-progress`, line: '.counted', first: '.counted > span', tree: '.counted > span + span' },
  drawn: { said: 'h2 + p', bar: 'ki-progress', line: 'div:has(> ki-progress) + div', first: 'div:has(> ki-progress) + div > span', tree: 'div:has(> ki-progress) + div > span + span' },
  read: ({ said, bar, line, first, tree }, { box, words, css }) => ({
    'over the bar': box(bar).top - box(said).bottom,
    'under the bar': box(line).top - box(bar).bottom,
    'the count at the left': words(first).left - box(bar).left, 'the tree at the right': box(bar).right - words(tree).right,
    'their size': css(first, 'fontSize'), 'their ink': css(tree, 'color'),
  }),
};

const card = {
  app: { card: '.state', bar: 'ki-progress' },
  drawn: { card: '.cn-s', bar: 'ki-progress' },
  read: ({ card, bar }, { box }) => ({ 'the bar under the card': box(bar).top - box(card).bottom, 'as wide as it': box(card).width - box(bar).width, 'how thick': box(bar).height }),
};

const leaving = {
  app: { dialog: 'ki-dialog >>> [part~="dialog"]', title: 'ki-dialog >>> [part~="heading"]', foot: 'ki-dialog > .vv-dlg-f' },
  drawn: { dialog: '[role="alertdialog"]', title: 'h2', foot: '.vv-dlg-f' },
  read: ({ dialog, title, foot }, { box, words }) => ({
    'how wide it is': box(dialog).width,
    'over the title': (words(title).top + words(title).bottom) / 2 - box(dialog).top,
    'over the foot': box(foot).top - box(foot.previousElementSibling).bottom,
  }),
};

/** The variants of the two ways out of a dialog, which its cell draws a size smaller than the dialogs of Copia.dc.html are. */
const ways = (app, drawnWays) => ({
  app: { ways: app }, drawn: { ways: drawnWays },
  read: ({ ways }) => Object.fromEntries([...ways.querySelectorAll('ki-button')].map((one) => [one.textContent.trim(), one.variant])),
});

/** A cell that draws the words of a dialog on the paper of the board: the title is the dialog's own. */
const cell = (title, go, least, { but = {}, ...more } = {}) => ({ go, board: 'CopiaEstados', cell: title, within: 'ki-dialog.connect', least, but, ...more });
const OWN_TITLE = 'the title of the dialog, as Copia.dc.html draws them all';

const back = (browser) => eventually(() => page(browser, 'click', 'Atrás', 'dialog'), () => true);
const toTheCode = async ({ browser }) => {
  await click(browser, 'Seguir');
  await says(browser, CODE);
};

boards('E116, E117, E118 · the steps of connecting', asked, [
  ...drawn('1', ({ browser }) => click(browser, 'Conectar').then(() => says(browser, 'En GitHub')), 9, frame('.options', '[role="radiogroup"]'), places),
  ...drawn('q', ({ browser }) => click(browser, 'Qué se sube'), 9, sends),
  ...drawn('2', async ({ browser }) => { await click(browser, 'Entendido'); await toTheCode({ browser }); }, 10, frame('.unseen', '.cn-p + p'), code, waits),
  cell('El código ha caducado', ({ github, browser }) => { github.answer('expired_token'); return says(browser, 'Este código ya no sirve'); }, 2, {
    measures: {
      app: { code: '.code', letters: '.code strong', again: 'vv-cloud-sign-in ki-button' }, drawn: { code: '.cn-k', letters: '.cn-k b', again: 'ki-button' },
      read: ({ code, letters, again }, { box, css }) => ({ 'the ink of the code': css(letters, 'color'), 'under it': box(code.nextElementSibling).top - box(code).bottom, 'over the button': box(again).top - box(again.previousElementSibling).bottom }),
    },
  }),
  cell('No se dio permiso', async ({ github, browser }) => {
    await click(browser, 'Pedir otro código');
    await says(browser, CODE);
    github.answer('access_denied');
    await says(browser, 'GitHub no nos ha dejado entrar');
  }, 3),
  ...drawn('o', async ({ browser }) => { await back(browser); await otherPlace(browser); await click(browser, 'Seguir'); }, 9, frame('.fields', 'div:has(> ki-input)'), fields),
  cell('En otro sitio: no se puede entrar', async ({ browser, refused }) => {
    await typeAddress(browser, refused.address);
    await submit(browser);
    await says(browser, 'No hemos podido entrar.');
  }, 2, { measures: refusal }),
  cell('En otro sitio: el repositorio no está vacío', async ({ t, browser }) => {
    await typeAddress(browser, takenCopy(t, { withASpace: false }));
    await submit(browser);
    await says(browser, 'Ahí ya hay otras cosas');
  }, 3, { ignoring: ['surface', 'control'], but: { 'Ahí ya hay otras cosas': OWN_TITLE }, measures: ways('.vv-dlg-f', '.gi-f') }),
  cell('Ya hay una copia en esa cuenta', async ({ t, browser }) => {
    await click(browser, 'Cambiar la dirección');
    await typeAddress(browser, takenCopy(t, { withASpace: true }));
    await submit(browser);
    await says(browser, 'Ya hay una copia de');
  }, 2, { ignoring: ['surface', 'control'], measures: ways('.vv-dlg-f', '.gi-f') }),
]);

boards('E117, E130 · the first upload, and leaving the copy', asked, [
  ...drawn('3', async (context) => {
    context.slow = slowCopy(context.t);
    await chooseAnotherPlace(context.browser);
    await typeAddress(context.browser, context.slow.copy);
    await submit(context.browser);
    await says(context.browser, 'Subiendo tu obra');
  }, 4, frame('.counted', 'div:has(> ki-progress) + div'), upload),
  { go: ({ browser }) => click(browser, 'Seguir escribiendo'), board: 'CopiaEstados', cell: 'La primera subida, con la ventana cerrada', within: 'vv-cloud-state', ignoring: ['size', 'surface'], least: 1, measures: card },
  ...drawn('x', async ({ browser, slow }) => {
    slow.go();
    await says(browser, 'Al día');
    await click(browser, 'Más opciones de la copia');
    await page(browser, 'click', 'Desconectar…');
    await says(browser, '¿Desconectar la copia?');
  }, 3, leaving),
]);
