// E74: what the author changes in the Escaleta where it is (P19, EscaletaEstados): pointing explains, a part between two,
// a thread placed along the episodes, an episode's card, «Deshacer» on a move, a new work and a change from outside.
// Each test prepares Tidewater with invented text, starts the debug build and reads what the author sees and what is on disk.
import assert from 'node:assert/strict';
import { chmodSync, readFileSync, readdirSync, rmSync, writeFileSync } from 'node:fs';
import path from 'node:path';
import { test } from 'node:test';
import { setTimeout as sleep } from 'node:timers/promises';
import { chooseWork, commitAt, launchAt } from '../support/resume.mjs';
import { removeSpace, snapshotDiff } from '../support/space.mjs';
import { eventually, page } from '../support/ui.mjs';
import { DATED, EP4, NOW, OUTLINE, RESUMED, WORK, authorFiles, inOutline, openOutline, serialSpace } from '../support/outline-views.mjs';
import { slow } from '../support/waits.mjs';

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
    // Deleting it asks first, with the red on the button that deletes.
    await inPage(browser, () => {
      document.querySelector('.de-station ki-menu-item[value="remove"]').click();
      return true;
    }, '«Eliminar» of the card');
    const tone = await inPage(browser, () => [...document.querySelectorAll('vv-outline-station-card ki-dialog ki-button')].at(-1)?.getAttribute('tone'), 'the red of the question');
    assert.equal(tone, 'danger');
    // PropEstados, «Eliminar sin perder la ventana»: the small question, the one the navigator asks, and not Kimen's own.
    const question = () => browser.execute(() => {
      const dialog = document.querySelector('vv-outline-station-card ki-dialog');
      const [surface, heading, body] = ['dialog', 'heading', 'body'].map((part) => dialog.shadowRoot.querySelector(`[part="${part}"]`));
      const [words, button] = [dialog.querySelector('p'), dialog.querySelector('ki-button')];
      const set = (el) => { const css = getComputedStyle(el); return `${css.fontSize}/${css.lineHeight} ${css.fontWeight} ${css.textAlign}`; };
      return {
        width: surface.offsetWidth,
        heading: set(heading),
        body: set(body),
        room: [heading, body, dialog.shadowRoot.querySelector('[part="footer"]')].map((el) => getComputedStyle(el).padding),
        'under the heading': Math.round(words.getBoundingClientRect().top - heading.getBoundingClientRect().bottom),
        'over the buttons': Math.round(button.getBoundingClientRect().top - words.getBoundingClientRect().bottom),
      };
    });
    const asked = { width: 352, heading: '14px/20px 600 start', body: '13px/20px 400 start', room: ['16px 16px 0px', '6px 16px 0px', '14px 16px 16px'], 'under the heading': 6, 'over the buttons': 14 };
    await eventually(question, (now) => now.width === asked.width, { timeout: 4_000, message: 'the width of the question' }).catch(() => undefined);
    assert.deepEqual(await question(), asked);
  });
});

