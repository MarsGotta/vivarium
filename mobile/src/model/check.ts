// What «Revisar» shows: above, what Vivarium sees by itself in the saved part (misspellings, dashes and quotes, names, the craft), with
// their fixes; below, the readings the AI makes on the Mac when she asks. And what publishing says first. The rules and the words are
// the desktop's (`ui/src/rules/{norm,correction,review,passage}.ts`, `ui/src/copy`), so that the two read the same.
import { agree, es, fill } from '@ui/copy/es';
import type { Comment, Gender, IndexedCraft, LastReading, Model, NormSlip, PublishInfo, ReviewProgress, ReviewReading, ReviewStage, SameModelReason } from '@engine/bindings';
import { isPlain } from '@ui/rules/correction';
import { countLine, fixLabel, rhythmLine, stepTitle, type Slip, whyLine } from '@ui/rules/norm';
import { passageNow } from '@ui/rules/passage';
import { repeated } from '@ui/rules/metrics';
import { joinWith } from '@ui/rules/phrases';
import { longLine } from '@ui/rules/norm';
import { changedLine, commentGroups, commentsLine, groupOf, lastReadLine, readLine, readingNames } from '@ui/rules/review';

import type { PassagePiece, SpelledWord } from '../../editor-web/protocol';

/** One of the things «Uno a uno» goes through, with the sentence it is in and what names it from one check to the next. */
export type NowStep = { readonly passage: readonly PassagePiece[]; readonly key: string } & (
  | ({ readonly kind: 'spelling' } & SpelledWord)
  | { readonly kind: 'norm'; readonly slip: NormSlip }
);

const nameOf = (kind: string, passage: readonly PassagePiece[]): string => `${kind}:${passageNow(passage)}`;

/** The steps the page told, the misspellings first, without what she left as it is. */
export function nowSteps(
  told: { readonly spelled: readonly (SpelledWord & { passage: PassagePiece[] })[]; readonly slips: readonly { slip: NormSlip; passage: PassagePiece[] }[] },
  left: ReadonlySet<string>,
): NowStep[] {
  return [
    ...told.spelled.map(({ target, correction, passage }) => ({ kind: 'spelling' as const, target, correction, passage, key: nameOf('spelling', passage) })),
    ...told.slips.map(({ slip, passage }) => ({ kind: 'norm' as const, slip, passage, key: nameOf(slip.kind, passage) })),
  ].filter(({ key }) => !left.has(key));
}

/** What one press corrects: every slip of the norm, and the misspellings that are plainly a slip of a common word. */
export const plainSteps = (steps: readonly NowStep[]): NowStep[] => steps.filter((step) => step.kind === 'norm' || isPlain(step.target.word, step.correction));

const slipOf = (step: NowStep): Slip => (step.kind === 'norm' ? step : { kind: 'spelling', word: step.target.word, correction: step.correction });

/** «Rayas y comillas · 2 de 3», and why it is one. */
export function stepWords(steps: readonly NowStep[], at: number): { title: string; why: string } {
  const current = steps[at];
  return { title: stepTitle(steps.map(slipOf), at), why: current ? whyLine(slipOf(current)) : '' };
}

export interface NowModel {
  readonly spelling: string;
  readonly marks: string;
  readonly names: string;
  /** «Nombrado sin explicar», in the text being reviewed. */
  readonly early: string;
  /** Nothing to say of the part: one line instead of three. */
  readonly clear: boolean;
  /** «Arreglar los 4»; null when nothing is plain enough to correct at once. */
  readonly fix: string | null;
  readonly oneByOne: boolean;
}

export function nowModel(input: { steps: readonly NowStep[]; misspelled: number; names: number; warnings: number; early?: number }): NowModel {
  const { steps, misspelled, names, warnings, early = 0 } = input;
  const slips = steps.filter(({ kind }) => kind === 'norm').length;
  const plain = plainSteps(steps).length;
  return {
    early: countLine(early, es.norm.slips),
    spelling: countLine(misspelled, es.norm.misspelled),
    marks: countLine(slips, es.norm.slips),
    names: countLine(names, es.norm.slips),
    clear: misspelled + slips + names + warnings + early === 0,
    fix: plain ? fixLabel(plain) : null,
    oneByOne: steps.length > 0,
  };
}

/** «Ritmo variado», and under it «Diálogo 42 % · lo que más repites: «despacio» ×3»; in a work that writes no dialogue,
 * the sentences that are hard to follow stand in its place. */
