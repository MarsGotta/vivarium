// Tu voz: the author's voice as the engine reads it from her space. The rules are the desktop's (`ui/src/rules/voice.ts`).
import { fill } from '@ui/copy/es';
import type { GapFrequency, VoiceKindView, VoiceLog, VoiceView } from '@engine/bindings';
import { gapFrequency, leadIn, logText, voiceDay, voiceExample } from '@ui/rules/voice';

import { voiceCopy } from './notebook-copy';

export function parseVoice(json: string): VoiceView {
  return JSON.parse(json) as VoiceView;
}

export interface TraitRow {
  /** The bold opening words of a trait, or the whole line. */
  readonly title: string;
  /** What follows them, quiet and small. */
  readonly detail: string | null;
}

export function traitRows(kind: VoiceKindView): TraitRow[] {
  return kind.traits.map((trait) => {
    const line = leadIn(trait);
    return line.lead ? { title: line.lead.replace(/\.$/, ''), detail: line.rest || null } : { title: line.rest, detail: null };
  });
}

export interface PassageCard {
  readonly text: string;
  /** «Capítulo 5 (I) · marcado el 14 dic». */
  readonly meta: string;
}

/** The passages she marked as «esto es», newest first. */
export function passageCards(kind: VoiceKindView, year: number): PassageCard[] {
  return [...kind.passages].reverse().map((passage) => ({
    text: passage.text,
    meta: fill(voiceCopy.marked, { place: passage.place, day: voiceDay(passage.date, year) }),
  }));
}

export interface GapCard {
  readonly title: string;
  readonly before: string;
  readonly cut: string;
  readonly after: string;
  readonly meta: string;
}

export function gapCards(kind: VoiceKindView): GapCard[] {
  return kind.gaps.map((gap) => {
    const shown = voiceExample(gap.text, gap.cut);
    return { title: leadIn(gap.title).rest, ...shown, meta: gap.frequency ? gapFrequency(gap.frequency as GapFrequency) : gap.place };
  });
}

export interface LogRow {
  readonly text: string;
  /** «14 dic», «sep». */
  readonly day: string;
}

export function logRows(log: readonly VoiceLog[], year: number): LogRow[] {
  return log.map((entry) => ({ text: logText(entry.kind, entry.text).replace(/\.$/, ''), day: voiceDay(entry.date, year) }));
}

/** The kinds of writing she has a voice for: all of them, with their names. */
export function hasVoice(kind: VoiceKindView): boolean {
  return kind.traits.length > 0 || kind.declared.length > 0 || kind.passages.length > 0 || kind.gaps.length > 0;
}

/** The text a trait list is edited as: one trait for each line, as the desktop edits it. */
export function traitsText(kind: VoiceKindView): string {
  return kind.traits.join('\n');
}
