import { Injectable, inject, signal } from '@angular/core';
import type { ViewDocument, ViewMarksOutcome } from '../../engine/bindings';
import { Engine } from '../../engine/engine.service';

/** How the last run of «Preparar para la vista» ended, for the document it was about. */
export interface ViewMarksEnd {
  /** The document, as `viewMarksKey` names it. */
  readonly key: string;
  /** What the engine said, or null when the run could not start. */
  readonly outcome: ViewMarksOutcome | null;
}

/** The same document, whatever object names it. */
export function viewMarksKey(document: ViewDocument | null): string {
  if (!document) return '';
  return document.kind === 'work' ? `work:${document.workId}:${document.id}` : 'practiceGuide';
}

/**
 * The run of «Preparar para la vista» outlives the Vista that started it: the author may turn to «Texto» and back, or open
 * another page, while the AI reads. Whichever Vista of the document is on screen shows that it runs, offers «Detener», and
 * reads the proposals again with how the run ended.
 */
@Injectable({ providedIn: 'root' })
export class ViewMarksStore {
  private readonly engine = inject(Engine);
  /** The document a run is preparing, while it runs. */
  readonly running = signal<string | null>(null);
  /** How the last run ended. */
  readonly ended = signal<ViewMarksEnd | null>(null);

  /** Asks the AI for the marks `document` lacks; one run at a time. */
  async run(document: ViewDocument): Promise<void> {
    const key = viewMarksKey(document);
    if (this.running() !== null || key === '') return;
    this.running.set(key);
    let outcome: ViewMarksOutcome | null = null;
    try {
      outcome = await this.engine.runViewMarks(document);
    } catch {
      outcome = null;
    }
    this.running.set(null);
    this.ended.set({ key, outcome });
  }

  /** Writes a proposed paragraph in its document. */
  accept(document: ViewDocument, id: string): Promise<void> {
    return this.engine.acceptParagraphProposal(document, id);
  }

  /** Sets a proposed paragraph aside; it is not offered again for the same text, unless it no longer fitted the document. */
  dismiss(document: ViewDocument, id: string): Promise<void> {
    return this.engine.dismissParagraphProposal(document, id);
  }

  /** The AI's example of one head of the Tono. */
  example(document: ViewDocument, block: number): Promise<ViewMarksOutcome> {
    return this.engine.runHeadExample(document, block);
  }

  /** Stops the run; what it already proposed stays. */
  async stop(): Promise<void> {
    try {
      await this.engine.stopViewMarks();
    } catch {
      // The run ends by itself; nothing else to do.
    }
  }
}
