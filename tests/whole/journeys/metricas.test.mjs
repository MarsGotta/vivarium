// E72, P13 «Métricas»: «La historia» and «La escritura», their states and what the author sets aside.
import assert from 'node:assert/strict';
import { existsSync, writeFileSync } from 'node:fs';
import path from 'node:path';
import { test } from 'node:test';
import { CHAPTER, ASIDE, click, openMetricas, partFile, shown, until, writePart } from '../support/metricas.mjs';
import { write } from '../support/maps.mjs';
import { snapshot, text } from '../support/space.mjs';
import { pointAt, press } from '../support/views.mjs';
import { eventually, page } from '../support/ui.mjs';

const SIDE = 'vv-metrics-pane .vv-side';
const side = (browser, ok, message) => until(browser, ok, message, SIDE);
const columns = (browser) => browser.execute(() => [...document.querySelectorAll('vv-metrics-grid [role=columnheader]')].map((head) => head.getAttribute('aria-label')));
const markdown = (space) => Object.fromEntries(Object.entries(snapshot(space)).filter(([file]) => file.endsWith('.md')));
const aside = (space) => (existsSync(path.join(space, ASIDE)) ? JSON.parse(text(space, ASIDE)) : {});

test('E72 · «La historia» has a column per written part, asks in whole sentences, explains, details and opens', async (t) => {
  const { browser, space } = await openMetricas(t);
  const before = markdown(space);
  await until(browser, (value) => value.includes('Quién sale y cuándo'), '«La historia»');
  await eventually(() => columns(browser), (found) => found.length === 7, { message: 'the seven written parts, not the two empty ones' });
  await until(browser, (value) => /Ada no sale desde .+\. Son ya 5 partes\./.test(value) && value.includes('La boya roja salió una vez'), 'the questions');
  await side(browser, (value) => value.includes('Cómo se lee'), 'how to read it');

  const head = await pointAt(browser, 'vv-metrics-grid [role=columnheader]', null);
  assert.match(head.foot, /Sale Nora/);
  const cell = await pointAt(browser, 'vv-metrics-grid [role=gridcell]', 'Nora sale 3 veces');
  assert.match(cell.foot, /Nora sale 3 veces/);

  await press(browser, 'vv-metrics-grid [role=gridcell]', 'Nora sale 3 veces');
  await side(browser, (value) => /Aquí sale\s+3 veces/.test(value) && value.includes('Es la primera vez'), 'the detail of the square');
  await click(browser, `${SIDE} ki-button`, `Leer las frases en ${await browser.execute(() => document.querySelector('vv-metrics-grid [role=columnheader]').textContent.trim())}`)
    .catch(() => browser.execute(() => [...document.querySelectorAll('vv-metrics-pane .vv-side ki-button')].find((item) => item.textContent.includes('Leer las frases')).click()));
  await side(browser, (value) => value.includes('Sale 3 veces') && value.includes('párrafo 2'), 'the sentences');

  await click(browser, 'vv-metrics-asked ki-button', 'Verlo');
  await side(browser, (value) => value.includes('Su recorrido') && /de 7 partes/.test(value), 'the route beside the grid');
  assert.equal((await columns(browser)).length, 7, 'the view stayed');
  assert.deepEqual(markdown(space), before, 'looking writes nothing in her text');
});

