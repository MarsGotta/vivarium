// How the screens of the library say where things are kept. Plain TypeScript with no framework, so it is run as it is.
import assert from 'node:assert/strict';
import { test } from 'node:test';
import '../support/ts-source.mjs';

const { draftSaid, fromHome, treeLine } = await import('../../../ui/src/rules/library/library.ts');

test('library-1 · a folder of her own is said from her home, as BibliotecaVacia writes it', () => {
  assert.equal(fromHome('/Users/lia/Documentos/Lía Montero'), '~/Documentos/Lía Montero');
  assert.equal(fromHome('/Users/lia'), '~');
  assert.equal(fromHome('/Volumes/Disco/Users/lia/obra'), '/Volumes/Disco/Users/lia/obra');
});

test('P3 · a conversation left half way says which day she left it', () => {
  const noon = (day) => new Date(2026, 11, day, 12).getTime() / 1000;
  const said = (saved) => draftSaid({ saved }, noon(16));
  assert.equal(said('2026-12-16'), 'Nuevo árbol · la conversación quedó a medias hoy.');
  assert.equal(said('2026-12-15'), 'Nuevo árbol · la conversación quedó a medias ayer.');
  assert.equal(said('2026-12-13'), 'Nuevo árbol · la conversación quedó a medias el domingo 13.');
  assert.equal(said(undefined), 'Nuevo árbol · la conversación quedó a medias.', 'one kept before the day was written');
});

test('P2 · a tree with nothing in it yet does not say its form, as the Biblioteca draws it', () => {
  const work = { kitName: 'Narrativa larga', formName: 'Serie', branches: 'capítulos' };
  assert.equal(treeLine({ ...work, outline: '9 episodios' }, true), 'Narrativa larga · Serie · 9 episodios');
  assert.equal(treeLine({ ...work, outline: null }, true), 'Narrativa larga · Sin capítulos todavía');
});
