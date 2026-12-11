// Plain TypeScript, no framework: how the voice's dates and examples are worded.
import { es, fill } from '../copy/es';

/** "2 dic" for a day written as `YYYY-MM-DD`; the text itself when it is not one. */
export function voiceDay(date: string): string {
  const match = /^\d{4}-(\d{2})-(\d{2})$/.exec(date);
  const month = match ? es.versions.shortMonths[Number(match[1]) - 1] : undefined;
  return match && month ? `${Number(match[2])} ${month}` : date;
}

/** An example split around the part the author would cut. */
export function voiceExample(text: string, cut: string | null): { before: string; cut: string; after: string } {
  const at = cut ? text.indexOf(cut) : -1;
  if (!cut || at < 0) return { before: text, cut: '', after: '' };
  return { before: text.slice(0, at), cut, after: text.slice(at + cut.length) };
}

/** What a line of the log says, with the words for the kinds that are not a trait. */
export function logText(kind: string, text: string): string {
  const copy = es.voice;
  switch (kind) {
    case 'removed': return fill(copy.removed, { text });
    case 'declared': return fill(copy.declared, { text });
    case 'passage': return fill(copy.passage, { text });
    default: return text;
  }
}
