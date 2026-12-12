import type { CanonDocumentView, CanonLineView, CanonSceneView, CanonSearchQuery } from '../engine/bindings';

/** One row of a document as it is read: a heading, or a line with the scene it is in. */
export type CanonRow =
  | { readonly kind: 'scene'; readonly key: string; readonly scene: CanonSceneView }
  | { readonly kind: 'line'; readonly key: string; readonly line: CanonLineView };

/** The document in reading order: each scene or episode heading comes before the first line it holds. */
export function canonRows(view: CanonDocumentView): readonly CanonRow[] {
  const rows: CanonRow[] = [];
  let next = 0;
  const heading = (until: number): void => {
    while (next <= until && next < view.scenes.length) {
      const scene = view.scenes[next];
      if (scene) rows.push({ kind: 'scene', key: scene.id, scene });
      next += 1;
    }
  };
  for (const line of view.lines) {
    heading(line.scene ?? -1);
    rows.push({ kind: 'line', key: line.id, line });
  }
  heading(view.scenes.length);
  return rows;
}

/** Who speaks and to whom, as the line says it: «NORA → IRIS». */
export function whoOf(speaker: string | null, addressee: string | null): string {
  if (!speaker) return '';
  return addressee ? `${speaker} → ${addressee}` : speaker;
}

/** A search with nothing asked is no search. */
export function isAsked(query: CanonSearchQuery): boolean {
  return [query.speaker, query.addressee, query.words, query.scene].some((part) => part.trim() !== '');
}

export function emptyQuery(): CanonSearchQuery {
  return { speaker: '', addressee: '', words: '', scene: '', document: null };
}
