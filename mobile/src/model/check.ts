// What «Comprobar» shows, from what the engine says of the saved part without asking a model: the norm's slips, the names that look
// like a root's, the warnings of the story's scenes and the part's craft. The rules and the words are the desktop's
// (`ui/src/rules/norm.ts`, `ui/src/rules/metrics.ts`, `ui/src/copy/language.ts`).
import { es, fill, agree } from '@ui/copy/es';
import type { IndexedCraft, NormKind, NormSlip, PublishInfo, StoryWarning, UnknownNameCard } from '@engine/bindings';
import { fixLabel } from '@ui/rules/norm';
import { flatNote, repeated } from '@ui/rules/metrics';
import { warningText } from '@ui/rules/story-warnings';

const KINDS: readonly NormKind[] = ['dash', 'quotes', 'opening', 'dots', 'space'];

/** The kinds the slips are of, in the desktop's order, each said as the check names the rule: «raya de diálogo». */
export function kindsOf(slips: readonly NormSlip[]): string[] {
  return KINDS.filter((kind) => slips.some((slip) => slip.kind === kind)).map((kind) => es.norm.rules[kind].toLowerCase());
}

/** «2 avisos de norma (raya de diálogo)». */
export function normPart(slips: readonly NormSlip[]): string | null {
  if (slips.length === 0) return null;
  const noun = slips.length === 1 ? es.norm.aviso : es.norm.avisos;
  return `${slips.length} ${noun} ${es.norm.deNorma} (${kindsOf(slips).join(', ')})`;
}

/** «un nombre que parece de raíz: «Ris»», or the names in a row when there are several. */
export function namesPart(cards: readonly UnknownNameCard[]): string | null {
  if (cards.length === 0) return null;
  const words = cards.map((card) => `«${card.word}»`).join(', ');
  return cards.length === 1 ? `un nombre que parece de raíz: ${words}` : `${cards.length} nombres que parecen de raíz: ${words}`;
}

/** «3 faltas», or «1 falta»; null when the spelling check found nothing or was not run. */
export function spellingPart(count: number | null): string | null {
  if (!count) return null;
  return count === 1 ? '1 falta' : `${count} faltas`;
}

/** The sentence of the first step, as the board writes it: «3 faltas, 2 avisos de norma (raya de diálogo) y un nombre que parece de raíz: «Ris».» */
export function summaryLine(input: { spelling: number | null; slips: readonly NormSlip[]; names: readonly UnknownNameCard[] }): string {
  const parts = [spellingPart(input.spelling), normPart(input.slips), namesPart(input.names)].filter((part): part is string => part !== null);
  if (parts.length === 0) return 'Todo en orden.';
  const last = parts.pop() as string;
  const head = parts.join(', ');
  return `${head ? `${head} y ` : ''}${last}.`.replace(/^./, (letter) => letter.toUpperCase());
}

/** «Arreglar todo» when the check found several, «Arreglar los N» in the desktop's words for a count. */
export function fixAllLabel(count: number): string {
  return count > 1 ? fixLabel(count) : 'Arreglar';
}

/** «Aviso 2 de 3». */
export function stepLine(step: number, total: number): string {
  return fill(es.norm.stepLine, { n: String(step + 1), total: String(total) });
}

/** «Raya de diálogo: «-Esta» → «—Esta»»: what the slip is, and what «Arreglar esta» makes of it. */
export function changeLine(kind: NormKind, change: { before: string; after: string } | null): string | null {
  if (!change) return null;
  if (kind === 'dots') return es.norm.dotsChange;
  return fill(es.norm.changeLine, { rule: es.norm.rules[kind], before: change.before, after: change.after });
}

export interface CraftRow {
  readonly label: string;
  readonly value: string;
}

/** The three rows of «Oficio de esta parte»: the rhythm of the sentences, the dialogue and what repeats most. */
export function craftRows(craft: IndexedCraft, paragraphs: number): CraftRow[] {
  const note = flatNote(craft.flat, paragraphs);
  const words = repeated(craft.crutch, craft.repeats, 2).map(({ word, count }) => fill(es.metrics.repetition, { word, count: String(count) }));
  return [
    { label: es.norm.rhythm, value: note ? note.toLowerCase().replace(/^un /, '') : 'variado' },
    { label: es.norm.dialogue, value: `${craft.dialogue} %` },
    ...(words.length ? [{ label: 'Lo que más se repite', value: words.join(', ') }] : []),
  ];
}

/** What the story's scenes disagree about in this part: the sentence and where it is. */
export function warningLines(warnings: readonly StoryWarning[]): string[] {
  return warnings.map((warning) => warningText(warning));
}

export interface PublishModel {
  readonly title: string;
  readonly facts: string | null;
  readonly comments: string | null;
  readonly reading: string;
}

/** The confirmation of publishing, in the desktop's words, for a part whose name and gender are known. */
export function publishModel(info: PublishInfo, label: string, gender: 'masculine' | 'feminine'): PublishModel {
  const article = agree(es.outside.article, gender);
  const values = { article: article.toLowerCase(), label: label.toLowerCase(), published: agree(es.status.published, gender) };
  const facts = info.facts;
  const shown = facts.slice(0, 3);
  const list = [...shown, ...(facts.length > shown.length ? [fill(es.publish.moreFacts, { count: String(facts.length - shown.length) })] : [])].join('; ');
  return {
    title: fill(es.publish.title, values),
    facts: facts.length === 0 ? null : fill(facts.length === 1 ? es.publish.oneFact : es.publish.facts, { count: String(facts.length), list }),
    comments: info.openComments === 0 ? null : info.openComments === 1 ? es.publish.oneComment : fill(es.publish.comments, { count: String(info.openComments) }),
    reading: info.readingMinutes === 1 ? es.publish.oneMinute : fill(es.publish.reading, { minutes: String(info.readingMinutes) }),
  };
}

