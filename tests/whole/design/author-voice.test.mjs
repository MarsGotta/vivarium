// gdd:voice-2 — «Tu voz» says what it shares with its boards as they draw it, light and dark: the overview with "Voz.dc.html",
// a trait with "VozActual.dc.html", the ideal voice with "VozIdeal.dc.html", a proposal with "VozPropuesta.dc.html", and what it
// shows with little or nothing written with the cells of "VozEstados.dc.html".
import { sizeViewport } from '../support/design-page.mjs';
import { later, publish, waitForExit, withClose } from '../support/cycle-close.mjs';
import { boards } from '../support/same-words.mjs';
import { PART_2 } from '../support/paths.mjs';
import { git, makeSpace, removeSpace } from '../support/space.mjs';
import { eventually, closeWork, page } from '../support/ui.mjs';
import { waitForText } from '../support/claude-review.mjs';
import {
  CURRENT, DECLARED, IDEAL, INDEX, VOICE_FILES, launchVoice, makeVoiceSpace, openVoice, pressIn, writeVoice,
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