test('outline-edit-5 · E74 a move on the Tablero can be taken back with «Deshacer», which puts back the bytes', async () => {
  await withOutline(async (browser, space) => {
    await openOutline(browser);
    await inOutline(browser, 'press', 'Mover partes en el Tablero');
    await eventually(() => inOutline(browser, 'board'), (view) => view?.columns.length === 4, { message: 'the Tablero' });
    const before = authorFiles(space);
    await inOutline(browser, 'altArrow', id(RESUMED), 'ArrowDown');
    await eventually(() => inOutline(browser, 'board'), (view) => view.toast?.includes('5 (II) · Iris cambia de sitio'), { timeout: 10_000, message: 'the passing notice, naming the card by its title' });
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

const CARD = `.dt-card[data-unit="${id(RESUMED)}"]`;
const LINE = 'Nora e Iris caminan por el muelle.';

/** Opens the Escaleta on its Tablero. */
async function openTablero(browser) {
  await openOutline(browser);
  await inOutline(browser, 'press', 'Mover partes en el Tablero');
  await eventually(() => inOutline(browser, 'board'), (view) => view?.columns.length === 4, { message: 'the Tablero' });
}

/** Presses `selector` as WebKit does: the focus goes first to the nearest thing that takes it, which for a name or a button is its card. */
const pressFocused = (browser, selector) => browser.execute((target) => {
  const piece = document.querySelector(target);
  piece.closest('[tabindex]').focus();
  piece.click();
}, selector);

const field = (browser, selector) => browser.execute((target) => document.querySelector(`${target} textarea`)?.value ?? null, selector);

test('outline-edit-8 · P19 a press opens a card of the Tablero where it is: its words, who narrates it, «Listo» and «Abrir»', async () => {
  await withOutline(async (browser, space) => {
    await openTablero(browser);
    const original = read(space, OUTLINE);
    await press(browser, `${CARD} h3`);
    await browser.keys([...' Llueve.']);
    // Choosing who narrates leaves the words that are being written as they are.
    await press(browser, `${CARD} .vv-chip`, 'Nora');
    await eventually(() => inOutline(browser, 'board'), (view) => view.columns[2].cards.some((card) => card.title === '5 (II) · Nora'), { timeout: 10_000, message: 'the name with who tells it now' });
    assert.equal(await field(browser, CARD), `${LINE} Llueve.`);
    await pressFocused(browser, `${CARD} .dt-ways ki-button:last-child`);
    const saved = await eventually(() => read(space, OUTLINE), (source) => source.includes('Llueve.'), { timeout: 10_000, message: '«Listo» saved the words' });
    assert.equal(saved, original.replace(`**5 (II).** ${LINE}`, `**5 (II) (Nora).** ${LINE} Llueve.`));
    assert.equal(await field(browser, CARD), null, 'the card is still open');
    await press(browser, `${CARD} h3`);
    await browser.keys([...' Y truena.']);
    await press(browser, `${CARD} .dt-ways ki-button`, 'Abrir');
    await eventually(() => page(browser, 'editor'), (editor) => editor.exists && editor.title === 'Parte (II)', { timeout: 10_000, message: '«Abrir» goes to the part' });
    assert.ok(read(space, OUTLINE).includes(`${LINE} Llueve. Y truena.`), 'the words typed before «Abrir» are not in the outline');
  });
});

test('outline-edit-9 · P19 «Añadir parte» leaves the new card open, and ↵ saves what happens in it', async () => {
  await withOutline(async (browser, space) => {
    await openTablero(browser);
    await press(browser, `.dt-col[data-station="${id(EP4)}/branch.md"] .dt-add`);
    await inPage(browser, () => document.activeElement?.matches('.dt-card[data-ed] textarea'), 'the caret in the new card');
    await browser.keys([...'Nadie duerme.']);
    await browser.keys('Enter');
    await eventually(() => read(space, OUTLINE), (source) => source.includes('**7 (II).** Nadie duerme.'), { timeout: 10_000, message: 'what happens in the new part' });
  });
});

test('outline-edit-10 · P19 no press inside a card, nor leaving it, loses the words being written in it', async () => {
  await withOutline(async (browser, space) => {
    await openTablero(browser);
    await press(browser, `${CARD} h3`);
    await browser.keys([...' Llueve.']);
    await pressFocused(browser, `${CARD} h3`);
    await browser.execute(() => document.activeElement?.blur());
    await eventually(() => read(space, OUTLINE), (source) => source.includes(`${LINE} Llueve.`), { timeout: 10_000, message: 'the words saved' });
    await sleep(1500);
    await browser.execute(() => document.activeElement?.blur());
    await sleep(1500);
    assert.ok(read(space, OUTLINE).includes(`${LINE} Llueve.`), 'the words that were saved were written over with the ones before');
  });
});

test('outline-edit-11 · P19 a double click on a word of an open card picks it, and does not open the part', async () => {
  await withOutline(async (browser) => {
    await openTablero(browser);
    await press(browser, `${CARD} h3`);
    await inPage(browser, (target) => document.querySelector(`${target} textarea`), 'the field', CARD);
    await browser.execute((target) => {
      const words = document.querySelector(`${target} textarea`);
      for (const [type, detail] of [['click', 1], ['click', 2], ['dblclick', 2]]) words.dispatchEvent(new MouseEvent(type, { bubbles: true, cancelable: true, view: window, detail }));
    }, CARD);
    await sleep(1000);
    assert.equal(await field(browser, CARD), LINE, 'the card closed');
  });
});

test('outline-edit-12 · P19 words that cannot be saved stay in their field, with the notice', async () => {
  const space = serialSpace();
  const folder = path.join(space, WORK);
  await withOutline(async (browser) => {
    await openOutline(browser);
    await inOutline(browser, 'press', 'Editar el resumen de 5 (II)');
    await browser.keys([...' Llueve.']);
    chmodSync(folder, 0o555);
    try {
      await browser.keys('Enter');
      await inPage(browser, () => document.querySelector('vv-doc-outline-view .failed')?.textContent.includes('No se ha podido guardar el cambio'), 'the notice');
      assert.equal(await field(browser, '.de-part'), `${LINE} Llueve.`);
    } finally {
      chmodSync(folder, 0o755);
    }
  }, space);
});

test('outline-edit-13 · P19 a summary opened again as soon as it is saved goes on from the words just written', async () => {
  await withOutline(async (browser, space) => {
    await openOutline(browser);
    const original = read(space, OUTLINE);
    await slow(browser, 'document_view', 4000);
    const write = async (words, message) => {
      await inOutline(browser, 'press', 'Editar el resumen de 5 (II)');
      await inPage(browser, () => document.activeElement?.matches('.de-part textarea'), 'the caret in the summary');
      await browser.keys([...words]);
      await browser.keys('Enter');
      const saved = await eventually(() => read(space, OUTLINE), (source) => source.includes(words), { timeout: 10_000, message });
      const card = await browser.execute(() => document.querySelector('.de-part[data-cur]')?.textContent ?? '');
      return { saved, card };
    };
    const first = await write(' Llueve.', 'the first words saved');
    const second = await write(' Y truena.', 'the second ones');
    assert.equal(second.saved, original.replace(LINE, `${LINE} Llueve. Y truena.`), 'the words that were saved first were written over');
    assert.ok(first.card.includes(`${LINE} Llueve.`), `the card goes back to what it said: ${first.card}`);
  });
});

/** Opens the card of 5 (II), leaves it untouched and changes its line from outside, as the phone does; the file as that left it. */
async function openedThenChangedOutside(browser, space) {
  await openTablero(browser);
  await press(browser, `${CARD} h3`);
  await inPage(browser, (target) => document.querySelector(`${target} textarea`), 'the field', CARD);
  writeFileSync(path.join(space, OUTLINE), read(space, OUTLINE).replace(LINE, 'La cena en el faro se tuerce.'));
  await inPage(browser, (target) => document.querySelector(`${target}[data-changed]`), 'the change read', CARD);
  return read(space, OUTLINE);
}

test('outline-edit-14 · P19 a card she only looked at writes nothing over the line that came from outside', async () => {
  await withOutline(async (browser, space) => {
    const changed = await openedThenChangedOutside(browser, space);
    await browser.execute(() => document.activeElement?.blur());
    await sleep(1500);
    assert.equal(read(space, OUTLINE), changed, 'the old line was written over the one from outside');
    assert.equal(await field(browser, CARD), null, 'the card is still open');
  });
});

test('outline-edit-15 · P19 a double click on an untouched card opens its part, though its line changed from outside meanwhile', async () => {
  await withOutline(async (browser, space) => {
    const changed = await openedThenChangedOutside(browser, space);
    await browser.execute((target) => document.querySelector(`${target} h3`).dispatchEvent(new MouseEvent('dblclick', { bubbles: true, cancelable: true, view: window, detail: 2 })), CARD);
    await eventually(() => page(browser, 'editor'), (editor) => editor.exists && editor.title === 'Parte (II)', { timeout: 10_000, message: 'the part' });
    assert.equal(read(space, OUTLINE), changed);
  });
});
