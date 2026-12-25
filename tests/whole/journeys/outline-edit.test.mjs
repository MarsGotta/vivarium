// E74: what the author changes in the Escaleta where it is (P19, EscaletaEstados): pointing explains, a part between two,
// a thread placed along the episodes, an episode's card, «Deshacer» on a move, a new work and a change from outside.
// Each test prepares Tidewater with invented text, starts the debug build and reads what the author sees and what is on disk.
import assert from 'node:assert/strict';
import { readFileSync, readdirSync, rmSync, writeFileSync } from 'node:fs';
import path from 'node:path';
import { test } from 'node:test';
import { setTimeout as sleep } from 'node:timers/promises';
import { chooseWork, commitAt, launchAt } from '../support/resume.mjs';
import { removeSpace, snapshotDiff } from '../support/space.mjs';
import { eventually, page } from '../support/ui.mjs';
import { DATED, NOW, OUTLINE, RESUMED, WORK, authorFiles, inOutline, openOutline, serialSpace } from '../support/outline-views.mjs';

const id = (file) => file.slice(`${WORK}/`.length);
const read = (space, file) => readFileSync(path.join(space, file), 'utf8');

async function withOutline(run, space = serialSpace()) {
  const app = await launchAt(space, NOW);
  try {
    await run(app.browser, space);
  } finally {
    await app.close();
    removeSpace(space);
  }
}

/** Runs a script in the page until it answers something truthy. */
const inPage = (browser, script, message, ...args) => eventually(() => browser.execute(script, ...args), Boolean, { timeout: 10_000, message });

const press = (browser, selector, words = null) =>
  inPage(browser, (target, said) => {
    const found = [...document.querySelectorAll(target)].find((el) => el.getClientRects().length && (said === null || el.textContent.trim().startsWith(said)));
    // A Kimen button stays unavailable until its attribute goes, a moment after the property.
    if (!found || found.disabled || found.hasAttribute('disabled')) return false;
    found.click();
    return true;
  }, `press ${selector} ${words ?? ''}`, selector, words);

const fill = (browser, selector, value) =>
  inPage(browser, (target, text) => {
    const field = document.querySelector(target);
    if (!field) return false;
    field.focus();
    field.value = text;
    field.dispatchEvent(new Event('input', { bubbles: true }));
    field.dispatchEvent(new Event('change', { bubbles: true }));
    return true;
  }, `fill ${selector}`, selector, value);

const says = (browser, selector) => browser.execute((target) => document.querySelector(target)?.textContent.replace(/\s+/g, ' ').trim() ?? null, selector);

test('outline-edit-1 · E74 pointing at an episode says what happens there, and «Entendido» is kept until «?» asks again', async () => {
  await withOutline(async (browser, space) => {
    await openOutline(browser);
    const before = authorFiles(space);
    await inPage(browser, () => {
      document.querySelector('.de-stop[data-station="branches/ep4-the-storm/branch.md"]')
        .dispatchEvent(new PointerEvent('pointerenter', { pointerType: 'mouse' }));
      return true;
    }, 'point at episode 4');
    const card = await inPage(browser, () => document.querySelector('.vv-tip-card')?.innerText, 'the card of episode 4');
    assert.match(card, /4 · El temporal/);
    assert.match(card, /[Pp]or escribir · 1 parte · 20 oct/);
    await inPage(browser, () => document.querySelector('vv-how-to .help')?.textContent.includes('Pulsa un resumen'), 'the line of the first time');
    await press(browser, 'vv-how-to ki-button');
    await inPage(browser, () => !document.querySelector('vv-how-to .help'), 'the line gone');
    await eventually(() => read(space, '.vivarium/space.json'), (settings) => settings.includes('seenHowTo'), { message: 'kept in the space settings' });
    await press(browser, 'vv-how-to-button ki-icon-button');
    await inPage(browser, () => document.querySelector('vv-how-to .help'), '«Cómo se usa» brings it back');
    assert.equal(snapshotDiff(before, authorFiles(space)), '', 'pointing and reading the help changed a file of the author');
  });
});

test('outline-edit-2 · E74 «+» between two parts adds another one there and renumbers the unpublished ones, touching no prose', async () => {
  await withOutline(async (browser, space) => {
    await openOutline(browser);
    const prose = read(space, RESUMED).split('---').at(-1);
    await inPage(browser, (unit) => {
      const after = document.querySelector(`.de-part[data-unit="${unit}"]`)?.closest('vv-outline-unit');
      const plus = after?.previousElementSibling;
      if (!plus?.matches('button.de-mas')) return false;
      plus.click();
      return true;
    }, '«+» before 5 (III)', id(DATED));
    const view = await eventually(() => inOutline(browser, 'recorrido'), (now) => now?.strip.length === 6, { timeout: 10_000, message: 'six units in episode 3' });
    assert.deepEqual(view.strip.map((part) => part.title), ['Víspera', '5 (I)', '5 (II)', '5 (III)', '5 (IV)', '6 (I)']);
    assert.equal(view.strip[3].line, 'Escribe qué ocurre…');
    assert.equal(read(space, RESUMED).split('---').at(-1), prose, 'the prose of 5 (II) changed');
  });
});

