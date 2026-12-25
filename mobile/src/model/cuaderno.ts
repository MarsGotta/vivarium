// The pages of the Cuaderno, from the payloads the Mac's own commands return: Decisiones. The rules are the desktop's (`ui/src/rules/notebook.ts`), shared as they are.
import { es, fill } from '@ui/copy/es';
import type { Notebook, NotebookEntry, RetiredPlace, WorkView } from '@engine/bindings';
import { wholeLine, partsOf } from '@ui/features/notebook/notebook-rules';
import { countStandings, opensInWindow, pendingWhere, placesTelling, standingOf, type DecisionFilter, type Standing, type WorkPlaces } from '@ui/rules/notebook';

import { decisionsCopy } from './notebook-copy';
import { unitOf } from './library';

/** What the bridge sends, as JSON text, for the Cuaderno. */
export interface NotebookReads {
  notebook(workId: string): string;
  retiredEverywhere(workId: string): string;
}

// ── Decisiones ───────────────────────────────────────────────────────────────────────────────────────────────────────────

export interface DecisionRow {
  readonly id: string;
  /** The entry as the engine read it, with the revision its actions are done over. */
  readonly entry: NotebookEntry;
  /** Where the old version is still told and can be opened. */
  readonly place: RetiredPlace | null;
  readonly standing: Standing;
  /** «Falta llevarla al texto», «Al día», «Retirada». */
  readonly label: string;
  /** «13 dic». */
  readonly day: string | null;
  /** What she decided, in one paragraph. */
  readonly text: string;
  /** The places it touches, or where the old version is still told; none when nothing names one. */
  readonly where: string | null;
}

const shortMonths: readonly string[] = es.versions.shortMonths;

/** «13 dic» for a day written `2026-12-13`; a day written in her own words stays as it is. */
export function dayMonth(date: string | null): string | null {
  if (!date) return null;
  const found = /^(\d{4})-(\d{2})-(\d{2})$/.exec(date);
  const month = found ? shortMonths[Number(found[2]) - 1] : undefined;
  return found && month ? `${Number(found[3])} ${month}` : date;
}

function standingLabel(standing: Standing): string {
  return es.notebook.standing[standing];
}

/** The decisions of the notebook, newest first as the engine gives them, with what waits for the text first. */
export function decisionRows(book: Notebook, retired: readonly RetiredPlace[], work: WorkPlaces): DecisionRow[] {
  const section = book.sections.find((found) => found.kind === 'decision');
  const entries: readonly NotebookEntry[] = section?.entries ?? [];
  const rows = entries.map((entry): DecisionRow => {
    const places = entry.retired || entry.phrases.length === 0 ? [] : placesTelling(retired, entry);
    const standing = standingOf(entry, places);
    const text = wholeLine(entry) || entry.title;
    let where: string | null = null;
    if (standing === 'pending') {
      const place = pendingWhere(places, work);
      where = fill(places.length > 1 ? decisionsCopy.contradicts.many : decisionsCopy.contradicts.one, { place });
    } else {
      where = partsOf(entry, [], work) || null;
    }
    const telling = standing === 'pending' ? places : [];
    const place = telling.find((found) => opensInWindow(found, work)) ?? null;
    return { id: entry.id, entry, place, standing, label: standingLabel(standing), day: dayMonth(entry.date), text, where };
  });
  return [...rows.filter((row) => row.standing === 'pending'), ...rows.filter((row) => row.standing !== 'pending')];
}

export interface DecisionTab {
  readonly filter: DecisionFilter;
  readonly label: string;
}

/** The three segments: «Todas · 44», «Por llevar · 2», and the retired, as the desktop narrows them. */
export function decisionTabs(rows: readonly DecisionRow[]): DecisionTab[] {
  const counts = countStandings(rows.map((row) => row.standing));
  return [
    { filter: 'all', label: `${decisionsCopy.filters.all} · ${counts.all}` },
    { filter: 'pending', label: `${decisionsCopy.filters.pending} · ${counts.pending}` },
    { filter: 'retired', label: `${decisionsCopy.filters.retired} · ${counts.retired}` },
  ];
}

export function filterDecisions(rows: readonly DecisionRow[], filter: DecisionFilter): DecisionRow[] {
  return filter === 'all' ? [...rows] : rows.filter((row) => row.standing === filter);
}

/** The paragraphs of a note, the quoted ones apart: in a conversation that was kept, those are her questions. */
export function noteBlocks(text: string): readonly { quoted: boolean; text: string }[] {
  const blocks: { quoted: boolean; lines: string[] }[] = [];
  for (const line of text.split('\n')) {
    const quoted = line.startsWith('>');
    const last = blocks.at(-1);
    const said = quoted ? line.replace(/^> ?/, '') : line;
    if (last && last.quoted === quoted) last.lines.push(said);
    else blocks.push({ quoted, lines: [said] });
  }
  return blocks.map((block) => ({ quoted: block.quoted, text: block.lines.join('\n').trim() })).filter((block) => block.text !== '');
}

/** How many decisions the notebook holds, for the row of the Cuaderno. */
export function decisionCount(book: Notebook): number {
  return book.sections.find((found) => found.kind === 'decision')?.entries.length ?? 0;
}

/** What the Cuaderno needs of a work to name its places. */
export function placesOf(view: Pick<WorkView, 'nodes' | 'documents'>): WorkPlaces {
  return { nodes: view.nodes, documents: view.documents };
}

export { unitOf };
