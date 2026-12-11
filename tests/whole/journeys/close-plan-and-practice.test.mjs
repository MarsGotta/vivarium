// gdd:closeplan-1 closeplan-2 closepractice-1 closepractice-2
import assert from 'node:assert/strict';
import { existsSync, mkdirSync, readFileSync, writeFileSync } from 'node:fs';
import path from 'node:path';
import { test } from 'node:test';
import { waitForText } from '../support/claude-review.mjs';
import { accept, action, authorFiles, pending, publish, withClose } from '../support/cycle-close.mjs';
import { decisionLines } from '../support/publish.mjs';
import { snapshotDiff, text } from '../support/space.mjs';

const WORK = 'tidewater';
const PLAN = `${WORK}/branches/ep3-harvest-festival/branch.md`;
const GUIDE = 'practice/narrative-guide.md';
const LOG = 'practice/practice-log.md';
const QUOTE = 'Iris vuelve a casa de Nora después de dos años sin hablarse.';
const QUESTION = 'Si Iris sube sola al faro en el capítulo 6 o lo deja para la última parte del episodio.';
const ENTRY = 'Subtexto: dos escenas en las que nadie nombra lo que pasa. La del muelle funciona sin explicación.';
const TODAY = '2026-12-09';

const withGuide = (space) => {
  mkdirSync(path.join(space, 'practice'), { recursive: true });
  writeFileSync(path.join(space, GUIDE), '# Guía de práctica\n\nAhora: subtexto en el diálogo.\n');
};

test('closeplan-1, closepractice-1 · the close shows the plan question and the practice entry as groups of their own', () =>
  withClose({ review: 'close-plan', prepare: withGuide }, async ({ browser, space, claude }) => {
    await publish(browser);
    const before = authorFiles(space);
    await waitForText(browser, '0 de 4 aceptadas');
    for (const words of ['Plan del episodio', 'queda por decidir', QUESTION, 'Bitácora de práctica', ENTRY]) await waitForText(browser, words);
    const kinds = pending(space).map(({ kind }) => kind).sort();
    assert.deepEqual(kinds, ['plan', 'practice', 'root', 'root']);
    assert.deepEqual(['plan-invented-refused', 'plan-kept', 'practice-kept', 'practice-repeat-same-card'].map((name) => claude.read(name)), ['true', 'true', 'true', 'true']);
    assert.match(claude.read('practice-guide'), /subtexto en el diálogo/);
    const buttons = (target) => browser.execute((name) => {
      const found = [...document.querySelectorAll('vv-cycle-close .vv-prop')].find((item) => item.textContent.includes(name));
      return [...found.querySelectorAll('ki-button')].map((button) => button.textContent.trim());
    }, target);
    assert.deepEqual(await buttons(QUESTION), ['Aceptar', 'Editar', 'Rechazar']);
    assert.deepEqual(await buttons(ENTRY), ['Aceptar', 'Editar', 'Rechazar']);
    assert.deepEqual(authorFiles(space), before, 'nothing is written until the author decides');
  }));

test('closeplan-2, closepractice-2 · accepting writes the plan and the log through the store, and the other bytes stay', () =>
  withClose({ review: 'close-plan', prepare: withGuide }, async ({ browser, space }) => {
    const plan = text(space, PLAN);
    await publish(browser);
    const before = authorFiles(space);
    await waitForText(browser, '0 de 4 aceptadas');
    await accept(browser, QUESTION);
    await waitForText(browser, '1 de 4 aceptadas');
    assert.equal(text(space, PLAN), plan.replace(QUOTE, `${QUOTE}\n\nPor decidir: ${QUESTION}`));
    await accept(browser, ENTRY);
    await waitForText(browser, '2 de 4 aceptadas');
    assert.equal(text(space, LOG), `---\ntype: Practice\nx-vivarium-practice: log\n---\n\n# Bitácora de práctica\n\n## ${TODAY}\n\n${ENTRY}\n`);
    const changed = snapshotDiff(before, authorFiles(space)).split('\n').sort();
    assert.deepEqual(changed, [`added ${LOG}`, `changed ${PLAN}`].sort());
    const logged = decisionLines(space).map(JSON.parse).filter(({ kind }) => kind === 'acceptClose');
    assert.deepEqual(logged.map(({ target }) => target), ['branches/ep3-harvest-festival/branch.md', LOG], 'both decisions are logged');
  }));

test('closepractice-2 · rejecting the entry writes no log and leaves the plan as it was', () =>
  withClose({ review: 'close-plan', prepare: withGuide }, async ({ browser, space }) => {
    await publish(browser);
    await waitForText(browser, '0 de 4 aceptadas');
    await action(browser, 'Rechazar', ENTRY);
    await action(browser, 'Rechazar', ENTRY);
    await waitForText(browser, 'Rechazada');
    assert.equal(existsSync(path.join(space, LOG)), false);
    assert.equal(readFileSync(path.join(space, PLAN), 'utf8').includes('Por decidir'), false);
  }));
