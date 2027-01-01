// gdd:order-1, order-2, order-3, order-4, order-5, order-6, order-8, order-11, E15
import assert from 'node:assert/strict';
import { existsSync, mkdirSync, readFileSync, writeFileSync } from 'node:fs';
import path from 'node:path';
import { test } from 'node:test';
import { launchApp } from '../support/app.mjs';
import { fakeClaude } from '../support/claude-review.mjs';
import { CHAPTER_6, mentionSpace, openMentionBranch } from '../support/mentions.mjs';
import { CHAPTER_5, PART_2 } from '../support/paths.mjs';
import { bytes, git, makeSpace, removeSpace, splitBranch } from '../support/space.mjs';
import { eventually, expandAll, openBranch, openWork, page, pressSpaceCrumb, rowsInside, typeAtEnd } from '../support/ui.mjs';

const PART_1 = `${CHAPTER_5}/part-1.md`;
const PART_3 = `${CHAPTER_5}/part-3.md`;
const partInSix = `${CHAPTER_6}/part-2.md`;
const DRAFT_CHAPTER = 'tidewater/branches/ep3-harvest-festival/ch-06-draft';
const EPISODE_4 = 'tidewater/branches/ep4-direct-part';

function reorderSpace(third = false) {
  const space = makeSpace({ additions: [
    ['mentions/ch-06-barca/branch.md', `${CHAPTER_6}/branch.md`],
    ...(third ? [['space-additions/part-3-quoted-keys.md', PART_3]] : []),
  ] });
  return space;
}

async function withWork(space, run, env = {}) {
  const fake = fakeClaude({ state: 'signedOut' });
  let app;
  try {
    app = await launchApp(space, { env: { ...fake.env, ...env } });
    await openWork(app.browser);
    await expandAll(app.browser);
    await run(app.browser);
    assert.equal(fake.saw('pid'), false, 'no model ran');
  } finally {
    await app?.close();
    fake.close();
    removeSpace(space);
  }
}

function moveKey(browser, file, key) {
  return browser.execute((id, key) => {
    const opener = document.querySelector(`[data-branch="${id}"] .vv-row-open`);
    opener.focus();
    opener.dispatchEvent(new KeyboardEvent('keydown', { bubbles: true, cancelable: true, altKey: true, key }));
  }, file.slice('tidewater/'.length), key);
}

function drag(browser, from, to) {
  return browser.execute((source, target) => {
    const handle = document.querySelector(`[data-branch="${source}"] [draggable="true"]`);
    const row = document.querySelector(`[data-branch="${target}"]`);
    const dataTransfer = new DataTransfer();
    const send = (el, type) => el.dispatchEvent(new DragEvent(type, {
      bubbles: true, cancelable: true, dataTransfer, clientY: row.getBoundingClientRect().top + row.offsetHeight / 2,
    }));
    send(handle, 'dragstart');
    send(row, 'dragover');
    send(row, 'drop');
    send(handle, 'dragend');
  }, from.slice('tidewater/'.length), to.slice('tidewater/'.length));
}

function waitForParts(browser, chapter, labels) {
  return eventually(() => page(browser, 'rows'), (rows) =>
    JSON.stringify(rowsInside(rows, chapter).map((row) => row.label)) === JSON.stringify(labels),
  { message: `${chapter} contains ${labels.join(', ')}` });
}

function focused(browser, file) {
  return eventually(() => browser.execute(() => document.activeElement?.closest('[data-branch]')?.getAttribute('data-branch')),
    (id) => id === file.slice('tidewater/'.length), { message: 'keyboard focus follows the moved part' });
}

/** The text of `file` is the one in the editor, as its row says. */
function inEditor(browser, file) {
  return eventually(() => browser.execute(() => document.querySelector('[data-branch][aria-current="page"]')?.getAttribute('data-branch')),
    (id) => id === file.slice('tidewater/'.length), { message: `${file} in the editor` });
}

/** What the author writes on in the text of the editor, which nobody opened again, is saved in `file`. */
async function goesOnIn(browser, space, file) {
  await inEditor(browser, file);
  await typeAtEnd(browser, -1, ' Y subía la marea.');
  await eventually(() => readFileSync(path.join(space, file), 'utf8'), (source) => source.includes('Y subía la marea.'), { message: `what she writes saved in ${file}` });
}

