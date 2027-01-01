// gdd:E163 — «Material» (P18, boards Material and MaterialAnadir), in the built app: a file, a link and a PDF are added, a line
// is quoted where the cursor was, the material says where it is used and its source goes out only when asked.
import assert from 'node:assert/strict';
import { readdirSync, readFileSync } from 'node:fs';
import path from 'node:path';
import { test } from 'node:test';
import { chooseFile, handFiles, press } from '../support/canon.mjs';
import { caretAtEnd } from '../support/dictation.mjs';
import { addLink, choose, chooseLine, inMaterial, INTERVIEW, openMaterial, shown } from '../support/material.mjs';
import { pdfOf } from '../support/pdf-file.mjs';
import { openRoot } from '../support/roots.mjs';
import { text } from '../support/space.mjs';
import { eventually, openBranch, page } from '../support/ui.mjs';

const PART = 'tidewater/branches/ep3-harvest-festival/ch-05-iris/part-2.md';
const QUOTE = 'Dejé la llave bajo la red.';

const material = (space) => readdirSync(path.join(space, 'tidewater/material')).filter((name) => name.endsWith('.md')).sort()
  .map((name) => text(space, `tidewater/material/${name}`));

/** Presses a button or an entry anywhere in the window by its words. */
const click = async (browser, words) => {
  await eventually(() => page(browser, 'find', words, null), (hits) => hits.length > 0, { message: words });
  await page(browser, 'click', words, null);
};
/** Notes how many bytes go to the engine with each command about the material; answers how to read it. */
async function watchSent(browser) {
  await browser.execute(() => {
    const send = window.fetch;
    window.vvSent = [];
    window.fetch = (address, options) => {
      const command = String(address).split('/').pop();
      if (/material/.test(command)) window.vvSent.push([command, options.body.byteLength ?? options.body.length]);
      return send(address, options);
    };
  });
  return () => browser.execute(() => window.vvSent);
}
const dialog = (browser) => browser.execute(() => document.querySelector('vv-book-dialog')?.textContent.replace(/\s+/g, ' ').trim() ?? '');

async function publish(browser, sources) {
  await click(browser, 'Más acciones del ciclo');
  await click(browser, 'Publicar la obra…');
  await eventually(() => dialog(browser), (now) => now.includes('De dónde sale cada cita'), { message: 'the choices' });
  await browser.execute((withSources) => {
    const labels = [...document.querySelectorAll('vv-book-dialog label')];
    const box = (words) => labels.find((label) => label.textContent.includes(words)).querySelector('input');
    box('Todo lo escrito').click();
    if (withSources) box('De dónde sale cada cita').click();
  }, sources);
  await click(browser, 'Guardar en HTML y PDF…');
  await eventually(() => dialog(browser), (now) => now.includes('HTML y PDF guardados'), { timeout: 30_000, message: 'the files saved' });
  await press(browser, 'Ahora no', 'vv-book-dialog');
}

