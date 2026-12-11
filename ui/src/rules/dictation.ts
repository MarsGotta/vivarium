// Plain TypeScript, no framework: how a dictation is worded and joined to the text around it.
import { es, fill } from '../copy/es';
import type { DictationModel } from '../engine/bindings';

/** A size as the cards word it: megabytes, as the design draws them. */
export function megabytes(bytes: number): string {
  return String(Math.max(1, Math.round(bytes / 1_000_000)));
}

/** "671 MB". */
export function sizeOf(bytes: number): string {
  return `${megabytes(bytes)} MB`;
}

/** "380 de 610 MB": what has arrived of the whole. */
export function progressOf(received: number, total: number): string {
  return fill(es.dictation.progress, { received: megabytes(received), total: sizeOf(total) });
}

/** What has arrived, from 0 to 100. */
export function percentOf(received: number, total: number): number {
  return total > 0 ? Math.min(100, Math.floor((received / total) * 100)) : 0;
}

/** The size of the whole model, in whatever state it is. */
export function totalOf(model: DictationModel): number {
  return model.total;
}

/** The dictated text as it joins what precedes the caret: a space unless something already separates them. */
export function joinDictation(before: string, text: string): string {
  const spoken = text.trim();
  if (!spoken) return '';
  return before === '' || /[\s(«“¿¡—-]$/u.test(before) ? spoken : ` ${spoken}`;
}
