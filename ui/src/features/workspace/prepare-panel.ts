import { ChangeDetectionStrategy, Component, computed, inject, signal } from '@angular/core';
import { KiEmptyState, KiIcon, KiMarkdown } from '@kimen/angular';
import { es, fill } from '../../copy/es';
import type { PreparationRoot } from '../../engine/bindings';
import { castOf, namesList, partNames, planExcerpt, practiceLine, shortName } from '../../rules/preparation';
import { PreparationStore } from '../../state/preparation.store';
import { WorkStore } from '../../state/work.store';

/**
 * The unfolded Preparar card: three short blocks in the interface's face. The plan in one or two sentences (the whole plan
 * a click away, as formatted text), who comes out in the part (what is known of each at this point a click away), and what to
 * practise.
 */
@Component({
  selector: 'vv-prepare-panel',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiEmptyState, KiIcon, KiMarkdown],
  templateUrl: './prepare-panel.html',
  styleUrl: './prepare-panel.css',
})
export class PreparePanel {
  protected readonly context = inject(PreparationStore).context;
  private readonly work = inject(WorkStore);
  protected readonly copy = es.prepare;
  protected readonly plans = this.work.plans;
  protected readonly wholePlan = signal(false);
  private readonly catalogue = computed(() => this.work.roots.catalogue.hasValue() ? this.work.roots.catalogue.value() : undefined);
  protected readonly excerpt = computed(() => planExcerpt(this.context()?.plan, partNames(this.work.work()?.nodes ?? [], this.work.current()?.id), this.context()?.part_item));
  private readonly people = computed(() => castOf(this.context()?.roots ?? [], this.catalogue()));
  protected readonly cast = computed(() => this.people().map((root) => this.line(root)));
  /** Who comes out, as one line: «Aida, Edith y Lucinda». What is known of each is a click away. */
  protected readonly names = computed(() => namesList(this.people().map((root) => shortName(root.name, this.catalogue()))));
  protected readonly detailed = computed(() => this.cast().some((root) => root.detail));
  protected readonly castDetail = signal(false);
  protected readonly practice = computed(() => practiceLine(this.context()?.practice_now, this.context()?.practice));
  protected readonly empty = computed(() => !this.context()?.plan && !this.practice() && this.cast().length === 0);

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
