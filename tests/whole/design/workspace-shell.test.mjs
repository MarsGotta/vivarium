// gdd:branch-menu-6 — The workspace shell's new controls match the design canvas, light and dark, at 1440×900: the menu of a
// branch (MenusEscribir, «Menú contextual de una rama»), the «+» of a container row (Navegador, EstadosNavegador), the foot of
// the navigator with «Guía de práctica» (Navegador) and «Ocultar» in «Dónde estamos» (Retomar, measured by resume-6).
// Each test renders the artboard in WebKit and the app with the same appearance, measures the same things in both (size,
// padding, radius, type, colors of the menu and of each entry that is neither active nor unavailable) and compares them.
import assert from 'node:assert/strict';
import { test } from 'node:test';
import { artboardRenderer } from '../support/artboard.mjs';
import { openPart2 } from '../support/design-page.mjs';
import { PART_2_ID, openBranchMenu } from '../support/workspace-shell.mjs';

/** What a menu looks like, entry by entry: the page-side function both the artboard and the app run. */
const MEASURE_MENU = `(function (menu) {
  const box = (el) => { const r = el.getBoundingClientRect(); return { w: Math.round(r.width * 10) / 10, h: Math.round(r.height * 10) / 10 }; };
  const css = (el) => { const s = getComputedStyle(el); return { size: s.fontSize, weight: s.fontWeight, color: s.color, radius: s.borderRadius, pl: s.paddingLeft, bg: s.backgroundColor, family: s.fontFamily.split(',')[0] }; };
  const entries = [...menu.children].map((el) => ({ kind: el.classList.contains('vv-sep') ? 'sep' : 'item', text: el.textContent.trim(), ...box(el), ...css(el), active: el.hasAttribute('data-active'), blocked: el.getAttribute('aria-disabled') === 'true', danger: el.classList.contains('vv-mi-danger') }));
  const m = getComputedStyle(menu);
  return { menu: { ...box(menu), padding: m.padding, radius: m.borderRadius, bg: m.backgroundColor, shadow: m.boxShadow, size: m.fontSize }, entries };
})`;

const PLAIN = ['Abrir', 'Nueva parte después', 'Renombrar…', 'Marcar como publicada…', 'Mostrar en el Finder', 'Archivar…'];

for (const [appearance, board] of [['Light', 'MenusEscribir'], ['Dark', 'OscuroMenusEscribir']]) {
  test(`branch-menu-6 · in the ${appearance.toLowerCase()} appearance the menu of a branch matches ${board}.dc.html in size, spacing, type and colors`, async () => {
    const renderer = await artboardRenderer();
    let drawn;
    try {
      const { page: artboard } = await renderer.render(board, { width: 1440, height: 2400 });
      drawn = await artboard.evaluate(`(${MEASURE_MENU})(document.querySelectorAll('.vv-menu')[2])`);
    } finally {
      await renderer.close();
    }
    const opened = await openPart2(appearance);
    try {
      await openBranchMenu(opened.browser, PART_2_ID);
      const made = await opened.browser.execute(`return (${MEASURE_MENU})(document.querySelector('.branch-menu'))`);
      // The board of 24 December draws neither «Tipo…» (the types of branches), «Preparar HTML y PDF…» (outputs-7) nor «Eliminar…», which
      // the app keeps: the three are left out, each with its height, and «Eliminar…» is still the one action in red.
      assert.ok(made.entries.find((entry) => entry.text === 'Eliminar…')?.danger, '«Eliminar…» is offered, in red');
      for (const text of ['Tipo…', 'Preparar HTML y PDF…', 'Eliminar…']) {
        const offered = made.entries.find((entry) => entry.text === text);
        assert.ok(offered, `the menu offers «${text}»`);
        made.entries = made.entries.filter((entry) => entry !== offered);
        made.menu.h -= offered.h;
      }
      assert.deepEqual(made.menu, drawn.menu, `the menu itself: ${JSON.stringify({ made: made.menu, drawn: drawn.menu })}`);
      assert.deepEqual(made.entries.map((entry) => entry.kind), drawn.entries.map((entry) => entry.kind), 'the entries and the lines between them');
      for (const text of PLAIN) {
        const have = made.entries.find((entry) => entry.text === text);
        const want = drawn.entries.find((entry) => entry.text === text);
        assert.ok(have && want, `${text} is in both`);
        for (const key of ['w', 'h', 'size', 'weight', 'color', 'radius', 'pl', 'bg', 'family', 'danger']) {
          assert.equal(have[key], want[key], `${text}: ${key} is ${have[key]} and the drawing's is ${want[key]}`);
        }
      }
      const lines = made.entries.filter((entry) => entry.kind === 'sep').map(({ w, h, bg }) => ({ w, h, bg }));
      assert.deepEqual(lines, drawn.entries.filter((entry) => entry.kind === 'sep').map(({ w, h, bg }) => ({ w, h, bg })), 'the lines between groups');
    } finally {
      await opened.close();
    }
  });
}

const MEASURE_ROW = `(function (row, add) {
  const r = row.getBoundingClientRect();
  const a = add.getBoundingClientRect();
  const s = getComputedStyle(add);
  const icon = add.querySelector('ki-icon').getBoundingClientRect();
  return { w: a.width, h: a.height, fromRight: Math.round((r.right - a.right) * 10) / 10, radius: s.borderRadius, color: s.color, icon: [icon.width, icon.height] };
})`;

for (const [appearance, board] of [['Light', 'EstadosNavegador'], ['Dark', 'OscuroEstadosNavegador']]) {
  test(`row-add-2 · in the ${appearance.toLowerCase()} appearance the «+» of a container row has the size, place and color of the hovered row of ${board}.dc.html`, async () => {
    const renderer = await artboardRenderer();
    let drawn;
    try {
      const { page: artboard } = await renderer.render(board, { width: 1440, height: 900 });
      drawn = await artboard.evaluate(`(function () {
        const row = document.querySelector('.vv-row[data-hover]');
        return (${MEASURE_ROW})(row, row.querySelector('.vv-row-add'));
      })()`);
    } finally {
      await renderer.close();
    }
    const opened = await openPart2(appearance);
    try {
      const made = await opened.browser.execute(`const row = document.querySelector('[data-branch$="ch-05-iris/branch.md"]'); const add = row.querySelector('.vv-row-add'); add.style.opacity = '1'; return (${MEASURE_ROW})(row, add);`);
      assert.deepEqual(made, drawn, `the «+»: ${JSON.stringify({ made, drawn })}`);
    } finally {
      await opened.close();
    }
  });
}
