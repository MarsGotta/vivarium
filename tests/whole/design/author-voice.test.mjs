// gdd:voice-2 — «Tu voz» says what it shares with its boards as they draw it, light and dark: the overview with "Voz.dc.html",
// a trait with "VozActual.dc.html", the ideal voice with "VozIdeal.dc.html", a proposal with "VozPropuesta.dc.html", and what it
// shows with little or nothing written with the cells of "VozEstados.dc.html".
import assert from 'node:assert/strict';
import { mkdirSync, readFileSync, writeFileSync } from 'node:fs';
import path from 'node:path';
import { test } from 'node:test';
import { artboardRenderer } from '../support/artboard.mjs';
import { matchesMeasures } from '../support/board-ruler.mjs';
import { sizeViewport } from '../support/design-page.mjs';
import { later, publish, waitForExit, withClose } from '../support/cycle-close.mjs';
import { boards } from '../support/same-words.mjs';
import { PART_2 } from '../support/paths.mjs';
import { git, makeSpace, removeSpace } from '../support/space.mjs';
import { eventually, closeWork, page } from '../support/ui.mjs';
import { waitForText } from '../support/claude-review.mjs';
import { openPart2 } from '../support/publish.mjs';
import {
  CURRENT, DECLARED, IDEAL, INDEX, PARAGRAPH, VOICE_FILES, launchVoice, makeVoiceSpace, openVoice, pressIn, writeVoice,
} from '../support/voice.mjs';

const head = (role) => `---\ntype: Voice\nx-vivarium-voice: ${role}\n---\n\n# Ficción por entregas\n`;
const passage = (text, date, note) => `> ${text}\n\n*Tidewater · 8 (III) · ${date}*\n${note ? `\nNota: ${note}\n` : ''}`;

/** The voice the boards draw, in the fixture's own Markdown. */
const DRAWN = {
  ...VOICE_FILES,
  [CURRENT]: `${head('current')}
- **Frases cortas en la tensión**

  Cuando la tensión sube, las frases se acortan y nadie comenta lo que hace. Se alargan después, cuando la escena respira y queda algo sin decir.

  **Cuándo no:** En las escenas de feria, frases largas y sin pausa.

  **Así suena**

  > Amarró la barca despacio. No dijo nada.

  > Dejó el farol en la verja. Esperó.

- **Diálogo que esquiva, casi sin acotar**

  Lo importante va en lo que no contesta.

- **Cosas que reaparecen**

  El fajo, la campana, el farol.

- **Nombra el sentir cuando ya se ha visto**

  Cuando el gesto ya lo había dicho.

  *Quiero cambiarlo.*
`,
  [IDEAL]: `${head('ideal')}\n${DECLARED}\n\nQue el paisaje diga el ánimo antes que una réplica.\n\n## Esto es\n\n${[
    passage('Tenía la cara de quien ha decidido algo y todavía no sabe qué.', '2026-12-13', 'El gesto carga con todo lo que se siente.'),
    passage('Ninguna estaba hecha para un muelle a oscuras.', '2026-12-13'),
    passage('La campana siguió sonando sola.', '2026-12-02'),
  ].join('\n')}`,
};

const inVoice = (options) => async (appearance, run) => {
  const space = makeVoiceSpace(options);
  if (options?.files) writeVoice(space, { files: options.files });
  let app;
  try {
    app = await launchVoice(space, { appearance });
    await sizeViewport(app.browser, 1440, 900);
    await openVoice(app.browser);
    await run({ browser: app.browser, space, app });
  } finally {
    try {
      await app?.close();
    } finally {
      removeSpace(space);
    }
  }
};

const chip = { 'Ficción por entregas': 'a chip while the space has one kind of writing; the app gives the drawn menu when there are several' };
const overview = async ({ browser }) => {
  await browser.execute(() => document.querySelector('vv-voice').dispatchEvent(new KeyboardEvent('keydown', { key: 'Escape', bubbles: true })));
  await eventually(() => browser.execute(() => Boolean(document.querySelector('vv-voice-overview'))), Boolean, { message: 'the overview of Tu voz' });
};

boards('voice-2 · Tu voz', inVoice({ files: DRAWN }), [
  { board: 'Voz', within: 'vv-voice', least: 24, but: chip },
  { go: ({ browser }) => pressIn(browser, 'Editar la voz actual'), board: 'VozActual', within: 'vv-voice', least: 22,
    // The title of the open trait is a field, whose words are not read: only its name in the list is, against the drawn title.
    but: { ...chip, 'Frases cortas en la tensión': 'the drawn title is a field in the app' } },
  {
    go: async (context) => {
      await overview(context);
      await pressIn(context.browser, 'Editar la voz ideal');
    },
    board: 'VozIdeal', within: 'vv-voice', least: 14, but: chip,
  },
]);

boards('voice-2 · a trait, new and removed', inVoice({ files: DRAWN }), [
  { go: ({ browser }) => pressIn(browser, 'Añadir un rasgo'), board: 'VozEstados', cell: 'Rasgo nuevo', within: 'vv-voice main', least: 3 },
  {
    go: async (context) => {
      await overview(context);
      await pressIn(context.browser, 'Editar la voz actual');
      await pressIn(context.browser, 'Cosas que reaparecen', 'vv-voice nav');
      await pressIn(context.browser, 'Más: duplicar, ver cambios, eliminar');
      await pressIn(context.browser, 'Eliminar');
    },
    board: 'VozEstados', cell: 'Eliminar un rasgo', within: 'vv-voice ki-dialog', drawnWithin: '[data-chosen]', least: 4,
    but: { '¿Eliminar «Cosas que reaparecen»?': 'Kimen\'s dialog, as every dialog of the app; the cell draws a plain box', 'Sale de tu voz en todos los árboles. Podrás recuperarlo desde el Registro.': 'the body of that dialog' },
  },
]);

