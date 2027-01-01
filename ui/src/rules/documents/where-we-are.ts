// Plain TypeScript, no framework: what «Dónde estamos» says, from what the engine computed on the author's own clock.
// Every day arrives as a day of her calendar (with its weekday and how long ago it was); here it is only named in
// Spanish. Nothing is computed from the webview's clock.
import { agree, es, fill } from '../../copy/es';
import type {
  CloseNote, DeliveryPlan, Forecast, Gender, Opening, PendingDecisions, PendingThreads, Season, SinceItem, StripDay, TodayPart, TypeInfo, WhereDay, ViewMoment, Week,
} from '../../engine/bindings';
import { shortWeekday } from '../dates';
import { markdownLine } from '../markdown';
import { firstSentences, planBlocks } from './preparation';

const copy = es.whereView;

/** What the work publishes, in the words of its kit: «parte», «partes». */
export interface Unit {
  readonly noun: string;
  readonly plural: string;
  readonly gender: Gender;
}

/** The words used when the work's kit publishes nothing. */
export const FALLBACK_UNIT: Unit = { noun: 'rama', plural: 'ramas', gender: 'feminine' };

const month = (day: WhereDay): string => es.when.months[day.month - 1] ?? '';
const shortMonth = (day: WhereDay): string => es.versions.shortMonths[day.month - 1] ?? '';
const capital = (text: string): string => text.charAt(0).toLocaleUpperCase('es') + text.slice(1);

/** «1.240»: a count of words with its thousands marked, as the board writes it. */
export function thousands(count: number): string {
  return String(count).replace(/\B(?=(\d{3})+(?!\d))/g, '.');
}

/** «1 parte», «8 partes». */
export function counted(count: number, unit: Unit): string {
  return `${count} ${count === 1 ? unit.noun : unit.plural}`;
}

/** «Martes 15 de diciembre». */
export function headingDay(day: WhereDay): string {
  return fill(copy.heading, { weekday: capital(es.when.weekdays[day.weekday] ?? ''), day: String(day.day), month: month(day) });
}

/** «a las 23:40», «a la 1:05». */
function atTime(moment: ViewMoment): string {
  return fill(moment.hour === 1 ? copy.atOne : copy.atMany, { time: moment.time });
}

/** «Se actualiza al cerrar cada sesión · la última, lun 14 dic a las 23:40»; only the first half without a close. */
export function lastCloseLine(close: ViewMoment | null): string {
  if (!close) return copy.updates;
  return fill(copy.lastClose, { updates: copy.updates, day: shortWeekday(close.day.date), at: atTime(close) });
}

/** «hoy», «ayer», «el jueves» within the week, then «el 2 de diciembre». */
export function dayWords(day: WhereDay): string {
  if (day.daysAgo === 0) return es.when.today;
  if (day.daysAgo === 1) return es.when.yesterday;
  if (day.daysAgo > 1 && day.daysAgo < 7) return fill(es.when.weekday, { weekday: es.when.weekdays[day.weekday] ?? '' });
  return fill(es.when.date, { day: String(day.day), month: month(day) });
}

/** «8 (III) · Nora», and the name alone when it already says who tells it («Víspera · Marta», told by Marta Sanz). */
export function todayHeading(part: TodayPart): string {
  const { name, pointOfView } = part;
  return pointOfView && !saysWho(name, pointOfView) ? `${name}${es.titleBar.crumbSeparator}${pointOfView}` : name;
}

/** Whether a name has a word of whoever tells it: a whole one, and never a short one such as an article, unless it is all the name they have. */
function saysWho(name: string, who: string): boolean {
  const words = (text: string) => text.toLocaleLowerCase('es').split(/[^\p{L}\p{N}]+/u).filter(Boolean);
  const said = new Set(words(name));
  const own = words(who);
  return own.every((word) => said.has(word)) || own.some((word) => word.length > 3 && said.has(word));
}

/** The sentence of the plan that names the part, when the plan has one: never the plan's opening, which is about the whole. */
export function planSentence(plan: string | null, names: readonly string[]): string {
  const blocks = planBlocks(plan ?? '');
  const own = names.map((name) => blocks.find((block) => block.lead?.includes(name))).find(Boolean);
  return own ? firstSentences(markdownLine(own.text || own.lead || ''), 1) : '';
}

/** The part's line: what its plan asks of it, and when the author last wrote in it. */
export function partLine(part: TodayPart): string {
  const left = part.leftAt ? `${fill(es.resume.last, { when: `${dayWords(part.leftAt.day)} ${atTime(part.leftAt)}` })}.` : '';
  return [planSentence(part.plan, part.planNames), left].filter(Boolean).join(' ');
}

