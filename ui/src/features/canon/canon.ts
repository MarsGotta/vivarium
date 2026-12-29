import { ChangeDetectionStrategy, Component, computed, DestroyRef, effect, inject, input, linkedSignal, output, resource, signal, untracked } from '@angular/core';
import { KiButton, KiEmptyState, KiIcon } from '@kimen/angular';
import { es, fill } from '../../copy/es';
import type { CanonSearchQuery, MaterialUse } from '../../engine/bindings';
import { Engine } from '../../engine/engine.service';
import { canonName, countText, emptyQuery, isAsked, linesText } from '../../rules/canon';
import { headerOf, isMaterial, linkFrom, pathOfDocument, sourceWords } from '../../rules/material';
import { mediaUrl } from '../../engine/media';
import { AddToRoot } from '../../state/add-to-root.store';
import { Toast } from '../../shared/toast';
import { MaterialAdd } from './add';
import { CanonHead } from './head';
import { MaterialUsed } from './used-in';
import { ConnectionsStore } from '../../state/connections.store';
import { WorkViewsStore } from '../../state/work-views.store';
import { WorkStore } from '../../state/work.store';
import { CanonFinder } from './finder';
import { CanonList } from './list';
import type { Confirmation } from './line-editor';
import { CanonReader, type LineAction } from './reader';
import { CanonResults } from './results';
import { CanonVersions } from './versions';
import { Wait } from '../../shared/wait';

/** Where the card stands: by the selected words, else by what holds the keyboard. */
function chosenBox(): DOMRect {
  const selection = window.getSelection();
  const words = selection?.rangeCount ? selection.getRangeAt(0).getBoundingClientRect() : null;
  return words?.width ? words : window.document.activeElement?.getBoundingClientRect() ?? new DOMRect(200, 200, 0, 24);
}

/** Canon: the work's transcripts and sources, to read and to search by who said what to whom and where. */
@Component({
  selector: 'vv-canon',
  host: { '(keydown.escape)': 'detail.set(false)', '(keydown.meta.enter)': 'goToUse($event)' },
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiButton, KiEmptyState, KiIcon, CanonHead, CanonFinder, CanonList, CanonReader, CanonResults, CanonVersions, Wait, MaterialAdd, MaterialUsed, Toast],
  templateUrl: './canon.html',
  styleUrl: './canon.css',
})
export class WorkCanon {
  readonly workId = input.required<string>();
  readonly openRoot = output<string>();
  readonly openPart = output<string>();

  private readonly engine = inject(Engine);
  private readonly work = inject(WorkStore);
  private readonly revision = signal(0);
  protected readonly views = inject(WorkViewsStore);
  protected readonly copy = es.canon;
  protected readonly material = es.material;
  private readonly roots = inject(AddToRoot);
  protected readonly revisions = this.revision;
  protected readonly gone = signal<{ readonly id: string; readonly text: string; readonly undo: boolean } | null>(null);
  private readonly offlineKept = signal(false);
  protected readonly offline = this.offlineKept.asReadonly();
  /** What «Citar en …» calls the open text: its number, or its name when it has none; empty when nothing takes a quote. */
  protected readonly citeName = computed(() => {
    const current = this.work.current();
    return current && !this.work.locked() ? current.label.split(' · ')[0] ?? current.label : '';
  });
  /** The view goes by «Material», or by the name the work gives it; each has its board. */
  protected readonly ofMaterial = computed(() => this.views.materialName() === this.material.viewName);
  protected readonly label = computed(() => fill(this.copy.label, { name: this.views.materialName() }));
  protected readonly opened = signal<string | null>(null);
  protected readonly focus = signal<string | null>(null);
  protected readonly query = signal<CanonSearchQuery | null>(null);
  protected readonly notice = signal('');
  protected readonly importFailed = signal(false);
  protected readonly saveFailed = signal(false);
  protected readonly attributing = signal(false);
  /** Whether the open document's versions are shown in place of its text. */
  protected readonly versionsOpen = signal(false);
  protected readonly attributeMessage = signal('');
  private readonly connections = inject(ConnectionsStore);
  /** Without an AI, «Atribuir con la IA» is dimmed and says how to connect one, as the bar's AI actions do (fix pass T8). */
  protected readonly aiTag = es.branchMenu.noAi;
  protected readonly noAi = computed(() => (this.connections.anyConnected() ? null : es.branchMenu.needsAi));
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

