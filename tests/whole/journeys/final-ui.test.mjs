// gdd:final-ui-1 final-ui-2 final-ui-3 final-ui-4 final-ui-5 final-ui-6
// What a last look at a real author space found on the screens: the library card quotes the author and not the template, the
// resume keeps «Seguir en…» in the first screen, the trail's place level is the node's own label, a document's first heading
// is not drawn twice, the map opens whole and with no card, and the skills' descriptions are plain words.
import assert from 'node:assert/strict';
import { readFileSync, writeFileSync, mkdirSync } from 'node:fs';
import path from 'node:path';
import { test } from 'node:test';
import { launchApp } from '../support/app.mjs';
import { sizeViewport } from '../support/design-page.mjs';
import { write } from '../support/maps.mjs';
import { makeChatSpace } from '../support/chat.mjs';
import { inOutline, openEscaleta, OUTLINE, outlineSpace } from '../support/outline.mjs';
import { NOW, WHERE, at, branchesChangedAt, commitAt, launchAt, prepareSpace, whereWeAreFile } from '../support/resume.mjs';
import { openSection, skillRows } from '../support/settings.mjs';
import { git, makeSpace, removeSpace } from '../support/space.mjs';
import { eventually, expandAll, openBranch, openWork, page, waitForLibrary, openView, pageOnce } from '../support/ui.mjs';

const LONG = [
  'Esto se lee lo primero al volver después de unos días sin escribir. Última actualización: 9 de diciembre de 2026.',
  '**Publicado.** El capítulo 5 está entero, con la víspera de Mollie y la parte (I) de Aida. Las dos salieron el mismo día, el martes 1 de diciembre, y desde entonces no se ha movido nada en el calendario.',
  '**Lo que sigue.** La parte (II) del capítulo 5 sale el miércoles 9 de diciembre, y con ella el capítulo está entero. Después vienen los tres capítulos del episodio siguiente, uno cada día, con los cortes que se pidieron.',
  'Quedan para lectura la amistad entre Iris y Nora, la petición de Theo y la noche en casa de los Marlow. Nada de esto cambia el orden de salida de las partes que ya están programadas.',
  'La hora de la segunda marea y el uso del faro se precisan en el capítulo siguiente, y de ahí no hay que moverse hasta que el episodio esté cerrado por completo.',
].join('\n\n');

async function within(space, run, { width = 1440, height = 900, launch = (folder) => launchApp(folder) } = {}) {
  let app;
  try {
    app = await launch(space);
    await sizeViewport(app.browser, width, height);
    return await run(app.browser);
  } finally {
    await app?.close();
    removeSpace(space);
  }
}

test('final-ui-1 · the library card quotes the first line the author wrote, as plain words, and skips the template\'s', async () => {
  const space = prepareSpace();
  writeFileSync(path.join(space, WHERE), whereWeAreFile(`<!-- Se actualiza al cerrar cada sesión.\nNo es para el chat. -->\n\n${LONG}`));
  commitAt(space, 'Where we are', at(9, 20, 0));
  await within(space, async (browser) => {
    await waitForLibrary(browser);
    const card = await eventually(() => browser.execute(() => document.querySelector('vv-tree-card .where')?.textContent.trim() ?? null), Boolean, { message: 'the card\'s line' });
    assert.match(card, /^Publicado\. El capítulo 5 está entero/);
    assert.doesNotMatch(card, /Esto se lee lo primero|<!--|\*\*/);
  });
});