test('order-1 · drag into chapter 6, renumber both chapters, and preserve the prose on disk', async () => {
  const space = reorderSpace(true);
  const old = [PART_1, PART_2, PART_3].map((file) => bytes(space, file));
  await withWork(space, async (browser) => {
    await openBranch(browser, 'Parte (II)');
    await drag(browser, PART_2, `${CHAPTER_6}/branch.md`);
    await waitForParts(browser, 'Capítulo 6', ['Parte (I)']);
    await waitForParts(browser, 'Capítulo 5', ['Parte (I)', 'II · Entre comillas']);
    assert.equal(existsSync(path.join(space, PART_2)), false);
    assert.deepEqual(bytes(space, PART_1), old[0]);
    for (const [file, original, order] of [[partInSix, old[1], '1'], [PART_3, old[2], '3']]) {
      const actual = splitBranch(bytes(space, file));
      const before = splitBranch(original);
      assert.equal(actual.body, before.body);
      assert.deepEqual(actual.bom, before.bom);
      assert.match(actual.frontMatter, new RegExp(`^(?:"x-vivarium-order"|x-vivarium-order): ${order}$`, 'm'));
      assert.equal(actual.frontMatter.replace(/^(?:"x-vivarium-order"|x-vivarium-order):.*\n/m, ''),
        before.frontMatter.replace(/^(?:"x-vivarium-order"|x-vivarium-order):.*\n/m, ''));
    }
    await eventually(() => git(space, 'ls-tree', '-r', '--name-only', 'HEAD', '--', PART_2, partInSix).trim(),
      (files) => files === partInSix, { message: 'the version records the move as a removal and an addition' });
    await pressSpaceCrumb(browser);
    await openWork(browser);
    await expandAll(browser);
    await waitForParts(browser, 'Capítulo 6', ['Parte (I)']);
  }, { VIVARIUM_DEBUG_VERSION_PAUSE_MS: '100' });
});

test('order-1 · a part dropped on an episode goes into it (a branch can go anywhere but into itself), and its prose is untouched', async () => {
  const space = reorderSpace();
  const episode = 'tidewater/branches/ep3-harvest-festival/branch.md';
  const old = bytes(space, PART_2);
  await withWork(space, async (browser) => {
    await drag(browser, PART_2, episode);
    await waitForParts(browser, 'Capítulo 5', ['Parte (I)']);
    const moved = 'tidewater/branches/ep3-harvest-festival/part-2.md';
    assert.equal(existsSync(path.join(space, PART_2)), false);
    assert.equal(splitBranch(bytes(space, moved)).body, splitBranch(old).body);
  });
});

test('order-1, E15 · the text in the editor goes with the chapter that holds it, and what she writes on is saved at its new place', async () => {
  const space = makeSpace({ additions: [['space-additions/ch-06-draft', DRAFT_CHAPTER], ['space-additions/ep4-direct-part', EPISODE_4]] });
  await withWork(space, async (browser) => {
    const open = `${DRAFT_CHAPTER}/part-2.md`;
    await browser.execute((id) => document.querySelector(`[data-branch="${id}"] .vv-row-open`).click(), open.slice('tidewater/'.length));
    await inEditor(browser, open);
    await drag(browser, `${DRAFT_CHAPTER}/branch.md`, `${EPISODE_4}/branch.md`);
    await focused(browser, `${EPISODE_4}/ch-06-draft/branch.md`);
    await goesOnIn(browser, space, `${EPISODE_4}/ch-06-draft/part-2.md`);
    assert.equal(existsSync(path.join(space, DRAFT_CHAPTER)), false);
  });
});

test('order-1, E15 · a part dropped into the one in the editor goes inside it, and what she writes on is saved there', async () => {
  const space = reorderSpace(true);
  await withWork(space, async (browser) => {
    await openBranch(browser, 'Parte (II)');
    await drag(browser, PART_3, PART_2);
    await focused(browser, `${CHAPTER_5}/part-2/part-3.md`);
    await goesOnIn(browser, space, `${CHAPTER_5}/part-2/branch.md`);
    assert.ok(existsSync(path.join(space, CHAPTER_5, 'part-2/part-3.md')), 'the other part is inside it');
    assert.equal(existsSync(path.join(space, PART_2)), false);
  });
});

