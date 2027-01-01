import { DestroyRef, Injectable, computed, effect, inject, linkedSignal, resource, signal, untracked } from '@angular/core';
import { showGoneLinks } from '../writing/gone-links';
import type { ViewKind, WorkViews } from '../../engine/bindings';
import { Engine } from '../../engine/engine.service';
import { listenTo } from '../../rules/listen-to';
import { viewName, viewNewsWords } from '../../rules/story/work-views';
import { RootStore } from '../roots/root.store';
import { RootCatalogueStore } from '../roots/root-catalogue.store';
import { EditorSessionStore } from '../writing/editor-session.store';
import { OpenWorkStore } from '../tree/open-work.store';
import { Notices } from '../base/notices.store';
import { es } from '../../copy/es';

/**
 * «Vistas» of the open work: which views have something to show, asked again whenever its tree, its roots or its files change,
 * and whether the line stands open, which each work remembers.
 */
@Injectable({ providedIn: 'root' })
export class WorkViewsStore {
  private readonly engine = inject(Engine);
  private readonly session = inject(EditorSessionStore);
  private readonly openWork = inject(OpenWorkStore);
  private readonly roots = inject(RootStore);
  private readonly rootList = inject(RootCatalogueStore);
  private readonly revision = signal(0);
  private readonly data = resource({
    params: () => {
      const work = this.openWork.work();
      if (!work) return undefined;
      const roots = this.roots;
      const list = this.rootList.catalogue;
      const catalogue = list.hasValue() ? list.value() : null;
      return { work: work.id, tree: work, catalogue, root: roots.view(), place: this.session.current()?.id, revision: this.revision() };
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
    return read && read.work === this.openWork.id() ? read.views : null;
  });
  readonly shown = computed<readonly ViewKind[]>(() => this.views()?.shown ?? []);
  readonly materialName = computed(() => this.views()?.materialName ?? '');
  readonly materialCount = computed(() => this.views()?.materialCount ?? null);
  readonly datedRoots = computed(() => this.views()?.datedRoots ?? 0);
  readonly knowingRoots = computed(() => this.views()?.knowingRoots ?? 0);
  readonly open = linkedSignal(() => this.views()?.open ?? false);
  /** «Añadir material…» was asked for: the material's view opens its box. */
  readonly adding = signal(false);
  private readonly notices = inject(Notices);
  /** How «Verla» opens a view: the screen that holds the views sets it. */
  opener: ((view: ViewKind) => void) | null = null;
  /** The reading of the views whose news has been said. */
  private told: WorkViews | null = null;
  /** The things the work keeps, so that a link to one taken out reads as its words. */
  private readonly things = resource({
    params: () => {
      const work = this.openWork.work();
      return work ? { work: work.id, revision: this.revision() } : undefined;
    },
    loader: ({ params }) => this.engine.canonDocuments(params.work),
  });

  constructor() {
    effect(() => {
      if (this.things.hasValue()) showGoneLinks(this.things.value().map((thing) => thing.id));
    });
    effect(() => {
      const views = this.views();
      const work = this.openWork.id();
      // Nobody asked for this one: it waits for a notice that stands to go, with whatever it offers.
      const free = this.notices.shown() === null;
      if (views?.news && work && free) untracked(() => this.tell(work, views));
    });
    const destroyed = inject(DestroyRef);
    const changed = (work: string): void => {
      if (work === this.openWork.id()) this.reload();
    };
    // A root another program wrote is told by its name, and a line it drew by the graph.
    void listenTo(destroyed, this.engine.onGraphChanged, changed);
    void listenTo(destroyed, this.engine.onMentionRulesChanged, changed);
  }

  reload(): void {
    this.revision.update((value) => value + 1);
  }

  toggle(): void {
    const work = this.openWork.id();
    if (!work) return;
    const open = !this.open();
    this.open.set(open);
    void this.engine.rememberViews(work, open, false).catch(() => undefined);
  }

  name(kind: ViewKind): string {
    return viewName(kind, this.materialName());
  }

  private tell(work: string, views: WorkViews): void {
    if (!views.news || views === this.told) return;
    this.told = views;
    const view = views.news.view;
    const action = { label: es.navigator.see, run: () => this.opener?.(view) };
    this.notices.say({ text: viewNewsWords(views.news, views.materialName), action });
    void this.engine.rememberViews(work, null, true).catch(() => undefined);
  }
}
