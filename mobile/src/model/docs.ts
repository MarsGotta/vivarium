// The work's documents as views (P19) on the phone and tablet: what the Semilla, the Tono, the Escaleta, Dónde estamos and the Guía
// de práctica show, from the payloads the Mac's own commands return. The rules and the words are the desktop's (`ui/src/rules/`,
// `ui/src/copy/`), shared as they are; this file only arranges them for the touch screens. A view reads and never writes: every
// change it makes is one paragraph of the author's own document, through the engine.
import { agree, es, fill } from '@ui/copy/es';
import type {
  Block,
  DocumentViewData,
  GuideItemView,
  GuideView,
  OutlineStation,
  OutlineUnit,
  OutlineView,
  PendingDecisions,
  Run,
  ToneHeadView,
  ToneView,
  WhereWeAreView,
  ZeedDecisionView,
  ZeedPersonView,
  ZeedView,
} from '@engine/bindings';
import { decisionCount, savedDay, viewDay } from '@ui/rules/document-views';
import { agreeing, composition, reached, shapeOf, stopDay, storyRange, unitFoot, unitsDone, columnMeta, visibleLines, type Shape } from '@ui/rules/outline-views';
import { markdownLine } from '@ui/rules/markdown';
import { richText } from '@ui/rules/rich';
import { calendarOf } from '@ui/rules/time';
import { dialPercent, firstName, foundLine, practisedSince, quotedExample, settledLine, settledRange, workedLine } from '@ui/rules/tone-guide';
import { feedLines, headingDay, lastCloseLine, partLine, planHeading, bufferLine, seasonMeta, publishedLine, forecastLine, weekLine, progressLabel, sinceHeading, stripState, stripTitle, todayHeading, wordsLine, prepareLabel, noteWhen, decisionLine, threadLine, practiceWords, unitOf as whereUnit, type FeedLine, type Unit } from '@ui/rules/where-we-are';

export type { Shape };

/** Which document of the work a view is for: the id the engine resolves is the file at the root of the work. */
export type DocKind = 'zeed' | 'tone' | 'outline' | 'whereWeAre' | 'guide';

/** The file of each document at the root of a work, as the engine names them. */
export const DOCUMENT_FILES = { zeed: 'zeed.md', tone: 'tone.md', outline: 'outline.md', whereWeAre: 'where-we-are.md' } as const;

/** The id the writing screen gives the practice guide, which lives in the space and not in a work. */
export const GUIDE_ID = 'practice-guide';

/** The back link's label and the title of each document's page. */
export const docTitle: Readonly<Record<DocKind, string>> = {
  zeed: es.documents.zeed,
  tone: es.documents.tone,
  outline: es.documents.outline,
  whereWeAre: es.documents.whereWeAre,
  guide: es.guideView.title,
};

export const docCopy = {
  view: es.docViews.view,
  text: es.docViews.text,
  loading: es.docViews.loading,
  failed: es.docViews.failed,
  retry: es.docViews.retry,
  notes: es.docViews.notes,
  notesHint: es.docViews.notesHint,
  empty: es.docViews.empty,
  conflict: 'El archivo ha cambiado desde que se leyó. Se ha vuelto a leer; vuelve a intentarlo.',
  failedAction: es.docViews.failedAction,
  waitsForMac: 'Lo hace el Mac, con la IA',
  missingGuide: 'Todavía no hay una guía de práctica. Escribe una en Tú, o desde el Mac.',
  recorrido: es.outlineViews.recorrido,
  tablero: 'Tablero',
};

// ── What a payload is ────────────────────────────────────────────────────────────────────────────────────────────────────

/** Reads what the bridge returned for a document's view. */
export function parseView(json: string): DocumentViewData {
  return JSON.parse(json) as DocumentViewData;
}

/** The text of a run of the author's words. */
export function plain(runs: readonly Run[]): string {
  return runs.map((run) => run.text).join('');
}