  /** The open document's own names: a thing of the material says what it is, a transcript of the canon how much is attributed. */
  protected readonly header = computed(() => {
    const document = this.document.hasValue() ? this.document.value().document : null;
    if (!document) return '';
    if (isMaterial(document.id)) return headerOf(document);
    return fill(this.copy.header, { name: this.views.materialName(), lines: linesText(document.lines), attributed: countText(document.attributed) });
  });
  protected readonly heading = computed(() => {
    const document = this.document.hasValue() ? this.document.value().document : null;
    if (!document) return '';
    return isMaterial(document.id) ? document.title : canonName(document.title, this.copy).heading;
  });
  /** The detail at the right, closed by hand or with esc until another thing is chosen. */
  protected readonly detail = linkedSignal({ source: () => this.opened(), computation: () => true });
  protected readonly isThing = computed(() => this.document.hasValue() && isMaterial(this.document.value().document.id));
  protected readonly kind = computed(() => (this.document.hasValue() ? this.document.value().document.kind : null));
  protected readonly pictures = computed(() => {
    const document = this.document.hasValue() ? this.document.value().document : null;
    if (document?.kind !== 'image') return [];
    return document.pictures.map((picture) => mediaUrl(this.workId(), document.id, picture.slice(document.id.lastIndexOf('/') + 1)));
  });
  protected readonly unattributed = computed(() => {
    const document = this.document.hasValue() ? this.document.value().document : null;
    return !!document && document.attributed < document.lines;
  });
  protected readonly speakers = computed(() => {
    const lines = this.document.hasValue() ? this.document.value().lines : [];
    return [...new Set(lines.flatMap((line) => (line.speaker ? [line.speaker] : [])))];
  });
  /** A PDF with no words in any page is a scan: it is seen, and it says it cannot be searched. */
  protected readonly scanned = computed(() => {
    const view = this.document.hasValue() ? this.document.value() : null;
    return !!view && view.document.pages !== null && view.lines.length === 0;
  });
  /** A web page whose text did not come yet. */
  protected readonly waiting = computed(() => this.kind() === 'web' && this.document.hasValue() && this.document.value().lines.length === 0);
  /** What the open thing has to say of itself before its words. */
  protected readonly notes = computed(() => [
    this.kind() === 'web' && !this.waiting() ? this.material.webKept : '',
    this.waiting() || this.offline() ? this.material.offline : '',
    this.scanned() ? this.material.scanned : '',
  ].filter(Boolean));
  /** How many lines answer the search, said in the field while one is asked. */
  /** The trail ends with the open document's heading (PropCanon «Raíces / Canon / Temporada 1 · Episodio 1»). */
  private readonly place = effect(() => {
    const heading = this.heading();
    untracked(() => this.work.canonPlace.set(heading));
  });
  private readonly leaving = inject(DestroyRef).onDestroy(() => this.work.canonPlace.set(''));
  /** How many lines the field stands for: those that answer the search, or those of the open document («1.373 líneas»). */
  protected readonly resultCount = computed(() => {
    const found = this.query() && this.results.hasValue() ? this.results.value() : null;
    if (found) return linesText(found.total);
    return this.document.hasValue() && !this.isThing() ? linesText(this.document.value().document.lines) : '';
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
    if ('document' in asked) {
      untracked(() => {
        this.open(asked.document);
        this.focus.set(asked.line ?? null);
      });
      return;
    }
    this.rootAsked.set(asked.root);
    this.query.set({ ...emptyQuery(), speaker: asked.name });
  });
  private readonly destroyed = inject(DestroyRef);
  protected readonly adding = this.views.adding;
  protected readonly empty = computed(() => this.documents.hasValue() && !this.documents.value().length);

