import { Injectable, inject, signal } from '@angular/core';
import type { PracticeGuide, SpaceDocument, SpaceDocumentView } from '../engine/bindings';
import { EngineError } from '../engine/client';
import { Engine } from '../engine/engine.service';
import { AUTOSAVE_MS } from '../rules/autosave';

/**
 * The author's practice guide and its log: two documents of the author space, outside any work. The screen that
 * shows them is opened from the navigator's foot, and from the library and the close, which call `show`.
 * What is typed is saved two seconds after the last key, and when the screen is left.
 */
@Injectable({ providedIn: 'root' })
export class PracticeStore {
  private readonly engine = inject(Engine);
  private timer: ReturnType<typeof setTimeout> | undefined;
  private saving: Promise<void> = Promise.resolve();

  /** Whether the screen of the documents is open. */
  readonly open = signal(false);
  readonly document = signal<SpaceDocument>('practiceGuide');
  readonly view = signal<SpaceDocumentView | null>(null);
  /** What the author typed and the file does not hold yet. */
  readonly draft = signal<string | null>(null);
  readonly failed = signal(false);
  /** The file changed outside while the author had text typed: they choose which to follow. */
  readonly conflict = signal(false);
  /** What the guide says the author practises now, for the library and the preparation. */
  readonly guide = signal<PracticeGuide | null>(null);

  /** Opens a document of the space, the guide unless another is asked for. */
  async show(document: SpaceDocument = 'practiceGuide'): Promise<void> {
    this.open.set(true);
    await this.load(document);
  }

  /** Reads what the guide says without opening its screen. */
  async refreshGuide(): Promise<void> {
    this.guide.set(await this.engine.practiceGuide().catch(() => null));
  }

  /** Saves what is typed, then closes the screen. */
  async hide(): Promise<void> {
    await this.flush();
    this.open.set(false);
    void this.refreshGuide();
  }

  async switchTo(document: SpaceDocument): Promise<void> {
    await this.flush();
    await this.load(document);
  }

  async create(): Promise<void> {
    try {
      this.view.set(await this.engine.createSpaceDocument(this.document()));
      this.failed.set(false);
    } catch {
      this.failed.set(true);
    }
  }

  /** The author typed. */
  type(text: string): void {
    this.draft.set(text);
    clearTimeout(this.timer);
    this.timer = setTimeout(() => void this.flush(), AUTOSAVE_MS);
  }

  /** Saves what is typed now. */
  flush(): Promise<void> {
    clearTimeout(this.timer);
    this.saving = this.saving.then(() => this.write());
    return this.saving;
  }

  /** The author chose the other program's text: what they typed is let go. */
  async followOutside(): Promise<void> {
    this.draft.set(null);
    this.conflict.set(false);
    await this.load(this.document());
  }

  /** The author chose their own text: it is written over what the file holds now. */
  async keepMine(): Promise<void> {
    const text = this.draft();
    if (text === null) return;
    try {
      const fresh = await this.engine.openSpaceDocument(this.document());
      this.view.set(await this.engine.saveSpaceDocument(this.document(), text, fresh.revision));
      this.draft.set(null);
      this.conflict.set(false);
    } catch {
      this.failed.set(true);
    }
  }

  private async write(): Promise<void> {
    const text = this.draft();
    const view = this.view();
    if (text === null || !view || this.conflict()) return;
    try {
      const saved = await this.engine.saveSpaceDocument(view.document, text, view.revision);
      this.view.set(saved);
      if (this.draft() === text) this.draft.set(null);
      this.failed.set(false);
    } catch (error) {
      if (error instanceof EngineError && error.code === 'externalEditConflict') this.conflict.set(true);
      else this.failed.set(true);
    }
  }

  private async load(document: SpaceDocument): Promise<void> {
    this.document.set(document);
    this.draft.set(null);
    this.conflict.set(false);
    try {
      this.view.set(await this.engine.openSpaceDocument(document));
      this.failed.set(false);
    } catch {
      this.view.set(null);
      this.failed.set(true);
    }
  }
}