/** The text of a block the view leaves under «Notas»: as she wrote it, without its Markdown. */
export function noteText(block: Block): { text: string; heading: boolean } {
  switch (block.kind) {
    case 'paragraph':
      return { text: plain(block.runs), heading: false };
    case 'rich':
      return { text: richText(block.node), heading: block.node.type === 'heading' };
    case 'media':
      return { text: block.text || block.path, heading: false };
    default:
      return { text: block.text, heading: false };
  }
}

/** The last day of her text a view says: «Actualizada el 3 oct». `now` is the author's clock. */
export function updated(template: string, seconds: number, now: number): string {
  return fill(template, { day: savedDay(seconds, now), date: savedDay(seconds, now) });
}

const initialsOf = (name: string): string =>
  name
    .split(/\s+/)
    .filter(Boolean)
    .slice(0, 2)
    .map((word) => word[0]?.toLocaleUpperCase('es') ?? '')
    .join('');

const lowered = (text: string): string => (text ? `${text[0]?.toLocaleLowerCase('es') ?? ''}${text.slice(1)}` : text);

/** The tone a thread takes, 1 to 4, as an index into the palette's four; a thread without one takes the first. */
export const toneIndex = (tone: number | null | undefined): number => Math.min(Math.max((tone ?? 1) - 1, 0), 3);

// ── Semilla ──────────────────────────────────────────────────────────────────────────────────────────────────────────────

export interface PersonCard {
  readonly blockId: string;
  readonly initials: string;
  readonly name: string;
  readonly role: string | null;
  readonly tone: number;
  /** «Quiere que nadie lea las cartas. Le cuesta mentir a Iris sin que se le note.» */
  readonly line: string;
  readonly wants: { label: string; text: string } | null;
  readonly fears: { label: string; text: string } | null;
}

export interface DecisionCard {
  readonly key: string;
  readonly blockId: string;
  readonly title: string;
  readonly text: string;
  readonly kind: 'decided' | 'proposed' | 'keptForEnd';
  /** «3 oct», or «la IA no lo adelanta» for what is kept for the end. */
  readonly foot: string | null;
}

export interface ZeedModel {
  readonly eyebrow: string | null;
  readonly title: string | null;
  readonly premise: readonly { text: string; root: string | null }[];
  readonly question: string | null;
  readonly answered: string | null;
  readonly peopleHeading: string;
  readonly people: readonly PersonCard[];
  readonly swap: string | null;
  readonly decisionsCount: string;
  readonly decisions: readonly DecisionCard[];
  readonly links: { outline: string | null; tone: string | null; people: string | null; watches: boolean };
  readonly updated: string;
  readonly notes: readonly Block[];
}

function personCard(person: ZeedPersonView): PersonCard {
  const parts = [person.wants, person.fears].filter((saying): saying is NonNullable<typeof person.wants> => saying !== null);
  return {
    blockId: person.blockId,
    initials: initialsOf(person.name),
    name: person.name,
    role: person.role ? lowered(person.role) : null,
    tone: toneIndex(person.thread),
    line: parts.map((saying) => `${saying.label} ${lowered(saying.text)}`).join(' '),
    wants: person.wants,
    fears: person.fears,
  };
}

function decisionCard(decision: ZeedDecisionView, index: number, year: number): DecisionCard {
  const state = decision.state;
  const foot = state.kind === 'keptForEnd' ? es.docViews.keptNote.replace(/^·\s*/, '') : state.kind === 'decided' && state.on ? viewDay(state.on, year) : null;
  return {
    key: `${decision.blockId}-${index}`,
    blockId: decision.blockId,
    title: decision.title || es.docViews.keptForEnd,
    text: plain(decision.body),
    kind: state.kind,
    foot,
  };
}