  protected open(id: string): void {
    this.versionsOpen.set(false);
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
    // What is asked of an open interview is asked of it alone.
    const spoken = this.isThing() && ['interview', 'transcript'].includes(this.kind() ?? '');
    this.query.set(isAsked(query) ? { ...query, document: spoken ? this.opened() : query.document } : null);
  }

  protected clear(): void {
    this.rootAsked.set(null);
    this.query.set(null);
  }

  protected added(id: string): void {
    this.revision.update((value) => value + 1);
    this.views.reload();
    this.open(id);
  }

  protected removed(gone: { readonly id: string; readonly title: string; readonly undo: boolean }): void {
    this.opened.set(null);
    this.revision.update((value) => value + 1);
    this.views.reload();
    this.gone.set({ id: gone.id, undo: gone.undo, text: fill(this.material.removed, { title: gone.title }) });
  }

  protected async takeBack(): Promise<void> {
    const gone = this.gone();
    this.gone.set(null);
    if (!gone?.undo) return;
    await this.engine.restoreMaterial(this.workId(), gone.id).catch(() => this.saveFailed.set(true));
    this.added(gone.id);
  }

  protected async lineAction({ action, line }: LineAction): Promise<void> {
    if (!this.document.hasValue()) return;
    const { document, scenes } = this.document.value();
    const source = sourceWords(isMaterial(document.id) ? document.title : this.heading(), line, scenes, document.pages !== null);
    if (action === 'cite') return this.quote(line.text, source, `${pathOfDocument(document.id)}#${line.id}`);
    if (action === 'copy') return void navigator.clipboard?.writeText(line.text).catch(reportError);
    if (action === 'root') return this.keep(line.text, document.id, source);
    await this.engine.underlineMaterial(this.workId(), document.id, line.id, !document.underlined.includes(line.id)).catch(() => this.saveFailed.set(true));
    this.revision.update((value) => value + 1);
  }

  private quote(words: string, source: string, target: string): void {
    const current = this.work.current();
    if (!current) return;
    const [path, anchor] = target.split('#');
    this.work.quoteRequest.set({ words, source, path: linkFrom(current.id, path ?? target, anchor ?? '') });
  }

  private keep(words: string, id: string, title: string): void {
    const { top, left, bottom } = chosenBox();
    void this.roots.open({ words, from: 'canon', path: pathOfDocument(id), title, anchor: { top, left, bottom } });
  }

  /** A name in «Quién habla»: joined to a root by keeping it there. */
  protected join(name: string, element: HTMLElement): void {
    if (!this.document.hasValue()) return;
    const { document } = this.document.value();
    const { top, left, bottom } = element.getBoundingClientRect();
    void this.roots.open({ words: name, from: 'canon', path: pathOfDocument(document.id), title: document.title, anchor: { top, left, bottom } });
  }

  protected openUse(use: MaterialUse): void {
    (use.root ? this.openRoot : this.openPart).emit(use.id);
  }

  /** ⌘↵: opens the root or goes to the text the chosen use names, or the first that uses what is open. */
  protected async goToUse(event: Event): Promise<void> {
    const id = this.opened();
    if (!id || !isMaterial(id)) return;
    event.preventDefault();
    const chosen = (event.target as HTMLElement).closest<HTMLElement>('[data-use]')?.dataset['use'];
    const uses = await this.engine.materialUsage(this.workId(), id).catch(() => []);
    const use = uses.find((item) => item.id === chosen) ?? uses[0];
    if (use) this.openUse(use);
  }

  protected openPage(): void {
    const id = this.opened();
    if (id) void this.engine.openMaterialPage(this.workId(), id).catch(() => this.saveFailed.set(true));
  }

  protected async keepAgain(): Promise<void> {
    const id = this.opened();
    if (!id) return;
    this.offlineKept.set(false);
    try {
      const kept = await this.engine.keepMaterialAgain(this.workId(), id);
      this.offlineKept.set(!kept);
      this.revision.update((value) => value + 1);
    } catch {
      this.saveFailed.set(true);
    }
  }

  /** A version was put back: the document is read again, and the screen returns to its text. */
  protected restored(): void {
    this.versionsOpen.set(false);
    this.revision.update((value) => value + 1);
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
    if (!id || this.attributing() || this.noAi()) return;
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
