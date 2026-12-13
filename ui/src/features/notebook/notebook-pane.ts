import { ChangeDetectionStrategy, Component, computed, effect, inject } from '@angular/core';
import { KiAlert, KiButton, KiIcon, KiIconButton, KiTooltip } from '@kimen/angular';
import { es } from '../../copy/es';
import { NotebookStore } from '../../state/notebook.store';
import { RootStore } from '../../state/root.store';
import { WorkStore } from '../../state/work.store';
import { NotebookSectionView } from './notebook-section';
import { partChoices } from './notebook-rules';

/**
 * The Cuaderno: the work's working memory, one section for each kind of entry, each a calm list with the
 * newest first. An entry opens where it is and is edited there.
 */
@Component({
  selector: 'vv-notebook-pane',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiAlert, KiButton, KiIcon, KiIconButton, KiTooltip, NotebookSectionView],
  templateUrl: './notebook-pane.html',
  styleUrl: './notebook-pane.css',
})
export class NotebookPane {
  protected readonly store = inject(NotebookStore);
  private readonly roots = inject(RootStore);
  private readonly work = inject(WorkStore);
  protected readonly copy = es.notebook;
  protected readonly parts = computed(() => partChoices(this.work.work()?.nodes ?? []));

  constructor() {
    // An entry asked for from outside, such as «Ver la decisión» in Comprobar, opens when the pane does.
    effect(() => {
      const asked = this.roots.notebookEntry();
      if (asked) this.store.selected.set(asked);
    });
  }
}
