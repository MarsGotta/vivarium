import { ChangeDetectionStrategy, Component, computed, inject, input, signal } from '@angular/core';
import { KiButton } from '@kimen/angular';
import { es, fill } from '../../copy/es';
import type { RootType, UnknownNameCard } from '../../engine/bindings';
import { UnknownNamesStore } from '../../state/unknown-names.store';
import { WorkStore } from '../../state/work.store';

/** One name «Ris» card of Comprobar: it looks like a root's name and is not one. The author decides. */
@Component({
  selector: 'vv-unknown-name-card',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiButton],
  templateUrl: './unknown-name-card.html',
  styleUrl: './unknown-name-card.css',
})
export class UnknownNameCardView {
  readonly card = input.required<UnknownNameCard>();
  protected readonly copy = es.norm.unknownName;
  protected readonly names = inject(UnknownNamesStore);
  private readonly work = inject(WorkStore);
  /** After «Nueva raíz»: the types to choose from, before the form opens. */
  protected readonly choosing = signal(false);
  protected readonly aliasLabel = computed(() => fill(this.copy.alias, { name: this.card().rootName ?? '' }));
  protected readonly types = computed<readonly RootType[]>(() => {
    const catalogue = this.work.roots.catalogue;
    return catalogue.hasValue() ? catalogue.value().types : [];
  });
}