export function zeedModel(zeed: ZeedView, savedAt: number, now: number): ZeedModel {
  const year = calendarOf(now).year;
  const links = zeed.links;
  return {
    eyebrow: zeed.label,
    title: zeed.title,
    premise: zeed.premise,
    question: zeed.question?.text ?? null,
    answered: zeed.question?.answered ?? null,
    peopleHeading: zeed.peopleHeading ?? es.zeedView.people,
    people: zeed.people.map(personCard),
    swap: zeed.swap?.text ?? null,
    decisionsCount: decisionCount(zeed.decisions),
    decisions: zeed.decisions.map((decision, index) => decisionCard(decision, index, year)),
    links: {
      outline: links.outline,
      tone: links.tone,
      people: links.people > 0 ? fill(es.zeedView.people_count, { n: String(links.people), label: links.peopleLabel ?? '' }).trim() : null,
      watches: links.watchesDecisions,
    },
    updated: updated(es.zeedView.updated, savedAt, now),
    notes: zeed.notes,
  };
}

// ── Tono ─────────────────────────────────────────────────────────────────────────────────────────────────────────────────

export interface DialModel {
  readonly name: string;
  readonly low: string;
  readonly high: string;
  readonly blockId: string | null;
  readonly value: number | null;
  readonly percent: number;
  readonly text: string;
}

export interface HeadModel {
  readonly blockId: string;
  readonly name: string;
  readonly initials: string;
  readonly tone: number;
  readonly lines: readonly string[];
  readonly example: string | null;
}

export interface RuleModel {
  readonly text: string;
  readonly found: string | null;
}

export interface ToneModel {
  readonly title: string;
  readonly layers: readonly { key: 'work' | 'voice' | 'craft'; title: string; line: string }[];
  readonly dials: readonly DialModel[];
  readonly scale: number;
  readonly heads: readonly HeadModel[];
  readonly yes: readonly RuleModel[] | null;
  readonly never: readonly RuleModel[] | null;
  readonly updated: string;
  readonly notes: readonly Block[];
}

export function toneModel(tone: ToneView, work: string, author: string, savedAt: number, now: number): ToneModel {
  const copy = es.toneView;
  return {
    title: work ? `${copy.title} ${work}` : copy.title,
    layers: [
      { key: 'work', title: copy.thisWork, line: copy.thisWorkLine },
      { key: 'voice', title: copy.voice, line: fill(copy.voiceLine, { name: firstName(author) }) },
      { key: 'craft', title: copy.craft, line: copy.craftLine },
    ],
    dials: tone.dials.map((dial) => ({
      name: dial.name,
      low: dial.low,
      high: dial.high,
      blockId: dial.blockId,
      value: dial.value,
      percent: dial.value === null ? 0 : dialPercent(dial.value, tone.scale),
      text: plain(dial.text),
    })),
    scale: tone.scale,
    heads: tone.heads.map(headModel),
    yes: tone.yes ? tone.yes.items.map((item) => ({ text: item.text, found: null })) : null,
    never: tone.never ? tone.never.items.map((item) => ({ text: item.text, found: item.count === null ? null : foundLine(item.count) })) : null,
    updated: updated(copy.updated, savedAt, now),
    notes: tone.notes,
  };
}

function headModel(head: ToneHeadView): HeadModel {
  return {
    blockId: head.blockId,
    name: head.name,
    initials: initialsOf(head.name),
    tone: toneIndex(head.thread),
    lines: head.lines,
    example: head.example ? quotedExample(head.example) : null,
  };
}

/** The value a touch at `x` over a track `width` points wide gives a dial: the nearest whole step of its scale. */
export function dialValueAt(x: number, width: number, scale: number): number {
  if (width <= 0) return 0;
  return Math.round(Math.min(Math.max(x / width, 0), 1) * scale);
}

// ── Guía de práctica ─────────────────────────────────────────────────────────────────────────────────────────────────────

export interface PracticeModel {
  readonly blockId: string;
  readonly eyebrow: string;
  /** «desde 5 oct». */
  readonly since: string;
  readonly title: string;
  readonly text: string;
  readonly not: string | null;
  readonly so: string | null;
  readonly trace: readonly boolean[] | null;
  readonly worked: string | null;
  readonly workedShort: string | null;
}

export interface GuideModel {
  readonly space: string;
  readonly main: PracticeModel | null;
  readonly also: readonly PracticeModel[];
  readonly quote: { text: string; who: string } | null;
  readonly checklist: { blockId: string; items: readonly { text: string; note: string | null; checked: boolean | null }[] } | null;
  readonly settled: readonly { blockId: string; title: string; line: string; range: string }[];
  readonly current: PracticeModel | null;
  readonly updated: string;
  readonly notes: readonly Block[];
}