boards('voice-2 · a voice still blank', inVoice({ voice: false }), [
  { board: 'VozEstados', cell: 'Sin voz todavía', within: 'vv-voice', least: 4 },
]);

boards('voice-2 · a voice with no ideal yet', inVoice({ files: { [INDEX]: VOICE_FILES[INDEX], [CURRENT]: VOICE_FILES[CURRENT] }, voice: false, polish: false }), [
  { board: 'VozEstados', cell: 'Hay voz actual, pero no ideal', within: 'vv-voice', least: 3 },
  { board: 'VozEstados', cell: 'La distancia, sin datos', within: 'vv-voice', least: 2 },
  { board: 'VozEstados', cell: 'Sin IA, o con Pulir mi voz apagado', within: 'vv-voice', least: 1 },
]);

const withProposal = (appearance, run) => withClose(
  { appearance, review: 'close-voice', prepare: (space) => writeVoice(space, { polish: false }) },
  async ({ browser, space }) => {
    await publish(browser);
    await waitForText(browser, 'Cortas la explicación después del gesto.');
    await later(browser);
    await waitForExit(browser);
    await closeWork(browser);
    await waitForText(browser, 'Tu voz tiene una propuesta del último cierre.');
    await page(browser, 'click', 'Verla', null);
    await waitForText(browser, 'Voz actual');
    await pressIn(browser, 'Ver la propuesta');
    await waitForText(browser, 'Nada cambia hasta que decidas.');
    await sizeViewport(browser, 1440, 900);
    await run({ browser, space });
  },
);

boards('voice-2 · a proposal', withProposal, [{ board: 'VozPropuesta', within: 'vv-voice', least: 8, but: chip }]);

// With several kinds of writing the head names the one shown in a menu, as Voz draws it (VozVarias, a heading for each, was
// withdrawn).
const severalKinds = async (appearance, run) => {
  const space = makeSpace({ additions: [['mark-published/part-2.md', PART_2], ['space-additions/orillas', 'orillas']], gitRepo: false });
  writeVoice(space, { files: DRAWN });
  git(space, 'init', '-q', '-b', 'main');
  git(space, 'config', 'user.name', 'Lía Montero');
  git(space, 'config', 'user.email', 'lia@example.invalid');
  git(space, 'add', '-A');
  git(space, 'commit', '-q', '-m', 'Prepared space');
  let app;
  try {
    app = await launchVoice(space, { appearance });
    await sizeViewport(app.browser, 1440, 900);
    await openVoice(app.browser);
    await run({ browser: app.browser, space, app });
  } finally {
    try {
      await app?.close();
    } finally {
      removeSpace(space);
    }
  }
};

boards('voice-2 · several kinds of writing', severalKinds, [{ board: 'Voz', within: 'vv-voice', least: 24, must: ['Ficción por entregas'] }]);

// What the words do not say (a line, a room, a mark, an order) is measured on the piece that has it, in the app and on its board.
const MEASURED = {
  ...DRAWN,
  [CURRENT]: DRAWN[CURRENT]
    .replace('  Cuando el gesto ya lo había dicho.\n\n  *Quiero cambiarlo.*\n', '  Cuando el gesto ya lo había dicho.\n\n  *Quiero cambiarlo.*\n\n  **Así suena**\n\n  > Cerró la puerta, triste.\n')
    .concat('\n- **Repite el nombre**\n\n  Cada dos frases.\n\n  *Quiero cambiarlo.*\n'),
};

/** The marks a passage of «La distancia» opens and closes with. */
const marks = (ruler, { passage }) => {
  const words = document.querySelector(passage).textContent.trim();
  return { 'the marks around the passage': `${words.at(0)} ${words.at(-1)}` };
};

async function theDistanceQuotes(browser, renderer, dark) {
  await matchesMeasures(browser, renderer, 'a passage of La distancia', {
    board: 'Voz', width: 1440, height: 900, dark, read: marks,
    app: { passage: 'vv-voice-column-distance .gap:has(.vv-del) > p' },
    drawn: { passage: 'div[style*="repeat(3"] > section:nth-child(3) p[style*="font-prose"]' },
  });
  const wanted = await browser.execute(() => [...document.querySelectorAll('vv-voice-column-distance .gap:not(:has(.vv-del)) > p')]
    .map((words) => words.textContent.trim()));
  assert.deepEqual(wanted, ['«Cerró la puerta, triste.»', 'Cada dos frases.'], 'an example is quoted and what a trait says of itself is not');
}

/** Where the three columns of the overview draw their lines, and the room around them. */
const columns = (ruler, s) => {
  const at = (name) => document.querySelector(s[name]);
  const rows = [...document.querySelectorAll(s.rows)];
  const line = (name) => ruler.look(at(name), 'borderTopWidth', 'borderTopStyle', 'borderTopColor', 'paddingTop');
  return {
    'the heading to the line under it': ruler.below(at('head'), at('meta')),
    'that line to the first trait': ruler.below(at('meta'), rows[0]),
    'the line over «Añadir un rasgo»': line('addLine'),
    'the last trait to that line': ruler.below(rows.at(-1), at('addLine')),
    '«Añadir un rasgo» from the edge of its column': ruler.round(ruler.box(at('add')).left - ruler.box(rows[0]).left),
    'the second heading to the line under it': ruler.below(at('idealHead'), at('idealMeta')),
    'that line to the declared words': ruler.below(at('idealMeta'), at('declared')),
    'the line over the declared words': line('declared'),
    'the declared words to the passage': ruler.below(at('declared'), at('quote')),
    'the third heading to the line under it': ruler.below(at('distanceHead'), at('distanceMeta')),
    'that line to the first gap': ruler.below(at('distanceMeta'), at('gap')),
  };
};

