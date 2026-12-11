// gdd:drafts-6
import assert from 'node:assert/strict';
import { test } from 'node:test';
import { SECOND, openDraftRequest, requestDraft, withDrafts } from '../support/ai-drafts.mjs';
import { artboardRenderer } from '../support/artboard.mjs';
import { waitForText } from '../support/claude-review.mjs';
import { sizeViewport } from '../support/design-page.mjs';
import { page } from '../support/ui.mjs';

function measures() {
  const block = document.querySelector('section[aria-label="Borrador de la IA"]');
  const [header, prose, actions] = block.children;
  const [title, note] = header.children;
  const pick = (node, keys) => keys.map((key) => getComputedStyle(node)[key]);
  return {
    block: pick(block, ['backgroundColor', 'borderTopColor', 'borderTopStyle', 'borderTopWidth', 'borderRadius']),
    header: pick(header, ['paddingTop', 'paddingLeft', 'rowGap', 'borderBottomStyle', 'borderBottomColor']),
    title: pick(title, ['columnGap']),
    note: [note.children.length, ...pick(note, ['display', 'columnGap', 'color', 'fontSize', 'lineHeight'])],
    prose: pick(prose, ['paddingTop', 'paddingLeft', 'paddingBottom', 'color']),
    actions: [...pick(actions, ['columnGap', 'paddingLeft', 'paddingBottom']),
      ...[...actions.querySelectorAll('ki-button')].map((button) => [button.getAttribute('variant'), button.getAttribute('size')])],
  };
}

function limit(selector) {
  const root = document.querySelector(selector);
  const alert = root.querySelector('ki-alert');
  const note = root.querySelector('.vv-meta');
  return {
    gap: getComputedStyle(root).rowGap,
    tone: alert.getAttribute('tone'),
    heading: alert.getAttribute('heading'),
    actions: [...alert.querySelectorAll('ki-button')].map((button) => [button.textContent.trim(), button.getAttribute('variant'), button.getAttribute('size')]),
    note: [note.textContent.trim(), getComputedStyle(note).fontSize, getComputedStyle(note).color],
  };
}

for (const [appearance, prefix] of [['light', ''], ['dark', 'Oscuro']]) {
  test(`drafts-6 · the marked block matches the ${appearance} artboard`, async () => {
    const renderer = await artboardRenderer();
    try {
      const drawing = await renderer.render(`${prefix}Borrador`);
      const expected = await drawing.page.evaluate(measures);
      await withDrafts(async (browser, _space, fake) => {
        await sizeViewport(browser, 1440, 900);
        await page(browser, 'caret', 0, 'end');
        await requestDraft(browser);
        fake.set('connected', 'draft-second');
        await page(browser, 'click', 'Pedir otra versión', 'editor');
        await waitForText(browser, SECOND, 'editor');
        await waitForText(browser, 'Versión 2 de 2', 'editor');
        assert.deepEqual(await browser.execute(measures), expected);
      }, { appearance });
    } finally {
      await renderer.close();
    }
  });
}

test('drafts-6 · the request dialog is a Kimen dialog as wide and as serif as Publicar draws its own, with a Kimen textarea', async () => {
  await withDrafts(async (browser) => {
    await sizeViewport(browser, 1440, 900);
    await openDraftRequest(browser);
    const dialog = await browser.execute(() => {
      const host = document.querySelector('ki-dialog[open]');
      const surface = host.shadowRoot.querySelector('dialog');
      const heading = host.shadowRoot.querySelector('[part~=heading]');
      const field = host.querySelector('ki-textarea');
      return {
        heading: heading.textContent.trim(), width: surface.offsetWidth, // the layout width: the box is still settling (scaled) when first measured
        radius: getComputedStyle(surface).borderTopLeftRadius, family: getComputedStyle(heading).fontFamily.split(',')[0],
        size: getComputedStyle(heading).fontSize, label: field.getAttribute('label'), nativeFields: host.querySelectorAll('textarea, dialog').length,
      };
    });
    assert.ok(Math.abs(dialog.width - 528) <= 1, `width ${dialog.width}`);
    assert.deepEqual({ ...dialog, width: 528 }, { heading: 'Borrador', width: 528, radius: '18px', family: 'Literata', size: '24px', label: 'Qué tiene que mover', nativeFields: 0 });
  });
});

// EstadosEditor draws «Usar Codex esta vez» beside «Esperar». Since the owner decision of 2026-12-11 a draft can run
// with Codex, so the button is there whenever Codex is connected; this test has no Codex, so the alert offers
// «Esperar» alone (journey codexai-3 covers the button).
for (const [appearance, prefix] of [['light', ''], ['dark', 'Oscuro']]) {
  test(`drafts-6 · the usage limit is the ${appearance} artboard's warning with its note`, async () => {
    const renderer = await artboardRenderer();
    try {
      const drawing = await renderer.render(`${prefix}EstadosEditor`, { height: 2200 });
      const expected = await drawing.page.evaluate(limit, '.st-cell:has(ki-alert[heading^="Has llegado"]) .st-frame');
      await withDrafts(async (browser) => {
        await sizeViewport(browser, 1440, 900);
        await openDraftRequest(browser);
        await page(browser, 'click', 'Pedir borrador', 'dialog');
        await waitForText(browser, 'Has llegado al límite de uso de Claude', 'editor');
        const actual = await browser.execute(limit, 'vv-draft-limit .limit');
        assert.deepEqual(actual, { ...expected, actions: expected.actions.filter(([name]) => name !== 'Usar Codex esta vez') });
        assert.equal(await browser.execute(() => [...document.querySelectorAll('vv-draft-notice *')].some((node) => node.textContent.includes('límite de uso'))), false, 'no second notice');
        await page(browser, 'click', 'Esperar', 'editor');
        assert.equal(await browser.execute(() => document.querySelector('vv-draft-limit .limit')), null);
      }, { appearance, review: 'draft-limit' });
    } finally {
      await renderer.close();
    }
  });
}
