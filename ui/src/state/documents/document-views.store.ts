import { Injectable, computed, inject, signal } from '@angular/core';
import type { DocumentViewAction } from '../../engine/bindings';
import { Engine } from '../../engine/engine.service';
import { EditorBridge } from '../writing/editor-bridge';
import { openInEditor, type ParagraphHost } from '../writing/paragraph-host';
import { EngineWritesStore } from '../writing/engine-writes.store';
import { EditorSessionStore } from '../writing/editor-session.store';
import { OpenWorkStore } from '../tree/open-work.store';

/** How a document of the work is seen: its Vista, or its text in the editor. */
export type DocumentMode = 'view' | 'text';

/** The key a document's mode is kept under: the practice guide, or a document of a work. */
export function modeKey(workId: string | null, documentId: string): string {
  return workId === null ? documentId : `${workId}/${documentId}`;
}

/**
 * The Vista of the work's documents (P19): which of Vista and Texto the author chose for each document while the app runs
 * (Vista until she chooses Texto), the paragraphs a view edits in place through the workspace's editor, and «Decidir» and
 * «Descartar», each one write of the open document through the engine's store.
 */
@Injectable({ providedIn: 'root' })
export class DocumentViewsStore {
  private readonly engine = inject(Engine);
  private readonly writes = inject(EngineWritesStore);
  private readonly session = inject(EditorSessionStore);
  private readonly openWork = inject(OpenWorkStore);
  private readonly bridge = inject(EditorBridge);
  private readonly modes = signal<ReadonlyMap<string, DocumentMode>>(new Map());

  /** The mode of a document: Vista unless the author chose Texto for it. */
  mode(key: string): DocumentMode {
    return this.modes().get(key) ?? 'view';
  }

  choose(key: string, mode: DocumentMode): void {
    this.modes.update((modes) => new Map(modes).set(key, mode));
  }

  /** The document of the work that is open, when what is open is one of them, with the key its mode is kept under. */
  readonly open = computed(() => {
    const work = this.openWork.work();
    const id = this.session.current()?.id;
    const document = work?.documents.find((candidate) => candidate.id === id);
    return work && document ? { workId: work.id, id: document.id, kind: document.kind, key: modeKey(work.id, document.id) } : null;
  });

  /** What the author chose in the bar for the open document: what was typed in Texto is saved before the Vista reads the text. */
  look(key: string, mode: DocumentMode): void {
    if (mode === 'view') void this.session.flushPending();
    this.choose(key, mode);
  }

  /** The paragraphs of the open document of the work, through the workspace's editor and its autosave. */
  readonly workParagraphs: ParagraphHost = {
    block: (blockId) => this.bridge.editor?.blockOf(blockId) ?? null,
    blocks: () => this.bridge.editor?.heldBlocks() ?? [],
    // While another change holds the editor the words wait in it, and are saved once it is free.
    open: (place, writer) => openInEditor(this.bridge.editor, place, writer, async () => (await this.session.untilEditorFree()) && this.session.flushPending()),
    editable: () => Boolean(this.bridge.editor) && this.session.editorFree() && !this.session.locked() && this.session.conflict() === null,
  };

  /**
   * «Decidir», «Descartar» or a dial on one paragraph of the open document: what is typed is saved first, the engine writes the
   * change over that revision, and the editor shows the document again from what was saved. False when nothing changed, which is
   * also what happens when the document was read again since the author `seen` the paragraph: its id may name another one by now.
   */
  async act(documentId: string, action: DocumentViewAction, seen: () => boolean): Promise<boolean> {
    const work = this.openWork.work();
    if (!work || !seen()) return false;
    let written = false;
    try {
      const done = await this.writes.changeSavedPart(documentId, async () => {
        const base = this.session.loaded()?.revision;
        if (base === undefined || !seen()) return;
        await this.engine.documentViewAction(work.id, documentId, base, action);
        written = true;
      });
      return done && written;
    } catch {
      return false;
    }
  }
}
