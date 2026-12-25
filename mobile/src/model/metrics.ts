// What the phone needs of the board the engine counted for Métricas (P13). What it says is the desktop's (`ui/src/rules` and
// `ui/src/copy`), shared as they are; this only reads the payloads and shapes them for a small screen.
import { es, fill } from '@ui/copy/es';
import type { DocumentViewData, TypeInfo, WorkView } from '@engine/bindings';
import { publishedType } from '@ui/rules/phrases';
import { latestWord, oneOf, type PartWords } from '@ui/rules/metrics-board';

/** The words of the kit for what is written: «parte», «partes», and its gender. */
export function partWords(types: readonly TypeInfo[]): PartWords {
  const part = publishedType(types);
  return { noun: part?.noun ?? es.metrics.noun, plural: part?.plural ?? es.board.parts, gender: part?.gender ?? 'feminine' };
}

/** «Cada cuadro es una parte. Más oscuro, sale más. Toca un nombre.» */
export const cellsNote = (words: PartWords): string => fill(es.board.touch.cells, { one: oneOf(words) });

/** «Las últimas partes donde sale». */
export const lastSeen = (words: PartWords): string =>
  fill(es.board.touch.lastSeen[words.gender], { latest: latestWord(words).toLocaleLowerCase('es'), plural: words.plural });

/** «Otra parte», the way to the list of parts. */
export const anotherPart = (words: PartWords): string => fill(es.board.touch.another[words.gender], { noun: words.noun });

/** The document of a work that is its outline, when it has one. */
export const outlineOf = (view: Pick<WorkView, 'documents'>): string | null => view.documents.find((document) => document.kind === 'outline')?.id ?? null;

/** The outline's sentence about each part, the same one in every view that points at a part. A part it does not name has none. */
export function partNotes(data: DocumentViewData | null): ReadonlyMap<string, string> {
  const view = data?.view;
  if (view?.kind !== 'outline') return new Map();
  const units = (view.outline?.stations ?? []).flatMap((station) => station.units);
  return new Map(units.map((unit) => [unit.id, unit.line.map((run) => run.text).join('').trim()] as const));
}