function practiceModel(item: GuideItemView, first: boolean, year: number): PracticeModel {
  return {
    blockId: item.blockId,
    eyebrow: practisedSince(item, first, year),
    since: item.since ? fill(es.guideView.since, { day: viewDay(item.since, year) }) : '',
    title: item.title,
    text: item.text,
    not: item.not,
    so: item.so,
    trace: item.trace,
    worked: workedLine(item.trace),
    workedShort: workedLine(item.trace, true),
  };
}

export function guideModel(guide: GuideView, author: string, savedAt: number, now: number): GuideModel {
  const year = calendarOf(now).year;
  const [first, ...rest] = guide.now;
  const quote = guide.quote;
  return {
    space: fill(es.guideView.space, { space: author }),
    main: first ? practiceModel(first, true, year) : null,
    also: rest.map((item) => practiceModel(item, false, year)),
    quote: quote ? { text: quote.quote, who: [quote.who, quote.day ? viewDay(quote.day, year) : null].filter(Boolean).join(' · ') } : null,
    checklist: guide.checklist,
    settled: guide.settled.map((item) => ({ blockId: item.blockId, title: item.title, line: settledLine(item), range: settledRange(item) })),
    current: first ? practiceModel(first, true, year) : null,
    updated: updated(es.zeedView.updated, savedAt, now),
    notes: guide.notes,
  };
}

// ── Escaleta ─────────────────────────────────────────────────────────────────────────────────────────────────────────────

export interface StopModel {
  readonly index: number;
  readonly id: string;
  readonly number: string;
  readonly name: string;
  readonly day: string;
  readonly shape: Shape;
  /** The moss line from the stop before runs to this one. */
  readonly reached: boolean;
  readonly here: boolean;
  readonly caps: readonly { text: string; tone: number }[];
  readonly eve: string | null;
  /** One dot for each of the lines drawn: filled when the station has a mark on it. */
  readonly threads: readonly boolean[];
  readonly squares: readonly Shape[];
  readonly units: readonly UnitRow[];
}

export interface UnitRow {
  readonly id: string;
  readonly code: string;
  readonly narrator: string | null;
  readonly tone: number;
  readonly shape: Shape;
  readonly current: boolean;
  readonly line: string;
  readonly foot: string;
  readonly eve: boolean;
}

export interface OutlineModel {
  readonly name: string;
  /** What the kit calls the eve of a station: «Víspera». */
  readonly eveLabel: string;
  readonly stats: readonly { n: string; label: string }[];
  readonly doneLine: string;
  /** «17/41» and «partes publicadas»: the third figure of the iPhone's head. */
  readonly publishedStat: { n: string; label: string };
  readonly range: string;
  readonly premise: OutlineView['premise'];
  readonly title: string;
  readonly stops: readonly StopModel[];
  readonly lines: readonly { root: string; name: string; kind: string; tone: number; marks: readonly ({ strength: number; key: string | null } | null)[] }[];
  readonly hereIndex: number | null;
  readonly legend: { published: string; underway: string; toWrite: string };
  readonly rules: { title: string; count: string } | null;
}

const unitRow = (unit: OutlineUnit, view: OutlineView): UnitRow => ({
  id: unit.id,
  code: unit.code,
  narrator: unit.narrator,
  tone: toneIndex(unit.tone),
  shape: shapeOf(unit.state),
  current: unit.current,
  line: plain(unit.line),
  foot: unitFoot(unit, view),
  eve: unit.eve,
});