/** «Preparar la parte». */
export function prepareLabel(level: TypeInfo): string {
  return fill(copy.prepare, { article: agree(copy.article, level.gender), noun: level.noun });
}

/** «1.240 de unas 2.500 palabras», or nothing when no part is published to learn the length from. */
export function wordsLine(part: TodayPart): string | null {
  return part.usualWords === null ? null : fill(copy.words, { written: thousands(part.words), usual: thousands(part.usualWords) });
}

/** «episodio 4 de 9». */
export function seasonMeta(season: Season): string | null {
  if (!season.level || season.current === null) return null;
  return fill(copy.seasonCurrent, { noun: season.level.noun, current: String(season.current), count: String(season.stops.length) });
}

/** «17 de 41 partes publicadas». */
export function publishedLine(season: Season, unit: Unit, together = false): string {
  const adjective = together ? copy.approvedAdjective : copy.publishedAdjective;
  return fill(copy.published, { published: String(season.published), total: String(season.total), adjective: fill(agree(adjective, unit.gender), { plural: unit.plural }) });
}

/** «Partes publicadas», the progress bar's name. */
export function progressLabel(unit: Unit, together = false): string {
  const adjective = together ? copy.approvedAdjective : copy.publishedAdjective;
  return capital(fill(agree(adjective, unit.gender), { plural: unit.plural }));
}

/** «3 temas aprobados», of this month. */
export function monthLine(week: Week, unit: Unit): string {
  const one = week.parts === 1;
  const adjective = agree(copy.approved, unit.gender);
  return fill(copy.monthValue, { parts: counted(week.parts, unit), adjective: one ? adjective : `${adjective}s` });
}

/** «8 partes en 5 días». */
export function weekLine(week: Week, unit: Unit): string {
  const days = week.days === 1 ? copy.days.one : fill(copy.days.many, { count: String(week.days) });
  return fill(copy.weekValue, { parts: counted(week.parts, unit), days });
}

/** «Pleamar sale el 6 de enero». */
export function forecastLine(forecast: Forecast): string {
  return fill(copy.paceValue, { name: forecast.name, day: String(forecast.day.day), month: month(forecast.day) });
}

/** «el 26», or «el 3 de enero» when it is not this month. */
function untilWords(until: WhereDay, today: WhereDay): string {
  return until.month === today.month ? fill(copy.until, { day: String(until.day) }) : fill(copy.untilMonth, { day: String(until.day), month: month(until) });
}

/** «Una parte al día hasta el 26», or how many parts are planned until when. */
export function planHeading(plan: DeliveryPlan, unit: Unit, today: WhereDay): string {
  if (!plan.until) return copy.nothingAhead;
  const until = untilWords(plan.until, today);
  if (plan.perDay === 1) return fill(agree(copy.perDayOne, unit.gender), { noun: unit.noun, until });
  if (plan.perDay !== null) return fill(copy.perDayMany, { count: String(plan.perDay), plural: unit.plural, until });
  if (plan.parts === 1) return fill(agree(copy.plannedOne, unit.gender), { noun: unit.noun, until });
  return fill(copy.plannedMany, { parts: counted(plan.parts, unit), until });
}

/** «Sin colchón: vas al día», or how many parts ahead or behind, calmly. */
export function bufferLine(plan: DeliveryPlan, unit: Unit): string {
  if (plan.buffer === 'ahead') return fill(copy.ahead, { parts: counted(plan.bufferParts, unit) });
  if (plan.buffer === 'behind') return fill(copy.behind, { parts: counted(plan.bufferParts, unit) });
  return copy.onTime;
}

/** «Del 9 al 27 de diciembre». */
export function stripLabel(plan: DeliveryPlan): string {
  const first = plan.days[0];
  const last = plan.days[plan.days.length - 1];
  if (!first || !last) return '';
  const values = { from: String(first.day.day), fromMonth: month(first.day), until: String(last.day.day), month: month(last.day) };
  return fill(first.day.month === last.day.month ? copy.stripLabel : copy.stripLabelMonths, values);
}

/** «15 dic · 8 (III)», «14 dic · Sin publicar». */
export function stripTitle(day: StripDay): string {
  const names = day.state === 'missed' || day.parts.length === 0 ? copy.missed : day.parts.map((part) => part.name).join(es.titleBar.crumbSeparator);
  return fill(copy.dayTitle, { day: String(day.day.day), month: shortMonth(day.day), names });
}

/** The state a day of the strip is drawn with, in the board's own words. */
export function stripState(day: StripDay): string {
  return { published: 'pub', today: 'hoy', planned: 'plan', missed: 'skip', quiet: 'quiet' }[day.state];
}

