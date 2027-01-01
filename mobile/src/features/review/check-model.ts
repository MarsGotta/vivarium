// What «Revisar» shows: above, what Vivarium sees by itself in the saved part (misspellings, dashes and quotes, names, the craft), with
// their fixes; below, the readings the AI makes on the Mac when she asks. And what publishing says first. The rules and the words are
// the desktop's (`ui/src/rules/{language/norm,language/correction,review/review,writing/passage}.ts`, `ui/src/copy`), so that the two read the same.
import { agree, es, fill } from '@ui/copy/es';
import type { Gender, IndexedCraft, LastReading, NormSlip, PublishInfo, ReviewReading } from '@engine/bindings';
import { isPlain } from '@ui/rules/language/correction';
import { countLine, fixLabel, rhythmLine, stepTitle, type Slip, whyLine } from '@ui/rules/language/norm';
import { passageNow } from '@ui/rules/writing/passage';
import { commentsFound, goesOnWithCodex, READING_STAGES, sameModelReason, stoppedBody, stoppedTitle, stoppedWhy } from '@ui/rules/review/readings';
import { repeated } from '@ui/rules/story/metrics';
import { publishWords } from '@ui/rules/phrases';
import { factsLine, openLine, readingLine, sinceLine } from '@ui/rules/publishing/publish';
import { longLine } from '@ui/rules/language/norm';
import { commentsLine, lastReadLine, type OpenComments, readLine, readingNames } from '@ui/rules/review/review';

import type { PassagePiece, SpelledWord } from '../../../editor-web/protocol';
import { review } from '../../copy/copy';
import type { ReadingNews } from '../team/ai';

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

/** How many misspellings are marked; `off` and `unavailable` when the check is not running; null before the first one. */
export type SpellingCount = number | 'off' | 'unavailable' | null;

export interface SpellingState {
  readonly count: SpellingCount;
  /** The marked words, in the order of the text. */
  readonly words: readonly string[];
}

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
      says: state === 'done' ? commentsLine(commentsFound(report)) : state === 'reading' ? es.review.under : es.review.next,
      comments: commentsFound(report),
    };
  });
}

export interface StoppedModel {
  readonly title: string;
  readonly body: string;
  /** Where to carry on from, among those asked for. */
  readonly from: number;
  /** With Codex when Claude's limit stopped it, or once more. At a limit with nobody else to read it is waited for. */
  readonly goOn: 'codex' | 'retry' | null;
}

/** Why the readings stopped before their end; null when they did not. `codex` is whether the Mac has Codex connected. */
export function stoppedModel(news: ReadingNews, offered: readonly ReviewReading[], codex: boolean): StoppedModel | null {
  if (news.running) return null;
  const report = news.progress.find(({ stage }) => stage !== 'done' && stage !== 'cancelled' && !READING_STAGES.has(stage));
  if (!report) return null;
  const reader = report.provider ?? 'claude';
  const withCodex = goesOnWithCodex(report.stage, report.provider, codex);
  const kept = news.progress.reduce((total, one) => total + commentsFound(one), 0);
  // The phone says in its own words that the Mac has no such program.
  const why = report.stage === 'missing' ? fill(review.missing, { model: es.settings.modelNames[reader], agent: es.settings.agentNames[reader] }) : stoppedWhy(report.stage, reader);
  return {
    title: stoppedTitle(offered.find((one) => one.id === report.reading)?.label),
    body: stoppedBody(why, { kept, resetAt: report.resetAt, codex: withCodex }),
    from: Math.max(0, news.asked.indexOf(report.reading ?? '')),
    goOn: report.stage !== 'usageLimit' ? 'retry' : withCodex ? 'codex' : null,
  };
}

/** «Esta vez redacta y revisa el mismo modelo», when who reads also writes; null when it is another. */
export function sameModelNote(news: ReadingNews, offered: readonly ReviewReading[]): { title: string; body: string } | null {
  for (const report of news.progress) {
    const reading = offered.find((one) => one.id === report.reading);
    if (!reading || report.provider !== 'claude' || !news.writers.includes('claude') || !READING_STAGES.has(report.stage)) continue;
    const reason = sameModelReason(report.provider, reading.labels, report.sameModelReason);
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
  /** «Marcar como publicada», or «publicado»: the button that marks it. */
  readonly confirm: string;
  /** «6 min de lectura», said on the button that copies. */
  readonly reading: string;
  /** «Queda abierto: 1 falta y 1 comentario de historia»; null when nothing is. */
  readonly open: string | null;
  readonly since: string;
  readonly facts: string | null;
}

export interface PublishInput {
  readonly info: PublishInfo;
  readonly label: string;
  readonly gender: Gender;
  readonly misspelled: number;
  readonly slips: number;
  readonly comments: readonly OpenComments[];
  readonly last: LastReading | null;
}

export function publishModel({ info, label, gender, misspelled, slips, comments, last }: PublishInput): PublishModel {
  return {
    title: publishWords({ label, level: { gender } }, es.publish.title),
    confirm: agree(es.norm.mark, gender),
    reading: readingLine(info.readingMinutes),
    open: openLine({ misspelled, slips }, comments),
    since: sinceLine(last),
    facts: factsLine(info.facts),
  };
}
