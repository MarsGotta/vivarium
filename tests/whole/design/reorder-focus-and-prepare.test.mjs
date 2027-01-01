// gdd:order-7
import assert from 'node:assert/strict';
import { test } from 'node:test';
import { artboardRenderer } from '../support/artboard.mjs';
import { openPart2 } from '../support/design-page.mjs';
import { slipShown } from '../support/drag-slip.mjs';
import { eventually, page } from '../support/ui.mjs';

function measure(selector) {
  const element = document.querySelector(selector);
  const style = getComputedStyle(element);
  const box = element.getBoundingClientRect();
  return {
    color: style.color, background: style.backgroundColor, size: style.fontSize,
    lineHeight: style.lineHeight, width: Math.round(box.width), height: Math.round(box.height), top: Math.round(box.top),
  };
}

function centre(selector) {
  const box = document.querySelector(selector).getBoundingClientRect();
  return Math.round((box.left + box.right) / 2);
}

for (const theme of ['Light', 'Dark']) {
  test(`order-7 · the navigator grip, Prepare card, and focus layout in ${theme.toLowerCase()}`, async () => {
    const renderer = await artboardRenderer();
    let opened;
    try {
      const dark = theme === 'Dark' ? 'Oscuro' : '';
      const { page: main } = await renderer.render(`${dark}Main`);
      // The card above the text is folded to one line (PropEscribir draws it); unfolded, its text keeps the type of the old card's body.
      // The drawing of the lateral has no handle in its rows, so the grip keeps the size the tree rows always drew: 12 by 14.
      const grip = { width: 12, height: 14 };
      const { page: states } = await renderer.render(`${dark}EstadosNavegador`);
      const target = await states.evaluate(measure, '.vv-drop-line');
      const drawnSlip = await states.evaluate(slipShown, { drawn: 0 });
      const { page: focus } = await renderer.render(`${dark}Foco`);
      const prose = await focus.evaluate(measure, 'main .vv-prose');
      const paper = await focus.evaluate(measure, '.vv-window');
      // The title sits between the drawn lights and the exit icon, 10px right of the window's middle; "esc" is a keycap.
      const drawnTitle = await focus.evaluate(centre, '.vv-window > div:first-child > .vv-meta');

      opened = await openPart2(theme);
      const { browser } = opened;
      await eventually(() => browser.execute(() => Boolean(document.querySelector('vv-prepare-bar .prepare-bar'))), Boolean);
      assert.ok((await browser.execute(measure, '.prepare-bar')).height <= 44, 'the bar above the text is one line');
      await browser.execute(() => document.querySelector('.prepare-bar').click());
      await eventually(() => browser.execute(() => Boolean(document.querySelector('vv-prepare-panel .prepare-body'))), Boolean);
      const body = await browser.execute(measure, '.prepare-body');
      const ink2 = await browser.execute(() => { const probe = document.createElement('span'); probe.style.color = 'var(--vv-ink-2)'; document.body.append(probe); const color = getComputedStyle(probe).color; probe.remove(); return color; });
      assert.deepEqual([body.color, body.size, body.lineHeight], [ink2, '13px', '20px']);
      const handle = await browser.execute(measure, '[draggable="true"] ki-icon');
      assert.deepEqual([handle.width, handle.height], [grip.width, grip.height]);
      // What follows the pointer is the slip of EstadosNavegador, not the row: the grip and the name, 180 wide.
      const slip = await browser.execute(slipShown, { handle: '[draggable="true"]' });
      const label = await browser.execute(() => document.querySelector('[draggable="true"]').closest('[data-branch]').querySelector('.vv-row-open').textContent.trim());
      assert.deepEqual(slip, [label, ...drawnSlip.slice(1)]);
      await eventually(() => browser.execute(() => document.querySelectorAll('.vv-dragging').length), (left) => left === 0, { message: 'the slip is taken away' });
      await browser.execute(() => {
        const grip = document.querySelector('[draggable="true"]');
        const row = document.querySelector('[data-branch$="/part-1.md"]');
        const dataTransfer = new DataTransfer();
        grip.dispatchEvent(new DragEvent('dragstart', { bubbles: true, cancelable: true, dataTransfer }));
        row.dispatchEvent(new DragEvent('dragover', {
          bubbles: true, cancelable: true, dataTransfer, clientY: row.getBoundingClientRect().bottom - 1,
        }));
      });
      const line = await browser.execute(measure, '.vv-drop-line');
      assert.deepEqual([line.height, line.background], [target.height, target.background]);
      await browser.execute(() => document.dispatchEvent(new KeyboardEvent('keydown', { key: 'Escape' })));

      await page(browser, 'click', 'Modo foco');
      await eventually(() => browser.execute(() => Boolean(document.querySelector('.focus-mode .tiptap'))), Boolean);
      const focused = await browser.execute(measure, '.focus-mode .tiptap');
      // Corrected for the owner report of 2026-12-12 (order-10, @assumed): the column follows the pane, so its width is not the drawn 640.
      for (const property of ['top', 'size', 'lineHeight', 'color']) {
        assert.equal(focused[property], prose[property], property);
      }
      assert.equal((await browser.execute(measure, '.focus-mode')).background, paper.background);
      assert.ok(Math.abs(await browser.execute(centre, '.focus-top .vv-meta') - drawnTitle) <= 1, 'the focus title sits where it is drawn');
      assert.equal(await browser.execute(() => [...document.querySelectorAll('.focus-bottom .vv-kbd')].filter((key) => key.textContent.trim() === 'esc').length), 1);
    } finally {
      await opened?.close();
      await renderer.close();
    }
  });
}
