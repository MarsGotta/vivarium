// gdd:shell-6 — The practice guide says what it is for where it appears: a line under its title, an empty state with an example,
// a starting text with the example, and a short hint on the navigator's row and the library's entry.
import assert from 'node:assert/strict';
import { existsSync, mkdirSync, readFileSync, writeFileSync } from 'node:fs';
import path from 'node:path';
import { test } from 'node:test';
import { launchApp } from '../support/app.mjs';
import { makeSpace, removeSpace } from '../support/space.mjs';
import { eventually, expandAll, openBranch, openWork, page, waitForLibrary, chooseFromSpaceMenu } from '../support/ui.mjs';

const GUIDE = 'practice/narrative-guide.md';
const EXAMPLE = '«subtexto en el diálogo»';

test('shell-6 · the guide explains itself on its screen, in its empty state, in the text it starts with, and in the entries that open it', async () => {
  const space = makeSpace();
  const app = await launchApp(space);
  try {
    const { browser } = app;
    await openWork(browser);
    await expandAll(browser);
    await openBranch(browser, 'Parte (II)');
    const tip = await browser.execute(() => document.querySelector('vv-navigator-footer ki-menu-item[value="guide"]')?.getAttribute('title') ?? null);
    assert.ok(tip?.includes('lo que practicas ahora') || tip?.includes('Lo que practicas ahora'), `the menu's entry carries a hint: ${tip}`);
    await chooseFromSpaceMenu(browser, 'Guía de práctica');
    const words = await eventually(() => page(browser, 'shownWords', null), (found) => found.includes('Aún no tienes una guía de práctica'), { message: 'the empty guide' });
    assert.ok(words.some((word) => word.includes('Aquí anotas qué estás practicando') && word.includes(EXAMPLE)), 'one line under the title says what the guide is, with an example');
    assert.ok(words.some((word) => word.includes('qué cambia en el texto') && word.includes(EXAMPLE)), 'the empty state says how to start, with the example');
    await page(browser, 'click', 'Crear la guía', null);
    await eventually(() => existsSync(path.join(space, GUIDE)), Boolean, { message: 'the guide created' });
    const seed = readFileSync(path.join(space, GUIDE), 'utf8');
    assert.match(seed, /^# Guía de práctica\n\n## Ahora\n/);
    assert.ok(seed.includes('\n## Ahora\n\nSubtexto en el diálogo.\n') && seed.includes('bitácora de práctica'), 'the starting text holds a line she can keep or replace and says what the close does with it');
    assert.ok(!seed.includes('<!--'), 'the starting text holds no HTML comment, which the editor would show as plain text');
  } finally {
    await app.close();
  }
  mkdirSync(path.join(space, 'practice'), { recursive: true });
  writeFileSync(path.join(space, GUIDE), '# Guía de práctica\n\n## Ahora\n\n## Cómo lo reconoces\n');
  const again = await launchApp(space);
  try {
    await waitForLibrary(again.browser);
    const entry = await eventually(() => again.browser.execute(() => {
      const item = [...document.querySelectorAll('vv-library header ki-button')].find((candidate) => candidate.textContent.includes('Guía de práctica'));
      return item ? { title: item.getAttribute('title') } : null;
    }), Boolean, { message: 'the library entry' });
    // R65 of the design review: the hint says it in neutral words, never «como escritor».
    assert.match(entry.title, /Lo que practicas ahora al escribir/, 'with no line to show, the entry says what the guide is for');
  } finally {
    await again.close();
    removeSpace(space);
  }
});