test('order-2 and order-3 · Option+Down and Option+Up cross chapter boundaries and keep focus', async () => {
  const space = reorderSpace();
  await withWork(space, async (browser) => {
    await moveKey(browser, PART_2, 'ArrowDown');
    await waitForParts(browser, 'Capítulo 6', ['Parte (I)']);
    await focused(browser, partInSix);
    await moveKey(browser, partInSix, 'ArrowUp');
    await waitForParts(browser, 'Capítulo 5', ['Parte (I)', 'Parte (II)']);
    await focused(browser, PART_2);
  });
});

test('order-4 · a published part has no handle and stays in place', async () => {
  const space = reorderSpace();
  const original = bytes(space, PART_1);
  await withWork(space, async (browser) => {
    assert.equal(await browser.execute(() => document.querySelector('[data-branch$="/part-1.md"] [draggable="true"]') !== null), false);
    await moveKey(browser, PART_1, 'ArrowDown');
    await openBranch(browser, 'Parte (I)');
    assert.deepEqual(bytes(space, PART_1), original);
    await waitForParts(browser, 'Capítulo 5', ['Parte (I)', 'Parte (II)']);
  });
});

test('order-5 · write with the workspace hidden and leave focus mode with Escape', async () => {
  const space = makeSpace();
  await withWork(space, async (browser) => {
    await openBranch(browser, 'Parte (II)');
    await page(browser, 'click', 'Modo foco');
    await eventually(() => page(browser, 'find', 'Salir del modo foco'), (matches) => matches.length > 0);
    for (const region of ['navigator', 'panel', 'titleBar', 'statusBar']) {
      assert.equal(await page(browser, 'shownText', region), null, region);
    }
    await typeAtEnd(browser, 0, ' La linterna se apagó.');
    await browser.execute(() => document.activeElement.dispatchEvent(new KeyboardEvent('keydown', {
      key: 'Escape', bubbles: true, cancelable: true,
    })));
    await eventually(() => page(browser, 'find', 'Modo foco'), (matches) => matches.length > 0);
    await eventually(() => splitBranch(bytes(space, PART_2)).body, (body) => body.includes('La linterna se apagó.'));
  });
});