const COLUMN = (n) => `div[style*="repeat(3"] > section:nth-child(${n})`;
const theColumns = (browser, renderer, dark) => matchesMeasures(browser, renderer, 'the columns of the overview', {
  board: 'Voz', width: 1440, height: 900, dark, read: columns,
  app: {
    head: 'vv-voice-column-current .vz-h', meta: 'vv-voice-column-current .vv-meta', rows: 'vv-voice-column-current .vz-row',
    addLine: 'vv-voice-column-current .add', add: 'vv-voice-column-current ki-button.add, vv-voice-column-current .add > ki-button',
    idealHead: 'vv-voice-column-ideal .vz-h', idealMeta: 'vv-voice-column-ideal .vv-meta', declared: 'vv-voice-column-ideal .declared', quote: 'vv-voice-column-ideal .vz-q',
    distanceHead: 'vv-voice-column-distance .vz-h', distanceMeta: 'vv-voice-column-distance .vv-meta', gap: 'vv-voice-column-distance .gap',
  },
  drawn: {
    head: `${COLUMN(1)} .vz-h`, meta: `${COLUMN(1)} .vv-meta`, rows: `${COLUMN(1)} .vz-row`,
    addLine: `${COLUMN(1)} > div:last-child`, add: `${COLUMN(1)} > div:last-child ki-button`,
    idealHead: `${COLUMN(2)} .vz-h`, idealMeta: `${COLUMN(2)} .vv-meta`, declared: `${COLUMN(2)} p[style*="padding-top"]`, quote: `${COLUMN(2)} .vz-q`,
    distanceHead: `${COLUMN(3)} .vz-h`, distanceMeta: `${COLUMN(3)} .vv-meta`, gap: `${COLUMN(3)} div[style*="padding-top: 11px"]`,
  },
});

/** VozIdeal draws the newest first, and Voz shows it: whatever the order of the file. */
async function theNewestFirst(browser, renderer, dark) {
  const first = await browser.execute(() => document.querySelector('vv-voice-column-ideal .vz-q').textContent.trim());
  await pressIn(browser, 'Editar la voz ideal');
  const listed = await eventually(() => browser.execute(() => [...document.querySelectorAll('vv-voice-ideal .words')].map((words) => words.textContent.trim())),
    (words) => words.length > 0, { message: 'the passages' });
  const newest = ['Ninguna estaba hecha para un muelle a oscuras.', 'Tenía la cara de quien ha decidido algo y todavía no sabe qué.', 'La campana siguió sonando sola.'];
  assert.deepEqual([first, ...listed], [newest[0], ...newest]);
}

/** The count beside «Esto es», in the ideal voice the step before left open. */
const theCount = (browser, renderer, dark) => matchesMeasures(browser, renderer, 'the count of passages', {
  board: 'VozIdeal', width: 1440, height: 900, dark,
  read: (ruler, { count }) => ({ 'the count beside «Esto es»': ruler.look(document.querySelector(count), 'fontSize', 'fontWeight', 'color') }),
  app: { count: 'vv-voice-ideal h2 .vv-meta' }, drawn: { count: '.vz-h h2 .vv-meta' },
});

/** Each step opens what it measures and measures it; every one is tried, so one run names all that differs. */
function measured(name, withApp, steps) {
  for (const appearance of ['light', 'dark']) {
    test(`${name} · as measured, in ${appearance}`, () => withApp(appearance, async ({ browser, space }) => {
      const renderer = await artboardRenderer();
      const wrong = [];
      try {
        for (const step of steps) await step(browser, renderer, appearance === 'dark', space).catch((error) => wrong.push(error.message));
      } finally {
        await renderer.close();
      }
      assert.equal(wrong.join('\n'), '');
    }));
  }
}

/** The way back, before the name of the space. */
const wayBack = (ruler, s) => {
  const [button, name] = [s.button, s.name].map((one) => document.querySelector(one));
  if (!button) return { 'the way back': 'none' };
  return { 'the way back': ruler.control(button), 'its size': ruler.size(button), 'from it to the name': ruler.beside(button, name) };
};

const theWayBack = (browser, renderer, dark) => matchesMeasures(browser, renderer, 'the way back', {
  board: 'Voz', width: 1440, height: 900, dark, read: wayBack,
  app: { button: 'vv-voice .bar ki-icon-button', name: 'vv-voice .crumb-home' },
  drawn: { button: 'header ki-icon-button', name: 'header ki-icon-button + span' },
});

// The small values of the boards: what only a ruler sees, read on every page of Tu voz.
const smallOfTheOverview = (ruler, s) => {
  const [link, row, above, heading, chip] = [s.link, s.row, s.above, s.heading, s.chip].map((one) => [...document.querySelectorAll(one)]);
  return {
    'the link to the passages': ruler.look(link.at(-1), 'fontSize', 'color'),
    'a row of the log': ruler.look(row[0], 'paddingTop', 'paddingBottom'),
    '«Registro» under what is above': ruler.below(ruler.words(above.at(-1)), heading[0]),
    'the chip of a trait': ruler.look(chip[0], 'paddingLeft', 'paddingRight'),
  };
};

const theSmallOfTheOverview = (browser, renderer, dark) => matchesMeasures(browser, renderer, 'the small values of the overview', {
  board: 'Voz', width: 1440, height: 900, dark, read: smallOfTheOverview,
  app: {
    link: 'vv-voice-column-ideal .vz-link', row: 'vv-voice-column-distance .log-row', above: 'vv-voice-column-distance .gap > span',
    heading: 'vv-voice-column-distance .log-h', chip: 'vv-voice-column-current .vz-chip',
  },
  drawn: {
    link: `${COLUMN(2)} > a`, row: `${COLUMN(3)} > div:last-child > div`, above: `${COLUMN(3)} div[style*="padding-top: 11px"] > span`,
    heading: `${COLUMN(3)} .vz-h + .vv-meta ~ .vz-h`, chip: `${COLUMN(1)} .vv-chip`,
  },
});

