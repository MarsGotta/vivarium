import { ChangeDetectionStrategy, Component, computed, input, signal } from '@angular/core';
import { KiCard, KiIcon, KiMarkdown } from '@kimen/angular';
import { es, fill } from '../../copy/es';
import type { Preparation, PreparationRoot } from '../../engine/bindings';

@Component({
  selector: 'vv-prepare-card',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiCard, KiIcon, KiMarkdown],
  templateUrl: './prepare-card.html',
  styleUrl: './prepare-card.css',
})
export class PrepareCard {
  readonly context = input.required<Preparation>();
  protected readonly copy = es.prepare;
  protected readonly expanded = signal(true);
  protected readonly summary = computed(() => (this.context().moves_unread ? this.copy.movesUnread : this.copy.summary));
  protected readonly cast = computed(() => this.context().roots.filter((root) => root.planned));
  protected readonly mentions = computed(() => this.context().roots.filter((root) => !root.planned && root.mentioned));

  protected details(root: PreparationRoot): string {
    return [
      ...root.relationships,
      ...root.knows.map((fact) => fill(this.copy.knows, { fact })),
      ...root.unaware.map((fact) => fill(this.copy.unaware, { fact })),
    ].join(es.titleBar.crumbSeparator);
  }
}
