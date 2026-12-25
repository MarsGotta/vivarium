// The pages of the Cuaderno, from the payloads the Mac's own commands return: Decisiones. The rules are the desktop's (`ui/src/rules/notebook.ts`), shared as they are.
import { es, fill } from '@ui/copy/es';
import type { Notebook, NotebookEntry, RetiredPlace, WorkView } from '@engine/bindings';
import { decisionFace } from '@ui/features/notebook/notebook-rules';
import { countStandings, opensInWindow, placesTelling, standingOf, type DecisionFilter, type Standing, type WorkPlaces } from '@ui/rules/notebook';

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
  readonly title: string;
  /** «13 dic · afecta a 8 (I)». */
  readonly meta: string;
  /** What its detail says, and where the old version is still told. */
  readonly said: string;
  readonly still: string | null;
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
    const telling = standing === 'pending' ? places : [];
    const place = telling.find((found) => opensInWindow(found, work)) ?? null;
    return { id: entry.id, entry, place, standing, label: standingLabel(standing), ...decisionFace(entry, standing, telling, work) };
  });
  return [...rows.filter((row) => row.standing === 'pending'), ...rows.filter((row) => row.standing !== 'pending')];
}

export interface DecisionTab {
  readonly filter: DecisionFilter;
  readonly label: string;
}

/** The three filters, «Todas · 44», «Por llevar al texto · 1» and «Retiradas · 1», in the desktop's words. */
export function decisionTabs(rows: readonly DecisionRow[]): DecisionTab[] {
  const counts = countStandings(rows.map((row) => row.standing));
  const words = es.notebook.pages;
  return [
    { filter: 'all', label: fill(words.all, { count: String(counts.all) }) },
    { filter: 'pending', label: fill(words.pending, { count: String(counts.pending) }) },
    { filter: 'retired', label: fill(words.retired, { count: String(counts.retired) }) },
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