measured('voice-2 · the overview', inVoice({ files: MEASURED }), [theWayBack, theDistanceQuotes, theColumns, theSmallOfTheOverview, theNewestFirst, theCount]);

/** The navigator of a voice, the head of a trait, its labels and its foot. */
const smallOfAVoice = (ruler, s) => {
  const [nav, seg, head, label, field, foot, saved, icon, kind, hint, add] = ['nav', 'seg', 'head', 'label', 'field', 'foot', 'saved', 'icon', 'kind', 'hint', 'add']
    .map((one) => document.querySelector(s[one]));
  const rows = [...document.querySelectorAll(s.rows)];
  return {
    'the segment from the edge': ruler.round(ruler.box(seg).left - ruler.box(nav).left),
    'the segment to the list': ruler.below(seg, rows[0]),
    'the list to «Añadir un rasgo»': ruler.below(rows.at(-1), add),
    '«Añadir un rasgo» from the edge of the rows': ruler.round(ruler.box(add).left - ruler.box(rows[0]).left),
    'the hint from the edge': ruler.round(ruler.box(hint).left - ruler.box(nav).left),
    'the lines of the hint': ruler.look(hint, 'lineHeight'),
    'the head of a trait': ruler.look(head, 'alignItems', 'columnGap'),
    'a label to its field': ruler.below(label, field),
    'the foot': ruler.look(foot, 'columnGap'),
    'the icon of «Guardado»': ruler.size(icon),
    'between it and the word': ruler.look(saved, 'columnGap'),
    '«Guardado» to the kind of writing': ruler.beside(saved, kind),
  };
};

async function theSmallOfAVoice(browser, renderer, dark) {
  await pressIn(browser, 'Editar la voz actual');
  await eventually(() => browser.execute(() => Boolean(document.querySelector('vv-voice-trait footer'))), Boolean, { message: 'the open trait' });
  await pressIn(browser, 'Quiero cambiarlo', 'vv-voice-trait footer');
  await eventually(() => browser.execute(() => Boolean(document.querySelector('vv-voice .saved ki-icon'))), Boolean, { message: 'what was saved' });
  await matchesMeasures(browser, renderer, 'the small values of the current voice', {
    board: 'VozActual', width: 1440, height: 900, dark, read: smallOfAVoice,
    app: {
      nav: 'vv-voice-editor nav', seg: 'vv-voice-editor nav .vv-seg', rows: 'vv-voice-editor nav ul .vz-li', add: 'vv-voice-editor nav .add',
      hint: 'vv-voice-editor nav .hint', head: 'vv-voice-trait .head', label: 'vv-voice-trait .vz-lab', field: 'vv-voice-trait vv-voice-field',
      foot: 'vv-voice-trait footer', saved: 'vv-voice .saved', icon: 'vv-voice .saved ki-icon', kind: 'vv-voice vv-voice-kind',
    },
    drawn: {
      nav: 'nav', seg: 'nav .vv-seg', rows: 'nav .vz-li', add: 'nav ki-button', hint: 'nav .vv-meta', head: 'main > div > div:first-child',
      label: 'main section .vz-lab', field: 'main section .vz-txt', foot: 'main section:last-of-type', saved: 'header .vv-meta',
      icon: 'header .vv-meta ki-icon', kind: 'header .vv-chip',
    },
  });
  await overview({ browser });
}

const smallOfTheIdeal = (ruler, s) => {
  const [first, second] = [...document.querySelectorAll(s.paragraphs)];
  const [heading, row] = [s.heading, s.row].map((one) => document.querySelector(one));
  return {
    'between two declared paragraphs': ruler.below(first, second),
    'the heading to the list': ruler.below(heading, row),
    'the height of a passage': ruler.round(ruler.box(row).height),
  };
};

async function theSmallOfTheIdeal(browser, renderer, dark) {
  await pressIn(browser, 'Editar la voz ideal');
  await eventually(() => browser.execute(() => document.querySelectorAll('vv-voice-ideal .vv-prose p').length), (count) => count > 1, { message: 'what is declared' });
  await matchesMeasures(browser, renderer, 'the small values of the ideal voice', {
    board: 'VozIdeal', width: 1440, height: 900, dark, read: smallOfTheIdeal,
    app: { paragraphs: 'vv-voice-ideal .vv-prose p', heading: 'vv-voice-ideal .vz-h', row: 'vv-voice-ideal li' },
    drawn: { paragraphs: '.vz-txt p', heading: '.vz-h', row: '.vz-h + div > div' },
  });
  // The closed menu takes no row, and open it still comes out by its button.
  await browser.execute(() => document.querySelector('vv-voice-ideal li ki-icon-button').click());
  const placed = () => browser.execute(() => {
    const [button, item] = ['li ki-icon-button', 'li ki-menu ki-menu-item'].map((one) => document.querySelector(`vv-voice-ideal ${one}`).getBoundingClientRect());
    return { shown: item.height > 0, left: Math.round(item.left - button.left), right: Math.round(item.right - button.right), below: Math.round(item.top - button.bottom) };
  });
  await eventually(placed, ({ shown, left, right, below }) => shown && Math.min(Math.abs(left), Math.abs(right)) < 24 && below > -4 && below < 24, { message: 'the menu of a passage by its button' });
  await browser.keys('Escape');
  await overview({ browser });
}

