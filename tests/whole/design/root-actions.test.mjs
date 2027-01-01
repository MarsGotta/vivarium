// gdd:relations-6 obsolete-5 malformed-4 picker-4
import assert from 'node:assert/strict';
import { rmSync } from 'node:fs';
import path from 'node:path';
import { test } from 'node:test';
import { artboardRenderer } from '../support/artboard.mjs';
import { Differences, sizeViewport } from '../support/design-page.mjs';
import { inMaps, openChapterMap, openMap, selectChapter, write } from '../support/maps.mjs';
import { choosePlace, editInput, openRoot } from '../support/roots.mjs';
import { chooseFromRootMenu, inRootActions } from '../support/root-actions.mjs';
import { seedProposals } from '../support/root-proposals.mjs';
import { eventually, page, openView } from '../support/ui.mjs';

// Each measure runs on the drawing and on the app, so what the app must have is read from the drawing.
function relationDialog() {
  const dialog = document.querySelector('[role="dialog"][aria-label="Nueva relación"], dialog[aria-label="Nueva relación"]');
  const css = getComputedStyle(dialog);
  const input = dialog.querySelector('ki-input');
  return {
    box: [css.backgroundColor, css.borderRadius, css.padding, css.rowGap, css.boxShadow],
    title: getComputedStyle(dialog.querySelector('h2, span')).fontSize,
    selects: [...dialog.querySelectorAll('ki-select')].map((select) => [select.label ?? select.getAttribute('label'), select.getAttribute('size')]),
    input: [input.label ?? input.getAttribute('label'), input.helpText ?? input.getAttribute('help-text'), input.getAttribute('size')],
    buttons: [...dialog.querySelectorAll('ki-button')].map((button) => [button.textContent.trim(), button.getAttribute('variant'), button.getAttribute('size')]),
  };
}

function rootMenu() {
  const menu = [...document.querySelectorAll('.vv-menu[role="menu"]')].find((item) => item.textContent.includes('Renombrar…'));
  const css = getComputedStyle(menu);
  // Retiring deletes nothing, so it is in ink like the rest: the only red is on what deletes (the board's hovered row is moss).
  const retire = [...menu.querySelectorAll('.vv-mi')].find((item) => item.textContent.trim() === 'Marcar como obsoleta…');
  return {
    box: [css.backgroundColor, css.borderRadius, css.padding],
    retire: retire && getComputedStyle(retire).color,
    items: [...menu.querySelectorAll('.vv-mi')].map((item) => item.textContent.trim()),
    separators: menu.querySelectorAll('.vv-sep').length,
  };
}

function malformed() {
  const alert = document.querySelector('ki-alert[heading="No sabemos qué tipo de raíz es"]') ?? document.querySelector('.root-card ki-alert, main ki-alert');
  const title = alert.previousElementSibling ?? alert.parentElement.previousElementSibling;
  const font = getComputedStyle(title);
  return {
    title: [font.fontSize, font.lineHeight, font.fontWeight, font.fontFamily],
    alert: [alert.getAttribute('tone'), alert.heading ?? alert.getAttribute('heading'), [...alert.childNodes].filter((node) => node.nodeType === 3).map((node) => node.data).join(' ').replace(/\s+/g, ' ').trim()],
    buttons: [...alert.querySelectorAll('ki-button')].map((button) => [button.textContent.trim(), button.getAttribute('variant'), button.getAttribute('size')]),
  };
}

// «Propuesta de la IA» of EstadosPropiedades, the board that draws the proposal on a property's row (P6).
const STRIP = {
  box: ['flex', '8px', '5px 6px 5px 10px', '8px', 'center', 'wrap', '4px 0px 2px'],
  wash: true,
  note: ['12px', true, true],
  buttons: [['Aceptar', 'secondary', 'xs'], ['Descartar', 'quaternary', 'xs']],
};

function strip() {
  const row = document.querySelector('vv-root-pane .strip');
  const css = getComputedStyle(row);
  const probe = row.appendChild(document.createElement('i'));
  probe.style.cssText = 'background: var(--vv-moss-wash); color: var(--vv-ink-3)';
  const [wash, ink] = [getComputedStyle(probe).backgroundColor, getComputedStyle(probe).color];
  probe.remove();
  const note = row.querySelector('small');
  return {
    box: [css.display, css.borderRadius, css.padding, css.columnGap, css.alignItems, css.flexWrap, css.margin],
    wash: css.backgroundColor === wash,
    note: [getComputedStyle(note).fontSize, getComputedStyle(note).color === ink, /^de .+ · Claude/.test(note.textContent)],
    buttons: [...row.querySelectorAll('ki-button')].map((button) => [button.textContent.trim(), button.getAttribute('variant'), button.getAttribute('size')]),
  };
}

