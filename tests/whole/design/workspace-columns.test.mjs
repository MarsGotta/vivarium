// gdd:shell-3 — The resize handles on the navigator's and the panel's inner edges, in light and dark: the resize cursor, no
// line at rest, a one-point moss line over the column's own border while pressed, a visible focus, and nothing that moves the
// drawn widths (the other workspace checks measure the default widths).
import assert from 'node:assert/strict';
import { test } from 'node:test';
import { setTimeout as sleep } from 'node:timers/promises';
import { openPart2 } from '../support/design-page.mjs';

const measure = () => {
  const moss = (() => {
    const probe = document.createElement('i');
    probe.style.color = 'var(--vv-moss)';
    document.body.append(probe);
    const color = getComputedStyle(probe).color;
    probe.remove();
    return color;
  })();
  return [...document.querySelectorAll('vv-column-handle')].map((host, index) => {
    const hit = host.querySelector('[role="separator"]');
    const column = document.querySelector(index === 0 ? 'vv-navigator .wrap' : 'vv-panel .panel').getBoundingClientRect();
    const line = getComputedStyle(hit, '::after');
    const box = hit.getBoundingClientRect();
    return {
      cursor: getComputedStyle(hit).cursor,
      rest: line.backgroundColor,
      width: box.width,
      moss,
      // The point the hairline covers, against the column's own border: the navigator's is its last point, the panel's its first.
      hairline: box.left + Number.parseFloat(line.left),
      border: index === 0 ? column.right - 1 : column.left,
      hairlineWidth: Number.parseFloat(line.width),
      hostWidth: host.getBoundingClientRect().width,
      column: column.width,
    };
  });
};

for (const appearance of ['Light', 'Dark']) {
  test(`shell-3 · the resize handles are drawn as a hairline on the column's border, in ${appearance}`, async () => {
    const opened = await openPart2(appearance);
    try {
      const { browser } = opened;
      const [navigator, panel] = await browser.execute(measure);
      assert.ok(Math.abs(navigator.column - 248) <= 2, `the navigator keeps the drawn width: ${navigator.column}`);
      assert.ok(Math.abs(panel.column - 340) <= 2, `and the panel: ${panel.column}`);
      for (const [name, handle] of [['navigator', navigator], ['panel', panel]]) {
        assert.equal(handle.cursor, 'col-resize', `${name}: the resize cursor`);
        assert.equal(handle.rest, 'rgba(0, 0, 0, 0)', `${name}: no line of its own at rest`);
        assert.equal(handle.hostWidth, 0, `${name}: the handle takes no width from the columns`);
        assert.ok(handle.width >= 8, `${name}: a handle at least 8 points wide to grab`);
        assert.ok(Math.abs(handle.hairline - handle.border) <= 1.01, `${name}: the hairline lies on the column's border (${handle.hairline} against ${handle.border})`);
        assert.equal(handle.hairlineWidth, 1, `${name}: one point`);
      }
      const handle = (index, script, ...args) => browser.execute(`const hit = document.querySelectorAll('vv-column-handle')[${index}].querySelector('[role="separator"]'); ${script}`, ...args);
      const states = [];
      for (const index of [0, 1]) {
        await handle(index, `const box = hit.getBoundingClientRect(); hit.dispatchEvent(new PointerEvent('pointerdown', { bubbles: true, composed: true, button: 0, pointerId: 1, pointerType: 'mouse', isPrimary: true, buttons: 1, clientX: box.left + box.width / 2, clientY: box.top + 100 }));`);
        await sleep(150);
        const pressed = await handle(index, "return getComputedStyle(hit, '::after').backgroundColor;");
        await handle(index, "document.dispatchEvent(new PointerEvent('pointerup', { bubbles: true, pointerId: 1 }));");
        await handle(index, "hit.dispatchEvent(new KeyboardEvent('keydown', { key: 'ArrowRight', bubbles: true, cancelable: true })); hit.dispatchEvent(new KeyboardEvent('keydown', { key: 'ArrowLeft', bubbles: true, cancelable: true })); ");
        await handle(index, 'hit.focus(); hit.dispatchEvent(new KeyboardEvent(\'keydown\', { key: \'ArrowRight\', bubbles: true, cancelable: true }));');
        await sleep(150);
        const focus = await handle(index, "const line = getComputedStyle(hit, '::after'); return (hit.matches(':focus-visible') || hit.classList.contains('keyed')) ? [line.backgroundColor, line.width] : null;");
        states.push({ index, pressed, focus });
      }
      const [{ moss }] = await browser.execute(measure);
      for (const state of states) {
        assert.equal(state.pressed, moss, `handle ${state.index}: moss while it is pressed`);
        assert.ok(state.focus, `handle ${state.index}: its focus is visible`);
        assert.equal(state.focus[0], moss, `handle ${state.index}: the focus is moss`);
        assert.equal(state.focus[1], '3px', `handle ${state.index}: and three points wide`);
      }
    } finally {
      await opened.close();
    }
  });
}
