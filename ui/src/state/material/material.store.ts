import { Injectable, inject } from '@angular/core';
import type { CanonDocumentView, ReviewStage } from '../../engine/bindings';
import { Engine } from '../../engine/engine.service';

/** What the author does with the material and the canon of a work: each thing is written by the engine, in its own file. */
@Injectable({ providedIn: 'root' })
export class MaterialStore {
  private readonly engine = inject(Engine);

  add(workId: string, name: string, file: File): Promise<string> {
    return this.engine.addMaterial(workId, name, file);
  }

  /** Several pictures as one thing: all of them, or none. */
  addPictures(workId: string, title: string, files: readonly File[]): Promise<string> {
    return this.engine.addMaterialPictures(workId, title, files);
  }

  addLink(workId: string, link: string): Promise<string> {
    return this.engine.addMaterialLink(workId, link);
  }

  /** A web page whose text did not come is asked for again. False when it still does not come. */
  keepAgain(workId: string, id: string): Promise<boolean> {
    return this.engine.keepMaterialAgain(workId, id);
  }

  underline(workId: string, id: string, line: string, on: boolean): Promise<void> {
    return this.engine.underlineMaterial(workId, id, line, on);
  }

  remove(workId: string, id: string): Promise<void> {
    return this.engine.removeMaterial(workId, id);
  }

  restore(workId: string, id: string): Promise<void> {
    return this.engine.restoreMaterial(workId, id);
  }

  /** Who speaks a line and to whom, as the author says it. */
  confirmLine(workId: string, line: { readonly document: string; readonly line: string; readonly speaker: string | null; readonly addressee: string | null }): Promise<CanonDocumentView> {
    return this.engine.confirmCanonLine(workId, line);
  }

  dismissProposal(workId: string, document: string, line: string): Promise<CanonDocumentView> {
    return this.engine.dismissCanonProposal(workId, document, line);
  }

  /** Asks the AI who speaks the lines nobody marks; its answer waits in the document for the author. */
  attribute(workId: string, document: string): Promise<ReviewStage> {
    return this.engine.attributeCanon(workId, document);
  }

  restoreVersion(workId: string, document: string, versionId: string): Promise<CanonDocumentView> {
    return this.engine.restoreCanonVersion(workId, document, versionId);
  }
}