measured('voice-2 · the small values of a voice', inVoice({ files: DRAWN }), [theSmallOfAVoice, theSmallOfTheIdeal]);

const notice = (ruler, s) => {
  const [line, icon] = [s.line, s.icon].map((one) => document.querySelector(one));
  return {
    'the notice': ruler.look(line, 'paddingTop', 'paddingLeft', 'columnGap', 'backgroundColor', 'borderTopLeftRadius'),
    'its icon': `${ruler.size(icon)} · ${ruler.look(icon, 'color')}`,
  };
};

const theNotice = (browser, renderer, dark) => matchesMeasures(browser, renderer, 'the notice without the AI', {
  board: 'VozEstados', cell: 'Sin IA, o con Pulir mi voz apagado', width: 1440, height: 900, dark, read: notice,
  app: { line: 'vv-voice-overview .note', icon: 'vv-voice-overview .note ki-icon' },
  drawn: { line: '[data-chosen] .gi-f > div > div', icon: '[data-chosen] .gi-f ki-icon' },
});

const formatBar = (ruler, s) => {
  const bar = document.querySelector(s.bar);
  const buttons = [...document.querySelectorAll(s.buttons)];
  if (!buttons.length) return { 'the buttons': 'made by hand' };
  return {
    'the bar': ruler.look(bar, 'borderTopLeftRadius', 'paddingTop', 'columnGap'),
    'the buttons': buttons.map((button) => ruler.control(button)).join(' | '),
    'a button': ruler.size(buttons[0]),
  };
};

async function theFormatBar(browser, renderer, dark) {
  await pressIn(browser, 'Editar la voz actual');
  await eventually(() => browser.execute(() => {
    const field = document.querySelector('vv-voice-trait [contenteditable][aria-label="Cómo es"]');
    if (!field?.textContent.trim()) return false;
    field.focus();
    getSelection().selectAllChildren(field);
    return Boolean(document.querySelector('.vv-voice-tools'));
  }), Boolean, { message: 'the format bar over the selection' });
  await matchesMeasures(browser, renderer, 'the format bar', {
    board: 'VozEstados', cell: 'Formato, al seleccionar', width: 1440, height: 900, dark, read: formatBar,
    app: { bar: '.vv-voice-tools', buttons: '.vv-voice-tools ki-icon-button' },
    drawn: { bar: '[data-chosen] .vv-pop', buttons: '[data-chosen] .vv-pop ki-icon-button' },
  });
}

measured('voice-2 · the notice and the format bar', inVoice({ files: DRAWN, polish: false }), [theNotice, theFormatBar]);

/** What every empty field asks, as VozEstados «Rasgo nuevo» draws it, and what «Esto es» says with nothing marked. */
async function theEmptyFields(browser) {
  const asked = (label) => eventually(() => browser.execute((named) => document.querySelector(`vv-voice [aria-label="${named}"] p.is-editor-empty`)?.dataset.placeholder ?? null, label),
    (words) => words !== null, { message: `the empty field «${label}»` });
  await pressIn(browser, 'Escribir mi voz ideal');
  const ideal = {
    declared: await asked('Lo que declaras para tu voz ideal'),
    ...await browser.execute(() => ({
      heading: document.querySelector('vv-voice-ideal h2').textContent.trim(),
      under: document.querySelector('vv-voice-ideal section > p')?.textContent.trim() ?? null,
      nav: document.querySelector('vv-voice nav [class="vz-li"]:not([aria-current]) small')?.textContent.trim() ?? null,
    })),
  };
  await overview({ browser });
  await pressIn(browser, 'Escribir el primer rasgo');
  assert.deepEqual({ ...ideal, how: await asked('Cómo es'), when: await asked('Cuándo no') }, {
    declared: 'Una frase basta.',
    heading: 'Esto es',
    under: 'También cuentan los pasajes que marques con «Esto es».',
    nav: null,
    how: 'Qué haces y qué efecto tiene. Dos frases bastan.',
    when: 'En qué momentos no vale. Puede quedarse vacío.',
  });
}

measured('voice-2 · a voice still blank', inVoice({ voice: false }), [theEmptyFields]);

/** A part is named as VozPropuesta names it, «8 (II)», and as the rest of the app does, not by the long name the voice's files keep. */
async function theNameOfThePart(browser) {
  const named = await browser.execute(() => [...document.querySelectorAll('vv-voice-proposal .quote button')].map((quote) => quote.textContent.trim()));
  assert.deepEqual([...new Set(named)], ['5 (II)']);
}

measured('voice-2 · a proposal', withProposal, [theNameOfThePart]);

/** Three cuts of voice comments of the chapter that she accepted: what a proposal gives as its reason. */
function acceptedCuts(space) {
  const part = 'branches/ep3-harvest-festival/ch-05-iris/part-1.md';
  const comments = ['c1', 'c2', 'c3'].map((id) => ({ id, label: 'voz' }));
  const leaves = path.join(space, 'tidewater/.vivarium/leaves', `${part}.json`);
  mkdirSync(path.dirname(leaves), { recursive: true });
  writeFileSync(leaves, JSON.stringify({ comments }));
  writeFileSync(path.join(space, 'tidewater/.vivarium/decisions.jsonl'),
    comments.map(({ id }) => `${JSON.stringify({ kind: 'acceptComment', branch: part, commentId: id, quote: 'Esperó, y Nora contaba.' })}\n`).join(''));
}

