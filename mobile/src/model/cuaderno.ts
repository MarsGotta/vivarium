// The Cuaderno tab and the pages under it, from the payloads the Mac's own commands return: «Dónde estamos» on top, Decisiones and
// Entregas. The rules are the desktop's (`ui/src/rules/where-we-are.ts`, `notebook.ts`, `calendar.ts`), shared as they are.
import { es, fill } from '@ui/copy/es';
import type { Calendar, CalendarEntry, Notebook, NotebookEntry, RetiredPlace, TypeInfo, WhereWeAreView, WorkView } from '@engine/bindings';
import { wholeLine, partsOf } from '@ui/features/notebook/notebook-rules';
import { countStandings, pendingWhere, placesTelling, standingOf, type DecisionFilter, type Standing, type WorkPlaces } from '@ui/rules/notebook';
import { counted, planHeading, todayHeading, unitOf as whereUnit } from '@ui/rules/where-we-are';

import { decisionsCopy, deliveriesCopy, notebook as copy } from './notebook-copy';
import { unitOf } from './library';

/** What the bridge sends, as JSON text, for the Cuaderno. */
export interface NotebookReads {
  notebook(workId: string): string;
  retiredEverywhere(workId: string): string;
  workCalendar(workId: string): string;
  whereWeAreView(workId: string, now: number, zone: number): string;
  partWords(workId: string, partId: string): number;
}

// ── Dónde estamos ────────────────────────────────────────────────────────────────────────────────────────────────────────

export interface WhereCard {
  /** «Dónde estamos · hoy». */
  readonly eyebrow: string;
  /** «8 (III) · Nora», or nothing when no part is in progress. */
  readonly title: string;
  /** «Una parte al día hasta el 17 · vas al día, sin colchón». */
  readonly line: string;
}

/** The buffer in the board's words, in lower case after the plan. */
export function bufferWords(plan: NonNullable<WhereWeAreView['plan']>, unit: ReturnType<typeof whereUnit>): string {
  if (plan.buffer === 'ahead') return fill(copy.buffer.ahead, { parts: counted(plan.bufferParts, unit) });
  if (plan.buffer === 'behind') return fill(copy.buffer.behind, { parts: counted(plan.bufferParts, unit) });
  return copy.buffer.onTime;
}

export function whereCard(view: WhereWeAreView, kind: TypeInfo | null): WhereCard {
  const unit = whereUnit(kind ?? undefined);
  const plan = view.plan;
  const line = plan ? [planHeading(plan, unit, view.today), plan.until ? bufferWords(plan, unit) : null].filter(Boolean).join(' · ') : '';
  return { eyebrow: copy.where.eyebrow, title: view.todayPart ? todayHeading(view.todayPart) : copy.nothingToday, line };
}

// ── Decisiones ───────────────────────────────────────────────────────────────────────────────────────────────────────────

export interface DecisionRow {
  readonly id: string;
  readonly standing: Standing;
  /** «Por llevar al texto», «Llevada al texto», «Retirada». */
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
  return decisionsCopy.standing[standing];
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
    return { id: entry.id, standing, label: standingLabel(standing), day: dayMonth(entry.date), text, where };
  });
  return [...rows.filter((row) => row.standing === 'pending'), ...rows.filter((row) => row.standing !== 'pending')];
}

export interface DecisionTab {
  readonly filter: DecisionFilter;
  readonly label: string;
}

/** The three segments of the board: «Todas · 44», «Por llevar · 2», and the decided. */
export function decisionTabs(rows: readonly DecisionRow[]): DecisionTab[] {
  const counts = countStandings(rows.map((row) => row.standing));
  return [
    { filter: 'all', label: `${decisionsCopy.filters.all} · ${counts.all}` },
    { filter: 'pending', label: `${decisionsCopy.filters.pending} · ${counts.pending}` },
    { filter: 'decided', label: `${decisionsCopy.filters.decided} · ${counts.decided}` },
  ];
}