test('order-6 · show local plan, practice, and root context on an unfinished branch', async () => {
  const space = mentionSpace();
  mkdirSync(path.join(space, 'practice'));
  writeFileSync(path.join(space, 'practice/narrative-guide.md'), 'Subtexto en el diálogo.\n');
  const facts = 'tidewater/roots/secrets/letters.md';
  const original = bytes(space, facts).toString().replace('since: ../../branches/ep3-harvest-festival/ch-05-iris/part-1.md',
    'since: ../../branches/ep3-harvest-festival/ch-05-iris/part-2.md');
  writeFileSync(path.join(space, facts), original);

  await withWork(space, async (browser) => {
    await openMentionBranch(browser);
    // Preparar is only the card above the text: folded to one line, it unfolds in place when the author presses it.
    // The plan and the practice guide are formatted text inside a Kimen element's shadow tree, which innerText leaves out.
    const card = () => browser.execute(() => {
      const card = document.querySelector('vv-prepare-panel');
      return card ? [card.innerText, ...[...card.querySelectorAll('ki-markdown')].map((node) => node.shadowRoot?.textContent ?? '')].join('\n') : undefined;
    });
    const bar = () => browser.execute(() => document.querySelector('vv-prepare-bar')?.innerText);
    // R13 of the design review: unfolded, the card is three short blocks, and what is known of each person is a click away.
    const openBar = async () => {
      await browser.execute(() => document.querySelector('vv-prepare-bar .prepare-bar').click());
      await eventually(() => browser.execute(() => {
        const more = [...document.querySelectorAll('vv-prepare-panel .cast-section button.link')].find((button) => button.textContent.includes('Ver lo que sabe cada uno'));
        more?.click();
        return Boolean(more);
      }), Boolean, { message: 'the details of who comes out' });
    };
    await eventually(bar, (value) => value?.includes('Preparar') && value?.includes('El pueblo prepara') && value?.includes('Salen'), { message: 'the card, folded to one line with the plan, the cast and the practice' });
    assert.equal(await card(), null, 'nothing of Preparar is open until the author asks');
    await openBar();
    assert.deepEqual(await browser.execute(() => [...document.querySelectorAll('aside[aria-label="Panel"] [role="tab"]')].map((tab) => tab.textContent.trim())), ['Chat', 'Comentarios'], 'the panel has no Preparar tab');
    // Corrected for E171: who knows what is said as what is found out in the part, no longer per person of the cast.
    const noraKnows = (value) => value?.replace(/\s+/g, ' ').includes('Nora se entera Las cartas');
    const prepared = await eventually(card, noraKnows);
    for (const copy of ['El pueblo prepara', 'Quién sale', 'Nora Vance', 'Iris Calloway', 'En esta parte se descubre', 'Practicar', 'Subtexto en el diálogo.']) {
      assert.ok(prepared.toLocaleLowerCase('es').includes(copy.toLocaleLowerCase('es')), copy);
    }
    // Corrected for E171 and the board Preparar: the plan is one grey line with no «Plan del episodio» box, then the rows.
    // The sections stack at full height instead of sitting in three squeezed columns.
    const stacked = await browser.execute(() => {
      const boxes = ['.plan-section', '.scene-section', '.cast-section', '.practice-section'].map((query) => document.querySelector(`vv-prepare-panel ${query}`).getBoundingClientRect());
      return boxes.every((box, at) => at === 0 || (boxes[at - 1].bottom <= box.top + 1 && box.left === boxes[0].left));
    });
    assert.equal(stacked, true, 'plan, what is found out, cast and practice are stacked');
    // The card follows the open part: a published part keeps no card, and Preparar then has nothing to say.
    await openMentionBranch(browser, 'Parte (I)');
    await eventually(bar, (value) => value == null);
    await openMentionBranch(browser);
    await eventually(bar, (value) => value?.includes('Preparar'));
    await openBar();
    await drag(browser, PART_2, `${CHAPTER_6}/branch.md`);
    await waitForParts(browser, 'Capítulo 6', ['Parte (III)', 'Parte (IV)']);
    await eventually(bar, (value) => value?.includes('Preparar'));
    await openBar();
    await eventually(card, noraKnows);
    assert.equal(bytes(space, facts).toString(), original, 'the dated reference still works without rewriting the root');
  });
});

test('order-6 · say so when the record of where parts moved cannot be read', async () => {
  const space = mentionSpace();
  mkdirSync(path.join(space, 'tidewater/.vivarium'), { recursive: true });
  writeFileSync(path.join(space, 'tidewater/.vivarium/branch-locations.json'), '{ not json');
  await withWork(space, async (browser) => {
    await openMentionBranch(browser);
    await eventually(() => browser.execute(() => { const bar = document.querySelector('vv-prepare-bar .prepare-bar'); bar?.click(); return Boolean(bar); }), Boolean);
    await eventually(() => browser.execute(() => document.querySelector('vv-prepare-panel')?.innerText),
      (value) => value?.includes('No se pudo leer dónde se movieron las partes'));
  });
});

