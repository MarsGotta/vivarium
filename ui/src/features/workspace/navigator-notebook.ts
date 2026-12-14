import { ChangeDetectionStrategy, Component, computed, inject, output, resource } from '@angular/core';
import { KiIcon } from '@kimen/angular';
import { es } from '../../copy/es';
import type { NotebookSection, WorkDocument } from '../../engine/bindings';
import { Engine } from '../../engine/engine.service';
import type { ViewName } from '../../rules/history';
import { dayWords } from '../../rules/phrases';
import { MetricsStore } from '../../state/metrics.store';
import { NotebookStore } from '../../state/notebook.store';
import { WorkStore } from '../../state/work.store';
import { WorkspaceViews } from '../../state/workspace-views';
import { DOCUMENT_ICONS, documentOf, isDocumentCurrent } from './navigator-places';

/** How many entries the section of decisions holds, or nothing when the work keeps none. */
function decisionCount(sections: readonly NotebookSection[]): number | null {
  return sections.find((section) => section.kind === 'decision')?.entries.length ?? null;
}

/** The mode Cuaderno of the lateral, as PropLateral draws it: where we are, the memory of the work and its follow-up. */
@Component({
  selector: 'vv-navigator-notebook',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiIcon],
  templateUrl: './navigator-notebook.html',
  styleUrl: './navigator-mode.css',
})
export class NavigatorNotebook {
  protected readonly store = inject(WorkStore);
  protected readonly views = inject(WorkspaceViews);
  protected readonly metrics = inject(MetricsStore);
  protected readonly copy = es.navigator;
  protected readonly documentNames = es.documents;
  protected readonly metricsCopy = es.metrics;
  protected readonly icons = DOCUMENT_ICONS;
  /** A view of the work the lateral asks the workspace to open in the centre. */
  readonly view = output<ViewName>();
  /** A place the lateral opened, so that any view standing in the centre gives way to it. */
  readonly opened = output<void>();
  private readonly engine = inject(Engine);

  private readonly notebook = inject(NotebookStore);

  /**
   * What the rows say beside their names (PropLateral): when «Dónde estamos» was written, and how many decisions the work
   * keeps. Read once when the mode comes on screen; a row whose fact cannot be read says nothing.
   */
  private readonly facts = resource({
    params: () => {
      const work = this.store.work()?.id;
      return work ? { work } : undefined;
    },
    loader: async ({ params }) => {
      const [resume, now, notebook] = await Promise.all([this.engine.resume(params.work), this.engine.clockNow(), this.engine.notebook(params.work)]);
      return { written: resume.whereWeAre ? dayWords(resume.whereWeAre.at, now) : null, decisions: decisionCount(notebook.sections) };
    },
  });
  /** «hoy», «ayer», «hace 3 días» or the date: when «Dónde estamos» was last written. */
  protected readonly written = computed(() => (this.facts.hasValue() ? this.facts.value().written : null));
  /** How many decisions the work keeps: the open Cuaderno's own count once it is read, so a new entry counts at once. */
  protected readonly decisions = computed(() => {
    if (this.notebook.data.hasValue()) return decisionCount(this.notebook.sections());
    return this.facts.hasValue() ? this.facts.value().decisions : null;
  });

  protected whereWeAre(): WorkDocument | null {
    return documentOf(this.store, 'whereWeAre');
  }

  protected isCurrent(document: WorkDocument): boolean {
    return isDocumentCurrent(this.store, this.views, this.metrics, document);
  }

  protected openDocument(document: WorkDocument): void {
    void this.store.openBranch(document.id).then(() => this.opened.emit());
  }

  protected openSection(section: 'decision' | 'revision'): void {
    void this.store.openNotebook(null, section).then(() => this.opened.emit());
  }

  /** Whether the page of that section is the place the author is in. */
  protected isSection(section: 'decision' | 'revision'): boolean {
    return this.store.roots.notebookOpen() && this.store.roots.notebookSection() === section && !this.views.centreTaken();
  }
}
