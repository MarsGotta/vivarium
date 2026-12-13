import { afterNextRender, ChangeDetectionStrategy, Component, computed, ElementRef, inject, Injector, input, output, signal, viewChild } from '@angular/core';
import { KiIcon, KiMenu, KiMenuItem } from '@kimen/angular';
import { es, fill } from '../../copy/es';
import type { MapEdge, MapFact } from '../../engine/bindings';
import { edgeKey, type MapLayout, type PlacedEdge, type PlacedNode } from './layout';

/** How far a pointer travels from a node before the press is a drag that draws a line, not a click that opens the root. */
const DRAG_DISTANCE = 6;
/** How long the click that ends a drag may take to arrive. */
const SWALLOW_MS = 120;

interface Dragging {
  readonly from: PlacedNode;
  readonly pointer: number;
  readonly startX: number;
  readonly startY: number;
  moved: boolean;
}

@Component({
  selector: 'vv-map-graph',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiIcon, KiMenu, KiMenuItem],
  templateUrl: './graph.html',
  styleUrl: './graph.css',
  host: {
    '(document:pointermove)': 'moveDrag($event)',
    '(document:pointerup)': 'endDrag($event)',
    '(document:pointercancel)': 'cancelDrag()',
  },
})
export class MapGraph {
  readonly drawing = input.required<MapLayout>();
  readonly selected = input<PlacedNode>();
  readonly general = input.required<boolean>();
  /** The line whose panel is open, by its key. */
  readonly chosenEdge = input<string | null>(null);
  readonly selectedRoot = output<string>();
  readonly openRoot = output<string>();
  readonly showOnly = output<string>();
  readonly relate = output<string>();
  readonly linkFrom = output<string>();
  readonly knows = output<string>();
  readonly edgeChosen = output<PlacedEdge>();
  /** A press on one node was dragged onto another: the author wants a line between them. */
  readonly linked = output<{ readonly from: string; readonly to: string }>();
  protected readonly menuCopy = es.maps.nodeMenu;
  private readonly injector = inject(Injector);
  private readonly host = inject<ElementRef<HTMLElement>>(ElementRef);
  private readonly menu = viewChild<string, ElementRef<HTMLKiMenuElement>>('menu', { read: ElementRef });
  private readonly menuRoot = signal<string | null>(null);
  protected readonly menuAnchor = computed(() => {
    const id = this.menuRoot();
    return id ? this.nodeId(id) : '';
  });
  /** The line being drawn while a node is dragged, in the map's own coordinates. */
  protected readonly pending = signal<{ readonly from: PlacedNode; readonly x: number; readonly y: number } | null>(null);
  private dragging: Dragging | null = null;
  /** A drag ends in a click on the node it started from; that click must not open the root. */
  private swallowClick = false;

  protected nodeId(root: string): string {
    return `map-node-${root}`;
  }

  protected key(placed: PlacedEdge): string {
    return edgeKey(placed.edge);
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
    else if (value === 'link') this.linkFrom.emit(root);
    else if (value === 'knows') this.knows.emit(root);
  }

  protected readonly accent = computed(() => {
    const id = this.selected()?.node.root.id;
    return this.drawing().edges.find(({ edge }) => edge.kind === 'relationship' && (edge.from === id || edge.to === id))?.id;
  });

  protected edgeLabel(edge: MapEdge): string | null {
    if (edge.kind === 'suggested') return fill(edge.count === 1 ? es.maps.scenesOne : es.maps.scenesMany, { count: String(edge.count ?? 0) });
    return edge.label ?? (this.general() && edge.kind === 'draft' ? es.maps.draftEdge : null);
  }

  protected edgeName(placed: PlacedEdge): string {
    return fill(es.maps.edge.title, { first: placed.from.node.root.name, second: placed.to.node.root.name });
  }

  protected factText(fact: MapFact): string {
    return fill(es.maps[fact.state], { root: fact.name });
  }

  protected hasDraft(facts: MapFact[]): boolean {
    return facts.some((fact) => fact.state === 'draft');
  }

  /** The map's own coordinates of a pointer: the graph is drawn scaled and moved by the camera. */
  private point(event: PointerEvent): { readonly x: number; readonly y: number } | null {
    const svg = this.host.nativeElement.querySelector('svg');
    if (!svg || !svg.clientWidth) return null;
    const box = svg.getBoundingClientRect();
    const scale = box.width / svg.clientWidth;
    return { x: (event.clientX - box.left) / scale, y: (event.clientY - box.top) / scale };
  }

  protected startDrag(event: PointerEvent, from: PlacedNode): void {
    if (event.button !== 0 || !event.isPrimary) return;
    this.dragging = { from, pointer: event.pointerId, startX: event.clientX, startY: event.clientY, moved: false };
  }

  protected moveDrag(event: PointerEvent): void {
    const drag = this.dragging;
    if (drag?.pointer !== event.pointerId) return;
    if (!drag.moved && Math.hypot(event.clientX - drag.startX, event.clientY - drag.startY) < DRAG_DISTANCE) return;
    drag.moved = true;
    const at = this.point(event);
    if (at) this.pending.set({ from: drag.from, ...at });
  }

  protected endDrag(event: PointerEvent): void {
    const drag = this.dragging;
    if (drag?.pointer !== event.pointerId) return;
    this.dragging = null;
    this.pending.set(null);
    if (!drag.moved) return;
    this.swallowClick = true;
    // The click that ends a drag comes at once; one that never comes must not swallow the next real press.
    window.setTimeout(() => { this.swallowClick = false; }, SWALLOW_MS);
    const target = document.elementFromPoint(event.clientX, event.clientY)?.closest<HTMLElement>('.vv-node button');
    const to = target?.dataset['root'];
    if (to && to !== drag.from.node.root.id) this.linked.emit({ from: drag.from.node.root.id, to });
  }

  protected cancelDrag(): void {
    this.dragging = null;
    this.pending.set(null);
  }

  protected open(root: string): void {
    if (this.swallowClick) {
      this.swallowClick = false;
      return;
    }
    this.openRoot.emit(root);
  }
}