test('order-8 · the episode plan is read as formatted text, never as HTML', async () => {
  const space = mentionSpace();
  const plan = 'tidewater/branches/ep3-harvest-festival/branch.md';
  const before = bytes(space, plan).toString();
  writeFileSync(path.join(space, plan), `${before}\n**Cuándo.** El día de la fiesta, *al anochecer*.\n\n- Iris llega\n- Nora espera\n\n> Una cita del plan\n\n<img src=x onerror="window.__ran = true"><b>cruda</b>\n`);
  const after = bytes(space, plan);
  await withWork(space, async (browser) => {
    await openMentionBranch(browser);
    await eventually(() => browser.execute(() => { const bar = document.querySelector('vv-prepare-bar .prepare-bar'); bar?.click(); return Boolean(bar); }), Boolean);
    // R13 of the design review: the card shows the plan in a sentence or two; the whole plan, formatted, is a click away.
    await eventually(() => browser.execute(() => {
      const whole = [...document.querySelectorAll('vv-prepare-panel .plan-section button.link')].find((button) => button.textContent.includes('Ver el plan entero'));
      whole?.click();
      return Boolean(whole);
    }), Boolean, { message: 'the whole plan offered' });
    const shown = await eventually(() => browser.execute(() => {
      const root = document.querySelector('vv-prepare-panel ki-markdown');
      const shadow = root?.shadowRoot ?? root;
      return shadow ? {
        text: shadow.textContent,
        strong: [...shadow.querySelectorAll('strong, b')].map((node) => node.textContent),
        em: [...shadow.querySelectorAll('em, i')].map((node) => node.textContent),
        items: [...shadow.querySelectorAll('li')].map((node) => node.textContent.replace(/^[\s•]+/, '').trim()),
        quote: shadow.querySelector('blockquote')?.textContent.trim() ?? null,
        injected: Boolean(shadow.querySelector('img, script')),
        ran: window.__ran === true,
      } : null;
    }), (value) => value?.text.includes('Iris llega'), { message: 'the formatted plan' });
    assert.ok(shown.strong.includes('Cuándo.'), JSON.stringify(shown.strong));
    assert.ok(shown.em.includes('al anochecer'), JSON.stringify(shown.em));
    assert.deepEqual(shown.items, ['Iris llega', 'Nora espera']);
    assert.equal(shown.quote, 'Una cita del plan');
    assert.ok(!shown.text.includes('**') && !shown.text.includes('> Una'), shown.text);
    assert.ok(shown.text.includes('<img src=x'), 'the tag shows as text');
    assert.equal(shown.injected, false);
    assert.equal(shown.ran, false);
    assert.deepEqual(bytes(space, plan), after, 'the plan file is not changed by reading it');
  });
});

test('order-8 · the practice guide is read as formatted text with the same renderer as the plan', async () => {
  const space = mentionSpace();
  mkdirSync(path.join(space, 'practice'));
  writeFileSync(path.join(space, 'practice/narrative-guide.md'), '# Guía de práctica\n\n## Ahora\n\nSubtexto en el **diálogo**.\n');
  await withWork(space, async (browser) => {
    await openMentionBranch(browser);
    await eventually(() => browser.execute(() => { const bar = document.querySelector('vv-prepare-bar .prepare-bar'); bar?.click(); return Boolean(bar); }), Boolean);
    const shown = await eventually(() => browser.execute(() => {
      const root = document.querySelector('vv-prepare-panel ki-markdown.practice');
      const shadow = root?.shadowRoot ?? root;
      return shadow ? {
        text: shadow.textContent,
        headings: [...shadow.querySelectorAll('h1, h2, h3, h4')].map((node) => node.textContent.trim()),
        strong: [...shadow.querySelectorAll('strong, b')].map((node) => node.textContent),
      } : null;
    }), (value) => value?.text.includes('Subtexto'), { message: 'the formatted practice guide' });
    assert.ok(!shown.text.includes('#') && !shown.text.includes('**'), shown.text);
    // R13 of the design review: «Practicar» is the guide's line under «Ahora», not the whole guide with its headings.
    assert.deepEqual(shown.headings, []);
    assert.deepEqual(shown.strong, ['diálogo']);
  });
});

test('order-11 · Preparar says the plan\'s item for the open part, found by a name the outline\'s reader recognises', async () => {
  const space = mentionSpace();
  const episode = path.join(space, 'tidewater/branches/ep3-harvest-festival/branch.md');
  writeFileSync(episode, `${readFileSync(episode, 'utf8').trimEnd()}\n\n- **Parte (I).** Iris llega tarde al muelle.\n- **Parte (II).** Nora esconde la señal en la barca. Nadie lo ve.\n`);
  await withWork(space, async (browser) => {
    await openMentionBranch(browser);
    const bar = () => browser.execute(() => document.querySelector('vv-prepare-bar')?.innerText);
    await eventually(bar, (value) => value?.includes('Nora esconde la señal en la barca'), { message: 'order-11: the folded card says the item of this part' });
    assert.ok(!(await bar()).includes('Iris llega tarde'), 'order-11: it does not say the item of another part');
  });
});
