// gdd:metrics-1 metrics-2 metrics-3 metrics-4 metrics-5
import assert from 'node:assert/strict';
import { writeFileSync } from 'node:fs';
import path from 'node:path';
import { test } from 'node:test';
import { INDEX } from '../support/mentions.mjs';
import { authorFiles, BROKEN, choosePart, gridNames, metricsFixture, openHealth, openMetrics, TARGET, TONE } from '../support/metrics.mjs';
import { PART_2 } from '../support/paths.mjs';
import { text } from '../support/space.mjs';
import { inMaps, write } from '../support/maps.mjs';
import { eventually, openView, page, typeAtEnd, backToEditor } from '../support/ui.mjs';

/** How many parts the row of a root names it in. */
const namedIn = (browser, name) => browser.execute((name) => {
  const head = [...document.querySelectorAll('vv-metrics-grid .name')].find((item) => item.textContent.trim() === name);
  return head ? head.parentElement.querySelectorAll('.square i:not([data-v="0"])').length : null;
}, name);

// E72, Metricas.dc.html: «La historia» is a grid of written parts; the planted table and its cards give way to it.
test('metrics-1 · E72 · an object with no later mention is named in one part until it returns', async (t) => {
  const { browser, space } = await metricsFixture(t);
  await openMetrics(browser);
  await eventually(() => namedIn(browser, 'La brújula'), (parts) => parts === 1, { message: 'the object named in one part' });
  const source = text(space, PART_2);
  await backToEditor(browser);
  await typeAtEnd(browser, -1, ' La brújula volvió.', { gap: 0 });
  await openMetrics(browser);
  await eventually(() => namedIn(browser, 'La brújula'), (parts) => parts === 2, { message: 'the object to return in the draft' });
  assert.equal(text(space, PART_2), source, 'the draft is counted before autosave');
  await eventually(() => text(space, PART_2), (saved) => saved.includes('La brújula volvió.'));
  writeFileSync(path.join(space, PART_2), source);
  await eventually(() => namedIn(browser, 'La brújula'), (parts) => parts === 1, { message: 'the external edit to reach the index' });
});

const writing = (browser) => eventually(() => browser.execute(() => {
  const view = document.querySelector('vv-metrics-writing main');
  return view?.querySelector('.bars') ? view.innerText.replace(/\s+/g, ' ').trim() : null;
}), Boolean, { message: '«La escritura»' });

// E72, MetricasOficio.dc.html: the craft table gives way to the page of one part.
test('metrics-2 and metrics-5 · E72 · the writing is descriptive and survives a cache rebuild without changing the work', async (t) => {
  const fixture = await metricsFixture(t, { problems: true });
  const { before } = fixture;
  await openMetrics(fixture.browser, true);
  await choosePart(fixture.browser, '(II)');
  const craft = await writing(fixture.browser);
  assert.match(craft, /2 párrafos/);
  assert.match(craft, /50 % de diálogo/);
  assert.match(craft, /«corre» · 2/);
  assert.doesNotMatch(craft, /puntuación|objetivo|comparación/i);
  const health = await openHealth(fixture.browser);
  assert.deepEqual(authorFiles(fixture.space), before);
  const browser = await fixture.rebuild(INDEX);
  await openMetrics(browser, true);
  await choosePart(browser, '(II)');
  assert.equal(await writing(browser), craft);
  assert.equal(await openHealth(browser), health);
  assert.deepEqual(authorFiles(fixture.space), before);
  assert.equal(fixture.fake.saw('pid'), false);
});

test('metrics-3 and metrics-4 · the health dot names each issue in plain words, with no path and no counter, and offers its fix', async (t) => {
  const { browser, space } = await metricsFixture(t, { problems: true });
  const health = await openHealth(browser);
  // REVISION2 S14, S34: each document and root by its name in words, never its file, and every row a sentence.
  for (const detail of [/Falta el Tono\./, /la raíz «shell»\./, /Nora e Iris/, /enlaza a un archivo que ya no existe\./, /NORA/i, /es alias de .+ y de /]) {
    assert.match(health, detail);
  }
  // The popover is for the author, not for a file listing: no folders, no «../» and no count of notices.
  assert.doesNotMatch(health, /\.\.\/|\w\/\w|\d+ avisos?/, 'plain words: no path, no counter');
  assert.ok(!health.includes(TARGET), 'the target of the broken link is not shown');
  assert.ok((await page(browser, 'editor')).text.includes('Corre'));
  writeFileSync(path.join(space, TONE), '---\ntype: Tone\n---\n');
  await eventually(() => browser.execute(() => document.querySelector('footer [role=region]')?.innerText),
    (value) => value?.includes('«shell»') && !value.includes('Falta el Tono'), { message: 'health after restoring the file' });
  const source = text(space, BROKEN);
  // «Arreglar» asks which root the link should lead to, shows the exact text, and writes nothing until «Cambiar el enlace».
  await page(browser, 'click', 'Arreglar', 'statusBar');
  await eventually(() => browser.execute((label) => {
    const select = document.querySelector(`footer vv-link-repair ki-select[label="${label}"]`);
    const option = [...(select?.querySelectorAll('ki-option') ?? [])].find((item) => item.textContent.trim() === 'Iris Calloway');
    if (!select || !option) return false;
    select.value = option.getAttribute('value') ?? option.value;
    select.dispatchEvent(new Event('change', { bubbles: true, composed: true }));
    return true;
  }, 'Llevar el enlace a'), Boolean, { message: 'the root chosen for the link' });
  const shown = await eventually(() => browser.execute(() => document.querySelector('footer vv-link-repair .exact')?.innerText),
    Boolean, { message: 'the exact text' });
  assert.match(shown, /Cambiará «..\/characters\/missing\.md» por «\.\.\/characters\/iris-calloway\.md»\./);
  assert.equal(text(space, BROKEN), source, 'showing it writes nothing');
  await page(browser, 'click', 'Cambiar el enlace', 'statusBar');
  await eventually(() => text(space, BROKEN), (now) => now.includes('](../characters/iris-calloway.md)') && !now.includes(TARGET), { message: 'the link repaired' });
});

// backlog metrics-order-by-kit: the page lists people first and then the kinds in the order its kit gives them (Metricas.dc.html):
// secrets, objects, places. The lateral of Raíces keeps the kit's own order.
test('metrics-6 · the roots of the page are listed people first, then secrets, objects and places', () => inMaps(async (browser) => {
  await openView(browser, 'Métricas');
  const names = await eventually(() => gridNames(browser), (found) => found.length > 3, { message: 'the rows' });
  const at = (name) => names.indexOf(name);
  assert.ok([at('Nora Vance'), at('Iris'), at('Theo')].every((place) => place >= 0 && place < at('Las cartas')), `people first: ${names.join(' | ')}`);
  assert.ok(at('Las cartas') < at('La campana') && at('La campana') < at('Casa de Nora'), `secret, object, place: ${names.join(' | ')}`);
}, undefined, (space) => write(space, 'tidewater/branches/ep3-harvest-festival/ch-05-iris/part-3.md', 'type: Branch\nx-vivarium-level: part\nx-vivarium-order: 3\nstatus: stable', 'Nora volvió a Casa de Nora. Theo oyó La campana.')));
