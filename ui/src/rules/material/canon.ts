import { es, fill } from '../../copy/es';
import type { CanonDocumentView, CanonLineView, CanonSceneView, CanonSearchQuery } from '../../engine/bindings';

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

/** The line's number as the transcript counts it: «0412» for the anchor `l0412`. */
export function lineNumber(id: string): string {
  return id.replace(/^[a-z]+/iu, '');
}

/** A search with nothing asked is no search. */
export function isAsked(query: CanonSearchQuery): boolean {
  return [query.speaker, query.addressee, query.words, query.scene].some((part) => part.trim() !== '');
}

export function emptyQuery(): CanonSearchQuery {
  return { speaker: '', addressee: '', words: '', scene: '', document: null };
}

/** How a canon document is named on screen: the group it belongs to, its row in the list and its heading. */
export interface CanonName {
  readonly group: string;
  readonly row: string;
  readonly heading: string;
  /** «T1 · Episodio 6»: its heading in little room, as the phone lists it. */
  readonly short: string;
}

/** The words a series' code turns into: «Temporada {season}», «Episodio {episode}». */
export interface CanonWords {
  readonly season: string;
  readonly episode: string;
  readonly documents: string;
}

const SERIES_CODE = /^\s*[ts](\d{1,2})\s*[ex](\d{1,3})\s*$/iu;

/**
 * A transcript named by its series code («t1e01», «S01E02») is read as its season and episode; any other title is shown as
 * it is, under the list's own heading.
 */
export function canonName(title: string, words: CanonWords): CanonName {
  const code = SERIES_CODE.exec(title);
  if (!code) return { group: words.documents, row: title, heading: title, short: title };
  const season = words.season.replace('{number}', String(Number(code[1])));
  const episode = words.episode.replace('{number}', String(Number(code[2])));
  return { group: season, row: episode, heading: `${season} · ${episode}`, short: `${season.charAt(0)}${Number(code[1])} · ${episode}` };
}

/** The documents under their headings, in the order they come: one heading per season, and one for the rest. */
export function canonGroups<T extends { readonly title: string }>(documents: readonly T[], words: CanonWords): { readonly label: string; readonly items: { readonly document: T; readonly name: CanonName }[] }[] {
  const groups: { label: string; items: { document: T; name: CanonName }[] }[] = [];
  for (const document of documents) {
    const name = canonName(document.title, words);
    const group = groups.find((item) => item.label === name.group);
    if (group) group.items.push({ document, name });
    else groups.push({ label: name.group, items: [{ document, name }] });
  }
  return groups;
}

/** A count with its thousands marked, as Spanish writes them even under ten thousand: «1.373». */
export function countText(count: number): string {
  return String(count).replace(/\B(?=(\d{3})+(?!\d))/g, '.');
}

/** «1 línea», «1.373 líneas». */
export function linesText(count: number): string {
  return count === 1 ? es.canon.oneLine : fill(es.canon.lines, { count: countText(count) });
}

/** How much of a document says who speaks, as a share of its lines («0 %» while none does); a dash for an empty one. */
export function shareText(attributed: number, lines: number): string {
  return lines ? `${Math.round((attributed / lines) * 100)} %` : '—';
}

/** A transcript's cue at the start of a line nobody attributed: «-[Father] The body of Christ.» says Father, then the words. */
export function cueOf(text: string): { readonly cue: string | null; readonly said: string } {
  const cue = /^\s*-?\s*\[([^\]]{1,30})\]\s+(\S.*)$/u.exec(text);
  if (cue) return { cue: cue[1].trim(), said: cue[2] };
  return { cue: null, said: text.replace(/^\s*-(?=\S)/u, '') };
}

/** The line a transcript site puts on top of every page («… · Original transcript»): not something anyone says. */
export function isSiteHeader(text: string): boolean {
  return /·\s*original transcript\s*$/iu.test(text.trim());
}
