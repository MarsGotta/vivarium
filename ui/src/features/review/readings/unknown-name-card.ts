import { ChangeDetectionStrategy, Component, computed, inject, input, signal } from '@angular/core';
import { KiButton } from '@kimen/angular';
import { es, fill } from '../../../copy/es';
import type { RootType, UnknownNameCard } from '../../../engine/bindings';
import { UnknownNamesStore } from '../../../state/review/unknown-names.store';
import { RootCatalogueStore } from '../../../state/roots/root-catalogue.store';

/** One name «Ris» card of Revisar: it looks like a root's name and is not one. The author decides. */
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
  private readonly rootList = inject(RootCatalogueStore);
  /** After «Nueva raíz»: the types to choose from, before the form opens. */
  protected readonly choosing = signal(false);
  protected readonly aliasLabel = computed(() => fill(this.copy.alias, { name: this.card().rootName ?? '' }));
  protected readonly types = computed<readonly RootType[]>(() => {
    const catalogue = this.rootList.catalogue;
    return catalogue.hasValue() ? catalogue.value().types : [];
  });
}
