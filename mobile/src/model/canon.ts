// The canon as the phone and the tablet read it (P18): the transcripts of the work, who says what to whom, and how much of each says
// who speaks. It stays in the work's folder on the device; nothing here publishes or copies it.
import type { CanonDocument, CanonDocumentView, CanonHit, CanonSearch } from '@engine/bindings';
import { canonRows, countText, shareText } from '@ui/rules/canon';
import { fill } from '@ui/copy/es';

import { roots as words } from './copy';

const SERIES_CODE = /^\s*[ts](\d{1,2})\s*[ex](\d{1,3})\s*$/iu;

export interface EpisodeRow {
  readonly id: string;
  /** «T1 · Episodio 6». */
  readonly label: string;
  /** «78 %». */
  readonly share: string;
}

/** A transcript named by its series code is listed as «T1 · Episodio 6»; any other keeps its title. */
export function episodeLabel(title: string): string {
  const code = SERIES_CODE.exec(title);
  return code ? `T${Number(code[1])} · Episodio ${Number(code[2])}` : title;
}

/** «Temporada 1 · Episodio 6» for a series code, else the title: the heading over its lines. */
export function headingOf(title: string): string {
  const code = SERIES_CODE.exec(title);
  return code ? `Temporada ${Number(code[1])} · Episodio ${Number(code[2])}` : title;
}

export function episodeRows(documents: readonly CanonDocument[]): EpisodeRow[] {
  return documents.map((document) => ({ id: document.id, label: episodeLabel(document.title), share: shareText(document.attributed, document.lines) }));
}

/** The tones the speakers of a transcript take, in the order they first speak; the line nobody attributed has its own. */
const SPEAKER_TONES = [0, 1, 3] as const;
export const UNATTRIBUTED_TONE = 2;

export interface LineRow {
  readonly key: string;
  /** «IRIS», or «SIN ATRIBUIR». */
  readonly who: string;
  readonly tone: number;
  readonly text: string;
  readonly attributed: boolean;
}

export interface ReaderModel {
  readonly heading: string;
  /** «78 % atribuido». */
  readonly share: string;
  readonly lines: readonly LineRow[];
}

function speakerTones(view: CanonDocumentView): Map<string, number> {
  const tones = new Map<string, number>();
  for (const line of view.lines) {
    const name = line.speaker?.trim();
    if (name && !tones.has(name)) tones.set(name, SPEAKER_TONES[tones.size % SPEAKER_TONES.length] ?? 0);
  }
  return tones;
}

export function reader(view: CanonDocumentView): ReaderModel {
  const tones = speakerTones(view);
  const lines = canonRows(view).flatMap<LineRow>((row) => {
    if (row.kind !== 'line') return [];
    const speaker = row.line.speaker?.trim();
    return [
      {
        key: row.key,
        who: speaker ? speaker.toLocaleUpperCase('es') : words.canon.unattributed.toLocaleUpperCase('es'),
        tone: speaker ? (tones.get(speaker) ?? 0) : UNATTRIBUTED_TONE,
        text: row.line.text,
        attributed: Boolean(speaker),
      },
    ];
  });
  return {
    heading: headingOf(view.document.title),
    share: fill(words.canon.attributedShare, { share: shareText(view.document.attributed, view.document.lines) }),
    lines,
  };
}

/** One answer of a search, as a row: the line, who says it and which transcript it is in. */
export function hitRow(hit: CanonHit): LineRow & { readonly document: string } {
  const speaker = hit.line.speaker?.trim();
  return {
    key: `${hit.document}#${hit.line.id}`,
    who: speaker ? speaker.toLocaleUpperCase('es') : words.canon.unattributed.toLocaleUpperCase('es'),
    tone: speaker ? 0 : UNATTRIBUTED_TONE,
    text: hit.line.text,
    attributed: Boolean(speaker),
    document: episodeLabel(hit.documentTitle),
  };
}

export function resultsLine(found: CanonSearch): string {
  return fill(found.total === 1 ? words.canon.results.one : words.canon.results.many, { count: countText(found.total) });
}
