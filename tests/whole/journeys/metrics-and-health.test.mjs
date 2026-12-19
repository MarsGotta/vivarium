// gdd:metrics-1 metrics-2 metrics-3 metrics-4 metrics-5
import assert from 'node:assert/strict';
import { writeFileSync } from 'node:fs';
import path from 'node:path';
import { test } from 'node:test';
import { INDEX } from '../support/mentions.mjs';
import { authorFiles, BROKEN, metricsFixture, openHealth, openMetrics, TARGET, TONE } from '../support/metrics.mjs';
import { PART_2 } from '../support/paths.mjs';
import { text } from '../support/space.mjs';
import { inMaps, write } from '../support/maps.mjs';
import { eventually, openView, page, typeAtEnd, backToEditor } from '../support/ui.mjs';

async function table(browser, label) {
  return eventually(() => browser.execute((label) => {
    const table = document.querySelector(`main [role=table][aria-label="${label}"]`);
    return table && [...table.querySelectorAll('[role=row]')].map((row) => row.innerText.trim());
  }, label), (rows) => rows?.length > 1, { message: label });
}

test('metrics-1 · an object with no later mention is listed until it returns', async (t) => {
  const { browser, space } = await metricsFixture(t);
  await openMetrics(browser);
  const roots = await table(browser, 'Menciones por raíz');
  assert.match(roots.find((row) => row.includes('La brújula')), /La brújula\s+1\s+Ep\. 3 · Cap\. 4/);
  const planted = () => browser.execute(() => [...document.querySelectorAll('main section')]
    .find((section) => section.textContent.includes('Plantados que no han vuelto'))?.innerText);
  assert.match(await planted(), /La brújula · desde Capítulo 4\s+Objeto con 1 mención/);
  // Owner decision of 2026-12-11: the drawn cards are shown when the index already has what they need.
  const cards = await browser.execute(() => [...document.querySelectorAll('vv-metric-cards h2')].map((heading) => heading.textContent.trim()));
  assert.deepEqual(cards, ['Llevan tiempo sin aparecer', 'Plantados que no han vuelto', 'Quién coincide con quién']);
  assert.match(await page(browser, 'shownText', 'editor'), /Menciones por nombre y alias/);
  const source = text(space, PART_2);
  await backToEditor(browser);
  await typeAtEnd(browser, -1, ' La brújula volvió.', { gap: 0 });
  await openMetrics(browser);
  await eventually(planted, (value) => value && !value.includes('La brújula'), { message: 'the object to return in the draft' });
  assert.equal(text(space, PART_2), source, 'the draft is counted before autosave');
  await eventually(() => text(space, PART_2), (saved) => saved.includes('La brújula volvió.'));
  writeFileSync(path.join(space, PART_2), source);
  await eventually(planted, (value) => value?.includes('La brújula'), { message: 'the external edit to reach the index' });
});

test('metrics-2 and metrics-5 · craft is descriptive and survives a cache rebuild without changing the work', async (t) => {
  const fixture = await metricsFixture(t, { problems: true });
  const { before } = fixture;
  await openMetrics(fixture.browser, true);
  const craft = await table(fixture.browser, 'Oficio por parte');
  const current = craft.find((row) => row.includes('Cap. 5 · Parte (II)'));
  assert.match(current, /1 min\s+40 %\s+«corre» ×2/);
  assert.equal(await fixture.browser.execute(() => document.querySelector('main [aria-label="Longitud de las frases"]') !== null), true);
  assert.ok(!craft.some((row) => /puntuación|objetivo|comparación/i.test(row)));
  const health = await openHealth(fixture.browser);
  assert.deepEqual(authorFiles(fixture.space), before);
  const browser = await fixture.rebuild(INDEX);
  await openMetrics(browser, true);
  assert.deepEqual(await table(browser, 'Oficio por parte'), craft);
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
  const roots = await table(browser, 'Menciones por raíz');
  const names = roots.slice(1).map((row) => row.split('\n')[0].trim());
  const at = (name) => names.indexOf(name);
  assert.ok([at('Nora Vance'), at('Iris'), at('Theo')].every((place) => place >= 0 && place < at('Las cartas')), `people first: ${names.join(' | ')}`);
  assert.ok(at('Las cartas') < at('La campana') && at('La campana') < at('Casa de Nora'), `secret, object, place: ${names.join(' | ')}`);
}, undefined, (space) => write(space, 'tidewater/branches/ep3-harvest-festival/ch-05-iris/part-3.md', 'type: Branch\nx-vivarium-level: part\nx-vivarium-order: 3\nstatus: stable', 'Nora volvió a Casa de Nora.')));
