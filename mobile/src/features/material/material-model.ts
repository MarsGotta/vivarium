// Material as the phone and the tablet list and read it (P18). The rules are the Mac's own (`ui/src/rules/material` and `canon`);
// this only lays them out: the material under its kinds, then the canon's transcripts, and what a thing says of itself.
import type { CanonDocument, CanonDocumentView, CanonLineView } from '@engine/bindings';
import { es, fill } from '@ui/copy/es';
import { shareText } from '@ui/rules/material/canon';
import { headerOf, iconOf, linkFrom, pathOfDocument, shortDay, sourceWords } from '@ui/rules/material/material';
import { shelvesOf } from '@ui/rules/material/shelf';

import { materialRows as rows } from '../../copy/record-copy';

export interface ThingRow {
  readonly id: string;
  readonly title: string;
  /** The word at the right: how many pictures, or how much of a transcript is attributed. */
  readonly meta: string;
  /** The line under the title: what the thing is, and what of it is used. */
  readonly detail: string;
  readonly icon: string;
}

export interface ThingGroup {
  readonly label: string;
  readonly rows: readonly ThingRow[];
}

/** What a thing is, in a line: how long, how many pages, or the day its page was kept. Only what the engine knows. */
function whatItIs(item: CanonDocument): string {
  if (item.kind === 'web') return item.added ? fill(rows.page, { day: shortDay(item.added) }) : '';
  if (item.minutes) return fill(es.material.minutes, { count: String(item.minutes) });
  if (!item.pages || !item.media?.toLowerCase().endsWith('.pdf')) return '';
  return item.pages === 1 ? rows.pdfOnePage : fill(rows.pdfPages, { count: String(item.pages) });
}

/** The list (`shelvesOf`), as the phone's rows say each thing. `used` says what of a thing the work holds. */
export function materialList(documents: readonly CanonDocument[], viewName: string, used: (id: string) => string = () => ''): ThingGroup[] {
  return shelvesOf(documents, viewName).map(({ label, transcripts, items }) => ({
    label,
    rows: items.map(({ document: item, row }) =>
      transcripts
        ? { id: item.id, title: row, meta: shareText(item.attributed, item.lines), detail: '', icon: iconOf('transcript') }
        : { id: item.id, title: row, meta: item.pictures.length > 1 ? String(item.pictures.length) : '', detail: [whatItIs(item), used(item.id)].filter(Boolean).join(' · '), icon: iconOf(item.kind) }),
  }));
}

/** What a tree that calls its material something of its own says of it under the list. */
export function listFoot(viewName: string): string {
  return !viewName || viewName === es.material.viewName ? es.material.footer : fill(es.material.footerNamed, { name: viewName });
}

/** The source under a quote of a line, and where the quote points from the part it goes into. */
export function quoteOf(view: CanonDocumentView, line: CanonLineView, part: string): { words: string; source: string; href: string } {
  const source = sourceWords(view.document.title, line, view.scenes, view.document.pages !== null);
  return { words: line.text, source, href: linkFrom(part, pathOfDocument(view.document.id), line.id) };
}

/** «Entrevista · 12 min · 86 líneas» over what she reads; the day it was added is not said there. */
export const thingHeader = (view: CanonDocumentView): string => headerOf(view.document.kind === 'web' ? view.document : { ...view.document, added: null });
