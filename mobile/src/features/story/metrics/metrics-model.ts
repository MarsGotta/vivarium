// What the phone needs of the board the engine counted for Métricas (P13). What it says is the desktop's (`ui/src/rules` and
// `ui/src/copy`), shared as they are; this only reads the payloads and shapes them for a small screen.
import { es, fill } from '@ui/copy/es';
import type { DocumentViewData, WorkView } from '@engine/bindings';
import { summariesOf } from '@ui/rules/story/discoveries-act';
import { latestWord, oneOf, type PartWords } from '@ui/rules/story/metrics-board';

/** «Cada cuadro es una parte. Más oscuro, sale más. Toca un nombre.» */
export const cellsNote = (words: PartWords): string => fill(es.board.touch.cells, { one: oneOf(words) });

/** «Las últimas partes donde sale». */
export const lastSeen = (words: PartWords): string =>
  fill(es.board.touch.lastSeen[words.gender], { latest: latestWord(words).toLocaleLowerCase('es'), plural: words.plural });

/** The document of a work that is its outline, when it has one. */
export const outlineOf = (view: Pick<WorkView, 'documents'>): string | null => view.documents.find((document) => document.kind === 'outline')?.id ?? null;

/** The outline's sentence about each part, the same one in every view that points at a part. A part it does not name has none. */
export function partNotes(data: DocumentViewData | null): ReadonlyMap<string, string> {
  return new Map([...summariesOf(data)].map(([id, line]) => [id, line.trim()] as const));
}
