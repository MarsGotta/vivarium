import { ChangeDetectionStrategy, Component, computed, inject, linkedSignal, output, resource } from '@angular/core';
import { KiIcon, KiIconButton, KiTooltip } from '@kimen/angular';
import { es } from '../../../copy/es';
import type { WorkDocument } from '../../../engine/bindings';
import type { ViewName } from '../../../rules/shell/history';
import { Engine } from '../../../engine/engine.service';
import { documentName } from '../../../rules/documents/outline-views';
import { rowDayWords } from '../../../rules/phrases';
import { RootStore } from '../../../state/roots/root.store';
import { WorkViewsStore } from '../../../state/story/work-views.store';
import { WorkStore } from '../../../state/writing/work.store';
import { EditorSessionStore } from '../../../state/writing/editor-session.store';
import { OpenWorkStore } from '../../../state/tree/open-work.store';
import { CentreStore } from '../../../state/shell/centre.store';
import { NavigatorVistas } from './navigator-vistas';
import { DOCUMENT_ICONS, documentOf, TREE_PAGES, viewOpen } from './navigator-places';

/**
 * «Árbol», the whole work, at the top of the lateral (PropLateral): its pages (Semilla, Tono, the outline and Dónde estamos)
 * stay at hand whatever tab is chosen under them. A page the work has no file for has no row, and with none there is no block.
 */
@Component({
  selector: 'vv-navigator-tree',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiIcon, KiIconButton, KiTooltip, NavigatorVistas],
  template: `
    @if (pages().length || vistas.shown().length) {
      <div class="tree-pages" role="group" [attr.aria-label]="copy.tree">
        <div class="vv-side-h head">
          {{ copy.tree }}
          <ki-tooltip [label]="copy.treeTip" placement="bottom">
            <ki-icon-button variant="quaternary" size="xs" [label]="copy.treeHelp"><ki-icon name="circle-help" /></ki-icon-button>
          </ki-tooltip>
        </div>
        @for (page of pages(); track page.kind) {
          <button type="button" class="vv-row vv-row-link" [attr.data-document]="page.kind" [attr.aria-current]="isCurrent(page) ? 'page' : null" (click)="open(page)">
            <ki-icon [name]="icons[page.kind]" aria-hidden="true" /><span>{{ name(page) }}</span>
            @if (page.kind === 'whereWeAre' && written(); as when) {
              <span class="vv-row-meta">{{ when }}</span>
            }
          </button>
        }
        <vv-navigator-vistas (view)="view.emit($event)" />
      </div>
    }
  `,
  styleUrl: './navigator-mode.css',
  styles: `
    .tree-pages { flex: none; display: flex; flex-direction: column; gap: 1px; padding: 6px 10px 8px; border-bottom: 1px solid var(--vv-line); }
    .head { position: static; margin-top: 0; }
  `,
})
export class NavigatorTree {
  private readonly store = inject(WorkStore);
  private readonly session = inject(EditorSessionStore);
  private readonly openWork = inject(OpenWorkStore);
  private readonly roots = inject(RootStore);
  private readonly centre = inject(CentreStore);
  private readonly engine = inject(Engine);
  protected readonly copy = es.navigator;
  protected readonly icons = DOCUMENT_ICONS;
  /** A place the lateral opened, so that any view standing in the centre gives way to it. */
  readonly opened = output<void>();
  /** A view of «Vistas» to open in the centre. */
  readonly view = output<ViewName>();
  protected readonly vistas = inject(WorkViewsStore);
  protected readonly pages = computed(() => TREE_PAGES.map((kind) => documentOf(this.openWork, kind)).filter((page) => page !== null));

  /** When «Dónde estamos» was written: read again as the author goes from place to place, since a close rewrites it. */
  private readonly facts = resource({
    params: () => {
      const work = this.openWork.work();
      return work && documentOf(this.openWork, 'whereWeAre') ? { work: work.id, place: this.session.current()?.id ?? null } : undefined;
    },
    loader: async ({ params }) => {
      const [resume, now] = await Promise.all([this.engine.resume(params.work), this.engine.clockNow()]);
      return { work: params.work, written: resume.whereWeAre ? rowDayWords(resume.whereWeAre.at, now) : null };
    },
  });
  /** What was last read, kept while it is read again so that the row does not blink. */
  private readonly lastFacts = linkedSignal<{ work: string; written: string | null } | null, { work: string; written: string | null } | null>({
    source: () => (this.facts.hasValue() ? this.facts.value() : null),
    computation: (read, before) => read ?? before?.value ?? null,
  });
  /** «hoy», «ayer», «hace 3 días» or the date, beside «Dónde estamos». */
  protected readonly written = computed(() => {
    const read = this.lastFacts();
    return read && read.work === this.openWork.id() ? read.written : null;
  });

  /** The page's name: the outline's is its kit's word, or the author's (P19). */
  protected name(page: WorkDocument): string {
    return page.kind === 'outline' ? documentName(this.openWork.work()?.documents, 'outline') : es.documents[page.kind];
  }

  /** Whether the page is the place the author is in: it is open in the editor, with no view, page or root over it. */
  protected isCurrent(page: WorkDocument): boolean {
    const { notebookOpen, templates, view } = this.roots;
    const covered = notebookOpen() || templates() || view() || viewOpen(this.centre) || this.centre.taken();
    return !covered && this.session.current()?.id === page.id;
  }

  protected open(page: WorkDocument): void {
    void this.store.openBranch(page.id).then(() => this.opened.emit());
  }
}
