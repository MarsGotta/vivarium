import { Injectable, computed, inject, linkedSignal } from '@angular/core';
import type { BranchView } from '../../engine/bindings';
import type { Place, ViewName, ViewPlace } from '../../rules/shell/history';
import { OpenWorkStore } from '../tree/open-work.store';
import { RootStore } from '../roots/root.store';
import { TemplatesStore } from '../roots/templates.store';
import { EditorSessionStore } from '../writing/editor-session.store';
import { ResumeStore } from '../writing/resume.store';
import { WorkStore } from '../writing/work.store';
import { AuthorPages } from './author-pages';
import { ViewMemory } from './view-memory';

/** The close of a part's cycle, which takes the centre until she finishes it or goes elsewhere. */
export interface Closing {
  readonly workId: string;
  readonly branch: BranchView;
  readonly justPublished: boolean;
}

/** What stands over the writing. */
type Over = ViewPlace | { readonly kind: 'close'; readonly close: Closing };

/** The view with nothing asked of it: the two that can be asked are each their own kind of place. */
const viewPlace = (view: ViewName): ViewPlace => ({ kind: 'view', view } as ViewPlace);

const isMetrics = (view: ViewName | null): boolean => view === 'metrics-roots' || view === 'metrics-craft';

/**
 * What stands in the centre of the window and the way there. Over the writing stands one thing at a time, so that opening one is
 * leaving the other, and a page of the author's takes its place. The writing stays under it, with its text and what is not saved
 * yet. Each visit of a work starts with the writing in sight.
 */
@Injectable({ providedIn: 'root' })
export class CentreStore {
  private readonly open = inject(OpenWorkStore);
  private readonly pages = inject(AuthorPages);
  private readonly session = inject(EditorSessionStore);
  private readonly roots = inject(RootStore);
  private readonly templates = inject(TemplatesStore);
  private readonly work = inject(WorkStore);
  private readonly resume = inject(ResumeStore);
  private readonly memory = inject(ViewMemory);
  private readonly standing = linkedSignal<string, Over | null>({ source: () => `${this.open.visits()} ${this.pages.arrivals()}`, computation: () => null });
  /** The view in the centre, or null. */
  readonly view = computed(() => {
    const over = this.standing();
    return over?.kind === 'view' ? over.view : null;
  });
  /** The close of a cycle in the centre, or null. */
  readonly closing = computed(() => {
    const over = this.standing();
    return over?.kind === 'close' ? over.close : null;
  });
  /** The root the map is asked to stand around, until the map takes it. */
  readonly mapRoot = computed(() => {
    const over = this.standing();
    return over?.kind === 'view' && over.view === 'map' ? over.root ?? null : null;
  });
  /** The lines the canon is asked to open at, until the canon takes them. */
  readonly canonLines = computed(() => {
    const over = this.standing();
    return over?.kind === 'view' && over.view === 'canon' ? over.lines ?? null : null;
  });
  /** Whether something stands over the writing. */
  readonly covered = computed(() => this.standing() !== null);
  /** Where she is, as «Atrás» remembers it: a view, the Cuaderno, the templates, a root or the branch in the editor. */
  readonly place = computed<Place | null>(() => {
    const view = this.view();
    if (view) return { kind: 'view', view };
    if (this.roots.notebookOpen()) return { kind: 'notebook', section: this.roots.notebookSection() };
    const templates = this.roots.templates();
    if (templates) return { kind: 'templates', id: templates.editing };
    const root = this.roots.view()?.summary.id;
    if (root) return { kind: 'root', id: root };
    const branch = this.session.current()?.id;
    return branch ? { kind: 'branch', id: branch } : null;
  });
  /** Whether the close in the centre is of the part that is open: the lateral keeps the part marked then (Cierre). */
  readonly closingCurrent = computed(() => {
    const closing = this.closing()?.branch.id;
    return closing !== undefined && closing === this.session.current()?.id && !this.roots.active();
  });
  /**
   * Whether something stands in place of what she was writing, a page of the author's too: the lateral then marks only that
   * view's entry, or none when it has no entry (PropLateral: one selected row).
   */
  readonly taken = computed(() => (this.pages.open() || this.covered()) && !this.closingCurrent());
  private readonly narrowed = linkedSignal({ source: this.view, computation: () => '' });
  /** The chapter the timeline is narrowed to, as the timeline says it; '' for the whole work. */
  readonly scope = this.narrowed.asReadonly();

  /**
   * Goes to `place`. False when it is not there any more, and the view that was over the writing is gone: nothing says so, as
   * what is not a view is only gone to on the way back, never by its name.
   */
  async goTo(place: Place): Promise<boolean> {
    if (place.kind !== 'view') this.uncover();
    if (place.kind === 'branch') return this.work.tryOpenBranch(place.id);
    if (place.kind === 'root') return this.work.tryOpenRoot(place.id);
    if (place.kind === 'templates') return this.templates.tryOpen(place.id);
    if (place.kind === 'view') await this.goToView(place);
    else await this.work.openNotebook(null, place.section);
    return true;
  }

  /** What a button that stands pressed does: the view it opened goes when it is pressed again. */
  async toggle(view: ViewName): Promise<void> {
    const current = this.view();
    if (current === view || (isMetrics(view) && isMetrics(current))) this.uncover();
    else await this.goToView(viewPlace(view));
  }

  /**
   * The writing takes the centre again: views, pages, a root, the Cuaderno and the templates give way. With no part open yet the
   * form of a new root stays, and what opening the work offered to go on with is taken.
   */
  backToText(): void {
    if (this.pages.open()) void this.pages.closeAll();
    this.uncover();
    const open = this.session.loaded() !== null;
    if (!open && this.resume.offered()) this.resume.follow();
    else if (this.roots.active() && (open || this.roots.draft() === null)) void this.work.backToText();
  }

  /** The view takes the centre at once, as it was left: a tab of the metrics, or what leads there from the panel. */
  show(view: ViewName): void {
    this.put(viewPlace(view));
  }

  showClose(close: Closing): void {
    this.put({ kind: 'close', close });
  }

  /** What stood over the writing goes: the writing is in sight again. */
  uncover(): void {
    this.standing.set(null);
  }

  /** The view in the centre has taken what it was asked to show. */
  answered(): void {
    const view = this.view();
    if (view) this.standing.set(viewPlace(view));
  }

  narrowTo(scope: string): void {
    this.narrowed.set(scope);
  }

  /**
   * A view over the place, once what was typed is saved; the metrics count what is typed and not saved yet, so they open without
   * waiting for that. One that arrives anew starts as if never seen; between the two pages of the metrics nothing starts again.
   */
  private async goToView(place: ViewPlace): Promise<void> {
    const { view } = place;
    const current = this.view();
    if (current !== view && !(isMetrics(view) && isMetrics(current))) {
      if (!isMetrics(view) && !await this.session.flushPending()) return;
      for (const name of isMetrics(view) ? (['metrics-roots', 'metrics-craft'] as const) : [view]) this.memory.forget(name);
    }
    this.put(place);
  }

  /** The author's page gives way to what takes the centre; the guide saves first, and stays with its notice when it cannot. */
  private put(over: Over): void {
    this.standing.set(over);
    if (this.pages.open()) void this.pages.closeAll();
  }
}