/** A close that proposes changing a trait she wants to change, with the three acceptances that explain it. */
const withChange = (appearance, run) => withClose(
  {
    appearance, review: 'close-voice-changed',
    prepare: (space) => {
      writeVoice(space, { polish: false, files: DRAWN });
      acceptedCuts(space);
    },
  },
  async ({ browser, space }) => {
    await publish(browser);
    await waitForText(browser, 'Quita la glosa que sigue a cada gesto');
    await later(browser);
    await waitForExit(browser);
    await closeWork(browser);
    await openVoice(browser);
    await pressIn(browser, 'Ver la propuesta');
    await waitForText(browser, 'Nada cambia hasta que decidas.');
    await sizeViewport(browser, 1440, 900);
    await run({ browser, space });
  },
);

const proposalCards = (ruler, s) => {
  const card = document.querySelector(s.card);
  const [label, name, how] = [s.label, s.name, s.how].map((one) => document.querySelector(one));
  return {
    'the room inside a card': ruler.look(card, 'paddingTop', 'paddingLeft'),
    'the trait': ruler.look(name, 'fontWeight', 'fontSize', 'color'),
    'what it says': ruler.look(how, 'color', 'fontSize', 'lineHeight'),
    'the label to the trait': ruler.below(ruler.words(label), name),
    'the trait to what it says': ruler.below(name, how),
  };
};

const theProposalCards = (browser, renderer, dark) => matchesMeasures(browser, renderer, 'a card of the proposal', {
  board: 'VozPropuesta', width: 1440, height: 900, dark, read: proposalCards,
  app: { card: 'vv-voice-proposal .cards .vv-card', label: 'vv-voice-proposal .cards .vz-lab', name: 'vv-voice-proposal .cards b', how: 'vv-voice-proposal .cards b + p' },
  drawn: { card: '.vv-card', label: '.vv-card > .vv-meta', name: '.vv-card b', how: '.vv-card b + p' },
});

const proposalReason = (ruler, s) => {
  const [label, count, first, second] = [s.label, s.count, s.first, s.second].map((one) => document.querySelector(one));
  if (!count) return { 'the count': 'not on the line of «Por qué lo propone»' };
  return {
    'the count beside the label': ruler.look(count, 'fontSize', 'fontWeight', 'color'),
    'the label to the count': ruler.beside(ruler.words(label), ruler.words(count)),
    'the label to the first passage': ruler.below(label, first),
    'the room of a passage': ruler.look(first, 'paddingTop', 'paddingBottom', 'borderTopWidth', 'borderTopColor'),
    'between passages': second ? ruler.below(first, second) : 0,
  };
};

const theReason = (browser, renderer, dark) => matchesMeasures(browser, renderer, 'why the change is proposed', {
  board: 'VozPropuesta', width: 1440, height: 900, dark, read: proposalReason,
  app: {
    label: 'vv-voice-proposal section .vz-lab', count: 'vv-voice-proposal section .vz-lab span', first: 'vv-voice-proposal .quote',
    second: 'vv-voice-proposal .quote + .quote',
  },
  drawn: {
    label: 'section .vz-lab', count: 'section .vz-lab span', first: 'section > div > div:first-child',
    second: 'section > div > div:nth-child(2)',
  },
});

const proposalHead = (ruler, s) => {
  const [who, title, subtitle, place] = [s.who, s.title, s.subtitle, s.place].map((one) => document.querySelector(one));
  return {
    'who proposes to the title': ruler.below(who, title),
    'the title to the subtitle': ruler.below(title, subtitle),
    'the lines of the subtitle': ruler.look(subtitle, 'lineHeight', 'fontSize', 'color'),
    'the place of a passage': ruler.look(place, 'fontSize', 'color'),
  };
};

const theProposalHead = (browser, renderer, dark) => matchesMeasures(browser, renderer, 'the head of the proposal', {
  board: 'VozPropuesta', width: 1440, height: 900, dark, read: proposalHead,
  app: { who: 'vv-voice-proposal header .vv-meta', title: 'vv-voice-proposal h1', subtitle: 'vv-voice-proposal .sub', place: 'vv-voice-proposal .quote button' },
  drawn: { who: 'p.vv-meta', title: 'h1', subtitle: 'h1 + p', place: 'section > div a' },
});

async function theRowThatWaits(browser, renderer, dark) {
  await pressIn(browser, 'Atrás', 'vv-voice .bar');
  await eventually(() => browser.execute(() => Boolean(document.querySelector('vv-voice-overview .banner'))), Boolean, { message: 'the row that waits' });
  await matchesMeasures(browser, renderer, 'the row of a proposal', {
    board: 'Voz', width: 1440, height: 900, dark,
    read: (ruler, { row }) => ({ 'the room inside it': ruler.look(document.querySelector(row), 'paddingTop', 'paddingRight', 'paddingBottom', 'paddingLeft') }),
    app: { row: 'vv-voice-overview .banner' }, drawn: { row: 'a[href="VozPropuesta.dc.html"]' },
  });
}

measured('voice-2 · a trait changed', withChange, [theProposalCards, theReason, theProposalHead, theRowThatWaits]);

/** A part with its first paragraph just marked «Esto es», which opens the card of the cell of that name. */
const justMarked = async (appearance, run) => {
  const space = makeVoiceSpace({ voice: false });
  let app;
  try {
    app = await launchVoice(space, { appearance });
    await sizeViewport(app.browser, 1440, 900);
    await openPart2(app.browser);
    await page(app.browser, 'selectBetween', PARAGRAPH.slice(0, 40), 0, PARAGRAPH.slice(-40), 40);
    await eventually(() => page(app.browser, 'find', 'Esto es', 'editor'), (hits) => hits.length > 0, { message: 'Esto es on the selection' });
    await page(app.browser, 'click', 'Esto es', 'editor');
    await waitForText(app.browser, 'Guardado en tu voz ideal');
    await run({ browser: app.browser, space });
  } finally {
    try {
      await app?.close();
    } finally {
      removeSpace(space);
    }
  }
};

