// gdd:copyedit-1 copyedit-2
// On 24 December 2026 «Revisar» and «Comprobar» became one (documento.md, P8): the copy-editing pass is the reading
// «Corrección», unmarked until the author marks it.
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { test } from 'node:test';
import { goToReview, pressRead, readingRows, waitForRead } from '../support/claude-review.mjs';
import { openPart2, withConsistency } from '../support/consistency.mjs';
import { LEAVES } from '../support/review-comments.mjs';
import { snapshot } from '../support/space.mjs';
import { eventually } from '../support/ui.mjs';

const written = (space) => Object.fromEntries(Object.entries(snapshot(space)).filter(([name]) => !name.includes('.vivarium')));
const boxes = (browser) => browser.execute(() => [...document.querySelectorAll('vv-review-readings ki-checkbox')]
  .map((box) => [box.textContent.trim(), box.checked]));

test('copyedit-1 · «Corrección» starts unmarked, and runs when the author marks it and asks', () =>
  withConsistency({ failure: undefined }, async (browser, fake) => {
    await openPart2(browser);
    await goToReview(browser);
    assert.deepEqual(await boxes(browser), [['Historia', true], ['Escritura', true], ['Corrección', false]]);
    assert.ok(!fake.ran('claude-norm') && !fake.ran('codex-norm'), 'the pass does not start by itself');
    const before = written(fake.space);
    await browser.execute(() => document.querySelectorAll('vv-review-readings ki-checkbox')[2].shadowRoot.querySelector('input').click());
    await pressRead(browser);
    await waitForRead(browser);
    assert.ok(fake.ran('claude-norm') || fake.ran('codex-norm'));
    await eventually(() => readingRows(browser).then(async (rows) => rows.length ? rows.join() : browser.execute(() => document.querySelector('vv-review-readings').textContent)),
      (said) => /comentario/.test(said), { message: 'what the readings left' });
    assert.deepEqual(written(fake.space), before, 'the author\'s text is not changed');
    const leaves = JSON.parse(readFileSync(`${fake.space}/${LEAVES}`, 'utf8'));
    assert.ok(leaves.comments.some(({ label, rationale }) => label === 'norma' && rationale.includes('Mejor una coma antes de')), 'the comment is an ordinary norm comment of the part');
  }));