export function filterDecisions(rows: readonly DecisionRow[], filter: DecisionFilter): DecisionRow[] {
  return filter === 'all' ? [...rows] : rows.filter((row) => row.standing === filter);
}

/** How many decisions the notebook holds, for the row of the Cuaderno. */
export function decisionCount(book: Notebook): number {
  return book.sections.find((found) => found.kind === 'decision')?.entries.length ?? 0;
}

/** What the Cuaderno needs of a work to name its places. */
export function placesOf(view: Pick<WorkView, 'nodes' | 'documents'>): WorkPlaces {
  return { nodes: view.nodes, documents: view.documents };
}

// ── Entregas ─────────────────────────────────────────────────────────────────────────────────────────────────────────────

export interface DeliveryRow {
  readonly id: string;
  /** The day of the month, «15», and its weekday, «mar». */
  readonly day: string;
  readonly weekday: string;
  /** «Capítulo 5 (I)». */
  readonly name: string;
  /** «Borrador · hoy», «Por escribir». */
  readonly state: string;
  /** The dot: written (`bor`), still to write (`no`) or sealed (`pub`). */
  readonly dot: 'pub' | 'bor' | 'no';
  readonly today: boolean;
}

export interface DeliveryMonth {
  readonly title: string;
  readonly rows: readonly DeliveryRow[];
}

function capital(text: string): string {
  return text.charAt(0).toLocaleUpperCase('es') + text.slice(1);
}

function stateOf(entry: CalendarEntry, words: number, gender: 'masculine' | 'feminine', isToday: boolean): { state: string; dot: DeliveryRow['dot'] } {
  const suffix = isToday ? ` · ${deliveriesCopy.today}` : '';
  if (entry.status === 'draft') {
    return words === 0 ? { state: deliveriesCopy.toWrite, dot: 'no' } : { state: `${deliveriesCopy.draft}${suffix}`, dot: 'bor' };
  }
  const word = entry.status === 'approved' ? es.state.badgeApproved : entry.status === 'scheduled' ? es.state.badgeScheduled : es.badge.published;
  return { state: `${capital(word[gender])}${suffix}`, dot: 'pub' };
}

/**
 * The parts that are planned, from the calendar the engine gives: every part with a day that is not published yet, month by month,
 * and the approved ones that have no day last. `words` says how much text a draft holds, to tell a draft from a part still to write.
 */
export function deliveryMonths(
  calendar: Calendar,
  words: (partId: string) => number,
  genderOf: (partId: string) => 'masculine' | 'feminine',
  todayDay: string,
): DeliveryMonth[] {
  const planned = calendar.entries.filter((entry) => entry.status !== 'published');
  const months: DeliveryMonth[] = [];
  const add = (title: string, row: DeliveryRow): void => {
    const last = months[months.length - 1];
    if (last?.title === title) (last.rows as DeliveryRow[]).push(row);
    else months.push({ title, rows: [row] });
  };
  for (const entry of planned.filter((found) => found.date !== null)) {
    const date = entry.date ?? '';
    const [year, month, day] = date.split('-').map(Number) as [number, number, number];
    const weekday = new Date(Date.UTC(year, month - 1, day)).getUTCDay();
    const isToday = date === todayDay;
    const { state, dot } = stateOf(entry, words(entry.branchId), genderOf(entry.branchId), isToday);
    add(capital(es.when.months[month - 1] ?? ''), {
      id: entry.branchId,
      day: String(day),
      weekday: es.when.shortWeekdays[weekday] ?? '',
      name: entry.short,
      state,
      dot,
      today: isToday,
    });
  }
  for (const entry of planned.filter((found) => found.date === null)) {
    const { state, dot } = stateOf(entry, 1, genderOf(entry.branchId), false);
    add(deliveriesCopy.noDay, { id: entry.branchId, day: '', weekday: '', name: entry.short, state, dot, today: false });
  }
  return months;
}

export { unitOf };