export function craftLines(craft: IndexedCraft, talks = true): { title: string; detail: string } {
  const words = repeated(craft.crutch, craft.repeats).map(({ word, count }) => fill(es.metrics.repetition, { word, count: String(count) }));
  const speech = talks ? fill(es.norm.dialogueLine, { n: String(craft.dialogue) }) : longLine(craft.rhythm.flat());
  const detail = [speech, ...(words.length ? [fill(es.norm.repeatsLine, { words: words.join(', ') })] : [])].filter(Boolean).join(es.titleBar.crumbSeparator);
  return { title: rhythmLine(craft.rhythm.flat()), detail: detail.replace(/^./, (letter) => letter.toUpperCase()) };
}

// ---------------------------------------------------------------------------------------------------------------------
// «Que la lea la IA»
// ---------------------------------------------------------------------------------------------------------------------

/** What the Mac says of the readings of a part (`AiReply::Reading`). */
export interface ReadingNews {
  readonly running: boolean;
  readonly asked: readonly string[];
  readonly progress: readonly ReviewProgress[];
  readonly last: LastReading | null;
  readonly writers: readonly Model[];
}

const ACTIVE: ReadonlySet<ReviewStage> = new Set(['readingBranch', 'readingContext', 'reviewing']);
const DISCONNECTED: ReadonlySet<ReviewStage> = new Set(['missing', 'outdated', 'signedOut']);

export interface ReadingRow {
  readonly id: string;
  readonly label: string;
  readonly state: 'done' | 'reading' | 'next';
  /** Who reads it: «Codex». Empty until the Mac says. */
  readonly reader: string;
  /** «1 comentario», «leyendo…», «después». */
  readonly says: string;
  readonly comments: number;
}

const found = (report: ReviewProgress | undefined): number => report?.commentsByLens.reduce((total, count) => total + count, 0) ?? 0;

/** The lines of the readings asked for: the ones done, the one under way and the ones to come. */
export function readingRows(news: ReadingNews, offered: readonly ReviewReading[]): ReadingRow[] {
  const reports = news.asked.map((id) => news.progress.find((report) => report.reading === id));
  const at = reports.findIndex((report) => report?.stage !== 'done');
  return news.asked.map((id, index) => {
    const report = reports[index];
    const done = report?.stage === 'done';
    const reading = index === at && news.running;
    const state = done ? 'done' : reading ? 'reading' : 'next';
    return {
      id,
      label: offered.find((one) => one.id === id)?.label ?? id,
      state,
      reader: report?.provider ? es.settings.modelNames[report.provider] : '',
      says: state === 'done' ? commentsLine(found(report)) : state === 'reading' ? es.review.under : es.review.next,
      comments: found(report),
    };
  });
}

export interface StoppedModel {
  readonly title: string;
  readonly body: string;
  /** Where to carry on from, among those asked for. */
  readonly from: number;
  /** Claude's limit stopped it: Codex can carry on. */
  readonly codex: boolean;
}

/** Why the readings stopped before their end; null when they did not. */
export function stoppedModel(news: ReadingNews, offered: readonly ReviewReading[]): StoppedModel | null {
  if (news.running) return null;
  const report = news.progress.find(({ stage }) => stage !== 'done' && stage !== 'cancelled' && !ACTIVE.has(stage));
  if (!report) return null;
  const reading = offered.find((one) => one.id === report.reading)?.label;
  const provider = report.provider ?? 'claude';
  const kept = news.progress.reduce((total, one) => total + found(one), 0);
  const why = whyStopped(report.stage, es.settings.modelNames[provider]);
  const comments = kept === 0 ? '' : kept === 1 ? es.review.keptOne : fill(es.review.keptMany, { count: String(kept) });
  return {
    title: reading ? fill(es.review.stoppedIn, { reading }) : es.review.stopped,
    body: [why, comments].filter(Boolean).join(' '),
    from: Math.max(0, news.asked.indexOf(report.reading ?? '')),
    codex: report.stage === 'usageLimit' && provider === 'claude',
  };
}

function whyStopped(stage: ReviewStage, agent: string): string {
  if (stage === 'usageLimit') return fill(es.review.usageLimit, { model: agent });
  if (stage === 'mcpUnavailable') return fill(es.review.mcpUnavailable, { agent });
  if (stage === 'integrityError') return es.review.integrityError;
  if (DISCONNECTED.has(stage)) return fill(es.review[stage as 'missing' | 'outdated' | 'signedOut'], { agent });
  return es.review.failed;
}

