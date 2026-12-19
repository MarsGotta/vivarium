import { Injectable, inject, signal } from '@angular/core';
import type { BlockEdit, GuideViewAction, PracticeGuide, SpaceDocument, SpaceDocumentView } from '../engine/bindings';
import { EngineError } from '../engine/client';
import { Engine } from '../engine/engine.service';
import { AUTOSAVE_MS } from '../rules/autosave';

/**
 * The author's practice guide and its log: two documents of the author space, outside any work. The screen that
 * shows them is opened from the navigator's foot, and from the library and the close, which call `show`.
 * It opens in the editor like any document: what is typed is saved as edits of its blocks two seconds after the last key, and when the screen is left.
 */
@Injectable({ providedIn: 'root' })
export class PracticeStore {
  private readonly engine = inject(Engine);
  private timer: ReturnType<typeof setTimeout> | undefined;
  private saving: Promise<void> = Promise.resolve();
  private editor: { edits: () => BlockEdit[]; acknowledge: (edits: readonly BlockEdit[]) => void } | null = null;
  private changes = 0;

  /** Whether the screen of the documents is open. */
  readonly open = signal(false);
  readonly document = signal<SpaceDocument>('practiceGuide');
  readonly view = signal<SpaceDocumentView | null>(null);
  /** Whether the author typed what the file does not hold yet. */
  readonly dirty = signal(false);
  /** Counts the times the document was read: the editor shows its blocks again when it moves. */
  readonly loadSerial = signal(0);
  readonly failed = signal(false);
  /** The file changed outside while the author had text typed: they choose which to follow. */
  readonly conflict = signal(false);
  /** What the guide says the author practises now, for the library and the preparation. */
  readonly guide = signal<PracticeGuide | null>(null);

  /**
   * Opens a document of the space, the guide unless another is asked for. With the screen open already it moves to that
   * document the way `switchTo` does, and stays where it is when that one is shown.
   */
  async show(document: SpaceDocument = 'practiceGuide'): Promise<boolean> {
    if (this.open()) return this.switchTo(document);
    this.open.set(true);
    await this.load(document);
    return true;
  }

  /**
   * The author space changed: the document belongs to the folder it left, so the screen closes without writing into the
   * new one, and the guide is read again from there.
   */
  drop(): void {
    clearTimeout(this.timer);
    this.dirty.set(false);
    this.conflict.set(false);
    this.failed.set(false);
    this.view.set(null);
    this.open.set(false);
    void this.refreshGuide();
  }

  /** Reads what the guide says without opening its screen. */
  async refreshGuide(): Promise<void> {
    this.guide.set(await this.engine.practiceGuide().catch(() => null));
  }

  /**
   * Saves what is typed, then closes the screen. When the save fails or the file changed outside, the screen stays with
   * its notice, so that the typed words are not let go: the answer says whether it closed.
   */
  async hide(): Promise<boolean> {
    if (!await this.settle()) return false;
    this.open.set(false);
    void this.refreshGuide();
    return true;
  }

  /** Saves what is typed, then shows the other document; it stays on this one, with its notice, when the save fails. */
  async switchTo(document: SpaceDocument): Promise<boolean> {
    if (!await this.settle()) return false;
    if (document !== this.document() || !this.view()) await this.load(document);
    return true;
  }

  /**
   * Saves what is typed and says whether nothing is left unsaved. A key pressed while the save was on its way is saved
   * in a second pass. With no editor attached there is nothing it could still save.
   */
  private async settle(): Promise<boolean> {
    await this.flush();
    if (this.dirty() && !this.failed() && !this.conflict()) await this.flush();
    return !this.dirty() || this.editor === null;
  }

  /**
   * Changes the saved document through the engine, with what is typed saved first and the document read again after, so
   * that the editor shows what the file holds: what accepting a paragraph the AI proposed does. False when what is typed
   * could not be saved, and then nothing is changed.
   */
  async changeSaved(change: () => Promise<void>): Promise<boolean> {
    if (!await this.settle()) return false;
    try {
      await change();
    } finally {
      if (this.open()) await this.load(this.document());
    }
    return true;
  }

  /**
   * «Dar por asentado» or a tick of the list before publishing, from the guide's Vista or from Revisar: one write of the guide
   * through the engine over `base`, the bytes the view was read from, or over what the open guide saved last. What is typed
   * is saved first and the guide is read again after. False when nothing was written.
   */
  async guideAction(base: string, action: GuideViewAction): Promise<boolean> {
    let written = false;
    try {
      const done = await this.changeSaved(async () => {
        const revision = this.open() && this.document() === 'practiceGuide' ? (this.view()?.revision ?? base) : base;
        await this.engine.guideViewAction(revision, action);
        written = true;
      });
      return done && written;
    } catch {
      return false;
    }
  }

  async create(): Promise<void> {
    try {
      await this.engine.createSpaceDocument(this.document());
      await this.load(this.document());
    } catch {
      this.failed.set(true);
    }
  }

  /** The editor that shows the document: what it holds now as edits, and the receipt of a save it must know. */
  attach(editor: { edits: () => BlockEdit[]; acknowledge: (edits: readonly BlockEdit[]) => void }): () => void {
    this.editor = editor;
    return () => {
      if (this.editor === editor) this.editor = null;
    };
  }

  /** The author changed the text: it is saved a moment after the last key. */
  edited(): void {
    this.changes += 1;
    this.dirty.set(true);
    clearTimeout(this.timer);
    this.timer = setTimeout(() => void this.flush(), AUTOSAVE_MS);
  }

  /** Saves what is typed now. */
  flush(): Promise<void> {
    clearTimeout(this.timer);
    this.saving = this.saving.then(() => this.write(false));
    return this.saving;
  }

  /** The author chose the other program's text: what they typed is let go. */
  async followOutside(): Promise<void> {
    this.dirty.set(false);
    this.conflict.set(false);
    await this.load(this.document());
  }

  /** The author chose their own text: it is written over what the file holds now. */
  async keepMine(): Promise<void> {
    this.saving = this.saving.then(() => this.write(true));
    await this.saving;
  }

  private async write(keepMine: boolean): Promise<void> {
    const view = this.view();
    const editor = this.editor;
    if (!this.dirty() || !view || !editor || (this.conflict() && !keepMine)) return;
    const seen = this.changes;
    const edits = editor.edits();
    try {
      const receipt = await this.engine.saveSpaceDocumentEdits(view.document, edits, view.revision, keepMine);
      editor.acknowledge(edits);
      this.view.set({ ...view, revision: receipt.revision });
      this.failed.set(false);
      this.conflict.set(false);
      if (seen === this.changes) this.dirty.set(false);
      else this.edited();
    } catch (error) {
      if (error instanceof EngineError && error.code === 'externalEditConflict') this.conflict.set(true);
      else this.failed.set(true);
    }
  }

  private async load(document: SpaceDocument): Promise<void> {
    this.document.set(document);
    this.dirty.set(false);
    this.conflict.set(false);
    try {
      this.view.set(await this.engine.openSpaceDocument(document));
      this.loadSerial.update((serial) => serial + 1);
      this.failed.set(false);
    } catch {
      this.view.set(null);
      this.failed.set(true);
    }
  }
}