/** «Desde el miércoles 9», with the month when the week started in another one. */
export function sinceHeading(from: WhereDay, today: WhereDay, together = false): string {
  const values = { weekday: es.when.weekdays[from.weekday] ?? '', day: String(from.day), month: month(from) };
  if (together) return fill(copy.sinceFirst, values);
  return fill(from.month === today.month ? copy.since : copy.sinceMonth, values);
}

/** One line of the week as the board draws it: its date, its mark, what it was and a quiet word after it. */
export interface FeedLine {
  readonly date: string;
  readonly mark: 'published' | 'decided' | 'closed';
  readonly title: string;
  readonly meta: string;
  /** What each one decided, when several decisions of the day share the title. */
  readonly each: readonly string[];
}

/** «8 (I) y 8 (II)». */
export const listed = (names: readonly string[]): string =>
  names.length < 2 ? names.join('') : `${names.slice(0, -1).join(', ')}${copy.and}${names[names.length - 1] ?? ''}`;

/** «el episodio 4»: a branch with a plan by its type and number, or by its title. */
function openingName(opening: Opening): string {
  return opening.number ? `${opening.level.noun} ${opening.number}` : opening.title ?? opening.level.noun;
}

function earlyWords(early: number | null): string {
  if (!early) return '';
  const days = Math.abs(early);
  if (early > 0) return days === 1 ? copy.earlyOne : fill(copy.earlyMany, { days: String(days) });
  return days === 1 ? copy.lateOne : fill(copy.lateMany, { days: String(days) });
}

/** What follows a day's parts: the branch they open, or how they kept to the plan, or who tells them and «el mismo día». */
function publishedMeta(item: Extract<SinceItem, { kind: 'published' }>): string {
  if (item.opens) return fill(copy.opens, { article: agree(copy.article, item.opens.level.gender), name: openingName(item.opens) });
  const early = earlyWords(item.early);
  if (early) return early;
  return [item.pointOfView, item.names.length > 1 ? copy.sameDay : null].filter(Boolean).join(', ');
}

/** «decidida por la noche», or «decididas…» over several. */
function decidedMeta(item: Extract<SinceItem, { kind: 'decided' }>): string {
  const several = item.each.length > 1;
  if (item.by) return fill(several ? copy.decidedManyBy : copy.decidedBy, { by: item.by });
  return several ? copy.decidedMany : copy.decided;
}

/** The week's lines, newest first, in words. */
export function feedLines(items: readonly SinceItem[], unit: Unit = FALLBACK_UNIT, together = false): FeedLine[] {
  return items.map((item): FeedLine => {
    const date = `${item.day.day} ${shortMonth(item.day)}`;
    if (item.kind === 'decided') return { date, mark: 'decided', title: item.title, meta: decidedMeta(item), each: item.each.map(markdownLine) };
    if (item.kind === 'completed') {
      const name = item.branch.number ? `${item.branch.level.label} ${item.branch.number}` : item.branch.title ?? item.branch.level.label;
      return { date, mark: 'closed', title: fill(copy.completed, { name, closed: agree(copy.closed, item.branch.level.gender) }), meta: fill(copy.closedWith, { last: item.last }), each: [] };
    }
    const meta = together ? agree(copy.approved, unit.gender) : publishedMeta(item);
    return { date, mark: 'published', title: listed(item.names), meta, each: [] };
  });
}

/** «Una frase de 8 (I) contradice lo que decidiste el 13.» */
export function decisionLine(pending: PendingDecisions, place: string, today: WhereDay): string {
  const day = pending.decided;
  const when = !day ? '' : day.month === today.month ? fill(copy.decidedOn, { day: String(day.day) }) : fill(copy.decidedOnMonth, { day: String(day.day), month: month(day) });
  const count = pending.place.hits.length;
  return count === 1 ? fill(copy.decisionOne, { place, when }) : fill(copy.decisionMany, { count: String(count), place, when });
}

/** «Se abrió en 6 (II): La carta.» */
export function threadLine(threads: PendingThreads): string {
  return threads.plantedIn ? fill(copy.threadPlanted, { part: threads.plantedIn, name: threads.name }) : fill(copy.threadOpen, { name: threads.name });
}

/** «Subtexto en el diálogo. Te lo recuerdo al preparar 8 (III).» */
export function practiceWords(practice: string, part: TodayPart | null): string {
  const line = markdownLine(practice);
  return part ? fill(copy.practiceReminder, { practice: line, part: part.name }) : line;
}

/** «· tu nota al cerrar ayer». */
export function noteWhen(note: CloseNote): string {
  const day = note.day;
  const when = dayWords(day);
  return fill(copy.note, { when });
}

/** What the work publishes, in its kit's words. */
export function unitOf(kind: TypeInfo | undefined): Unit {
  return kind ? { noun: kind.noun, plural: kind.plural, gender: kind.gender } : FALLBACK_UNIT;
}
