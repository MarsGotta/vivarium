// gdd:close-13 — The close of part 2 looks as Cierre.dc.html (and its Oscuro twin) draws it: its heading, the groups of proposals,
// what each one offers and the line at the foot.
import assert from 'node:assert/strict';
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