const card = (ruler, s) => {
  const [pop, title, field, row] = [s.pop, s.title, s.field, s.row].map((one) => document.querySelector(one));
  const [first, second] = row.children;
  return {
    'the card': `${ruler.round(ruler.box(pop).width)} wide, ${ruler.look(pop, 'paddingTop', 'paddingLeft')}`,
    'the title': ruler.look(title, 'fontWeight'),
    'an icon before the title': String(Boolean(title.querySelector('ki-icon'))),
    'the field': `${ruler.round(ruler.box(field).height)} high · ${ruler.look(field, 'backgroundColor', 'borderTopColor', 'borderTopLeftRadius')}`,
    'the title to the field': ruler.below(ruler.words(title), field),
    'the field to the buttons': ruler.below(field, first),
    'the first button': ruler.control(first),
    'the second button': ruler.control(second),
    'between the buttons': ruler.beside(first, second),
  };
};

const theMarkedCard = (browser, renderer, dark) => matchesMeasures(browser, renderer, 'the card after «Esto es»', {
  board: 'VozEstados', cell: 'Marcar «Esto es» desde el texto', width: 1440, height: 900, dark, read: card,
  app: { pop: 'vv-voice-marked .vv-pop', title: 'vv-voice-marked p', field: 'vv-voice-marked input', row: 'vv-voice-marked .vv-pop > div' },
  drawn: { pop: '[data-chosen] .vv-pop', title: '[data-chosen] .vv-pop > b', field: '[data-chosen] .vv-ar-inp', row: '[data-chosen] .vv-pop > div:last-child' },
});

measured('voice-2 · a passage just marked', justMarked, [theMarkedCard]);

const search = (ruler, s) => {
  const [card, head, close, field, first, second] = [s.card, s.head, s.close, s.field, s.first, s.second].map((one) => document.querySelector(one));
  if (!card) return { 'the card': 'no shared card' };
  const place = first.querySelector('small');
  return {
    'the card': ruler.look(card, 'borderTopLeftRadius', 'backgroundColor', 'boxShadow'),
    'its title': ruler.look(head, 'fontSize', 'lineHeight', 'fontWeight', 'paddingTop', 'paddingRight', 'paddingBottom', 'paddingLeft'),
    'the control that closes it': ruler.control(close),
    'the field': `${ruler.round(ruler.box(field).height)} high · ${ruler.look(field, 'borderTopColor', 'boxShadow', 'borderTopLeftRadius', 'marginLeft')}`,
    'a row': ruler.look(first, 'minHeight', 'borderTopLeftRadius', 'paddingLeft'),
    'the lit row': ruler.look(first, 'backgroundColor', 'color'),
    'the next row': ruler.look(second, 'backgroundColor', 'color'),
    'the sentence': ruler.look(first.querySelector('span'), 'fontSize'),
    'the place of the sentence': ruler.look(place, 'fontSize', 'color'),
    'the place from the right': ruler.round(ruler.box(first).right - ruler.box(place).right),
  };
};

/** «Añadir un pasaje» of a trait, as its cell draws it: one row is lit, the arrows move it and ↵ takes it. */
async function thePassageSearch(browser, renderer, dark, space) {
  await pressIn(browser, 'Editar la voz actual');
  await pressIn(browser, 'Añadir un pasaje');
  await eventually(() => browser.execute(() => {
    const field = document.querySelector('vv-voice-passage-add input');
    if (!field) return false;
    field.value = 'barca';
    field.dispatchEvent(new Event('input', { bubbles: true }));
    return true;
  }), Boolean, { message: 'the search' });
  const rows = () => browser.execute(() => [...document.querySelectorAll('vv-voice-passage-add .vv-ar-l button, vv-voice-passage-add li button')]
    .map((row) => ({ words: row.querySelector('span').textContent.trim(), lit: row.hasAttribute('data-active') })));
  const found = await eventually(rows, (list) => list.length > 1, { message: 'the sentences with that word' });
  await matchesMeasures(browser, renderer, 'the search of a passage', {
    board: 'VozEstados', cell: 'Añadir un pasaje', width: 1440, height: 900, dark, read: search,
    app: {
      card: 'vv-voice-passage-add .vv-ar', head: 'vv-voice-passage-add .vv-ar-h', close: 'vv-voice-passage-add ki-icon-button', field: 'vv-voice-passage-add .vv-ar-s',
      first: 'vv-voice-passage-add .vv-ar-i:nth-child(1)', second: 'vv-voice-passage-add .vv-ar-i:nth-child(2)',
    },
    drawn: {
      card: '[data-chosen] .vv-ar', head: '[data-chosen] .vv-ar-h', close: '[data-chosen] ki-icon-button', field: '[data-chosen] .vv-ar-s',
      first: '[data-chosen] .vv-ar-i:nth-child(1)', second: '[data-chosen] .vv-ar-i:nth-child(2)',
    },
  });
  const press = (key) => browser.execute((name) => document.querySelector('vv-voice-passage-add input').dispatchEvent(new KeyboardEvent('keydown', { key: name, bubbles: true, cancelable: true })), key);
  await press('ArrowDown');
  await eventually(rows, (list) => list[1].lit && !list[0].lit, { message: 'the arrow lights the next row' });
  await press('Enter');
  await eventually(() => readFileSync(path.join(space, CURRENT), 'utf8'), (source) => source.includes(found[1].words), { message: '↵ takes the lit sentence' });
}

/** What stands under the passages of a trait, how far from the edge of its column and how far apart. */
const sounds = (ruler, s) => {
  const buttons = [...document.querySelectorAll(s.buttons)];
  const edge = ruler.box(document.querySelector(s.label)).left;
  return {
    'the buttons under «Así suena»': buttons.map((button) => ruler.control(button)).join(' | '),
    'the first of them from the edge': ruler.round(ruler.box(buttons[0]).left - edge),
    'between them': buttons.length > 1 ? ruler.beside(buttons[0], buttons[1]) : 0,
  };
};

