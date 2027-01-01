// What the phone says in words of its own, in a work of any kind (P28, E149, E166): with the words of the open work, as the copy it
// shares with the Mac does. A long form narrative reads as it always did.
import { readdirSync, readFileSync } from 'node:fs';
import { join } from 'node:path';
import { es } from '@ui/copy/es';
import { speak } from '@ui/copy/words';
import { canonName } from '@ui/rules/material/canon';
import ts from 'typescript';

import { ai, close, review, roots, write } from '../src/copy/copy';
import { relationSummary } from '../src/features/roots/root-card';
import { scenesTogether } from '../src/features/roots/roots-list';

const inLibre = () => speak({ narrative: false, shortTexts: false }, [{ singular: 'Tema', plural: 'Temas', gender: 'masculine' }]);

afterEach(() => speak(null, []));

const SENTENCES: readonly [() => string, string, string][] = [
  [() => write.missing, 'No se pudo abrir esta parte.', 'No se pudo abrir este tema.'],
  [() => review.now.checking, 'Mirando la parte…', 'Mirando el tema…'],
  [() => review.now.unreadable, 'No se pudo mirar la parte.', 'No se pudo mirar el tema.'],
  [() => close.missing, 'No se pudo abrir el cierre de esta parte.', 'No se pudo abrir el cierre de este tema.'],
  [() => close.waiting, 'Los cambios de esta parte los prepara la IA desde tu Mac. Cuando estén, aparecerán aquí.', 'Los cambios de este tema los prepara la IA desde tu Mac. Cuando estén, aparecerán aquí.'],
  [() => ai.refusals.notFound, 'Tu Mac no encuentra esta parte.', 'Tu Mac no encuentra este tema.'],
  [() => ai.refusals.locked, 'Esta parte está cerrada: no se puede cambiar.', 'Este tema está cerrado: no se puede cambiar.'],
  [() => ai.entries.noPart, 'Para preguntar sobre una raíz hace falta una parte escrita en esta obra.', 'Para preguntar sobre una raíz hace falta un tema escrito en esta obra.'],
  [() => scenesTogether(1), '1 escena en común', '1 pasaje en común'],
  [() => scenesTogether(6), '6 escenas juntas', '6 pasajes juntos'],
  [() => relationSummary(1, 1, 'episodio', 'episodios'), '1 escena en 1 episodio', '1 pasaje en 1 episodio'],
  [() => relationSummary(6, 3, 'episodio', 'episodios'), '6 escenas en 3 episodios', '6 pasajes en 3 episodios'],
  [() => roots.relation.canon, 'Canon · {document}', 'Material · {document}'],
  [() => roots.relation.inSeries, 'en la serie', 'en el material'],
  [() => roots.chronology.published, 'publicada', 'publicado'],
  [() => roots.canon.episodes, 'Episodios', 'Temas'],
  [() => canonName('T1E6', es.canon).heading, 'Temporada 1 · Episodio 6', 'Obra 1 · Tema 6'],
  [() => canonName('T1E6', es.canon).short, 'T1 · Episodio 6', 'O1 · Tema 6'],
  [() => roots.canon.foot, 'El canon se queda en este dispositivo; no se publica ni se copia a la obra.', 'El material se queda en este dispositivo; no se publica ni se copia a la obra.'],
];

it('E149 · what is read of a work of short texts is called stories, whatever its kit is called', () => {
  speak({ narrative: false, shortTexts: true }, []);
  expect(es.settings.codexAway).toBe('Si Codex no está, Historia la lee Claude y te avisamos.');
});

it.each(SENTENCES)('E149 · %#: reads as it always did in a narrative, and with the work’s words in Libre', (sentence, narrative, libre) => {
  expect(sentence()).toBe(narrative);
  inLibre();
  expect(sentence()).toBe(libre);
});

const ROOT = join(__dirname, '..');
const NARRATIVE = /\b(parte|cap[ií]tulo|episodio|escena|historia|temporada|personaje|novela|relato)s?\b|\bla serie\b/iu;
/** «Canon» and «el canon», and not the names of a route or a file. */
const CANON = /(^|\s)Canon\b|\b(el|del) canon\b/u;

/** The files with what the phone says: not its tests, nor what the screenshots' build adds. */
function files(folder: string): string[] {
  return readdirSync(join(ROOT, folder), { withFileTypes: true }).flatMap((entry) => {
    const path = join(folder, entry.name);
    if (entry.isDirectory()) return ['generated', 'e2e'].includes(entry.name) ? [] : files(path);
    return /\.tsx?$/.test(entry.name) ? [path] : [];
  });
}

/** The words written in a file, without its comments and without what `either` says only of a narrative. */
function written(path: string): string[] {
  const found: string[] = [];
  const visit = (node: ts.Node): void => {
    if (ts.isCallExpression(node) && node.expression.getText() === 'either') return node.arguments.slice(1).forEach(visit);
    if (ts.isLiteralExpression(node) || ts.isTemplateLiteralToken(node) || ts.isJsxText(node)) found.push(node.text);
    ts.forEachChild(node, visit);
  };
  visit(ts.createSourceFile(path, readFileSync(join(ROOT, path), 'utf8'), ts.ScriptTarget.Latest, true));
  return found;
}

it('nothing the phone says names a kind of writing by itself', () => {
  const all = [...files('src'), ...files('editor-web')];
  expect(all.length).toBeGreaterThan(200);
  const named = all.flatMap((path) => written(path).filter((words) => NARRATIVE.test(words) || CANON.test(words)).map((words) => `${path}: ${words.trim()}`));
  expect(named).toEqual([]);
});