test('outline-edit-3 · E74 a thread is placed by pressing the episodes, written in the outline, and its chip hides it', async () => {
  await withOutline(async (browser, space) => {
    await openOutline(browser);
    const original = read(space, OUTLINE);
    await press(browser, '.de-new-thread');
    await fill(browser, '.de-thread input', 'La campana del faro');
    await press(browser, '.de-pick:nth-of-type(2)');
    for (let times = 0; times < 2; times += 1) await press(browser, '.de-pick:nth-of-type(4)');
    await press(browser, '.de-add-thread');
    const written = await eventually(() => read(space, OUTLINE), (source) => source.includes('La campana del faro'), { timeout: 10_000, message: 'the thread in the outline' });
    assert.ok(written.startsWith(original.trimEnd()), 'what was written before changed');
    assert.equal(written.slice(original.trimEnd().length), '\n\n## Hilos\n\n- **La campana del faro.** Episodio 2: asoma · Episodio 4: pesa.\n');
    const drawn = await eventually(() => inOutline(browser, 'recorrido'), (now) => now?.lines.some((line) => line.name === 'La campana del faro'), { timeout: 10_000, message: 'the line drawn' });
    assert.deepEqual(drawn.lines.find((line) => line.name === 'La campana del faro').marks, ['', '1', '', '2']);
    await inOutline(browser, 'pickLine', 'La campana del faro');
    await eventually(() => inOutline(browser, 'recorrido'), (now) => !now.lines.some((line) => line.name === 'La campana del faro'), { message: 'the line hidden' });
  });
});

test('outline-edit-4 · E74 «Editar episodio» saves its name and what it tells in the outline', async () => {
  await withOutline(async (browser, space) => {
    await openOutline(browser);
    await press(browser, '.de-edit-station');
    await fill(browser, '.de-station [data-field="summary"]', 'Nora quiere enseñar las cartas y se echa atrás.');
    await eventually(() => read(space, OUTLINE), (source) => source.includes('Nora quiere enseñar las cartas'), { timeout: 10_000, message: 'what it tells, saved' });
    await fill(browser, '.de-station [data-field="name"]', 'La carta perdida');
    await eventually(() => read(space, OUTLINE), (source) => source.includes('· La carta perdida'), { timeout: 10_000, message: 'the name in the heading' });
    await eventually(() => inOutline(browser, 'recorrido'), (now) => now?.stations[2].name === 'La carta perdida', { timeout: 10_000, message: 'the stop renamed' });
  });
});

test('outline-edit-5 · E74 a move on the Tablero can be taken back with «Deshacer», which puts back the bytes', async () => {
  await withOutline(async (browser, space) => {
    await openOutline(browser);
    await inOutline(browser, 'press', 'Mover partes en el Tablero');
    await eventually(() => inOutline(browser, 'board'), (view) => view?.columns.length === 4, { message: 'the Tablero' });
    const before = authorFiles(space);
    await inOutline(browser, 'altArrow', id(RESUMED), 'ArrowDown');
    await eventually(() => inOutline(browser, 'board'), (view) => view.toast?.includes('cambia de sitio'), { timeout: 10_000, message: 'the passing notice' });
    await press(browser, 'ki-toast ki-button', 'Deshacer');
    await eventually(() => snapshotDiff(before, authorFiles(space)), (diff) => diff === '', { timeout: 10_000, message: 'the bytes back' });
  });
});

/** The serial with no episode: its outline holds only the premise. */
function newWork() {
  const space = serialSpace();
  const branches = path.join(space, WORK, 'branches');
  for (const entry of readdirSync(branches)) rmSync(path.join(branches, entry), { recursive: true });
  writeFileSync(path.join(space, OUTLINE), '---\ntype: Outline\n---\n');
  commitAt(space, 'Sin episodios', new Date(2026, 11, 18, 21, 0, 0));
  return space;
}

test('outline-edit-6 · E74 a new work pastes a scheme, corrects it and accepts, which creates the episodes and parts', async () => {
  await withOutline(async (browser, space) => {
    await chooseWork(browser);
    await page(browser, 'click', 'Escaleta', 'navigator');
    await inPage(browser, () => document.querySelector('.de-empty-work')?.textContent.includes('Todavía no hay Escaleta'), 'the empty state');
    await press(browser, '.de-paste-open');
    await fill(browser, '.de-paste', 'Episodio 1 · La llegada\n- Nora vuelve.\n- Iris la ve.\nEpisodio 2 · El pregón\n- Nora oye el pregón.');
    assert.match(await says(browser, '.de-preview'), /La llegada\s*Nora vuelve\.\s*Iris la ve\.\s*El pregón\s*Nora oye el pregón\./);
    await press(browser, '.de-paste-accept');
    const view = await eventually(() => inOutline(browser, 'recorrido'), (now) => now?.stations.length === 2, { timeout: 15_000, message: 'two episodes' });
    assert.deepEqual(view.stations.map((station) => station.name), ['La llegada', 'El pregón']);
    const written = read(space, OUTLINE);
    assert.match(written, /## Episodio 1 · La llegada\n\n\*\*1 \(I\)\.\*\* Nora vuelve\.\n\n\*\*1 \(II\)\.\*\* Iris la ve\./);
  }, newWork());
});

test('outline-edit-7 · E74 what changes from outside is marked for a moment and the mark goes away by itself', async () => {
  await withOutline(async (browser, space) => {
    await openOutline(browser);
    await sleep(500);
    const file = path.join(space, OUTLINE);
    writeFileSync(file, read(space, OUTLINE).replace('Nora e Iris caminan por el muelle.', 'La cena en el faro se tuerce.'));
    await eventually(() => inOutline(browser, 'recorrido'), (now) => now?.strip.some((part) => part.changed && part.line === 'La cena en el faro se tuerce.'), { timeout: 20_000, message: 'the part marked' });
    await eventually(() => inOutline(browser, 'recorrido'), (now) => now.strip.every((part) => !part.changed), { timeout: 8000, message: 'the mark gone' });
  });
});