async function theButtonsOfAPassage(browser, renderer, dark) {
  await pressIn(browser, 'Editar la voz actual');
  await eventually(() => browser.execute(() => document.querySelectorAll('vv-voice-trait .sounds ki-button').length), Boolean, { message: 'the open trait' });
  await matchesMeasures(browser, renderer, 'the passages of a saved trait', {
    board: 'VozActual', width: 1440, height: 900, dark, read: sounds,
    // VozActual draws the first button alone: «Pegar texto» stands after it, as VozEstados draws the two together.
    app: { label: 'vv-voice-trait .sounds .vz-lab', buttons: 'vv-voice-trait .sounds .row ki-button:first-child' },
    drawn: { label: 'section:nth-of-type(3) .vz-lab', buttons: 'section:nth-of-type(3) > div:last-child ki-button' },
  });
  await pressIn(browser, 'Añadir un rasgo');
  await eventually(() => browser.execute(() => document.querySelector('vv-voice-trait .name')?.value === ''), Boolean, { message: 'a new trait' });
  await matchesMeasures(browser, renderer, 'the passages of a new trait', {
    board: 'VozEstados', cell: 'Rasgo nuevo', width: 1440, height: 900, dark, read: sounds,
    app: { label: 'vv-voice-trait .sounds .vz-lab', buttons: 'vv-voice-trait .sounds .row ki-button' },
    drawn: { label: '[data-chosen] .gi-f > div > div:last-child > .vz-lab', buttons: '[data-chosen] .gi-f ki-button' },
  });
}

measured('voice-2 · the buttons of «Así suena»', inVoice({ files: DRAWN }), [theButtonsOfAPassage]);

measured('voice-2 · adding a passage', inVoice({ files: DRAWN }), [thePassageSearch]);

/** The head of the open trait: what its name leaves cut, how tall it is, where the first label starts and «⋯» ends. */
const traitHead = () => {
  const pane = document.querySelector('vv-voice-trait');
  const [article, name, more, label] = ['article', '.name', '.head ki-icon-button', '.vz-lab'].map((one) => pane.querySelector(one));
  const box = (one) => one.getBoundingClientRect();
  return {
    cut: name.scrollWidth > name.clientWidth || name.scrollHeight > name.clientHeight,
    height: box(name).height,
    under: Math.round(box(label).top - box(name).bottom),
    short: Math.round(box(article).right - parseFloat(getComputedStyle(article).paddingRight) - box(more).right),
  };
};

const LONG_NAME = 'Frases cortas después de un gesto; las largas, para cuando la escena respira y nadie mira';

test('voice-2 · a long name of a trait goes on in the next line, and Enter leaves it', () => inVoice({ files: DRAWN })('light', async ({ browser, space }) => {
  await pressIn(browser, 'Editar la voz actual');
  await eventually(() => browser.execute(() => Boolean(document.querySelector('vv-voice-trait .name'))), Boolean, { message: 'the open trait' });
  assert.deepEqual(await browser.execute(traitHead), { cut: false, height: 36, under: 26, short: 0 }, 'a name of one line, as VozActual draws it');
  // Pasted over two lines, and the field left.
  const pasted = await browser.execute((words) => {
    const name = document.querySelector('vv-voice-trait .name');
    name.focus();
    name.select();
    const clipboardData = new DataTransfer();
    clipboardData.setData('text/plain', words);
    name.dispatchEvent(new ClipboardEvent('paste', { clipboardData, bubbles: true, cancelable: true }));
    const { value } = name;
    name.blur();
    return value;
  }, LONG_NAME.replace('; ', ';\n'));
  assert.equal(pasted, LONG_NAME, 'its line breaks are spaces at once');
  await eventually(() => readFileSync(path.join(space, CURRENT), 'utf8'), (source) => source.includes(`**${LONG_NAME}**`), { message: 'the name saved in one line' });
  const { cut, height, under, short } = await browser.execute(traitHead);
  assert.deepEqual({ cut, lines: height / 36, under, short }, { cut: false, lines: 2, under: 26, short: 0 }, 'nothing of a long name is cut');
  // A new trait: its name written as dictation writes it, which changes nothing a field counts, and another typed, which does.
  for (const [words, dictated] of [['El farol se apaga', true], ['La marea no espera', false]]) {
    await pressIn(browser, 'Añadir un rasgo');
    await eventually(() => browser.execute(() => document.activeElement?.matches('vv-voice-trait .name') && document.activeElement.value === ''), Boolean, { message: 'the name of a new trait' });
    await browser.execute((said, spoken) => {
      const name = document.activeElement;
      if (!spoken) return document.execCommand('insertText', false, said);
      name.setRangeText(said, 0, 0, 'end');
      return name.dispatchEvent(new InputEvent('input', { bubbles: true }));
    }, words, dictated);
    await browser.keys('Enter');
    await eventually(() => readFileSync(path.join(space, CURRENT), 'utf8'), (source) => source.includes(`- ${words}`), { message: 'the new trait saved' });
    assert.equal(await browser.execute(() => document.activeElement?.matches('vv-voice-trait .name') ?? false), false, 'Enter leaves the field');
    await eventually(() => browser.execute(() => Boolean(document.querySelector('vv-voice-trait footer'))), Boolean, { message: 'the saved trait' });
    await new Promise((done) => setTimeout(done, 500));
    assert.equal(readFileSync(path.join(space, CURRENT), 'utf8').split(words).length - 1, 1, 'the trait is added once');
  }
}));
