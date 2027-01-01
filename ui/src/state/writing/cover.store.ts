import { Injectable, computed, effect, inject, signal, untracked } from '@angular/core';
import { es } from '../../copy/es';
import type { PartCoverView } from '../../engine/bindings';
import { EngineError } from '../../engine/error';
import { Engine } from '../../engine/engine.service';
import { bytesOf } from '../../engine/media-bytes';
import { type CoverRefusal, carriesCover, coverRefusal } from '../../rules/writing/cover';
import { WAIT } from '../../rules/waits';
import { HeldForms } from '../library/held-forms';
import { OpenWorkStore } from '../tree/open-work.store';
import { WorkStore } from './work.store';
import { EditorSessionStore } from './editor-session.store';
import { type Notice, type NoticeAction, Notices } from '../base/notices.store';

export interface CoverFailure {
  readonly kind: CoverRefusal;
  /** Tries the same again, when the write is what failed. */
  readonly again?: () => void;
}

/** What is going on with the header image of the open part: the box where one is put, the wait, what failed and what can be undone. */
@Injectable({ providedIn: 'root' })
export class CoverStore {
  private readonly engine = inject(Engine);
  private readonly work = inject(WorkStore);
  private readonly open = inject(OpenWorkStore);
  private readonly session = inject(EditorSessionStore);
  private readonly forms = inject(HeldForms);
  /** The dashed box, opened on purpose. */
  readonly boxOpen = signal(false);
  /** A file is being dragged over the area above the text. */
  readonly over = signal(false);
  /** A picture is on its way and the wait is long enough to be said. */
  readonly saving = signal(false);
  readonly failure = signal<CoverFailure | null>(null);
  readonly describing = signal(false);
  private readonly notices = inject(Notices);
  /** The notice of the last change to the image. */
  private told: Notice | null = null;
  private readonly partId = computed(() => this.session.current()?.id ?? null);
  /** A published part keeps its header as it is until «Editar igualmente». */
  readonly frozen = computed(() => this.session.locked() && this.session.current()?.status === 'published');
  /** Whether the open branch takes a header image now. */
  readonly takes = computed(() => carriesCover(this.session.current()) && !this.session.reading() && !this.frozen());
  private busy = false;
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
    this.notices.drop(this.told);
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
    const before = this.session.cover();
    this.failure.set(null);
    this.describing.set(false);
    // An older «Deshacer» would undo over this change.
    this.notices.drop(this.told);
    const refused = await this.waitFor(() => this.setCover(file));
    if (this.partId() !== part) return;
    this.boxOpen.set(false);
    if (refused === null) {
      this.forms.drop(this.wordsKey(part));
      if (before) this.offer(es.cover.changed, before);
      return;
    }
    const kind = coverRefusal(refused === 'nothing' ? null : refused.code);
    this.failure.set({ kind, ...(kind === 'save' ? { again: () => void this.take(file) } : {}) });
  }

  /** Takes the header image away, without asking: the notice gives it back. */
  async remove(): Promise<void> {
    const part = this.partId();
    const before = this.session.cover();
    if (!before || !this.takes() || this.busy) return;
    this.failure.set(null);
    this.describing.set(false);
    this.notices.drop(this.told);
    const refused = await this.waitFor(() => this.setCover(null));
    if (this.partId() !== part) return;
    if (refused === null) {
      this.forms.drop(this.wordsKey(part));
      this.offer(es.cover.removed, before);
    } else this.failure.set({ kind: 'save', again: () => void this.remove() });
  }

  /** The words the header of `part` is described with: the ones she wrote that could not be saved, else the saved ones. */
  words(part: string | null): string {
    return (this.forms.read(this.wordsKey(part))?.value as string | undefined) ?? this.session.cover()?.alt ?? '';
  }

  private wordsKey(part: string | null): string {
    return `cover/${this.open.id() ?? ''}/${part ?? ''}`;
  }

  /**
   * Holds what she types for the image of `part`, the one in front, from the first key: its turn to be written may come when
   * another part is in front, and closing the app asks about what was never written.
   */
  keep(part: string | null, words: string): void {
    if (this.partId() !== part) return;
    const [key, begun] = [this.wordsKey(part), this.session.cover()?.alt ?? ''];
    if (begun === words.trim()) return this.forms.drop(key);
    this.forms.write(key, { value: words, begun, place: { name: es.unsaved.where.cover, show: () => part && this.work.openBranch(part) } });
  }

  /** Saves the words the author wrote for the image of `part`, one write after another. */
  describe(part: string | null, words: string): void {
    this.keep(part, words);
    this.described = this.described.then(() => this.writeWords(part, words));
  }

  private async writeWords(part: string | null, words: string): Promise<void> {
    // With another part in front they stay held, for when she comes back to theirs.
    if (this.partId() !== part) return;
    const key = this.wordsKey(part);
    if ((this.session.cover()?.alt ?? '') === words.trim()) return this.dropWritten(key, words);
    // Words that could not be written stay held too.
    const done = await this.describeCover(words.trim());
    if (done) this.dropWritten(key, words);
    if (this.partId() !== part) return;
    this.failure.set(done ? null : { kind: 'save', again: () => this.describe(part, words) });
  }

  /** `words` are in the file: they are let go, unless she has typed others since. */
  private dropWritten(key: string, words: string): void {
    const held = this.forms.read(key)?.value as string | undefined;
    if (held?.trim() === words.trim()) this.forms.drop(key);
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

  /**
   * Puts a picture above the open part's text, or takes it away (`null`): the picture is copied in beside the part and the part's front
   * matter names it, and nothing else changes: not the text, so a part that is approved, scheduled or published takes it too. Resolves
   * with the engine's refusal when the file is not a picture it shows, with 'nothing' when nothing was written (the editor was busy,
   * its save was not settled, or the write failed), and with null when it was done.
   */
  private async setCover(file: File | null): Promise<EngineError | 'nothing' | null> {
    const result = await this.session.writeOnSaved(async (workId, loaded) => {
      const path = file ? await this.engine.importPartCover(workId, loaded.view.id, file.name || 'imagen.png', await bytesOf(file)) : null;
      return this.engine.setPartCover(workId, loaded.view.id, path, loaded.revision);
    }, (receipt, loaded) => loaded.cover.set(receipt.cover));
    if (result === 'done') return null;
    return result instanceof EngineError ? result : 'nothing';
  }

  /**
   * Gives the open part back the header image it had. `read` is the part as it was read when the change was made: another reading
   * since then is what came from outside, and nothing is undone over it.
   */
  private async restoreCover(cover: PartCoverView, read: object | null): Promise<'done' | 'outside' | 'failed'> {
    if (!this.session.loaded() || this.session.reading()) return 'failed';
    if (this.session.loaded() !== read) return 'outside';
    const result = await this.session.writeOnSaved(
      (workId, loaded) => this.engine.restorePartCover(workId, loaded.view.id, cover, loaded.revision),
      (receipt, loaded) => loaded.cover.set(receipt.cover),
    );
    if (result === 'done') return 'done';
    return result === 'outside' || this.session.conflict() !== null ? 'outside' : 'failed';
  }

  /** Says what the header image shows (empty takes the words away). */
  private async describeCover(alt: string): Promise<boolean> {
    if (!this.session.cover()) return false;
    return await this.session.writeOnSaved(
      (workId, loaded) => this.engine.describePartCover(workId, loaded.view.id, alt, loaded.revision),
      (receipt, loaded) => loaded.cover.set(receipt.cover),
    ) === 'done';
  }

  /** The notice of a change, with its way back to what there was. */
  private offer(text: string, before: PartCoverView): void {
    const read = this.session.loaded();
    this.say(text, { label: es.cover.undo, run: () => void this.undo(before, read) });
  }

  private async undo(before: PartCoverView, read: object | null): Promise<void> {
    const result = await this.restoreCover(before, read);
    if (result === 'outside') this.told = this.notices.say({ text: es.calendar.changedSince });
    else if (result === 'failed') this.failure.set({ kind: 'save', again: () => void this.undo(before, read) });
    else this.failure.set(null);
  }

  private say(text: string, action: NoticeAction | null = null): void {
    this.told = this.notices.say({ text, icon: 'check', action });
  }
}
