// gdd:copyedit-1 copyedit-2
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { test } from 'node:test';
import { openPart2, waitForCheck, withConsistency } from '../support/consistency.mjs';
import { pressComprobar } from '../support/norm.mjs';
import { LEAVES } from '../support/review-comments.mjs';
import { snapshot } from '../support/space.mjs';

const written = (space) => Object.fromEntries(Object.entries(snapshot(space)).filter(([name]) => !name.includes('.vivarium')));

test('copyedit-1 · the check shows the third phase waiting, and the author starts it on its own', () =>
  withConsistency({ failure: undefined }, async (browser, fake) => {
    await openPart2(browser);
    await pressComprobar(browser);
    await waitForCheck(browser, 'contradice una raíz');
    await waitForCheck(browser, 'Corrección');
    await waitForCheck(browser, 'después');
    await waitForCheck(browser, 'Puntuación fina y estilo, como comentarios de norma.');
    assert.equal(fake.saw('claude-copyedit'), false, 'the pass does not start by itself');
    const before = written(fake.space);
    await browser.execute(() => [...document.querySelectorAll('vv-check-panel ki-button')]
      .find((button) => button.textContent.trim() === 'Pasar la corrección').shadowRoot.querySelector('button').click());
    await waitForCheck(browser, '1 comentario de norma');
    assert.ok(fake.saw('claude-copyedit') || fake.saw('codex-copyedit'));
    assert.deepEqual(written(fake.space), before, 'the author\'s text is not changed');
    const leaves = JSON.parse(readFileSync(`${fake.space}/${LEAVES}`, 'utf8'));
    assert.ok(JSON.stringify(leaves).includes('Mejor una coma antes de'), 'the comment is an ordinary comment of the part');
  }));
