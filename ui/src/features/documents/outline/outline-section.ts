import { ChangeDetectionStrategy, Component, computed, inject, input, linkedSignal } from '@angular/core';
import { KiBadge, KiIcon } from '@kimen/angular';
import { es, fill } from '../../../copy/es';
import type { OutlineSection } from '../../../engine/bindings';
import { type OutlineColumns, columnsTemplate, hasHeading, startsOpen } from '../../../rules/documents/outline';
import { WorkStore } from '../../../state/writing/work.store';
import { OutlineRowView } from './outline-row';
import { sectionStatusText } from './outline-words';
import { MarkdownLine } from '../../../shared/markdown-line';

/**
 * A branch that holds a plan, with the plan's first lines and the rows below it. Its title opens its own document and
 * its chevron folds it: a section whose units are all published starts folded, unless the author's thread is in it.
 */
@Component({
  selector: 'vv-outline-section',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiBadge, KiIcon, MarkdownLine, OutlineRowView],
  templateUrl: './outline-section.html',
  styleUrl: './outline-section.css',
})
export class OutlineSectionView {
  private readonly store = inject(WorkStore);
  protected readonly copy = es.outline;
  readonly section = input.required<OutlineSection>();
  readonly columns = input.required<OutlineColumns>();
  /** Whether the author folded or unfolded it, over how it starts. */
  private readonly chosen = linkedSignal<OutlineSection, boolean | null>({ source: this.section, computation: () => null });
  protected readonly heading = computed(() => hasHeading(this.section()));
  protected readonly isOpen = computed(() => !this.heading() || (this.chosen() ?? startsOpen(this.section())));
  protected readonly template = computed(() => columnsTemplate(this.columns()));
  protected readonly status = computed(() => sectionStatusText(this.section()));
  protected readonly toggleLabel = computed(() => fill(this.isOpen() ? this.copy.collapse : this.copy.expand, { label: this.section().label }));
  protected readonly rowsLabel = computed(() => (this.section().id ? fill(this.copy.rows, { label: this.section().label }) : this.copy.rowsLoose));

  protected toggle(): void {
    this.chosen.set(!this.isOpen());
  }

  protected open(): void {
    const id = this.section().id;
    if (id) void this.store.openBranch(id);
  }
}