test('E72 · «Está bien así» sets a question aside in the work, «Deshacer» and «Volver a mostrar» bring it back', async (t) => {
  const { browser, space } = await openMetricas(t);
  const before = markdown(space);
  const asked = () => shown(browser, 'vv-metrics-asked');
  await until(browser, (value) => value.includes('La boya roja salió una vez'), 'the question', 'vv-metrics-asked');
  const count = (await browser.execute(() => document.querySelectorAll('vv-metrics-asked .question').length));
  await click(browser, 'vv-metrics-asked ki-button', 'Está bien así');
  await eventually(asked, (value) => value.includes('1 apartada'), { message: 'set aside' });
  assert.equal(aside(space).questions.length, 1);
  await eventually(() => browser.execute(() => document.querySelector('ki-toast')?.textContent ?? ''), (value) => value.includes('No te lo volverá a decir'), { message: 'the notice' });
  await click(browser, 'vv-metrics-asked ki-button', 'Volver a mostrar');
  await eventually(asked, (value) => !value.includes('apartada'), { message: 'shown again' });
  assert.equal(await browser.execute(() => document.querySelectorAll('vv-metrics-asked .question').length), count);
  assert.deepEqual(markdown(space), before);
});

test('E72 · «Decidir dónde vuelve» notes a decision about the part she chooses', async (t) => {
  const { browser, space } = await openMetricas(t);
  const before = markdown(space);
  await press(browser, 'vv-metrics-grid .name', 'Ada');
  await side(browser, (value) => value.includes('Su recorrido'), 'the route');
  await click(browser, `${SIDE} ki-button`, 'Decidir dónde vuelve');
  await side(browser, (value) => value.includes('¿Dónde vuelve Ada?') && value.includes('Todavía no lo sé'), 'the parts ahead');
  await click(browser, `${SIDE} .vv-ar-i`, null);
  await side(browser, (value) => value.includes('Su recorrido'), 'back on the route');
  const after = markdown(space);
  const made = Object.keys(after).filter((file) => !(file in before));
  assert.equal(made.length, 1, `one new note: ${made}`);
  assert.match(text(space, made[0]), /Ada vuelve en/);
  for (const file of Object.keys(before)) assert.equal(after[file], before[file], `${file} is untouched`);
});

test('E72 · a double click opens the part and going back finds what was chosen', async (t) => {
  const { browser } = await openMetricas(t);
  await press(browser, 'vv-metrics-grid [role=columnheader]', null, 2);
  await eventually(() => page(browser, 'editor'), (editor) => editor.exists, { message: 'the part in the editor' });
  await eventually(() => shown(browser), (value) => value === null, { message: 'Métricas closed' });
  await page(browser, 'click', 'Atrás', 'titleBar');
  // The two clicks of the double click chose the column, and that is what she finds.
  await side(browser, (value) => value.includes('Lectura') && value.includes('Ver en la Escaleta'), 'the same selection');
});

test('E72 · «La escritura» lists the written parts last first, keeps what is on purpose and never counts names', async (t) => {
  const { browser, space } = await openMetricas(t);
  const before = markdown(space);
  await click(browser, '.vv-seg ki-segment', 'La escritura');
  await until(browser, (value) => value.includes('Cómo suena') && value.includes('¿Cuánto se habla?'), '«La escritura»');
  assert.equal(await browser.execute(() => document.querySelectorAll('vv-metrics-parts .part').length), 5);
  await click(browser, 'vv-metrics-parts .all', null);
  await eventually(() => browser.execute(() => document.querySelectorAll('vv-metrics-parts .part').length), (count) => count === 7, { message: 'every written part' });
  await browser.execute(() => document.querySelectorAll('vv-metrics-parts .part')[4].click());
  await until(browser, (value) => value.includes('7 párrafos') && value.includes('miden casi lo mismo'), 'the level stretch of part 3');
  await click(browser, 'vv-metrics-writing ki-button', 'Es a propósito');
  await until(browser, (value) => value.includes('Marcado como a propósito'), 'kept');
  assert.equal(aside(space).level.length, 1);
  await browser.execute(() => document.querySelectorAll('vv-metrics-parts .part')[3].click());
  await until(browser, (value) => value.includes('«barcas» · 3'), 'the repeated word');
  const chips = await browser.execute(() => [...document.querySelectorAll('vv-metrics-writing .vv-chip')].map((chip) => chip.textContent.trim()));
  assert.ok(!chips.some((chip) => /nora/i.test(chip)), `no names: ${chips}`);
  await click(browser, 'vv-metrics-writing .vv-chip', '«barcas» · 3');
  await click(browser, 'vv-metrics-writing ki-button', 'No contar esta palabra');
  await eventually(() => shown(browser, 'vv-metrics-writing .chips'), (value) => !value.includes('barcas'), { message: 'not counted' });
  assert.deepEqual(aside(space).words, ['barcas']);
  assert.deepEqual(markdown(space), before);
});

