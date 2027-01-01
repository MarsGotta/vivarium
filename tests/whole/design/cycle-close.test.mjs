// gdd:close-13 — The close of part 2 looks as Cierre.dc.html (and its Oscuro twin) draws it: its heading, the groups of proposals,
// what each one offers and the line at the foot.
import assert from 'node:assert/strict';
import { test } from 'node:test';
import { waitForText } from '../support/claude-review.mjs';
import { publish, ready, withClose } from '../support/cycle-close.mjs';
import { boards } from '../support/same-words.mjs';

const inClose = (appearance, work) => withClose({ appearance, branchBody: 'Una tristesa.\n', env: { VIVARIUM_DEBUG_SPELLING: 'una' } }, work);

const open = async ({ browser }) => {
  await publish(browser);
  await ready(browser);
  await waitForText(browser, '0 de 2 aceptadas');
  const words = await browser.execute(() => document.querySelector('vv-cycle-close').innerText);
  // Close-13: the group heading keeps its «Aceptar el grupo», and «Dónde estamos» carries no count.
  assert.match(words, /Raíces\s+1/);
  assert.match(words, /Aceptar el grupo/);
  assert.match(words, /Dónde estamos\n/);
  assert.doesNotMatch(words, /Dónde estamos\s+1/);
  assert.doesNotMatch(words, /Plan del episodio|Bitácora de práctica|\bborrador\b|\bfirme\b/);
};

boards('close-13 · the close of a part', inClose, [
  { go: open, board: 'Cierre', within: 'vv-cycle-close', drawnWithin: 'main, main + div', least: 9, must: ['Aceptar el grupo', 'Ahora no'] },
]);

// What Cierre draws that the close above has nothing of: a line of a root that changes.
test('the close · a changed line of a root starts under its name, with a blank before the new words', () => withClose({ review: 'close-siblings' }, async ({ browser }) => {
  await publish(browser);
  await waitForText(browser, '0 de 3 aceptadas');
  const drawn = await browser.execute(() => {
    const card = [...document.querySelectorAll('vv-cycle-close .vv-prop')].find((item) => item.textContent.includes('en la barca'));
    const change = card.querySelector('.root-change');
    const name = card.querySelector('strong').getBoundingClientRect();
    return { in: Math.round(change.querySelector('.vv-del').getBoundingClientRect().left - name.left), words: change.textContent };
  });
  assert.deepEqual(drawn, { in: 0, words: 'Iris guardó el farol. Iris guardó el farol en la barca.' });
}));

test('the close · «queda por decidir», beside the plan, is in weight 500', () => withClose({ review: 'close-plan' }, async ({ browser }) => {
  await publish(browser);
  await waitForText(browser, 'queda por decidir');
  const weights = await browser.execute(() => [...document.querySelectorAll('vv-close-side h2 .vv-meta')].map((meta) => getComputedStyle(meta).fontWeight));
  assert.deepEqual(weights, ['500']);
}));
