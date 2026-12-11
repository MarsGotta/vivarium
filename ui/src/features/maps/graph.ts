import { afterNextRender, ChangeDetectionStrategy, Component, computed, ElementRef, inject, Injector, input, output, signal, viewChild } from '@angular/core';
import { KiIcon, KiMenu, KiMenuItem } from '@kimen/angular';
import { es, fill } from '../../copy/es';
import type { MapEdge, MapFact } from '../../engine/bindings';
import type { MapLayout, PlacedNode } from './layout';

@Component({
  selector: 'vv-map-graph',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiIcon, KiMenu, KiMenuItem],
  templateUrl: './graph.html',
  styleUrl: './graph.css',
})
export class MapGraph {
  readonly drawing = input.required<MapLayout>();
  readonly selected = input<PlacedNode>();
  readonly general = input.required<boolean>();
  readonly selectedRoot = output<string>();
  readonly openRoot = output<string>();
  readonly showOnly = output<string>();
  readonly relate = output<string>();
  readonly knows = output<string>();
  protected readonly menuCopy = es.maps.nodeMenu;
  private readonly injector = inject(Injector);
  private readonly menu = viewChild<string, ElementRef<HTMLKiMenuElement>>('menu', { read: ElementRef });
  private readonly menuRoot = signal<string | null>(null);
  protected readonly menuAnchor = computed(() => {
    const id = this.menuRoot();
    return id ? this.nodeId(id) : '';
  });

  protected nodeId(root: string): string {
    return `map-node-${root}`;
  }

  /** The node's menu opens on a secondary click, under the node. */
  protected openMenu(event: Event, root: string): void {
    event.preventDefault();
    this.menuRoot.set(root);
    // The menu opens once its anchor is the node that was asked for.
    afterNextRender(() => {
      const element = this.menu()?.nativeElement;
      if (element) element.open = true;
    }, { injector: this.injector });
  }

  protected chose(event: Event): void {
    const root = this.menuRoot();
    const value = (event as CustomEvent<{ value: string }>).detail.value;
    if (!root) return;
    if (value === 'open') this.openRoot.emit(root);
    else if (value === 'only') this.showOnly.emit(root);
    else if (value === 'relation') this.relate.emit(root);
    else if (value === 'knows') this.knows.emit(root);
  }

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
