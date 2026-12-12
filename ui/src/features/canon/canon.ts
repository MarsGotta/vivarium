import { ChangeDetectionStrategy, Component, DestroyRef, effect, inject, input, resource, signal, untracked } from '@angular/core';
import { KiButton, KiEmptyState } from '@kimen/angular';
import { es, fill } from '../../copy/es';
import type { CanonSearchQuery } from '../../engine/bindings';
import { Engine } from '../../engine/engine.service';
import { emptyQuery, isAsked } from '../../rules/canon';
import { WorkStore } from '../../state/work.store';
import { CanonFinder } from './finder';
import { CanonList } from './list';
import { CanonReader, type Confirmation } from './reader';
import { CanonResults } from './results';

/** Canon: the work's transcripts and sources, to read and to search by who said what to whom and where. */
@Component({
  selector: 'vv-canon',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiButton, KiEmptyState, CanonFinder, CanonList, CanonReader, CanonResults],
  templateUrl: './canon.html',
  styleUrl: './canon.css',
})
export class WorkCanon {
  readonly workId = input.required<string>();

  private readonly engine = inject(Engine);
  private readonly work = inject(WorkStore);
  private readonly revision = signal(0);
  protected readonly copy = es.canon;
  protected readonly opened = signal<string | null>(null);
  protected readonly focus = signal<string | null>(null);
  protected readonly query = signal<CanonSearchQuery | null>(null);
  protected readonly notice = signal('');
  protected readonly importFailed = signal(false);
  protected readonly saveFailed = signal(false);
  protected readonly attributing = signal(false);
  protected readonly attributeMessage = signal('');
  /** The root whose lines the author asked for: the search then answers with the lines it speaks or is spoken to in. */
  private readonly rootAsked = signal<string | null>(null);

  protected readonly documents = resource({
    params: () => ({ work: this.workId(), revision: this.revision() }),
    loader: ({ params }) => this.engine.canonDocuments(params.work),
  });
  protected readonly document = resource({
    params: () => {
      const id = this.opened();
      return id ? { work: this.workId(), id, revision: this.revision() } : undefined;
    },
    loader: ({ params }) => this.engine.canonDocument(params.work, params.id),
  });
  protected readonly results = resource({
    params: () => {
      const asked = this.query();
      return asked ? { work: this.workId(), asked, root: this.rootAsked(), revision: this.revision() } : undefined;
    },
    loader: ({ params }) => params.root ? this.engine.rootCanon(params.work, params.root) : this.engine.canonSearch(params.work, params.asked),
  });

  /** The first document opens by itself; a root that asked for its lines opens the search. */
  private readonly starting = effect(() => {
    const documents = this.documents.hasValue() ? this.documents.value() : [];
    if (untracked(this.opened) === null && documents[0]) this.opened.set(documents[0].id);
  });
  private readonly requested = effect(() => {
    const asked = this.work.canonRequest();
    if (asked === null) return;
    this.work.canonRequest.set(null);
    this.rootAsked.set(asked.root);
    this.query.set({ ...emptyQuery(), speaker: asked.name });
  });
  private readonly destroyed = inject(DestroyRef);

  protected open(id: string): void {
    this.query.set(null);
    this.focus.set(null);
    this.opened.set(id);
  }

  protected openLine(target: { readonly document: string; readonly line: string }): void {
    this.query.set(null);
    this.opened.set(target.document);
    this.focus.set(target.line);
  }

  protected ask(query: CanonSearchQuery): void {
    this.rootAsked.set(null);
    this.query.set(isAsked(query) ? query : null);
  }

  protected clear(): void {
    this.rootAsked.set(null);
    this.query.set(null);
  }

  protected async importFile(file: { readonly name: string; readonly bytes: readonly number[] }): Promise<void> {
    this.importFailed.set(false);
    this.notice.set('');
    try {
      const made = await this.engine.importCanon(this.workId(), file.name, file.bytes);
      this.notice.set(fill(this.copy.imported, { title: made.document.title }));
      this.revision.update((value) => value + 1);
      this.query.set(null);
      this.opened.set(made.document.id);
    } catch {
      this.importFailed.set(true);
    }
  }

  protected async confirm(change: Confirmation): Promise<void> {
    const id = this.opened();
    if (!id) return;
    this.saveFailed.set(false);
    try {
      await this.engine.confirmCanonLine(this.workId(), { document: id, ...change });
      this.revision.update((value) => value + 1);
    } catch {
      this.saveFailed.set(true);
    }
  }

  protected async dismiss(line: string): Promise<void> {
    const id = this.opened();
    if (!id) return;
    try {
      await this.engine.dismissCanonProposal(this.workId(), id, line);
      this.revision.update((value) => value + 1);
    } catch {
      this.saveFailed.set(true);
    }
  }

  /** Asks the AI who speaks the lines nobody marks; its answer waits in the document for the author. */
  protected async attribute(): Promise<void> {
    const id = this.opened();
    if (!id || this.attributing()) return;
    this.attributing.set(true);
    this.attributeMessage.set('');
    try {
      const stage = await this.engine.attributeCanon(this.workId(), id);
      this.attributeMessage.set(stage === 'done' ? this.copy.attributeDone : this.copy.attributeFailed);
    } catch {
      this.attributeMessage.set(this.copy.attributeFailed);
    } finally {
      if (!this.destroyed.destroyed) {
        this.attributing.set(false);
        this.revision.update((value) => value + 1);
      }
    }
  }
}
