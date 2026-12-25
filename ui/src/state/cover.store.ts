import { Injectable, computed, effect, inject, signal, untracked } from '@angular/core';
import { es } from '../copy/es';
import type { PartCoverView } from '../engine/bindings';
import { type CoverRefusal, carriesCover, coverRefusal } from '../rules/cover';
import { WAIT } from '../rules/waits';
import { WorkStore } from './work.store';

/** How long the notice of a change stays, with its «Deshacer». */
const NOTICE_MS = 10_000;

export interface CoverFailure {
  readonly kind: CoverRefusal;
  /** Tries the same again, when the write is what failed. */
  readonly again?: () => void;
}

export interface CoverNotice {
  readonly text: string;
  readonly undo?: () => void;
}

/** What is going on with the header image of the open part: the box where one is put, the wait, what failed and what can be undone. */
@Injectable({ providedIn: 'root' })
export class CoverStore {
  private readonly store = inject(WorkStore);
  /** The dashed box, opened on purpose. */
  readonly boxOpen = signal(false);
  /** A file is being dragged over the area above the text. */
  readonly over = signal(false);
  /** A picture is on its way and the wait is long enough to be said. */
  readonly saving = signal(false);
  readonly failure = signal<CoverFailure | null>(null);
  readonly describing = signal(false);
  readonly notice = signal<CoverNotice | null>(null);
  private readonly partId = computed(() => this.store.current()?.id ?? null);
  /** A published part keeps its header as it is until «Editar igualmente». */
  readonly frozen = computed(() => this.store.locked() && this.store.current()?.status === 'published');
  /** Whether the open branch takes a header image now. */
  readonly takes = computed(() => carriesCover(this.store.current()) && !this.store.reading() && !this.frozen());
  private busy = false;
  private noticeTimer: ReturnType<typeof setTimeout> | undefined;
  private described: Promise<void> = Promise.resolve();

  constructor() {
    effect(() => {
      this.partId();
      untracked(() => this.forget());
    });
  }

  private forget(): void {
    this.boxOpen.set(false);
    this.over.set(false);
    this.failure.set(null);
    this.describing.set(false);
    this.say(null);
  }

  openBox(): void {
    if (!this.takes()) return;
    this.describing.set(false);
    this.failure.set(null);
    this.boxOpen.set(true);
  }

  /** Puts a picture above the open part's text, or says why it could not. */
  async take(file: File): Promise<void> {
    this.over.set(false);
    if (!this.takes() || this.busy) return;
    const part = this.partId();
    const before = this.store.cover();
    this.failure.set(null);
    this.describing.set(false);
    // An older «Deshacer» would undo over this change.
    this.say(null);
    const refused = await this.waitFor(() => this.store.setCover(file));
    if (this.partId() !== part) return;
    this.boxOpen.set(false);
    if (refused === null) {
      if (before) this.offer(es.cover.changed, before);
      return;
    }
    const kind = coverRefusal(refused === 'nothing' ? null : refused.code);
    this.failure.set({ kind, ...(kind === 'save' ? { again: () => void this.take(file) } : {}) });
  }

  /** Takes the header image away, without asking: the notice gives it back. */
  async remove(): Promise<void> {
    const part = this.partId();
    const before = this.store.cover();
    if (!before || !this.takes() || this.busy) return;
    this.failure.set(null);
    this.describing.set(false);
    this.say(null);
    const refused = await this.waitFor(() => this.store.setCover(null));
    if (this.partId() !== part) return;
    if (refused === null) this.offer(es.cover.removed, before);
    else this.failure.set({ kind: 'save', again: () => void this.remove() });
  }

  /** Saves the words the author wrote for the image of `part`, one write after another. */
  describe(part: string | null, words: string): void {
    this.described = this.described.then(() => this.writeWords(part, words));
  }

  private async writeWords(part: string | null, words: string): Promise<void> {
    if (this.partId() !== part || (this.store.cover()?.alt ?? '') === words.trim()) return;
    const done = await this.store.describeCover(words.trim());
    if (this.partId() !== part) return;
    this.failure.set(done ? null : { kind: 'save', again: () => this.describe(part, words) });
  }

  private async waitFor<T>(work: () => Promise<T>): Promise<T> {
    this.busy = true;
    const timer = setTimeout(() => this.saving.set(true), WAIT.quiet);
    try {
      return await work();
    } finally {
      clearTimeout(timer);
      this.saving.set(false);
      this.busy = false;
    }
  }

  /** The notice of a change, with its way back to what there was. */
  private offer(text: string, before: PartCoverView): void {
    const read = this.store.loaded();
    this.say({ text, undo: () => void this.undo(before, read) });
  }

  private async undo(before: PartCoverView, read: object | null): Promise<void> {
    this.say(null);
    const result = await this.store.restoreCover(before, read);
    if (result === 'outside') this.say({ text: es.calendar.changedSince });
    else if (result === 'failed') this.failure.set({ kind: 'save', again: () => void this.undo(before, read) });
    else this.failure.set(null);
  }

  private say(notice: CoverNotice | null): void {
    clearTimeout(this.noticeTimer);
    this.notice.set(notice);
    if (notice) this.noticeTimer = setTimeout(() => this.notice.set(null), NOTICE_MS);
  }
}