function stopModel(station: OutlineStation, index: number, view: OutlineView, visible: readonly number[], lastReached: number): StopModel {
  const caps = station.groups.map((group) => ({
    text: `${group.number ?? ''} · ${(group.narrator ?? '').slice(0, 1).toLocaleUpperCase('es')}`.trim(),
    tone: toneIndex(group.tone),
  }));
  return {
    index,
    id: station.id,
    number: station.number ?? String(index + 1),
    name: station.name,
    day: stopDay(station.from),
    shape: shapeOf(station.state),
    reached: index > 0 && index <= lastReached,
    here: view.here === index,
    caps,
    eve: station.hasEve ? (station.eveNarrator ?? es.outlineViews.undecided) : null,
    threads: visible.map((line) => station.marks.some((mark) => mark.line === line)),
    squares: station.units.map((unit) => shapeOf(unit.state)),
    units: station.units.map((unit) => unitRow(unit, view)),
  };
}

/** The outline as the phone draws it; `chosen` is the lines she chose to draw (null: the outline's own). */
export function outlineModel(view: OutlineView, chosen: readonly string[] | null = null): OutlineModel {
  const visible = visibleLines(view.lines, chosen);
  const last = reached(view);
  const stats = [
    { n: String(view.stations.length), label: view.stationType.plural },
    ...(view.groupType ? [{ n: String(view.groups), label: view.groupType.plural }] : []),
    { n: String(view.units), label: view.unitType.plural },
  ];
  return {
    name: view.name,
    eveLabel: view.eveType?.label ?? '',
    stats,
    doneLine: unitsDone(view),
    publishedStat: { n: `${view.published}/${view.units}`, label: `${view.unitType.plural} ${agreeing(view.states[0] ?? '', view.unitType.gender, true)}` },
    range: storyRange(view.from, view.to),
    premise: view.premise,
    title: view.title,
    stops: view.stations.map((station, index) => stopModel(station, index, view, visible, last)),
    lines: visible.map((at) => {
      const line = view.lines[at];
      return {
        root: line?.root ?? '',
        name: line?.name ?? '',
        kind: line?.kind ?? '',
        tone: toneIndex(line?.tone),
        marks: view.stations.map((station) => {
          const mark = station.marks.find((found) => found.line === at);
          return mark ? { strength: mark.strength, key: mark.key } : null;
        }),
      };
    }),
    hereIndex: view.here,
    legend: { published: view.states[0] ?? '', underway: view.states[1] ?? '', toWrite: view.states[2] ?? '' },
    rules: view.rules ? { title: view.rules.title, count: fill(es.outlineViews.rules, { title: view.rules.title, n: String(view.rules.rules.length), rules: view.rules.rules.length === 1 ? es.outlineViews.ruleWords.one : es.outlineViews.ruleWords.many }) } : null,
  };
}

/** «Episodio 4 · La carta perdida» with its days and what it holds: the head of the open station. */
export function stationHead(station: OutlineStation, view: OutlineView): { heading: string; meta: string } {
  const days = station.from ? fill(es.outlineViews.fromTo, { from: stopDay(station.from), to: stopDay(station.to ?? station.from) }) : '';
  return { heading: station.heading, meta: [days, composition(station, view)].filter(Boolean).join(' · ') };
}

export function boardColumn(station: OutlineStation, view: OutlineView): string {
  return columnMeta(station, view);
}

// ── Dónde estamos ────────────────────────────────────────────────────────────────────────────────────────────────────────

export interface WhereModel {
  readonly lastClose: string;
  /** «Martes 15 de diciembre» on a tablet, «Martes 15» on a phone. */
  readonly heading: string;
  readonly headingShort: string;
  readonly today: {
    readonly branchId: string;
    readonly title: string;
    readonly line: string;
    readonly prepare: string;
    readonly words: string | null;
  } | null;
  readonly season: {
    readonly heading: string;
    readonly meta: string | null;
    readonly stops: readonly { id: string; number: string; shape: Shape; reached: boolean }[];
    readonly published: string;
    readonly outlineId: string | null;
    readonly value: number;
    readonly total: number;
    readonly progressLabel: string;
    readonly week: string | null;
    readonly pace: string | null;
  } | null;
  readonly plan: {
    readonly heading: string;
    readonly buffer: string;
    readonly bufferShort: string;
    readonly legend: { published: string; planned: string };
    readonly days: readonly { key: string; letter: string; day: number; state: string; title: string }[];
  } | null;
  readonly since: { heading: string; lines: readonly FeedLine[] } | null;
  readonly pending: {
    readonly decisions: { title: string; line: string; count: number } | null;
    readonly threads: { title: string; line: string; count: number; rootId: string } | null;
    readonly practice: { title: string; line: string; short: string } | null;
  };
  readonly note: { text: string; when: string } | null;
  readonly notes: readonly Block[];
}

