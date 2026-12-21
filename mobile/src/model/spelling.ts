// Spelling on the phone as the desktop's store does it (`ui/src/state/spelling.store.ts`): after a pause in typing, the paragraphs the
// check has not seen go to the engine in short batches; the marks are drawn only when every batch was checked against the same
// dictionary and roots; a change of either makes the whole text be checked again. The check itself is the engine's, with iOS's own
// checker under it; this file holds only the order of the steps, so it is tested with no WebView and no native module.
import { es, fill } from '@ui/copy/es';
import type { SpellingCheck, SpellingParagraph, SpellingResult, SpellingSettings } from '@engine/bindings';
import type { SpellingTarget } from '../../editor-web/protocol';

/** How long typing rests before the check, and how many paragraphs go to the checker at once: the desktop's. */
export const SPELLING_PAUSE_MS = 220;
export const SPELLING_BATCH = 8;

/** How many misspellings are marked; `off` and `unavailable` when the check is not running; null before the first one. */
export type SpellingCount = number | 'off' | 'unavailable' | null;

export interface SpellingState {
  readonly count: SpellingCount;
  /** The marked words, in the order of the text. */
  readonly words: readonly string[];
}

export const NO_SPELLING: SpellingState = { count: null, words: [] };

/** What the check needs of the engine. A read that cannot be made is `null`. */
export interface SpellingEnginePort {
  settings(): SpellingSettings | null;
  check(paragraphs: SpellingParagraph[]): SpellingCheck | null;
}

/** What the check needs of the editor page. */
export interface SpellingPagePort {
  /** The paragraphs the marks have not seen (all of them when `whole`). */
  paragraphs(whole: boolean): Promise<{ token: number; whole: boolean; paragraphs: SpellingParagraph[] }>;
  /** Draws the answer; `drawn` is false when the text moved on since the paragraphs were read. */
  show(token: number, whole: boolean, results: SpellingResult[]): Promise<{ drawn: boolean; count: number; words: string[] }>;
}

export interface Cancel {
  aborted: boolean;
}

const tick = (): Promise<void> => new Promise((resolve) => setTimeout(resolve, 0));

export class SpellingDriver {
  /** The context of the last check that was drawn: while it holds, only the paragraphs she edited are checked again. */
  private context: string | null = null;
  private drawn = false;

  constructor(
    private readonly engine: SpellingEnginePort,
    private readonly page: SpellingPagePort,
    private readonly changed: (state: SpellingState) => void,
  ) {}

  /** What was drawn no longer counts (another part was loaded, or the dictionary changed): the whole text is checked next. */
  forget(): void {
    this.context = null;
  }

  async run(cancel: Cancel): Promise<void> {
    try {
      const settings = this.engine.settings();
      if (!settings) {
        this.changed({ count: 'unavailable', words: [] });
        return;
      }
      if (!settings.enabled) {
        if (this.drawn) await this.clear();
        this.context = null;
        this.changed({ count: 'off', words: [] });
        return;
      }
      let context = this.context;
      while (!cancel.aborted) {
        const { token, whole, paragraphs } = await this.page.paragraphs(context === null);
        if (cancel.aborted) return;
        const reply = await this.batches(paragraphs, whole ? null : context, cancel);
        if (cancel.aborted) return;
        if (reply) {
          const shown = await this.page.show(token, whole, reply.results);
          // The text moved on while the engine answered: the page said so and drew nothing, and the edit that moved it asks again.
          if (cancel.aborted || !shown.drawn) return;
          this.context = reply.context;
          this.drawn = true;
          this.changed({ count: reply.enabled ? shown.count : 'off', words: reply.enabled ? shown.words : [] });
          return;
        }
        // A different dictionary or set of root names is already on disk: every paragraph is checked against the same one.
        context = null;
      }
    } catch {
      if (!cancel.aborted) this.changed({ count: 'unavailable', words: [] });
    }
  }

  private async clear(): Promise<void> {
    const { token } = await this.page.paragraphs(true);
    await this.page.show(token, true, []);
    this.drawn = false;
  }

  private async batches(paragraphs: readonly SpellingParagraph[], context: string | null, cancel: Cancel) {
    const pending = paragraphs.filter(({ text }) => text.trim());
    const results: SpellingResult[] = [];
    let enabled = true;
    // Even an empty part needs a context, without asking the checker.
    for (let index = 0; index < Math.max(1, pending.length); index += SPELLING_BATCH) {
      const batch = pending.slice(index, index + SPELLING_BATCH).map(({ id, text }) => ({ id, text }));
      const reply = this.engine.check(batch);
      if (!reply) throw new Error('the spelling check is unavailable');
      if (cancel.aborted || (context !== null && reply.context !== context)) return null;
      context = reply.context;
      enabled = reply.enabled;
      results.push(...reply.results);
      await tick();
    }
    return { context: context ?? '', enabled, results };
  }
}

/** «1 falta», «3 faltas»; null when there is nothing to say. */
export function spellingLine(count: SpellingCount): string | null {
  if (typeof count !== 'number' || count === 0) return null;
  return count === 1 ? es.spelling.one : fill(es.spelling.many, { count: String(count) });
}

/** One row of the list of misspellings: the word, and how many times the part marks it. */
export interface MisspeltRow {
  readonly word: string;
  readonly times: number;
  /** Where the first of its marks sits among all of them, in the order of the text: what «Ir a la falta» goes to. */
  readonly index: number;
}

/** The marked words of the part, each once, in the order of their first mark. */
export function misspeltRows(words: readonly string[]): MisspeltRow[] {
  const rows = new Map<string, MisspeltRow>();
  words.forEach((word, index) => {
    const key = word.toLowerCase();
    const known = rows.get(key);
    if (known) rows.set(key, { ...known, times: known.times + 1 });
    else rows.set(key, { word, times: 1, index });
  });
  return [...rows.values()];
}

/** What the menu of a marked word holds: its suggestions first, then the two choices that leave it be. */
export interface SpellingMenuModel {
  readonly target: SpellingTarget;
  readonly suggestions: readonly string[];
}
