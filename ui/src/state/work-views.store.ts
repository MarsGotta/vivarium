import { DestroyRef, Injectable, computed, effect, inject, linkedSignal, resource, signal, untracked } from '@angular/core';
import { showGoneLinks } from './gone-links';
import type { ViewKind, WorkViews } from '../engine/bindings';
import { Engine } from '../engine/engine.service';
import { viewName, viewNewsWords } from '../rules/work-views';
import { WorkStore } from './work.store';

/** How long the notice of a view that appeared stays, with its «Verla». */
const NOTICE = 8000;

/**
 * «Vistas» of the open work: which views have something to show, asked again whenever its tree, its roots or its files change,
 * and whether the line stands open, which each work remembers.
 */
@Injectable({ providedIn: 'root' })
export class WorkViewsStore {
  private readonly engine = inject(Engine);
  private readonly work = inject(WorkStore);
  private readonly revision = signal(0);
  private readonly data = resource({
    params: () => {
      const work = this.work.work();
      if (!work) return undefined;
      const roots = this.work.roots;
      const catalogue = roots.catalogue.hasValue() ? roots.catalogue.value() : null;
      return { work: work.id, tree: work, catalogue, root: roots.view(), place: this.work.current()?.id, revision: this.revision() };
    },
    loader: async ({ params }) => ({ work: params.work, views: await this.engine.workViews(params.work) }),
  });
  /** What was last read, kept while it is read again so that nothing blinks. */
  private readonly read = linkedSignal<{ work: string; views: WorkViews } | null, { work: string; views: WorkViews } | null>({
    source: () => (this.data.hasValue() ? this.data.value() : null),
    computation: (next, before) => next ?? before?.value ?? null,
  });
  private readonly views = computed(() => {
    const read = this.read();
    return read && read.work === this.work.work()?.id ? read.views : null;
  });
  readonly shown = computed<readonly ViewKind[]>(() => this.views()?.shown ?? []);
  readonly materialName = computed(() => this.views()?.materialName ?? '');
  readonly materialCount = computed(() => this.views()?.materialCount ?? null);
  readonly datedRoots = computed(() => this.views()?.datedRoots ?? 0);
  readonly knowingRoots = computed(() => this.views()?.knowingRoots ?? 0);
  readonly open = linkedSignal(() => this.views()?.open ?? false);
  /** «Añadir material…» was asked for: the material's view opens its box. */
  readonly adding = signal(false);
  /** The view that just appeared, while its notice stands. */
  readonly notice = signal<{ readonly view: ViewKind; readonly text: string } | null>(null);
  /** The things the work keeps, so that a link to one taken out reads as its words. */
  private readonly things = resource({
    params: () => {
      const work = this.work.work();
      return work ? { work: work.id, revision: this.revision() } : undefined;
    },
    loader: ({ params }) => this.engine.canonDocuments(params.work),
  });
  private readonly unlinking = effect(() => {
    if (this.things.hasValue()) showGoneLinks(this.things.value().map((thing) => thing.id));
  });
  private timer: ReturnType<typeof setTimeout> | undefined;

  private readonly telling = effect(() => {
    const views = this.views();
    const work = this.work.work()?.id;
    if (views?.news && work) untracked(() => this.tell(work, views));
  });

  constructor() {
    const destroyed = inject(DestroyRef);
    destroyed.onDestroy(() => clearTimeout(this.timer));
    void this.listen(destroyed);
  }

  private async listen(destroyed: DestroyRef): Promise<void> {
    const changed = (work: string): void => {
      if (work === this.work.work()?.id) this.reload();
    };
    // A root another program wrote is told by its name, and a line it drew by the graph.
    for (const subscribe of [this.engine.onGraphChanged, this.engine.onMentionRulesChanged]) {
      const stop = await subscribe(changed).catch(() => undefined);
      if (stop) destroyed.onDestroy(stop);
    }
  }

  reload(): void {
    this.revision.update((value) => value + 1);
  }

  toggle(): void {
    const work = this.work.work()?.id;
    if (!work) return;
    const open = !this.open();
    this.open.set(open);
    void this.engine.rememberViews(work, open, false).catch(() => undefined);
  }

  name(kind: ViewKind): string {
    return viewName(kind, this.materialName());
  }

  dismiss(): void {
    clearTimeout(this.timer);
    this.notice.set(null);
  }

  private tell(work: string, views: WorkViews): void {
    if (!views.news || this.notice()) return;
    this.notice.set({ view: views.news.view, text: viewNewsWords(views.news, views.materialName) });
    void this.engine.rememberViews(work, null, true).catch(() => undefined);
    this.timer = setTimeout(() => this.notice.set(null), NOTICE);
  }
}
