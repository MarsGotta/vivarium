// «Descubrimientos» (P22), in light and dark: every text is legible. Its new boards are not in design/canvas yet, so the screens
// are compared with them by eye, from the captures VIVARIUM_SHOTS keeps.
import { mkdirSync, writeFileSync } from 'node:fs';
import path from 'node:path';
import { test } from 'node:test';
import { sizeViewport } from '../support/design-page.mjs';
import { launchApp } from '../support/app.mjs';
import { checkContrast } from '../support/contrast.mjs';
import { openPart } from '../support/add-to-root.mjs';
import { guide, scene, story } from '../support/discoveries.mjs';
import { ROOT } from '../support/paths.mjs';
import { git, makeSpace, removeSpace } from '../support/space.mjs';
import { eventually, openView, openWork } from '../support/ui.mjs';

const SHOTS = process.env.VIVARIUM_SHOTS;

async function app(appearance, work, fill = story, view = 'Descubrimientos') {
  const space = makeSpace();
  fill(space);
  git(space, 'add', '-A');
  git(space, 'commit', '-q', '-m', 'Story');
  let launched;
  try {
    launched = await launchApp(space, { appearance });
    await openWork(launched.browser);
    if (view) await openView(launched.browser, view);
    await sizeViewport(launched.browser, 1440, 900);
    await work({ browser: launched.browser, appearance });
  } finally {
    await launched?.close();
    removeSpace(space);
  }
}

const press = (browser, selector) => eventually(() => browser.execute((selector) => {
  const found = document.querySelector(selector);
  (found?.localName === 'ki-segment' ? found.shadowRoot.querySelector('button') : found)?.click();
  return Boolean(found);
}, selector), Boolean, { message: `${selector} to press` });

const shown = (browser, selector) => eventually(() => browser.execute((selector) => Boolean(document.querySelector(selector)), selector), Boolean, { message: selector });

const measured = async ({ browser, appearance }, name, expected) => {
  await checkContrast(browser, `${name} in ${appearance}`, expected);
  if (!SHOTS) return;
  mkdirSync(path.resolve(ROOT, SHOTS), { recursive: true });
  writeFileSync(path.resolve(ROOT, SHOTS, `${name}-${appearance}.png`), await browser.takeScreenshot(), 'base64');
};

const moments = async (context) => {
  await press(context.browser, 'vv-who-knows [data-group="undecided"] button.row');
  await eventually(() => context.browser.execute(() => Boolean(document.querySelector('vv-discovery-choices'))), Boolean, { message: 'the panel' });
  await measured(context, 'momentos', ['Descubrimientos', 'Sin decidir dónde']);
};

const route = async (context) => {
  await press(context.browser, 'vv-who-knows .vv-seg ki-segment:nth-child(2)');
  await eventually(() => context.browser.execute(() => Boolean(document.querySelector('vv-discovery-line'))), Boolean, { message: 'the lines' });
  await measured(context, 'recorrido', ['Quien lee va por delante']);
};

for (const appearance of ['light', 'dark']) {
  test(`E170 · «Descubrimientos» is legible in Momentos and Recorrido, in ${appearance}`, () => app(appearance, async (context) => {
    await moments(context);
    await route(context);
  }));
}

for (const appearance of ['light', 'dark']) {
  for (const [name, fill] of [['preparar', scene(2)], ['preparar-tres', scene(3)], ['preparar-guia', guide]]) {
    test(`E171 · «Preparar», open, is legible (${name}), in ${appearance}`, () => app(appearance, async (context) => {
      await openPart(context.browser, 'Parte (II)');
      await press(context.browser, 'vv-prepare-bar .prepare-bar');
      await shown(context.browser, 'vv-prepare-scene p');
      await measured(context, name, ['Ver en Descubrimientos']);
    }, fill, null));
  }

  test(`E159 · in a guide the view is legible, in ${appearance}`, () => app(appearance, async (context) => {
    await press(context.browser, 'vv-discovery-glances button.told');
    await shown(context.browser, 'vv-discovery-trail');
    await measured(context, 'libre', ['Qué aprende quien lee']);
    await press(context.browser, 'vv-who-knows .vv-seg ki-segment:nth-child(2)');
    await shown(context.browser, 'vv-discovery-line .dot');
    await measured(context, 'libre-recorrido', ['Se nombra antes de explicarse']);
  }, guide));
}
