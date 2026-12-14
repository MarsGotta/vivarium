// gdd:roots-8 — The relation page (Relacion) and Raíces › Quién sabe qué (QuienSabe) are drawn as their artboards draw them, in
// light and dark: the people joined by their label, the strip and the latest scenes, and the list of secrets.
// Fix pass (R24, R25, R69, R70, R1): the type is said in sentence case, the two people span the column, «El dibujo» is one label
// and its table a card in the interface's face, and the secrets are links whose names wrap by words.
import { readFileSync, writeFileSync } from 'node:fs';
import path from 'node:path';
import { test } from 'node:test';
import { artboardRenderer } from '../support/artboard.mjs';
import { Differences, sizeViewport } from '../support/design-page.mjs';
import { inNotebook } from '../support/notebook.mjs';
import { ROOTS, openRoot } from '../support/roots.mjs';
import { inRootActions } from '../support/root-actions.mjs';
import { eventually, openView } from '../support/ui.mjs';

/** The relation of the fixture with a summary and its drawing, as an author writes them. */
function withDrawing(space) {
  const file = path.join(space, ROOTS, 'relationships', 'nora-iris.md');
  const source = readFileSync(file, 'utf8');
  writeFileSync(file, `${source.trimEnd()}\n\n## El dibujo\n\n|  | Nora | Iris |\n| --- | --- | --- |\n| Lo que siente | Miedo a la vez | Amor |\n| Su frontera | No decirlo | No ser un juego |\n`);
}

/** The page around the people: what kind of root it is, how wide the line runs, and the drawing as a card. */
function measureDrawing() {
  const own = (element) => (element ? getComputedStyle(element) : null);
  const board = !document.querySelector('vv-root-pane');
  const kind = board ? document.querySelector('main p.vv-meta') : document.querySelector('vv-root-head .type-name');
  const line = board ? document.querySelector('main header') : document.querySelector('vv-root-relation-head .joined');
  const card = board ? document.querySelector('.pr-grid') : document.querySelector('.root-prose table');
  const label = board ? document.querySelector('.pr-grid .pr-l') : card?.querySelector('td');
  const head = board ? document.querySelector('.pr-grid .pr-h') : card?.querySelector('th');
  const heading = board ? document.querySelector('main h2') : document.querySelector('.root-prose .ProseMirror > h2');
  const k = own(kind);
  const c = own(card);
  return {
    kind: [k?.fontSize, k?.color, k?.textTransform].join('|'),
    line: Math.round(line?.getBoundingClientRect().width ?? 0),
    card: [c?.borderTopLeftRadius, c?.borderTopWidth, c?.fontFamily.split(',')[0], c?.fontSize, c?.backgroundColor].join('|'),
    label: [own(label)?.color, own(label)?.paddingTop, own(label)?.paddingLeft].join('|'),
    head: [own(head)?.fontWeight, own(head)?.backgroundColor].join('|'),
    heading: [own(heading)?.fontSize, own(heading)?.fontWeight, own(heading)?.marginTop, own(heading)?.fontFamily.split(',')[0]].join('|'),
  };
}

function measureRelation(labelWords) {
  const root = document.querySelector('vv-root-relation-head') ?? document;
  const own = (element) => (element ? getComputedStyle(element) : null);
  const avatar = root.querySelector('.vv-ini[data-size="lg"]');
  const label = [...root.querySelectorAll('span')].find((span) => span.textContent.trim() === labelWords);
  const dot = document.querySelector('.pr-dots i');
  const scene = document.querySelector('.pr-scene');
  const box = (element) => element?.getBoundingClientRect();
  return {
    avatar: [box(avatar)?.width, box(avatar)?.height].join('x'),
    avatarFont: own(avatar)?.fontSize,
    labelFont: [own(label)?.fontFamily.split(',')[0], own(label)?.fontSize, own(label)?.fontStyle, own(label)?.color].join('|'),
    dot: [box(dot)?.width, own(dot)?.borderRadius].join('|'),
    scene: [box(scene)?.height, own(scene)?.gridTemplateColumns.split(' ')[0], own(scene)?.fontSize].join('|'),
  };
}

function measureKnowledge() {
  const main = document.querySelector('vv-who-knows main') ?? document.querySelector('main');
  const own = (element) => getComputedStyle(element);
  const title = own(main.querySelector('h1'));
  const row = main.querySelector('ul li');
  const list = row.querySelector('dl');
  return {
    paper: own(main).backgroundColor,
    title: [title.fontFamily.split(',')[0], title.fontSize, title.fontWeight].join('|'),
    row: [own(row).gridTemplateColumns.split(' ')[0], own(row).paddingTop, own(row).borderTopWidth, own(row).fontSize].join('|'),
    secret: own(row.firstElementChild).textDecorationLine,
    list: [own(list).gridTemplateColumns.split(' ')[0], own(list).columnGap].join('|'),
    term: own(list.querySelector('dt')).color,
  };
}

function compare(app, drawing, description) {
  const differences = new Differences(description);
  for (const [name, expected] of Object.entries(drawing)) differences.equal(name, app[name], expected);
  differences.assertNone();
}

for (const [appearance, prefix] of [['light', ''], ['dark', 'Oscuro']]) {
  test(`roots-8 · the relation page matches its drawing in ${appearance}`, async () => {
    const renderer = await artboardRenderer();
    try {
      const board = await renderer.render(`${prefix}Relacion`);
      const drawn = await board.page.evaluate(measureRelation, 'lo que no se dicen');
      const drawing = await board.page.evaluate(measureDrawing);
      await inRootActions(async ({ browser }) => {
        await sizeViewport(browser, 1440, 900);
        await openRoot(browser, 'Nora e Iris');
        await eventually(() => browser.execute(() => Boolean(document.querySelector('vv-root-relation-head .vv-ini'))), Boolean, { message: 'the relation page' });
        const app = await browser.execute(measureRelation, 'La marea entre ellas');
        // The strip and the latest scenes exist only when the pair shares a scene; what is not on the page is not compared.
        const shared = Object.fromEntries(Object.entries(drawn).filter(([name]) => !/^\|*$/.test(String(app[name]))));
        compare(app, shared, 'The relation page');
        await eventually(() => browser.execute(() => Boolean(document.querySelector('.root-prose table'))), Boolean, { message: 'the drawing' });
        compare(await browser.execute(measureDrawing), drawing, 'The type, the line and the drawing of the relation');
      }, { appearance, prepare: withDrawing });
    } finally {
      await renderer.close();
    }
  });

  test(`roots-8 · Quién sabe qué matches its drawing in ${appearance}`, async () => {
    const renderer = await artboardRenderer();
    try {
      const drawn = await (await renderer.render(`${prefix}QuienSabe`)).page.evaluate(measureKnowledge);
      await inNotebook(async ({ browser }) => {
        await sizeViewport(browser, 1440, 900);
        await openView(browser, 'Quién sabe qué');
        await eventually(() => browser.execute(() => Boolean(document.querySelector('vv-who-knows ul li'))), Boolean, { message: 'the secrets listed' });
        compare(await browser.execute(measureKnowledge), drawn, 'Quién sabe qué');
      }, { appearance });
    } finally {
      await renderer.close();
    }
  });
}
