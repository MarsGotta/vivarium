import { ChangeDetectionStrategy, Component, computed, inject } from '@angular/core';
import { KiEmptyState, KiIcon, KiMarkdown } from '@kimen/angular';
import { es, fill } from '../../copy/es';
import type { PreparationRoot } from '../../engine/bindings';
import { PreparationStore } from '../../state/preparation.store';
import { WorkStore } from '../../state/work.store';

/** The Preparar tab of the right panel: the plan, who appears and what to practise, stacked and scrolling with the panel. */
@Component({
  selector: 'vv-prepare-panel',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiEmptyState, KiIcon, KiMarkdown],
  templateUrl: './prepare-panel.html',
  styleUrl: './prepare-panel.css',
})
export class PreparePanel {
  protected readonly context = inject(PreparationStore).context;
  protected readonly copy = es.prepare;
  protected readonly plans = inject(WorkStore).plans;
  protected readonly cast = computed(() => (this.context()?.roots.filter((root) => root.planned) ?? []).map((root) => this.line(root)));
  protected readonly mentions = computed(() => (this.context()?.roots.filter((root) => !root.planned && root.mentioned) ?? []).map((root) => this.line(root)));
  protected readonly empty = computed(() => {
    const context = this.context();
    return !context?.plan && !context?.practice && this.cast().length === 0 && this.mentions().length === 0;
  });

  /** A name and what is known of it at this part, as one line. */
  private line(root: PreparationRoot): { name: string; detail: string } {
    return { name: root.name, detail: this.details(root) };
  }

  private details(root: PreparationRoot): string {
    return [
      ...root.relationships,
      ...root.knows.map((fact) => fill(this.copy.knows, { fact })),
      ...root.unaware.map((fact) => fill(this.copy.unaware, { fact })),
    ].join(es.titleBar.crumbSeparator);
  }
}