for (const [width, height] of [[1440, 900], [1100, 720]]) {
  test(`final-ui-2 · «Dónde estamos» shows four lines and «Ver más», and «Seguir en…» is in the first screen at ${width}×${height}`, async () => {
    const space = prepareSpace();
    writeFileSync(path.join(space, WHERE), whereWeAreFile(LONG));
    branchesChangedAt(space, { part1: at(8, 18, 0), part2: at(9, 19, 40) });
    commitAt(space, 'Where we are', at(9, 20, 0));
    await within(space, async (browser) => {
      await openWork(browser);
      const read = () => browser.execute(() => {
        const body = document.querySelector('vv-resume-section .body');
        const offer = [...document.querySelectorAll('vv-resume-section .follow ki-button')][0];
        const toggle = document.querySelector('vv-resume-section .more');
        return body && {
          body: body.getBoundingClientRect().height,
          full: body.scrollHeight,
          offerBottom: offer?.getBoundingClientRect().bottom ?? null,
          toggle: toggle?.textContent.trim() ?? null,
          expanded: toggle?.getAttribute('aria-expanded') ?? null,
          height: innerHeight,
        };
      });
      const closed = await eventually(read, (view) => view?.toggle !== null, { message: 'the clamped text with its toggle' });
      assert.ok(closed.body <= 113, `four lines at most: ${closed.body}`);
      assert.ok(closed.full > closed.body, 'there is more text than the four lines');
      assert.equal(closed.toggle, 'Ver más');
      assert.ok(closed.offerBottom !== null && closed.offerBottom <= closed.height, `«Seguir en…» is in the first screen: ${closed.offerBottom} of ${closed.height}`);
      await browser.execute(() => document.querySelector('vv-resume-section .more').click());
      const open = await eventually(read, (view) => view?.toggle === 'Ver menos', { message: 'the whole text' });
      assert.equal(open.expanded, 'true');
      assert.ok(open.body > closed.body, 'the whole text is taller');
      await browser.execute(() => document.querySelector('vv-resume-section .more').click());
      await eventually(read, (view) => view?.toggle === 'Ver más' && view.body <= 113, { message: 'four lines again' });
    }, { width, height, launch: (folder) => launchAt(folder, NOW) });
  });
}

test('final-ui-2 · a «Dónde estamos» that fits in its four lines is shown as it is, with no fade and nothing to open; one that does not fit fades until it is opened', async () => {
  const fade = (browser) => browser.execute(() => {
    const body = document.querySelector('vv-resume-section .body');
    return body && { fits: body.scrollHeight <= body.clientHeight + 1, mask: getComputedStyle(body).maskImage, toggle: document.querySelector('vv-resume-section .more') !== null };
  });
  for (const [text, fits] of [['Nora no suelta las cartas. '.repeat(7).trim(), true], [LONG, false]]) {
    const space = prepareSpace();
    writeFileSync(path.join(space, WHERE), whereWeAreFile(text));
    branchesChangedAt(space, { part1: at(8, 18, 0), part2: at(9, 19, 40) });
    commitAt(space, 'Where we are', at(9, 20, 0));
    await within(space, async (browser) => {
      await openWork(browser);
      const shown = await eventually(() => fade(browser), (view) => view && view.toggle === !fits, { message: `the card of a text that ${fits ? 'fits' : 'does not fit'}` });
      assert.equal(shown.fits, fits);
      assert.equal(shown.mask === 'none', fits, `the fade: ${shown.mask}`);
      if (fits) return;
      await browser.execute(() => document.querySelector('vv-resume-section .more').click());
      await eventually(() => fade(browser), (view) => view?.mask === 'none', { message: 'the open text with no fade' });
    }, { launch: (folder) => launchAt(folder, NOW) });
  }
});

test('final-ui-3 · the trail shows the whole way to the open node, each level with its text as its tooltip, and nothing is cut at 1440', () => within(makeSpace(), async (browser) => {
  await openWork(browser);
  await expandAll(browser);
  await openBranch(browser, 'Parte (II)');
  const trail = await browser.execute(() => [...document.querySelectorAll('header .trail .level')].map((level) => ({
    text: level.textContent.trim(), title: level.getAttribute('title'), cut: level.scrollWidth > level.clientWidth,
  })));
  const place = trail.at(-1);
  assert.equal(place.text, 'Parte (II)');
  assert.deepEqual(trail.map((level) => level.text), ['Tidewater', 'Episodio 3', 'Capítulo 5', 'Parte (II)'], 'the whole way, from the work to the part');
  assert.ok(trail.every((level) => level.title === level.text), 'each level keeps its text as its tooltip');
  assert.deepEqual(trail.filter((level) => level.cut), [], 'no level is cut');
}));

