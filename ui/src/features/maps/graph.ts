import { ChangeDetectionStrategy, Component, computed, input, output } from '@angular/core';
import { KiIcon } from '@kimen/angular';
import { es, fill } from '../../copy/es';
import type { MapEdge, MapFact } from '../../engine/bindings';
import type { MapLayout, PlacedNode } from './layout';

@Component({
  selector: 'vv-map-graph',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiIcon],
  templateUrl: './graph.html',
  styleUrl: './graph.css',
})
export class MapGraph {
  readonly drawing = input.required<MapLayout>();
  readonly selected = input<PlacedNode>();
  readonly general = input.required<boolean>();
  readonly selectedRoot = output<string>();
  readonly openRoot = output<string>();

  protected readonly accent = computed(() => {
    const id = this.selected()?.node.root.id;
    return this.drawing().edges.find(({ edge }) => edge.kind === 'relationship' && (edge.from === id || edge.to === id))?.id;
  });

  protected edgeLabel(edge: MapEdge): string | null {
    return edge.label ?? (this.general() && edge.kind === 'draft' ? es.maps.draftEdge : null);
  }

  protected factText(fact: MapFact): string {
    return fill(es.maps[fact.state], { root: fact.name });
  }

  protected hasDraft(facts: MapFact[]): boolean {
    return facts.some((fact) => fact.state === 'draft');
  }
}
