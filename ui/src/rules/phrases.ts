// Plain TypeScript, no framework: sentences built from the copy catalog and the kit's levels.
import { agree, es, fill } from '../copy/es';
import type { AddOption, BranchNode, BranchStatus, CopyReceipt, Follow, TypeInfo, NodeStatus, WhereWeAre } from '../engine/bindings';
import { calendarOf, clockOf, daysBefore } from './time';

/** The word with its first letter in capitals. */
export function capitalize(text: string): string {
  return text.charAt(0).toLocaleUpperCase('es') + text.slice(1);
}

export function lowerFirst(text: string): string {
  return text.charAt(0).toLocaleLowerCase('es') + text.slice(1);
}

/** «una», «dos»… for a small count; a bigger one is written in digits. */
export function countWord(count: number): string {
  return es.countWords[count] ?? String(count);
}

/** «Tu voz, Preferencias y el chat»: the words one after another, with `last` before the last one. */
export function joinWith(words: readonly string[], last: string): string {
  if (words.length < 2) return words.join('');
  return `${words.slice(0, -1).join(', ')} ${last} ${words[words.length - 1]}`;
}

/** The types that number their branches: the ones the author thinks of as the levels of her work (an eve is not one). */
function counted(types: readonly TypeInfo[]): readonly TypeInfo[] {
  const numbered = types.filter((kind) => kind.numbering !== 'none');
  return numbered.length > 0 ? numbered : types;
}

/** A branch's label inside a sentence: «la parte (IV)», where the label starts with its kit's noun; a name of its own stays as it is. */
export function labelInSentence(label: string, noun: string): string {
  return label.toLocaleLowerCase('es').startsWith(noun.toLocaleLowerCase('es')) ? lowerFirst(label) : label;
}

/** "Episodios y partes": the outermost and the innermost of the types that number, plural, so that it fits one line (PropLateral). */
export function levelsHeading(levels: readonly TypeInfo[]): string {
  const all = counted(levels);
  const ends = all.length > 2 ? [all[0], all[all.length - 1]] : all;
  return capitalize(joinWith(ends.flatMap((level) => (level ? [level.plural] : [])), 'y'));
}

/** The help of the navigator's «?»: the kit's levels, singular. */
export function branchHelp(levels: readonly TypeInfo[]): string {
  return fill(es.navigator.helpTip, { levels: counted(levels).map((level) => level.noun).join(', ') });
}

/** "Un episodio, un capítulo, una parte": what a branch of the work can be, in the words of its kit. */
export function emptyTreeBody(types: readonly TypeInfo[]): string {
  const withArticle = counted(types).map((kind) => `${kind.gender === 'feminine' ? 'una' : 'un'} ${kind.noun}`);
  return fill(es.editor.emptyTreeBody, { levels: withArticle.join(', ') });
}

/** The type whose branches the work publishes: the first that numbers, or else the first there is. */
export function publishedType(types: readonly TypeInfo[]): TypeInfo | undefined {
  const published = types.filter((kind) => kind.publishable);
  return published.find((kind) => kind.numbering !== 'none') ?? published[0];
}

/**
 * The word for a text that is firm without having gone out, «aprobada» as its level says it: what a work that comes out
 * together shows where one in installments says «publicada». Null for a published or unsettled text.
 */
export function approvedWord(node: Pick<BranchNode, 'firm' | 'status' | 'level'> | undefined): string | null {
  return node?.firm && node.status !== 'published' ? agree(es.state.approved, node.level.gender) : null;
}

/** The word beside a firm text, as its level says it: «aprobada» as above, or else «publicada» or «publicado». */
export function firmWord(node: Pick<BranchNode, 'firm' | 'status' | 'level'> | undefined): string {
  return approvedWord(node) ?? agree(es.status.published, node?.level.gender ?? 'feminine');
}

/** "Añadir un episodio, un capítulo o una parte": the types the work has. */
export function addTip(types: readonly TypeInfo[]): string {
  const withArticle = counted(types).map((kind) => `${kind.gender === 'feminine' ? 'una' : 'un'} ${kind.noun}`);
  return fill(es.navigator.addTip, { levels: joinWith(withArticle, 'o') });
}