test('final-ui-4 · a document whose first block is its own title is not given a second title, and the chips stay', async () => {
  const space = outlineSpace();
  const before = readFileSync(path.join(space, OUTLINE), 'utf8');
  try {
    await inOutline(space, async ({ browser }) => {
    await openEscaleta(browser);
    const shown = () => browser.execute(() => ({
      titles: [...document.querySelectorAll('main.pane h1')].filter((title) => title.getClientRects().length).map((title) => title.textContent.trim()),
      chips: document.querySelector('main.pane .heading .meta > *')?.textContent.trim() ?? null,
      prose: document.querySelector('main.pane .vv-prose h1')?.textContent.trim() ?? null,
    }));
    const escaleta = await eventually(shown, (view) => view.prose === 'Escaleta', { message: 'the Escaleta' });
    assert.deepEqual(escaleta.titles, ['Escaleta'], 'the title is shown once');
    assert.match(escaleta.chips ?? '', /^Actualizada el /, 'the line under the title of a document says when it was written, with no reading time');
    });
    assert.equal(readFileSync(path.join(space, OUTLINE), 'utf8'), before, 'the file is as it was');
  } finally {
    removeSpace(space);
  }
});

test('final-ui-5 · the map opens whole with no card, and its panels cover no node', async () => {
  const space = makeSpace();
  for (let index = 1; index <= 40; index += 1) write(space, `tidewater/roots/characters/p-${index}.md`, `type: Character\ntitle: Persona ${index}`);
  write(space, 'tidewater/roots/characters/nora.md', 'type: Character\ntitle: Nora Vance');
  git(space, 'add', '-A');
  git(space, 'commit', '-q', '-m', 'Many roots');
  for (const [width, height] of [[1440, 900], [1100, 720]]) {
    let app;
    try {
      app = await launchApp(space);
      await sizeViewport(app.browser, width, height);
      await openWork(app.browser);
      await openView(app.browser, 'Mapa');
      await eventually(() => pageOnce(app.browser, 'click', 'Todo', 'editor').then(() => true, () => false), Boolean, { message: 'the whole map' });
      const read = () => app.browser.execute(() => {
        const rect = (element) => element.getBoundingClientRect();
        const map = document.querySelector('vv-map .map');
        const nodes = [...document.querySelectorAll('vv-map .vv-node button')];
        if (nodes.length < 41 || !map) return null;
        const frame = rect(map);
        const panels = [...document.querySelectorAll('vv-map .legend, vv-map .zoom')].map(rect);
        const overlap = (a, b) => a.left < b.right && a.right > b.left && a.top < b.bottom && a.bottom > b.top;
        return {
          outside: nodes.filter((node) => { const box = rect(node); return box.left < frame.left - 1 || box.right > frame.right + 1 || box.top < frame.top - 1 || box.bottom > frame.bottom + 1; }).length,
          covered: nodes.filter((node) => panels.some((panel) => overlap(rect(node), panel))).length,
          card: Boolean(document.querySelector('vv-map .detail')),
        };
      });
      const view = await eventually(read, (now) => now !== null && now.outside === 0, { message: `the whole map at ${width}×${height}` });
      assert.equal(view.outside, 0, 'no node is cropped');
      assert.equal(view.covered, 0, 'no panel covers a node');
      assert.equal(view.card, false, 'no card opens before a root is selected');
    } finally {
      await app?.close();
    }
  }
  removeSpace(space);
});

test('final-ui-6 · a skill\'s description is plain words: link text only, no Markdown marks', async () => {
  const space = makeChatSpace([['skills', 'skills']]);
  const folder = path.join(space, 'skills', 'guia-con-enlaces');
  mkdirSync(folder, { recursive: true });
  writeFileSync(path.join(folder, 'SKILL.md'), '---\nname: "guia-con-enlaces"\ndescription: "**Úsala** al revisar: lee [la guía de estilo](https://example.invalid/estilo) y `la lista` antes."\n---\n\n# Guía\n');
  git(space, 'add', '-A');
  git(space, 'commit', '-q', '-m', 'A skill with marks');
  await within(space, async (browser) => {
    await waitForLibrary(browser);
    await openSection(browser, 'Skills', 'guia-con-enlaces');
    const rows = await eventually(() => skillRows(browser), (found) => found.some((row) => row.name === 'guia-con-enlaces'), { message: 'the skill' });
    const row = rows.find((found) => found.name === 'guia-con-enlaces');
    assert.equal(row.description, 'Úsala al revisar: lee la guía de estilo y la lista antes.');
  });
});
