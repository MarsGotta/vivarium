import { ChangeDetectionStrategy, Component, computed, inject, output, resource } from '@angular/core';
import { KiIcon } from '@kimen/angular';
import { es } from '../../copy/es';
import type { NotebookSection } from '../../engine/bindings';
import { Engine } from '../../engine/engine.service';
import type { ViewName } from '../../rules/history';
import { NotebookStore } from '../../state/notebook.store';
import { WorkStore } from '../../state/work.store';
import { WorkspaceViews } from '../../state/workspace-views';

/** The sections every work has. */
type Section = 'decision' | 'revision' | 'note';

/** How many entries a section holds, or nothing when the work keeps none. */
function entryCount(sections: readonly NotebookSection[], kind: string): number | null {
  return sections.find((section) => section.kind === kind)?.entries.length ?? null;
}

/** The tab Cuaderno of the lateral, as PropLateral draws it: the memory of the work, with its deliveries. */
@Component({
  selector: 'vv-navigator-notebook',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiIcon],
  templateUrl: './navigator-notebook.html',
  styleUrl: './navigator-mode.css',
})
export class NavigatorNotebook {
  private readonly store = inject(WorkStore);
  protected readonly views = inject(WorkspaceViews);
  protected readonly copy = es.navigator;
  /** A view of the work the lateral asks the workspace to open in the centre. */
  readonly view = output<ViewName>();
  /** A place the lateral opened, so that any view standing in the centre gives way to it. */
  readonly opened = output<void>();
  private readonly engine = inject(Engine);
  private readonly notebook = inject(NotebookStore);

  /** What the notebook keeps, read when the tab comes on screen and when something is kept from elsewhere; a row whose count cannot be read says nothing. */
  private readonly read = resource({
    params: () => {
      const work = this.store.work()?.id;
      return work ? { work, changes: this.notebook.changes() } : undefined;
    },
    loader: async ({ params }) => (await this.engine.notebook(params.work)).sections,
  });
  /** The open Cuaderno's own sections once they are read, so that a new entry counts at once. */
  private readonly sections = computed(() => {
    if (this.notebook.data.hasValue()) return this.notebook.sections();
    return this.read.hasValue() ? this.read.value() : [];
  });
  protected readonly decisions = computed(() => entryCount(this.sections(), 'decision'));
  protected readonly reviews = computed(() => entryCount(this.sections(), 'revision'));
  protected readonly notes = computed(() => entryCount(this.sections(), 'note'));

  protected openSection(section: Section): void {
    void this.store.openNotebook(null, section).then(() => this.opened.emit());
  }

  /** Whether the page of that section is the place the author is in. */
  protected isSection(section: Section): boolean {
    return this.store.roots.notebookOpen() && this.store.roots.notebookSection() === section && !this.views.centreTaken();
  }
}