/** "Nueva parte en el capítulo 5", or "Nueva parte" when it goes at the top of the work. */
export function newBranchLabel(option: AddOption): string {
  const { parent, level } = option;
  const noun = level ? level.noun : es.navigator.untypedNew;
  const fresh = agree(es.newBranch.new, level?.gender ?? 'feminine');
  if (parent === null) return level ? fill(es.newBranch.top, { new: fresh, noun }) : noun;
  if (!level) return fill(es.newBranch.untypedIn, { label: parent.label });
  return fill(es.newBranch.pattern, {
    new: fresh,
    noun,
    article: agree(es.newBranch.article, parent.level.gender),
    parentNoun: parent.level.noun,
    parentNumber: parent.number,
  }).trim();
}

/** The word on a row for its status, or null when the row says nothing. */
export function statusWord(node: BranchNode): string | null {
  const status: NodeStatus | null = node.status;
  if (status === 'draft') return es.status.draft;
  if (status === 'approved') return agree(es.state.approved, node.level.gender);
  if (status === 'scheduled') return agree(es.state.scheduled, node.level.gender);
  if (status === 'published') return agree(es.status.published, node.level.gender);
  if (status === 'empty') return agree(es.status.empty, node.level.gender);
  return null;
}

/** The badge above the prose, from the branch's own status. */
export function badgeWord(status: BranchStatus | null, level: Pick<TypeInfo, 'gender'>): string | null {
  if (status === 'draft') return es.badge.draft;
  if (status === 'approved') return agree(es.state.badgeApproved, level.gender);
  if (status === 'scheduled') return agree(es.state.badgeScheduled, level.gender);
  if (status === 'published') return agree(es.badge.published, level.gender);
  return null;
}

/** A branch as a sentence names it. */
export interface NamedBranch {
  readonly label: string;
  readonly level: Pick<TypeInfo, 'gender' | 'noun'>;
}

/** The title of the question about a branch that changed outside: "La parte (II) cambió fuera de Vivarium". */
export function outsideTitle(label: string): string {
  return fill(es.outside.title, { label });
}

/** What a sentence about publishing needs of a branch: what it is called and the gender of its level's noun. */
export function publishWords(branch: { readonly label: string; readonly level: Pick<TypeInfo, 'gender'> }, template: string): string {
  const { gender } = branch.level;
  const article = agree(es.outside.article, gender);
  return fill(template, {
    Article: article,
    article: lowerFirst(article),
    label: lowerFirst(branch.label),
    published: agree(es.status.published, gender),
  });
}

/** What the notice of a copy says when some blocks stayed out of it: «Texto copiado, sin 1 lista de tareas»; null when none did.
 *  With `header`, the header image of the part is named among what stayed out. */
export function copiedWithout({ left, inFiles }: CopyReceipt, header = false): string | null {
  if (left.length === 0) return null;
  const notice = fill(es.insert.copiedWithout, { blocks: leftWords(left, header) });
  // The header image goes in no file, so the notice does not say the rest does.
  if (!inFiles || header) return notice;
  const one = left.length === 1 && left[0]!.count === 1;
  return fill(one ? es.insert.inFile : es.insert.inFiles, { notice });
}

/** What is said of saved files, with the pictures they could not take. */
export function savedLine(saved: string, picturesLeft: number): string {
  if (picturesLeft === 0) return saved;
  return fill(es.insert.savedWithout, { saved, blocks: leftWords([{ kind: 'image', count: picturesLeft }]) });
}

/** Blocks by their kind and number: «1 lista de tareas y 2 tablas». */
export function leftWords(left: CopyReceipt['left'], header = false): string {
  const words = left.map(({ kind, count }) => `${count} ${es.insert.left[kind][count === 1 ? 0 : 1]}`);
  if (header) words.push(es.cover.leftOut);
  const last = words.at(-1) ?? '';
  return words.length > 1 ? `${words.slice(0, -1).join(', ')}${es.insert.and}${last}` : last;
}

