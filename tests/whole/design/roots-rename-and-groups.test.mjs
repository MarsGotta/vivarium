// gdd:rename-6
import assert from 'node:assert/strict';
import { test } from 'node:test';
import { artboardRenderer } from '../support/artboard.mjs';
import { Differences, sizeViewport } from '../support/design-page.mjs';
import { editInput } from '../support/roots.mjs';
import { matchesBoard } from '../support/same-words.mjs';
import { confirmName, dragRoot, inRenameSpace, openRename, startGroup } from '../support/roots-rename-and-groups.mjs';
import { eventually, page } from '../support/ui.mjs';

function dialogAppearance() {
  const dialog = document.querySelector('[role="dialog"][aria-label="Renombrar"], dialog[aria-label="Renombrar"]');
  const css = getComputedStyle(dialog);
  return [css.backgroundColor, css.borderRadius, css.padding, css.rowGap];
}

function renamedAppearance() {
  const main = document.querySelector('main');
  const heading = getComputedStyle(main.querySelector('h1'));
  const alert = main.querySelector('ki-alert');
  return [getComputedStyle(main).backgroundColor, getComputedStyle(main).padding, heading.fontSize, heading.lineHeight,
    heading.fontWeight, alert.getAttribute('tone'), getComputedStyle(main.querySelector('.vv-add')).backgroundColor];
}

function rootTools() {
  const add = document.querySelector('ki-icon-button[label="Añadir raíz o grupo"]');
  return [add.getAttribute('label')];
}

/** The handle of a root's row keeps the size the rows of the tree always drew; the drawing of the lateral shows none. */
function rootGrip() {
  const css = getComputedStyle(document.querySelector('.root-row .vv-grip ki-icon'));
  return [css.width, css.height];
}

function groupNameAppearance() {
  const group = document.querySelector('vv-root-group-name form')
    ?? document.querySelector('.st-side ki-icon[name="folder"]').parentElement;
  const css = getComputedStyle(group);
  return [css.backgroundColor, css.borderRadius, css.boxShadow, css.height, css.padding, css.columnGap];
}

function dropAppearance() {
  const css = getComputedStyle(document.querySelector('.vv-drop-target'));
  return [css.backgroundColor, css.borderRadius, css.boxShadow, css.padding];
}

function compare(differences, state, actual, expected) {
  differences.equal(state, JSON.stringify(actual), JSON.stringify(expected));
}

for (const [appearance, prefix] of [['light', ''], ['dark', 'Oscuro']]) {
  test(`rename-6 · rename and grouping controls match in ${appearance}`, async () => {
    const renderer = await artboardRenderer();
    try {
      const menus = await renderer.render(`${prefix}MenusRaices`);
      const drawnDialog = await menus.page.evaluate(dialogAppearance);
      const renamed = await renderer.render(`${prefix}RaizRenombrar`);
      const drawnCard = await renamed.page.evaluate(renamedAppearance);
      const drawnTools = await renamed.page.evaluate(rootTools);
      const groups = await renderer.render(`${prefix}EstadosNavegador`, { height: 1340 });
      const drawnGroupName = await groups.page.evaluate(groupNameAppearance);
      const drawnDrop = await groups.page.evaluate(dropAppearance);
      await inRenameSpace(async (browser) => {
        await sizeViewport(browser, 1440, 900);
        const differences = new Differences(`Roots in ${appearance}`);
        compare(differences, 'navigator controls', await browser.execute(rootTools), drawnTools);
        compare(differences, 'the handle of a root', await browser.execute(rootGrip), ['12px', '14px']);
        // The dark twins are wrappers whose Kimen parts draw in another family; the family is compared in light.
        const themed = prefix ? { ignoring: ['family'] } : {};
        const words = (board, what) => matchesBoard(browser, renderer, `${prefix}${board}`, { ...themed, ...what }).catch((error) => differences.ok(error.message, false));
        await openRename(browser);
        await words('MenusRaices', { cell: 'Renombrar una raíz', within: 'dialog[aria-label="Renombrar"]', least: 3 });
        compare(differences, 'dialog styling', await browser.execute(dialogAppearance), drawnDialog);
        await editInput(browser, 'ki-input[label="Nuevo nombre"]', 'Clara Whitfield');
        await confirmName(browser, 'Renombrar');
        await eventually(() => page(browser, 'shownText', 'editor'), (value) => value.includes('El texto todavía dice'));
        // The page takes the width of the canvas of the six phases (40px at the sides); RaizRenombrar has the older one.
        compare(differences, 'root styling', await browser.execute(renamedAppearance), drawnCard.map((value) => (value === '28px 32px' ? '28px 40px' : value)));
        // RaizRenombrar lists the alias and the source among the root's fields; the app heads every root as Raiz does.
        const oneHead = 'the app keeps the aliases in the head and the source beside the page, as Raiz draws them';
        // RaizRenombrar is an older drawing of the head: the board of now is Raiz, with the name of the template in 12 regular
        // grey and a chevron (P26), and its former names below it.
        const nowRaiz = 'RaizRenombrar is an older drawing; the head is the one of Raiz';
        await words('RaizRenombrar', { within: 'main', drawnWithin: 'main', least: 6,
          but: { Alias: oneHead, Fuente: oneHead, Personaje: nowRaiz, 'Nombres anteriores': nowRaiz } });

        await startGroup(browser);
        compare(differences, 'inline group name', await browser.execute(groupNameAppearance), drawnGroupName);
        await editInput(browser, 'input[aria-label="Nombre del grupo"]', 'High school', true);
        await eventually(() => page(browser, 'shownText', 'navigator'), (value) => value.includes('High school'));
        await dragRoot(browser, 'Theo', 'High school', { drop: false });
        assert.ok(await eventually(() => browser.execute(() => document.querySelector('vv-root-folder.vv-drop-target')?.getAttribute('aria-label')),
          (value) => value === 'High school'));
        compare(differences, 'drop target', await browser.execute(dropAppearance), drawnDrop);
        differences.assertNone();
      }, appearance);
    } finally {
      await renderer.close();
    }
  });
}