function fillRow() {
  const meta = [...document.querySelectorAll('.vv-meta')].find((item) => item.textContent.includes('Se guarda'));
  const row = meta.closest('.root-path') ?? meta.parentElement;
  const css = getComputedStyle(row);
  const button = [...row.querySelectorAll('ki-button')].find((item) => item.textContent.trim() === 'Pedir a la IA que la rellene');
  return { box: [css.display, css.flexWrap, css.alignItems, css.columnGap, css.paddingTop], button: [button.getAttribute('variant'), button.getAttribute('size')] };
}

function alone() {
  const button = [...document.querySelectorAll('ki-button')].find((item) => item.textContent.trim() === 'Añadir una relación');
  const text = [...document.querySelectorAll('span')].find((item) => item.textContent.trim().startsWith('No tiene relaciones ni enlaces todavía'));
  const root = document.querySelector('.vv-node .centre') ?? text.previousElementSibling;
  const css = getComputedStyle(text);
  const chip = getComputedStyle(root);
  const under = (one, other) => Math.round(one.getBoundingClientRect().top - other.getBoundingClientRect().bottom);
  return {
    root: [chip.backgroundColor, chip.color, chip.fontWeight, under(text, root)],
    button: [button.getAttribute('variant'), button.getAttribute('size'), button.querySelector('ki-icon')?.getAttribute('name'), under(button, text)],
    text: [css.color, css.fontSize, css.lineHeight, css.textAlign],
  };
}

function trigger() {
  const open = document.querySelector('vv-map-picker button') ?? [...document.querySelectorAll('button.vv-chip')].find((item) => item.textContent.trim().startsWith('8 ·'));
  const css = getComputedStyle(open);
  return [css.height, css.paddingLeft, css.borderRadius, css.backgroundColor, css.fontSize, css.fontWeight, css.color];
}

function pickerRows() {
  const own = (item) => {
    const copy = item.cloneNode(true);
    copy.querySelectorAll('.vv-mi-key, .vv-mi-check').forEach((node) => node.remove());
    return copy.textContent.trim();
  };
  const menu = document.querySelector('vv-map-picker ki-menu');
  if (menu) {
    return [...menu.querySelectorAll('ki-menu-group')].map((group) => [group.label, ...[...group.querySelectorAll('ki-menu-item')].map((item) => [item.textContent.trim(), item.shortcut || '', item.checked, item.disabled])]);
  }
  const list = document.querySelector('[role="listbox"][aria-label="Capítulo"]');
  const groups = [];
  for (const child of list.children) {
    if (child.classList.contains('vv-menu-label')) groups.push([child.textContent.trim()]);
    else groups.at(-1).push([own(child), child.querySelector('.vv-mi-key')?.textContent.trim() ?? '', child.getAttribute('aria-selected') === 'true', child.getAttribute('aria-disabled') === 'true']);
  }
  return groups;
}

/** How high the rows of the chapter picker stand and how the name of a group is set, on the drawing and on the app. */
function pickerMeasures() {
  const menu = document.querySelector('vv-map-picker ki-menu');
  const [label, row] = menu
    ? [menu.querySelector('ki-menu-group').shadowRoot.querySelector('[part="label"]'), menu.querySelector('ki-menu-item')]
    : ['.vv-menu-label', '.vv-mi'].map((piece) => document.querySelector(`[role="listbox"][aria-label="Capítulo"] ${piece}`));
  const css = getComputedStyle(label);
  return {
    row: Math.round(row.getBoundingClientRect().height),
    name: [css.fontSize, css.fontWeight, css.color, css.paddingTop, css.paddingBottom, css.paddingLeft].join(' '),
    'under the name': Math.round(row.getBoundingClientRect().top - label.getBoundingClientRect().bottom),
  };
}

const stable = (value) => JSON.stringify(value, (key, item) => (item && typeof item === 'object' && !Array.isArray(item)
  ? Object.fromEntries(Object.entries(item).sort(([left], [right]) => left.localeCompare(right))) : item));

function compare(differences, state, actual, expected) {
  differences.equal(state, stable(actual), stable(expected));
}