test('E163 · an interview, a link and a PDF are added; a line is quoted where the cursor was and its source goes out only when asked', () => inMaterial(async (browser, space, host, out) => {
  await caretAtEnd(browser);
  await openMaterial(browser);
  await chooseFile(browser, 'Iris en el muelle.txt', INTERVIEW, 'text/plain');
  await eventually(() => shown(browser), (now) => now.title === 'Iris en el muelle' && now.lines.length === 3, { message: 'the interview' });
  const interview = await shown(browser);
  assert.match(interview.head, /^Entrevista · 4 min · 3 líneas · añadida el /);
  assert.deepEqual(interview.speakers, ['Iris', 'Nora']);

  await addLink(browser, `http://${host}/mareas`);
  await eventually(() => shown(browser), (now) => now.title === 'Mareas vivas', { message: 'the web page' });
  const web = await shown(browser);
  assert.match(web.head, new RegExp(`^Guardada el .+ · ${host}$`));
  assert.ok(web.lines.includes('La marea viva llega con la luna nueva.'), web.lines.join(' / '));
  assert.ok(!web.lines.join(' ').includes('Menú') && !web.lines.join(' ').includes('document.title'));

  await chooseFile(browser, 'Tabla de mareas.pdf', pdfOf(['La pleamar es a las nueve.', 'La bajamar es a las tres.']), 'application/pdf');
  await eventually(() => shown(browser), (now) => now.title === 'Tabla de mareas' && now.pages === 2, { timeout: 30_000, message: 'the PDF with its pages' });
  assert.ok((await shown(browser)).lines.some((line) => line.includes('pleamar')));
  assert.equal(material(space).length, 3);

  await choose(browser, 'Iris en el muelle');
  await chooseLine(browser, QUOTE);
  await press(browser, 'Citar en Parte (II)', 'vv-canon-reader');
  await eventually(() => text(space, PART), (now) => now.includes(`> ${QUOTE}`), { timeout: 30_000, message: 'the quote in the part' });
  assert.match(text(space, PART), /> Dejé la llave bajo la red\.\n>\n> \[Iris en el muelle · 03:21\]\(\.\.\/\.\.\/\.\.\/material\/[0-9-]+\.md#l0002\)/);

  await openMaterial(browser);
  await choose(browser, 'Iris en el muelle');
  const used = await eventually(() => shown(browser), (now) => now.used.length === 1, { message: 'where it is used' });
  assert.match(used.used[0], /1 cita$/);

  await openBranch(browser, 'Parte (II)');
  await publish(browser, false);
  const without = readFileSync(path.join(out, 'tidewater.html'), 'utf8');
  assert.ok(without.includes(QUOTE) && !without.includes('Iris en el muelle') && !without.includes('material/'), 'no source');
  await publish(browser, true);
  const withSource = readFileSync(path.join(out, 'tidewater.html'), 'utf8');
  assert.ok(withSource.includes('Iris en el muelle · 03:21') && !withSource.includes('material/'), 'the source, listed');
}));

test('E163 · a line quoted while a root\'s page stands over the part goes to the end of its text', () => inMaterial(async (browser, space) => {
  await page(browser, 'click', 'Raíces', 'navigator');
  await openRoot(browser, 'Nora Vance');
  await openMaterial(browser);
  await chooseFile(browser, 'Iris en el muelle.txt', INTERVIEW, 'text/plain');
  await eventually(() => shown(browser), (now) => now.title === 'Iris en el muelle', { message: 'the interview' });
  await chooseLine(browser, QUOTE);
  await press(browser, 'Citar en Parte (II)', 'vv-canon-reader');
  const written = await eventually(() => text(space, PART), (now) => now.includes(`> ${QUOTE}`), { timeout: 30_000, message: 'the quote in the part' });
  assert.match(written.trimEnd(), /> \[Iris en el muelle · 03:21\]\([^)]+\)$/);
}));

test('E163 · an unreadable file is said and the others of the batch go in; an empty one adds nothing', () => inMaterial(async (browser, space) => {
  await openMaterial(browser);
  await press(browser, 'Añadir material');
  await handFiles(browser, [['Roto.bin', Buffer.from([0, 255, 254, 1]), 'application/octet-stream'], ['Nota del faro.txt', 'La luz se enciende a las ocho.', 'text/plain']]);
  await eventually(() => browser.execute(() => [...document.querySelectorAll('vv-material-add ki-alert')].map((item) => item.heading)), (now) => now.includes('No se puede leer «Roto.bin»'), { message: 'the unreadable file said' });
  await press(browser, 'Añadir', 'vv-material-add');
  await eventually(() => shown(browser), (now) => now.title === 'Nota del faro', { message: 'the other file in' });
  assert.equal(material(space).length, 1);
}));

test('E163 · a file goes to the engine byte for byte and no heavier, several go as one thing, and one that weighs too much is said', () => inMaterial(async (browser, space) => {
  const picture = (fill) => Buffer.concat([Buffer.from([0x89, 0x50, 0x4e, 0x47]), Buffer.alloc(300_000, fill)]);
  const [first, second] = [picture(7), picture(200)];
  const kept = () => readdirSync(path.join(space, 'tidewater/material'), { recursive: true }).filter((name) => name.endsWith('.png')).sort()
    .map((name) => readFileSync(path.join(space, 'tidewater/material', name)));
  await openMaterial(browser);
  const sent = await watchSent(browser);
  await chooseFile(browser, 'Año de mareas.png', first, 'image/png');
  await eventually(() => shown(browser), (now) => now.title === 'Año de mareas', { message: 'the picture' });
  assert.deepEqual((await sent()).slice(0, 2), [['preview_material', first.length], ['add_material', first.length]]);
  assert.ok(kept().length === 1 && kept()[0].equals(first), 'the picture is not the one that was added');

  await press(browser, 'Añadir material');
  await handFiles(browser, [['Muelle.png', first, 'image/png'], ['Bajamar.png', second, 'image/png'], ['Escaneo.pdf', 501, 'application/pdf']]);
  await eventually(() => browser.execute(() => [...document.querySelectorAll('vv-material-add ki-alert')].map((item) => item.heading)), (now) => now.includes('«Escaneo.pdf» pesa demasiado'), { message: 'the heavy file said' });
  await press(browser, 'Añadir', 'vv-material-add');
  await eventually(() => shown(browser), (now) => now.title === 'Muelle', { message: 'the pictures together' });
  assert.ok((await sent()).some(([command, size]) => command === 'add_material_pictures' && size === first.length + second.length));
  assert.ok(kept().length === 3 && kept().slice(1).some((bytes) => bytes.equals(first)) && kept().slice(1).some((bytes) => bytes.equals(second)));
  assert.equal(material(space).length, 2);
}));