export function copyNotice(branch: NamedBranch, result: CopyReceipt | 'outside' | 'failed', header = false): string {
  const { level, label } = branch;
  const copy = es.cycle;
  if (result === 'failed') return copy.failed;
  if (result === 'outside') {
    return fill(copy.outside, { article: lowerFirst(agree(es.outside.article, level.gender)), noun: level.noun });
  }
  const without = result.recorded ? copiedWithout(result, header) : null;
  if (without) return without;
  if (result.recorded && header) return fill(copy.withoutHeader, { label, copied: agree(copy.copied, level.gender) });
  return fill(result.recorded ? copy.success : copy.unrecorded, {
    label,
    copied: agree(copy.copied, level.gender),
    minutes: String(result.minutes),
  });
}

/** "Otro programa la editó a las 14:52. Las dos versiones se guardan; elige con cuál sigues." */
export function outsideBody(level: Pick<TypeInfo, 'gender'>, modifiedAt: number, kept = false): string {
  const { time, hour } = clockOf(modifiedAt);
  const at = fill(hour === 1 ? es.outside.atOne : es.outside.atMany, { time });
  return fill(kept ? es.outside.bodyKept : es.outside.body, { It: agree(es.outside.edited, level.gender), at });
}

/** The most days back that a day is named by how long ago it was, or by its weekday. */
const NAMED_DAYS = 6;

/** "el 2 de diciembre", with the year when it is not this one. */
export function dateWords(then: number, now: number): string {
  const { year, month, day } = calendarOf(then);
  const values = { day: String(day), month: es.when.months[month] ?? '', year: String(year) };
  return fill(year === calendarOf(now).year ? es.when.date : es.when.dateOfYear, values);
}

/** The day, by calendar day: "hoy", "ayer", "hace 2 días" to "hace 6 días", then the date. */
export function dayWords(then: number, now: number): string {
  const before = daysBefore(then, now);
  if (before === 0) return es.when.today;
  if (before === 1) return es.when.yesterday;
  if (before <= NAMED_DAYS) return fill(es.when.daysAgo, { days: String(before) });
  return dateWords(then, now);
}

/** The day at the end of a row, where few words fit: as `dayWords`, and further back the date said short, "9 dic". */
export function rowDayWords(then: number, now: number): string {
  if (daysBefore(then, now) <= NAMED_DAYS) return dayWords(then, now);
  const { year, month, day } = calendarOf(then);
  const date = `${day} ${es.versions.shortMonths[month] ?? ''}`;
  return year === calendarOf(now).year ? date : `${date} ${year}`;
}

/** The day and the time: "hoy a las 19:40", "ayer a las 22:10", "el jueves a las 23:40" within the last six days, then the date. */
export function dayAndTimeWords(then: number, now: number): string {
  const before = daysBefore(then, now);
  const weekday = es.when.weekdays[calendarOf(then).weekday] ?? '';
  const day = before >= 2 && before <= NAMED_DAYS ? fill(es.when.weekday, { weekday }) : dayWords(then, now);
  const { time, hour } = clockOf(then);
  return fill(hour === 1 ? es.when.atOne : es.when.atMany, { day, time });
}

/** The line of "Dónde estamos" that says how and when it came to be: "· escrito al cerrar el ciclo, hace 4 días". */
export function whereWeAreWhen(whereWeAre: WhereWeAre, now: number): string {
  return fill(whereWeAre.closed ? es.resume.closed : es.resume.edited, { day: dayWords(whereWeAre.at, now) });
}

/** The button that follows the thread: "Seguir en la parte (II)". */
export function followWords(follow: Follow): string {
  return fill(es.resume.follow, { article: agree(es.resume.article, follow.level.gender), label: follow.reference });
}

/** "Lo último que escribiste, hoy a las 19:40". */
export function lastWrittenWords(follow: Follow, now: number): string {
  return fill(es.resume.last, { when: dayAndTimeWords(follow.modifiedAt, now) });
}