for (const [appearance, prefix] of [['light', ''], ['dark', 'Oscuro']]) {
  test(`relations-6, obsolete-5, malformed-4 · the new controls of the roots match their artboards in ${appearance}`, async () => {
    const renderer = await artboardRenderer();
    try {
      const menus = await renderer.render(`${prefix}MenusRaices`);
      const states = await renderer.render(`${prefix}EstadosRaiz`);
      const fresh = await renderer.render(`${prefix}RaizNueva`);
      const drawn = {
        dialog: await menus.page.evaluate(relationDialog),
        menu: await menus.page.evaluate(rootMenu),
        malformed: await states.page.evaluate(malformed),
        alone: await states.page.evaluate(alone),
        strip: STRIP,
        fill: await fresh.page.evaluate(fillRow),
      };
      await inRootActions(async ({ browser }) => {
        await sizeViewport(browser, 1440, 900);
        const differences = new Differences(`Root controls in ${appearance}`);
        await openRoot(browser, 'Nora Vance');
        await eventually(() => browser.execute(() => document.querySelectorAll('vv-root-pane .strip').length), (count) => count > 0, { message: 'the proposal strip' });
        compare(differences, 'proposal strip', await browser.execute(strip), drawn.strip);
        await chooseFromRootMenu(browser, 'Theo', 'Nueva relación desde Theo…');
        await eventually(() => page(browser, 'find', 'Crear relación', 'dialog'), (hits) => hits.length > 0);
        compare(differences, 'relation dialog', await browser.execute(relationDialog), drawn.dialog);
        await page(browser, 'click', 'Cancelar', 'dialog');
        await eventually(() => page(browser, 'regionExists', 'dialog'), (open) => open === false);
        await browser.execute((name) => [...document.querySelectorAll('.root-row')].find((row) => row.textContent.trim() === name)
          .dispatchEvent(new MouseEvent('contextmenu', { bubbles: true, cancelable: true })), 'Theo');
        await eventually(() => page(browser, 'find', 'Marcar como obsoleta…', 'navigator'), (hits) => hits.length > 0);
        // MenusRaices draws neither when the root goes to the AI (the three choices, with their separator) nor «Eliminar…».
        // The Mac's board writes «mapa» and the phone's «Mapa», the name of the screen: both devices say the second.
        const words = drawn.menu.items.map((item) => item.replace('en el mapa', 'en el Mapa'));
        const { items, separators, ...box } = await browser.execute(rootMenu);
        const extra = items.filter((item) => !words.includes(item));
        assert.deepEqual(extra.map((item) => item.match(/^(Siempre|Cuando se menciona|Nunca|Eliminar…)/)?.[0]),
          ['Siempre', 'Cuando se menciona', 'Nunca', 'Eliminar…'], 'what the menu offers beyond the board');
        compare(differences, 'root menu', { ...box, items: items.filter((item) => !extra.includes(item)), separators: separators - 1 }, { ...drawn.menu, items: words });
        await openRoot(browser, 'La madre de Theo');
        compare(differences, 'malformed root', await browser.execute(malformed), drawn.malformed);
        await choosePlace(browser);
        await editInput(browser, 'input[aria-label="Nombre de la raíz"]', 'Casa de Iris');
        compare(differences, 'new root foot', await browser.execute(fillRow), drawn.fill);
        differences.assertNone();
      }, { appearance, prepare: seedProposals });
    } finally {
      await renderer.close();
    }
  });

  test(`picker-4 · the chapter picker and the lonely root match their artboards in ${appearance}`, async () => {
    const renderer = await artboardRenderer();
    try {
      const chapter = await renderer.render(`${prefix}MapaCapitulo`);
      const states = await renderer.render(`${prefix}EstadosRaiz`);
      const drawnTrigger = await chapter.page.evaluate(trigger);
      const menus = await renderer.render(`${prefix}MenusRaices`);
      const drawnRows = await menus.page.evaluate(pickerMeasures);
      const drawnAlone = await states.page.evaluate(alone);
      await inMaps(async (browser) => {
        await sizeViewport(browser, 1440, 900);
        const differences = new Differences(`Chapter picker in ${appearance}`);
        await openMap(browser);
        await openChapterMap(browser);
        await selectChapter(browser, 'Capítulo 5', 'Episodio 3');
        await browser.execute(() => document.querySelector('vv-map-picker button').click());
        await eventually(() => browser.execute(() => document.querySelector('vv-map-picker ki-menu')?.open && document.querySelector('vv-map-picker button').classList.contains('open')), Boolean, { message: 'the open picker' });
        compare(differences, 'picker trigger', await browser.execute(trigger), drawnTrigger);
        // MenusRaices lists another tree's chapters; the rows say what each chapter of this one is.
        compare(differences, 'picker rows', await browser.execute(pickerRows), [
          ['Episodio 3', ['Capítulo 4', '', false, false], ['Capítulo 5', 'borrador', true, false], ['Capítulo 6', 'vacío', false, true]],
          ['Episodio 2', ['Capítulo 1 a 5…', '', false, false]],
        ]);
        differences.equal('picker measures', stable(await browser.execute(pickerMeasures)), stable(drawnRows));
        differences.assertNone();
      }, { appearance }, seedPicker);
      await inMaps(async (browser) => {
        await sizeViewport(browser, 1440, 900);
        const differences = new Differences(`Root alone on the map in ${appearance}`);
        await openView(browser, 'Mapa');
        await eventually(() => browser.execute(() => Boolean(document.querySelector('vv-map .vv-node button'))), Boolean);
        await browser.execute(() => {
          const node = [...document.querySelectorAll('vv-map .vv-node button')].find((item) => item.textContent.trim() === 'La campana');
          node.dispatchEvent(new MouseEvent('contextmenu', { bubbles: true, cancelable: true }));
        });
        await eventually(() => browser.execute(() => {
          const menu = document.querySelector('vv-map-graph ki-menu');
          if (!menu?.open) return false;
          menu.querySelector('ki-menu-item[value="only"]').shadowRoot.querySelector('[part~=item]').click();
          return true;
        }), Boolean, { message: 'the node menu' });
        await eventually(() => page(browser, 'find', 'Añadir una relación', null), (hits) => hits.length > 0);
        const text = await page(browser, 'shownText', null);
        assert.match(text, /No tiene relaciones ni enlaces todavía/);
        const found = await browser.execute(alone);
        compare(differences, 'lonely root', found, drawnAlone);
        differences.assertNone();
      }, { appearance }, (space) => {
        // «La campana» is linked to nobody in this map once the work has no other root.
        rmSync(path.join(space, 'tidewater/roots/characters'), { recursive: true, force: true });
        rmSync(path.join(space, 'tidewater/roots/secrets'), { recursive: true, force: true });
        rmSync(path.join(space, 'tidewater/roots/relationships'), { recursive: true, force: true });
        rmSync(path.join(space, 'tidewater/roots/places'), { recursive: true, force: true });
      });
    } finally {
      await renderer.close();
    }
  });
}

