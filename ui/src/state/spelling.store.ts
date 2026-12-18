import { Injectable, computed, inject, resource, signal } from '@angular/core';
import { es, fill } from '../copy/es';
import type { ProseEditor } from '../editor/prose-editor';
import type { SpellingEdit, SpellingParagraph, SpellingRange, SpellingSettings } from '../engine/bindings';
import { Engine } from '../engine/engine.service';
import { SpaceStore } from './space.store';

// Let typing settle, then bound each native request so the event loop can take other work.
const PAUSE = 220;
const BATCH = 8;

@Injectable({ providedIn: 'root' })
export class SpellingStore {
  private readonly engine = inject(Engine);
  private readonly space = inject(SpaceStore);
  private readonly count = signal<number | 'off' | 'unavailable' | null>(null);
  private active: AbortController | null = null;
  private checkedContext: string | null = null;
  private context: { work: string | null; settings: SpellingSettings; rules: number } | null = null;

  readonly settings = resource({
    params: () => this.space.status()?.kind === 'space' ? this.space.status() : undefined,
    loader: () => this.engine.spellingSettings(),
  });
  /** How many misspellings are marked in the open branch; zero when spelling is off or not yet read. */
  readonly pending = computed(() => {
    const count = this.count();
    return typeof count === 'number' ? count : 0;
  });
  readonly busy = signal(false);
  readonly failed = signal(false);
  readonly status = computed(() => {
    const copy = es.spelling;
    if (this.settings.error()) return copy.unavailable;
    if (this.settings.hasValue() && !this.settings.value().enabled) return copy.off;
    const count = this.count();
    if (count === null) return null;
    if (count === 'off') return copy.off;
    if (count === 'unavailable') return copy.unavailable;
    if (count === 0) return null;
    return count === 1 ? copy.one : fill(copy.many, { count: String(count) });
  });

  constructor() {
    void this.engine.onSpellingSettingsChanged(() => this.settings.reload()).catch(() => undefined);
  }

  async change(edit: SpellingEdit): Promise<boolean> {
    if (this.busy()) return false;
    this.busy.set(true);
    this.failed.set(false);
    try {
      const settings = await this.engine.spellingSettings(edit);
      this.invalidate();
      this.settings.set(settings);
      return true;
    } catch {
      this.failed.set(true);
      return false;
    } finally {
      this.busy.set(false);
    }
  }

  /** The checker's guesses for a marked word, never more than three; none when the checker cannot answer. */
  async suggest(word: string): Promise<string[]> {
    try {
      return await this.engine.spellingSuggestions(word);
    } catch {
      return [];
    }
  }

  /** Leaves the word alone in this work: the engine keeps it in the work's own file and every mark of it goes. */
  async ignore(workId: string, word: string): Promise<boolean> {
    try {
      await this.engine.ignoreSpelling(workId, { kind: 'word', word });
      return true;
    } catch {
      this.failed.set(true);
      return false;
    }
  }

  invalidate(): void {
    this.active?.abort();
    this.active = null;
  }

  reset(): void {
    this.invalidate();
    this.context = null;
    this.checkedContext = null;
    this.count.set(null);
  }

  refresh(editor: ProseEditor, work: string | null, rules: number): () => void {
    const settings = this.settings.hasValue() ? this.settings.value() : null;
    if (!settings?.enabled) {
      if (this.context) editor.showSpelling(true, [], new Map());
      this.reset();
      return () => undefined;
    }
    const previous = this.context;
    if (previous?.work !== work || previous.settings !== settings || previous.rules !== rules) this.checkedContext = null;
    this.context = { work, settings, rules };
    const controller = new AbortController();
    this.active = controller;
    const timer = setTimeout(() => void this.check(editor, work, controller.signal), PAUSE);
    return () => {
      clearTimeout(timer);
      controller.abort();
    };
  }

  private async check(editor: ProseEditor, work: string | null, signal: AbortSignal): Promise<void> {
    if (signal.aborted) return;
    try {
      let context = this.checkedContext;
      while (!signal.aborted) {
        const { whole, paragraphs } = editor.spellingParagraphs(context === null);
        const reply = await this.checkBatches(work, paragraphs, whole ? null : context, signal);
        if (signal.aborted) return;
        if (reply) {
          this.checkedContext = reply.context;
          const count = editor.showSpelling(whole, paragraphs, reply.ranges);
          this.count.set(reply.enabled ? count : 'off');
          return;
        }
        // A different dictionary or set of root names is already on disk. Keep the existing marks
        // until every paragraph has a result from the same spelling context.
        context = null;
      }
    } catch {
      if (!signal.aborted) this.count.set('unavailable');
    }
  }

  private async checkBatches(work: string | null, paragraphs: readonly SpellingParagraph[], context: string | null, signal: AbortSignal) {
    const pending = paragraphs.filter(({ text }) => text.trim());
    const ranges = new Map<string, SpellingRange[]>();
    let enabled = true;
    // Even an empty branch needs a context, without initializing the native checker.
    for (let index = 0; index < Math.max(1, pending.length); index += BATCH) {
      const batch = pending.slice(index, index + BATCH).map(({ id, text }) => ({ id, text }));
      const reply = await this.engine.checkSpelling(work, batch);
      if (signal.aborted || (context !== null && reply.context !== context)) return null;
      context = reply.context;
      enabled = reply.enabled;
      for (const result of reply.results) ranges.set(result.id, result.ranges);
    }
    return { context, enabled, ranges };
  }
}