/** «Esta vez redacta y revisa el mismo modelo», when who reads also writes; null when it is another. */
export function sameModelNote(news: ReadingNews, offered: readonly ReviewReading[]): { title: string; body: string } | null {
  for (const report of news.progress) {
    const reading = offered.find((one) => one.id === report.reading);
    if (!reading || report.provider !== 'claude' || !news.writers.includes('claude') || !ACTIVE.has(report.stage)) continue;
    // Claude chosen for the reading is worth saying only for the one against the work's facts.
    const reason: SameModelReason | null = report.sameModelReason ?? (reading.labels.includes('continuidad') ? 'chosen' : null);
    if (reason) return { title: es.review.sameModel, body: fill(es.review.sameModelBody[reason], { reading: reading.label }) };
  }
  return null;
}

/** What the last reading of the whole part was, while what is marked has been read and nothing changed since. */
export function upToDate(last: LastReading | null, chosen: readonly string[], offered: readonly ReviewReading[], gender: Gender, now: number) {
  const read = new Set(last?.readings.map(({ id }) => id));
  if (!last || last.changed !== 0 || chosen.length === 0 || !chosen.every((id) => read.has(id))) return null;
  const comments = last.readings.reduce((total, one) => total + one.comments, 0);
  return { names: readingNames(last, offered), when: readLine(last, gender, now), comments: commentsLine(comments) };
}

/** «Leer la parte», or «Leer la selección». */
export function readLabel(noun: string, gender: Gender, selected: boolean): string {
  return selected ? es.review.readSelection : fill(es.review.read, { article: agree(es.review.article, gender), noun: noun.toLowerCase() });
}

/** The lines under the panel: when it was last read and what changed, or that nobody has, and that nothing blocks. */
export function footLine(last: LastReading | null, quiet: boolean, published: boolean, now: number, together = false): string {
  const said = quiet ? [] : [last ? lastReadLine(last, now) : es.review.unread];
  const blocks = together ? es.review.nothingBlocksTogether : es.review.nothingBlocks;
  return [es.review.arrives + '.', ...said, ...(published ? [] : [blocks])].join(' ');
}

// ---------------------------------------------------------------------------------------------------------------------
// Publicar
// ---------------------------------------------------------------------------------------------------------------------

export interface PublishModel {
  readonly title: string;
  /** «6 min de lectura», said on the button that copies. */
  readonly reading: string;
  /** «Queda abierto: 1 falta y 1 comentario de historia»; null when nothing is. */
  readonly open: string | null;
  readonly since: string;
  readonly facts: string | null;
}

const MOST_FACTS = 3;

export interface PublishInput {
  readonly info: PublishInfo;
  readonly label: string;
  readonly gender: Gender;
  readonly misspelled: number;
  readonly slips: number;
  /** The open comments, by the label of the group each falls in; `own` are hers. */
  readonly comments: readonly { readonly label: string; readonly own: boolean; readonly count: number }[];
  readonly last: LastReading | null;
}

export function publishModel({ info, label, gender, misspelled, slips, comments, last }: PublishInput): PublishModel {
  const article = agree(es.outside.article, gender);
  const values = { article: article.toLowerCase(), label: label.toLowerCase(), published: agree(es.status.published, gender) };
  const words = [
    ...(misspelled ? [countLine(misspelled, es.norm.misspelled)] : []),
    ...(slips ? [countLine(slips, es.norm.slips)] : []),
    ...comments.map((group) => {
      const says = group.own ? es.publish.openOwn : es.publish.openComments;
      return fill(group.count === 1 ? says.one : says.many, { n: String(group.count), label: group.label.toLowerCase() });
    }),
  ];
  const shown = info.facts.slice(0, MOST_FACTS);
  const list = [...shown, ...(info.facts.length > shown.length ? [fill(es.publish.moreFacts, { count: String(info.facts.length - shown.length) })] : [])].join('; ');
  return {
    title: fill(es.publish.title, values),
    reading: info.readingMinutes === 1 ? es.publish.oneMinute : fill(es.publish.reading, { minutes: String(info.readingMinutes) }),
    open: words.length ? fill(es.publish.open, { list: joinWith(words, es.review.and) }) : null,
    since: [changedLine(last), es.publish.notBlocking].filter(Boolean).join(' '),
    facts: info.facts.length === 0 ? null : fill(info.facts.length === 1 ? es.publish.oneFact : es.publish.facts, { count: String(info.facts.length), list }),
  };
}

/** The open comments of the part counted by the group each falls in, as the desktop counts them. */
export function openByGroup(comments: readonly Comment[], readings: readonly ReviewReading[]): PublishInput['comments'] {
  const groups = commentGroups(readings);
  const open = comments.filter(({ status }) => status === 'open');
  return groups.flatMap((group) => {
    const count = open.filter((comment) => groupOf(comment, groups) === group).length;
    return count ? [{ label: group.label, own: group.own, count }] : [];
  });
}