test('E72 · a long part keeps every one of its bars in the pace, in the strip of the talk and in the list', async (t) => {
  const paragraphs = Array.from({ length: 160 }, (_, at) => (at % 3 ? 'Nora contó las barcas amarradas.' : '—Faltan dos —dijo Nora.'));
  const { browser } = await openMetricas(t, { seed: (space) => writePart(space, 7, paragraphs.join('\n\n'), 'draft') });
  await click(browser, '.vv-seg ki-segment', 'La escritura');
  const widths = await eventually(() => browser.execute(() => ['.bars i', '.talk i', '.part:first-of-type .small i']
    .map((bars) => [...document.querySelectorAll(`vv-metrics-writing ${bars}`)].map((bar) => bar.getBoundingClientRect().width))), (found) => found.every((bars) => bars.length === 160), { message: 'a bar for each paragraph' });
  assert.ok(widths.every((bars) => Math.min(...bars) > 0.5), `every bar can be seen: ${widths.map((bars) => Math.min(...bars))}`);
});

test('E72 · with few parts it says so and asks nothing; with none it says what will be seen', async (t) => {
  await t.test('two parts', async (t) => {
    const { browser } = await openMetricas(t, { parts: 2 });
    await until(browser, (value) => value.includes('Con 2 partes aún no se ve ningún patrón. Las preguntas empiezan a partir de la quinta.'), 'few parts');
    assert.equal(await browser.execute(() => document.querySelector('vv-metrics-asked .question')), null);
  });
  await t.test('no parts', async (t) => {
    const { browser } = await openMetricas(t, { parts: 0 });
    await until(browser, (value) => value.includes('Aquí verás quién sale y cuándo') && value.includes('Escribir la primera parte'), 'no parts');
  });
});

test('E72 · a name of two roots asks whose it is, and a part that cannot be read is said', async (t) => {
  const seed = (space) => {
    write(space, 'tidewater/roots/characters/clara-vidal.md', 'type: Character\ntitle: Clara Vidal\nx-vivarium-alias: [Clara]');
    write(space, 'tidewater/roots/characters/clara-soto.md', 'type: Character\ntitle: Clara Soto\nx-vivarium-alias: [Clara]');
    writePart(space, 6, 'Clara no llegó. Nora preguntó por Clara.');
    // Bytes that are not text.
    writeFileSync(path.join(space, CHAPTER, 'part-10.md'), Buffer.from([0x2d, 0x2d, 0x2d, 0x0a, 0xff, 0xfe, 0x0a]));
  };
  const { browser, space } = await openMetricas(t, { seed });
  await until(browser, (value) => value.includes('no se ha podido leer') && value.includes('Lo demás está al día.') && value.includes('Volver a intentarlo'), 'the part that cannot be read');
  await eventually(() => columns(browser), (found) => found.length === 7, { message: 'the rest, still counted' });
  await until(browser, (value) => value.includes('«Clara» puede ser dos personas') && value.includes('Hay 2 menciones que no sé a quién contar.'), 'the shared name');
  await click(browser, 'vv-metrics-asked ki-button', 'Es ella');
  await eventually(() => shown(browser), (value) => !value.includes('puede ser dos personas'), { message: 'answered' });
  assert.equal(Object.keys(aside(space).names).length, 1);
  assert.ok(text(space, partFile(6)).includes('Clara no llegó. Nora preguntó por Clara.'), 'her text stays');
});
