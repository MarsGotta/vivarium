// E149 (P28): no fixed text of the app names a kind of writing. Every sentence that names a level is made from the words of
// the work's species (ui/src/copy/words.ts). This reads the copy files and the templates; it opens no app.
import assert from 'node:assert/strict';
import { readdirSync, readFileSync } from 'node:fs';
import path from 'node:path';
import { test } from 'node:test';

const SOURCE = path.resolve(import.meta.dirname, '../../../ui/src');
const WORDS = /(?<![\p{L}_{=.\/-])(partes?|episodios?|capítulos?|escenas?|personajes?|historias?|temporadas?|protagonistas?|tramas?|canon)(?![\p{L}_}:(-])/iu;

/** Whole files that are not read, each with why. */
const FILES = new Map([
  ['copy/words.ts', 'where the words of a long form narrative are kept, as the species data of a work with no species.md'],
]);

/** Sentences that keep one of the words: the file, the whole literal, and why. */
const SENTENCES = [
  // said only of a story: the Semilla draws them for a long form narrative alone, and any other work reads «Para quién»
  ['copy/documents.ts', 'Protagonistas'],
  ['copy/documents.ts', 'Añadir protagonista'],
  // said of a story; any other work reads «Decisión» (`either`)
  ['copy/agents.ts', 'Decisión de la trama · {title}'],
  // names a level can be given: the divisions she picks from, and the one a new level above starts with
  ['copy/levels.ts', 'Capítulos'],
  ['copy/levels.ts', 'Capítulo'],
  ['copy/levels.ts', 'Parte'],
  ['copy/levels.ts', 'Partes'],
  // words the search of the insert menu is found by; none is shown
  ['copy/insert.ts', 'nombre personaje lugar arroba'],
  // the word is plain Spanish for a portion of a name or of a text, not a level
  ['copy/insert.ts', 'Reparte un total en partes.'],
  // it explains what a branch is by naming several kinds of writing
  ['copy/library.ts', 'Cada trozo que escribes: un capítulo, un tema, un poema.'],
  // the names of the root templates a long form narrative offers when a tree is imported
  ['copy/library.ts', 'Un personaje'],
  ['copy/library.ts', 'Un reparto: un personaje por sección'],
  // the word is plain Spanish for a portion of a name or of a text, not a level
  ['copy/settings.ts', '«{alias}» es alias de {root} y parte del nombre de {names}. No cuenta menciones hasta que lo decidas.'],
  ['copy/settings.ts', '{count} alias son parte del nombre de otras raíces.'],
  ['copy/settings.ts', 'Un alias que es parte de otros nombres'],
  ['copy/settings.ts', 'Alias que son parte de otros nombres'],
  // the word is plain Spanish for a portion of a name or of a text, not a level
  ['copy/workspace.ts', 'Una parte de lo que escribiste en otra rama no está en ninguna versión. Tu texto sigue en su archivo.'],
];

const excused = (file, literal) => SENTENCES.some(([at, sentence]) => at === file && sentence === literal);

/** The string literals of a TypeScript source, comments left out. */
function literals(source) {
  const found = [];
  const token = /\/\/[^\n]*|\/\*[\s\S]*?\*\/|'((?:[^'\\\n]|\\.)*)'|`((?:[^`\\]|\\.)*)`/g;
  for (const match of source.matchAll(token)) {
    const literal = match[1] ?? match[2]?.replace(/\$\{[^}]*\}/g, '');
    if (literal !== undefined) found.push(literal);
  }
  return found;
}

/** What a template says by itself: its text and the attributes a reader reads, without bindings. */
function said(source) {
  const bare = source.replace(/<!--[\s\S]*?-->/g, '').replace(/\{\{[\s\S]*?\}\}/g, '').replace(/@[a-z]+[^{}\n]*\{|\}/g, '');
  const attributes = [...bare.matchAll(/\s(?:label|placeholder|aria-label|title|alt|helpText|heading)="([^"]*)"/g)].map((match) => match[1]);
  const text = bare.replace(/<[a-zA-Z/!](?:"[^"]*"|'[^']*'|[^>"'])*>/g, '\n').split('\n').map((line) => line.trim()).filter(Boolean);
  return [...attributes, ...text];
}

const files = readdirSync(SOURCE, { recursive: true }).map((name) => name.split(path.sep).join('/'));

test('E149 · no copy file and no template says parte, episodio, capítulo, escena, personaje, historia, temporada, protagonista, trama or canon', () => {
  const found = [];
  for (const file of files) {
    const read = file.startsWith('copy/') && file.endsWith('.ts') ? literals : file.endsWith('.html') ? said : null;
    if (!read || FILES.has(file)) continue;
    for (const literal of read(readFileSync(path.join(SOURCE, file), 'utf8'))) {
      if (WORDS.test(literal) && !excused(file, literal)) found.push(`${file}: ${literal}`);
    }
  }
  assert.deepEqual(found, []);
});

test('every exception is still needed', () => {
  const stale = SENTENCES.filter(([file, sentence]) => !literals(readFileSync(path.join(SOURCE, file), 'utf8')).includes(sentence));
  assert.deepEqual(stale.map(([file, sentence]) => `${file}: ${sentence}`), []);
});
