// Tu voz (P14): the author's voice as the engine reads it from her space, and what the touch screens draw of it. The rules are the
// desktop's (`ui/src/rules/voice/voice.ts`).
import type { Block, BlockEdit, Run, VoiceExample, VoiceGap, VoiceKindView, VoiceLog, VoicePassage, VoiceTrait, VoiceView } from '@engine/bindings';
import { es, fill } from '@ui/copy/es';
import { changedOn, gapFrequency, leadIn, logText, placeState, voiceDay, voiceExample } from '@ui/rules/voice/voice';
import { markdownLine } from '@ui/rules/markdown';

export function parseVoice(json: string): VoiceView {
  return JSON.parse(json) as VoiceView;
}

const plain = (run: Run): boolean => !run.bold && !run.italic && !run.strike && !run.code && !run.link;

/**
 * A field of the voice as the plain text the phone can edit without losing anything: one line for each paragraph. Null when it holds
 * what a plain field would drop (formatting, a list, a quote), and it is then only read here.
 */
export function fieldText(blocks: readonly Block[]): string | null {
  const lines = blocks.map((block) => (block.kind === 'paragraph' && block.runs.every(plain) ? block.runs.map((run) => run.text).join('') : null));
  return lines.every((line) => line !== null) ? lines.join('\n') : null;
}

/** What `text` writes over `blocks`: a paragraph for each line that says something, keeping the ids of those that were there. */
export function fieldEdits(blocks: readonly Block[], text: string): BlockEdit[] {
  return text
    .split('\n')
    .map((line) => line.trim())
    .filter((line) => line !== '')
    .map((line, at) => ({ kind: 'paragraph', id: blocks[at]?.id ?? null, runs: [{ text: line, bold: false, italic: false, strike: false, code: false, link: null }] }));
}

/** The runs of a field that is only read here, block by block. */
export function fieldRuns(blocks: readonly Block[], markdown: string): readonly (readonly Run[])[] {
  return blocks.every((block) => block.kind === 'paragraph')
    ? blocks.map((block) => (block.kind === 'paragraph' ? block.runs : []))
    : [[{ text: markdownLine(markdown), bold: false, italic: false, strike: false, code: false, link: null }]];
}

export function traitName(item: VoiceTrait): string {
  return markdownLine(item.name).replace(/\.$/, '');
}

/** What stands under a trait's name in the list: that she wants to change it, or how it is. */
export function traitLine(item: VoiceTrait): string | null {
  if (item.change) return es.voice.change;
  return markdownLine(item.how.split('\n')[0] ?? '') || null;
}

/** «8 (II) · publicada»: where an example comes from, and what happened to it there. */
export function exampleMeta(example: VoiceExample, year: number): string {
  const place = example.at?.label || example.label;
  const moved = example.at?.moved;
  if (moved) return `${place} · ${changedOn(moved, year)}`;
  const word = placeState(example.at);
  return word ? `${place} · ${word}` : place;
}

/** «8 (III) · marcado el 14 dic». */
export function passageMeta(passage: VoicePassage, year: number): string {
  const place = passage.at?.label || passage.place;
  const moved = passage.at?.moved;
  if (moved) return `${place} · ${changedOn(moved, year)}`;
  return fill(es.voice.markedOn, { place, day: voiceDay(passage.date, year) });
}

export interface GapCard {
  readonly title: string;
  readonly before: string;
  readonly cut: string;
  readonly after: string;
  readonly meta: string;
}

/** La distancia: what she wants to change, then what the closes keep finding. */
export function gapCards(kind: VoiceKindView): GapCard[] {
  const wanted = kind.items
    .filter((item) => item.change)
    .map((item) => ({ title: traitName(item), before: markdownLine(item.examples[0]?.text ?? item.how), cut: '', after: '', meta: es.voice.wantsChange }));
  const found = kind.gaps.map((gap: VoiceGap) => ({
    title: leadIn(gap.title).rest,
    ...voiceExample(gap.text, gap.cut),
    meta: gap.frequency ? gapFrequency(gap.frequency) : gap.place,
  }));
  return [...wanted, ...found];
}

export interface LogRow {
  readonly text: string;
  /** «14 dic», «sep». */
  readonly day: string;
  /** The id «Volver a esta» puts back, when there is one. */
  readonly restore: string | null;
}

export function logRows(log: readonly VoiceLog[], year: number): LogRow[] {
  return log.map((entry) => ({ text: markdownLine(logText(entry.kind, entry.text)).replace(/\.$/, ''), day: voiceDay(entry.date, year), restore: entry.restore }));
}

/** What a held field of her voice is the text of: the trait it names, null for what she declares, and whether the voice still has it. */
export function fieldOf(view: VoiceView, field: string): { readonly trait: string | null; readonly there: boolean } {
  const [id, ...rest] = field.split('/');
  const trait = rest.length > 1 ? rest.slice(0, -1).join('/') : null;
  const kind = view.kinds.find((one) => one.id === id);
  return { trait, there: kind !== undefined && (trait === null || kind.items.some((item) => item.name === trait)) };
}
