// gdd:writing-6 (@property) — Opening a branch and leaving it without an edit changes no byte of its file.
import assert from 'node:assert/strict';
import { mkdirSync, writeFileSync } from 'node:fs';
import path from 'node:path';
import { test } from 'node:test';
import { setTimeout as sleep } from 'node:timers/promises';
import { launchApp } from '../support/app.mjs';
import { seeded } from '../support/bytes.mjs';
import { CORPUS, CORPUS_FILES, corpusRows, makeCorpusSpace } from '../support/corpus.mjs';
import { git, removeSpace, snapshot, snapshotDiff } from '../support/space.mjs';
import { closeWork, expandAll, openRow, openWork, page, rowsInside } from '../support/ui.mjs';

// What each corpus branch must show once open, so that a branch shown empty, or one that lost words
// on the way in ("No." taken for a list marker, a dropped <etiqueta-x>), does not pass for opened.
const SHOWS = [
  ['Un episodio de casos difíciles para el formato'],
  ['Cada parte reúne casos que rompen otras herramientas'],
  ['No. Eso no fue lo que pasó en el puerto', 'Ya. Nadie quería oír otra vez', 'Sí. Nora gritó desde la cocina', '«¡Que no se apague el faro!»', 'Y) la radio siguió sonando'],
  ['taller de R&D del puerto', '<etiqueta-x>', 'snake_case', 'la_gaviota, el_lucero', 'Theo trabajó dos veranos'],
  ['La canción del año pasado sonaba igual', 'escrita de la otra manera'],
  ['Este archivo termina cada línea con un retorno de carro'],
  ['La última frase se queda pegada al final del archivo.'],
  ['Este archivo empieza con una marca de orden de bytes.'],
  ['Un encabezado dentro de la parte', 'Fin de los casos.'],
];

test('writing-6 · each branch of the round-trip corpus survives an open, 3 seconds and a close byte for byte, and git sees no change', async () => {
  const space = makeCorpusSpace();
  const before = snapshot(space);
  const app = await launchApp(space);
  try {
    const { browser } = app;
    for (const [k, file] of CORPUS_FILES.entries()) {
      const rows = await corpusRows(browser);
      const shown = await openRow(browser, rows[k]);
      for (const phrase of SHOWS[k]) {
        assert.ok(shown.text.normalize('NFC').includes(phrase), `opening ${file} should show "${phrase}"; the editor shows: ${shown.text}`);
      }
      await sleep(3000);
      await closeWork(browser);
      assert.equal(snapshotDiff(before, snapshot(space)), '', `opening and closing ${file} changed the space`);
    }
  } finally {
    await app.close();
  }
  assert.equal(snapshotDiff(before, snapshot(space)), '', 'every file of the corpus is byte for byte as it was');
  assert.equal(git(space, 'status', '--porcelain', '--untracked-files=all'), '', 'git reports a change in the space');
  removeSpace(space);
});

// Other inputs within the rule's range: branches generated with a fixed seed from the same hazards,
// mixed differently (line endings, byte order mark, final newline, front matter quirks, paragraphs).
const SEED = 20261208;
const HAZARDS = [
  'No. Nadie bajó al muelle aquella tarde.',
  'Ya. Lo sabía desde el principio.',
  'Sí. Iris volvió a cerrar la puerta.',
  'Y) la barca quedó varada hasta el lunes.',
  '—¿Quién anda ahí? —preguntó Nora.',
  '«¡Ni una palabra más!», gritó Theo.',
  'El cartel del taller de R&D decía <etiqueta-x> en letras rojas.',
  'Los nombres iban en snake_case: la_marea, el_faro.',
  '* * *',
  'Una línea partida\npor la mitad\nsin aviso.',
  'La canción del año pasado.',
  'Un salto duro  \ny otra línea.',
  '\\# No es un encabezado, \\* ni una lista.',
  'Lo dijo en voz baja.[^gen]',
];
const TITLES = ['Generado', "'Generado: con comillas'", '"Generado, dobles"', 'Generado   # con comentario'];

function generatedBranch(random, k) {
  const eol = random.pick(['\n', '\r\n']);
  const paragraphs = [`Caso generado ${k}.`, ...random.shuffle(HAZARDS).slice(0, 3 + Math.floor(random.next() * 3))];
  if (paragraphs.some((p) => p.includes('[^gen]'))) paragraphs.push('[^gen]: Era de noche.');
  const front = ['---', 'type: Branch', 'x-vivarium-level: part', `title: ${random.pick(TITLES)}`, 'status: draft', `x-vivarium-order: ${k}`];
  if (random.next() < 0.5) front.push('x-otra-herramienta: { clave: "valor", lista: [1, 2] }');
  front.push('---');
  let text = [...front, '', paragraphs.join('\n\n')].join('\n').replace(/\n/g, eol);
  if (random.next() < 0.7) text += eol;
  const bom = random.next() < 0.3 ? Buffer.from([0xef, 0xbb, 0xbf]) : Buffer.alloc(0);
  return Buffer.concat([bom, Buffer.from(text, 'utf8')]);
}

test('writing-6 · variation: four branches generated with seed 20261208 survive an open, 3 seconds and a close byte for byte', async () => {
  const random = seeded(SEED);
  const space = makeCorpusSpace();
  const chapter = `${CORPUS}/ch-02-generados`;
  mkdirSync(path.join(space, chapter));
  writeFileSync(path.join(space, chapter, 'branch.md'), '---\ntype: Branch\nx-vivarium-level: chapter\nstatus: draft\nx-vivarium-order: 2\nx-vivarium-number: 2\n---\n\nCasos generados con una semilla fija.\n');
  for (const k of [1, 2, 3, 4]) writeFileSync(path.join(space, chapter, `part-${k}.md`), generatedBranch(random, k));
  git(space, 'add', '-A');
  git(space, 'commit', '-q', '-m', 'Generated cases');
  const before = snapshot(space);
  const app = await launchApp(space);
  try {
    const { browser } = app;
    for (const k of [1, 2, 3, 4]) {
      await openWork(browser);
      await expandAll(browser);
      // writing-6: the row helper reports only what is visible in the scrollable navigator.
      await browser.execute((id) => {
        document.querySelector(`[data-branch="${id}"]`).scrollIntoView({ block: 'start' });
      }, `${chapter.slice('tidewater/'.length)}/branch.md`);
      const rows = await page(browser, 'rows');
      const parts = rowsInside(rows, 'Capítulo 2');
      assert.equal(parts.length, 4, `the generated chapter lists its 4 parts: ${parts.map((r) => r.text).join(' | ')}`);
      const shown = await openRow(browser, parts[k - 1].index);
      assert.ok(shown.text.includes(`Caso generado ${k}.`), `part-${k}.md opens showing its first paragraph; the editor shows: ${shown.text}`);
      await sleep(3000);
      await closeWork(browser);
      assert.equal(snapshotDiff(before, snapshot(space)), '', `seed ${SEED}: opening and closing ${chapter}/part-${k}.md changed the space`);
    }
  } finally {
    await app.close();
  }
  assert.equal(git(space, 'status', '--porcelain', '--untracked-files=all'), '', 'git reports a change in the space');
  removeSpace(space);
});