const STOP_SHAPE = { published: 'pub', current: 'bor', ahead: 'no' } as const;

export function whereModel(view: WhereWeAreView, unitKind: Parameters<typeof whereUnit>[0], workTitle: string, placeOf: (place: PendingDecisions['place']) => string): WhereModel {
  const unit: Unit = whereUnit(unitKind);
  const copy = es.whereView;
  const season = view.season;
  const plan = view.plan;
  const decisions = view.pending.decisions;
  const threads = view.pending.threads;
  const practice = view.pending.practice;
  const part = view.todayPart;
  const weekday = es.when.weekdays[view.today.weekday] ?? '';
  const capital = (text: string): string => `${text.charAt(0).toLocaleUpperCase('es')}${text.slice(1)}`;
  return {
    lastClose: lastCloseLine(view.lastClose),
    heading: headingDay(view.today),
    headingShort: `${capital(weekday)} ${view.today.day}`,
    today: part ? { branchId: part.branchId, title: todayHeading(part), line: partLine(part), prepare: prepareLabel(part.level), words: wordsLine(part) } : null,
    season: season
      ? {
          heading: season.whole ?? workTitle,
          meta: seasonMeta(season),
          stops: season.stops.map((stop, at) => ({ id: stop.branchId, number: stop.number, shape: STOP_SHAPE[stop.state], reached: at > 0 && stop.state !== 'ahead' })),
          published: publishedLine(season, unit),
          outlineId: season.outlineId,
          value: season.published,
          total: season.total,
          progressLabel: progressLabel(unit),
          week: view.week ? weekLine(view.week, unit) : null,
          pace: view.forecast ? forecastLine(view.forecast) : null,
        }
      : null,
    plan: plan
      ? {
          heading: planHeading(plan, unit, view.today),
          buffer: bufferLine(plan, unit),
          bufferShort: shortBuffer(plan.buffer, bufferLine(plan, unit)),
          legend: { published: es.badge.published[unit.gender].toLocaleLowerCase('es'), planned: es.calendar.planned[unit.gender].toLocaleLowerCase('es') },
          days: plan.days.map((day) => ({
            key: day.day.date,
            letter: copy.letters[day.day.weekday] ?? '',
            day: day.day.day,
            state: stripState(day),
            title: stripTitle(day),
          })),
        }
      : null,
    since: view.since.items.length ? { heading: sinceHeading(view.since.from, view.today), lines: feedLines(view.since.items) } : null,
    pending: {
      decisions: decisions ? { title: copy.decisions, line: decisionLine(decisions, placeOf(decisions.place), view.today), count: decisions.count } : null,
      threads: threads ? { title: copy.threads, line: threadLine(threads), count: threads.count, rootId: threads.rootId } : null,
      practice: practice ? { title: copy.practice, line: practiceWords(practice, part), short: practiceName(practice) } : null,
    },
    note: view.note ? { text: markdownLine(view.note.text), when: noteWhen(view.note) } : null,
    notes: view.notes,
  };
}

/** What she practises now in one word, as the iPhone's row says it: «Subtexto». */
export function practiceName(practice: string): string {
  const line = markdownLine(practice);
  const name = (line.split(/[.(]/)[0] ?? line).trim();
  return name.split(/\s+/)[0] ?? name;
}

/** The buffer as the phone's heading says it, in lower case: «sin colchón». */
function shortBuffer(buffer: 'ahead' | 'behind' | 'onTime' | string, line: string): string {
  if (buffer === 'onTime') return line.split(':')[0]?.toLocaleLowerCase('es') ?? line;
  return line.toLocaleLowerCase('es');
}

export { agree };