/** The work of the artboard: episode 3 with chapters 4 to 6 (5 not published, 6 with nothing in it) and episode 2 with chapters 1 to 5. */
function seedPicker(space) {
  const episode = 'tidewater/branches/ep3-harvest-festival';
  for (const old of ['ch-02', 'ch-03']) rmSync(path.join(space, episode, old), { recursive: true, force: true });
  write(space, `${episode}/ch-04/branch.md`, 'type: Branch\nx-vivarium-level: chapter\nx-vivarium-order: 4\nx-vivarium-number: 4');
  write(space, `${episode}/ch-04/part-1.md`, 'type: Branch\nx-vivarium-level: part\nx-vivarium-order: 1\nstatus: stable', 'Iris miraba el mar.');
  write(space, `${episode}/ch-05-iris/part-2.md`, 'type: Branch\nx-vivarium-level: part\nx-vivarium-order: 2\nstatus: draft', 'Theo vio Las cartas.');
  write(space, `${episode}/ch-06-vacio/branch.md`, 'type: Branch\nx-vivarium-level: chapter\nx-vivarium-order: 6\nx-vivarium-number: 6\nstatus: draft');
  write(space, 'tidewater/branches/ep2-start/branch.md', 'type: Branch\nx-vivarium-level: episode\nx-vivarium-order: 2\nx-vivarium-number: 2', 'El pueblo antes de la fiesta.');
  for (const order of [1, 2, 3, 4, 5]) {
    write(space, `tidewater/branches/ep2-start/ch-0${order}/branch.md`, `type: Branch\nx-vivarium-level: chapter\nx-vivarium-order: ${order}\nx-vivarium-number: ${order}`);
    write(space, `tidewater/branches/ep2-start/ch-0${order}/part-1.md`, 'type: Branch\nx-vivarium-level: part\nx-vivarium-order: 1\nstatus: stable', 'Iris miraba el mar.');
  }
}
