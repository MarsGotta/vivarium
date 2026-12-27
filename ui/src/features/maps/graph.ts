import { afterNextRender, ChangeDetectionStrategy, Component, computed, DestroyRef, ElementRef, inject, Injector, input, output, signal, viewChild } from '@angular/core';
import { KiIcon, KiMenu, KiMenuItem } from '@kimen/angular';
import { es, fill } from '../../copy/es';
import type { MapEdge, MapFact } from '../../engine/bindings';
import { initials } from '../../rules/connections';
import type { TipText } from '../../rules/tip';
import { MediaImage } from '../../shared/media-image';
import { Opens } from '../../shared/opens';
import { Tip } from '../../shared/tip';
import { WAIT } from '../../rules/waits';
import { edgeKey, factText, isRelation, type MapLayout, type MoreChip, type PlacedEdge, type PlacedNode } from './layout';

/** How far a pointer travels from a node before the press is a drag that draws a line, not a click that chooses the root. */
const DRAG_DISTANCE = 6;
/** How long the click that ends a drag may take to arrive. */
const SWALLOW_MS = 120;

interface Dragging {
  readonly from: PlacedNode;
  readonly pointer: number;
  readonly startX: number;
  readonly startY: number;
  /** Option held on the press: the node is moved, not joined to another. */
  readonly moves: boolean;
  /** Where the node is from where the pointer took it, so that it does not jump to the pointer. */
  readonly offset: { readonly x: number; readonly y: number };
  moved: boolean;
}

/** A node the author is moving or has put down, at the map's own coordinates. */
export interface Moved {
  readonly root: string;
  readonly x: number;
  readonly y: number;
}

@Component({
  selector: 'vv-map-graph',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiIcon, KiMenu, KiMenuItem, MediaImage, Opens, Tip],
  templateUrl: './graph.html',
  styleUrl: './graph.css',
  host: {
    '(document:pointermove)': 'moveDrag($event)',
    '(document:pointerup)': 'endDrag($event)',
    '(document:pointercancel)': 'cancelDrag()',
  },
})
export class MapGraph {
  protected readonly ini = initials;
  readonly drawing = input.required<MapLayout>();
  readonly selected = input<PlacedNode>();
  readonly general = input.required<boolean>();
  /** Whether a node can be moved: «Todo» and «Un capítulo» draw by the links, «Alrededor de» by its rings. */
  readonly movable = input(false);
  /** The line whose panel is open, by its key. */
  readonly chosenEdge = input<string | null>(null);
  /** What a root says beside it when it is pointed at, or nothing while the panel says it. */
  readonly tipOf = input.required<(root: PlacedNode) => TipText | null>();
  /** The pointer rests on a root, or the keyboard is on it: the panel shows its detail and nothing moves. */
  readonly pointed = output<string>();
  /** One click on a root: the map is drawn again around it. */
  readonly selectedRoot = output<string>();
  readonly openRoot = output<string>();
  readonly showOnly = output<string>();
  readonly relate = output<string>();
  readonly linkFrom = output<string>();
  readonly knows = output<string>();
  readonly edgeChosen = output<PlacedEdge>();
  /** A ring's «N más» was pressed: the panel lists what it holds. */
  readonly moreChosen = output<MoreChip['ring']>();
  /** A press on one node was dragged onto another: the author wants a line between them. */
  readonly linked = output<{ readonly from: string; readonly to: string }>();
  /** A node is being moved with Option held: it follows the pointer. */
  readonly moving = output<Moved>();
  /** The node was put down where it is: it stays there. */
  readonly placed = output<Moved>();
  /** The move was cancelled: the node goes back where the links put it. */
  readonly moveCancelled = output<void>();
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
  /** A drag ends in a click on the node it started from; that click must not choose the root. */
  private swallowClick = false;
  /** The root last pressed, while the next press may still be the second of a double click: by then something else is under the pointer. */
  private pressed: string | null = null;
  /** After a press the drawing changes under a pointer that has not moved: what is there now is not what the author points at. */
  private settling = false;
  private resting: ReturnType<typeof setTimeout> | undefined;

  constructor() {
    const page = this.host.nativeElement.ownerDocument;
    const click = (event: MouseEvent): void => { this.beforeClick(event); };
    const twice = (event: MouseEvent): void => { this.beforeDoubleClick(event); };
    page.addEventListener('click', click, true);
    page.addEventListener('dblclick', twice, true);
    inject(DestroyRef).onDestroy(() => {
      page.removeEventListener('click', click, true);
      page.removeEventListener('dblclick', twice, true);
      this.leave();
    });
  }

  /** The second click of a double click belongs to the root of the first, whatever the new drawing put under the pointer. */
  private beforeClick(event: MouseEvent): void {
    if (event.detail < 2) this.pressed = null;
    else if (this.pressed) event.stopPropagation();
  }

  private beforeDoubleClick(event: MouseEvent): void {
    const root = this.pressed;
    if (!root) return;
    this.pressed = null;
    event.preventDefault();
    event.stopPropagation();
    this.openRoot.emit(root);
  }

  protected over(event: PointerEvent, root: string): void {
    // A finger has no pointing, and a root crossed while a line is drawn is where it may end.
    if (event.pointerType !== 'touch' && !this.settling && !this.dragging) this.rest(root);
  }

  protected focused(event: FocusEvent, root: string): void {
    if ((event.target as Element).matches(':focus-visible')) this.rest(root);
  }

  protected leave(): void {
    clearTimeout(this.resting);
  }

  /** Crossing a root on the way to another, or to the panel, does not change what the panel shows. */
  private rest(root: string): void {
    this.leave();
    this.resting = setTimeout(() => { this.pointed.emit(root); }, WAIT.quiet);
  }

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

  /** The relation of the root pointed at, when no line is chosen: drawn in moss so its pair reads at a glance. */
  protected readonly accent = computed(() => {
    const id = this.selected()?.node.root.id;
    if (this.chosenEdge() || this.selected()?.centre) return undefined;
    return this.drawing().edges.find(({ edge }) => edge.kind === 'relationship' && (edge.from === id || edge.to === id))?.id;
  });

  /** How a line looks, of the three the legend names: a relation, a suggestion of the scenes, or a link to a place or a secret. */
  protected look(edge: MapEdge): string {
    if (edge.kind === 'suggested') return 'look-suggested';
    return isRelation(edge) && edge.kind !== 'labelled' ? 'look-relation' : 'look-link';
  }

  /** The line's classes, its kind first (what the checks read): «relationship look-relation chosen». */
  protected lineClass(placed: PlacedEdge): string {
    const marks = [placed.edge.kind, this.look(placed.edge)];
    if (placed.id === this.accent()) marks.push('accent');
    if (this.key(placed) === this.chosenEdge()) marks.push('chosen');
    return marks.join(' ');
  }

  protected edgeLabel(edge: MapEdge): string | null {
    if (edge.kind === 'suggested') return fill(edge.count === 1 ? es.maps.scenesOne : es.maps.scenesMany, { count: String(edge.count ?? 0) });
    return edge.label ?? (edge.kind === 'draft' && !edge.relationshipId ? es.maps.draftEdge : null);
  }

  protected moreLabel(chip: MoreChip): string {
    return fill(es.maps.moreChip, { count: String(chip.roots.length) });
  }

  protected moreName(chip: MoreChip): string {
    return `${this.moreLabel(chip)}: ${chip.roots.map((root) => root.name).join(', ')}`;
  }

  protected factsTitle(facts: readonly MapFact[]): string {
    return facts.map((fact) => factText(fact)).join('\n');
  }

  protected edgeName(placed: PlacedEdge): string {
    return fill(es.maps.edge.title, { first: placed.from.node.root.name, second: placed.to.node.root.name });
  }

  protected hasDraft(facts: readonly MapFact[]): boolean {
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
    this.leave();
    if (event.button !== 0 || !event.isPrimary) return;
    const at = this.point(event);
    const moves = event.altKey && this.movable() && at !== null;
    this.dragging = { from, pointer: event.pointerId, startX: event.clientX, startY: event.clientY, moves, offset: { x: from.x - (at?.x ?? from.x), y: from.y - (at?.y ?? from.y) }, moved: false };
  }

  protected moveDrag(event: PointerEvent): void {
    if (this.settling && !(event.target instanceof Element && event.target.closest('.vv-node'))) this.settling = false;
    const drag = this.dragging;
    if (drag?.pointer !== event.pointerId) return;
    if (!drag.moved && Math.hypot(event.clientX - drag.startX, event.clientY - drag.startY) < DRAG_DISTANCE) return;
    drag.moved = true;
    const at = this.point(event);
    if (!at) return;
    if (drag.moves) this.moving.emit({ root: drag.from.node.root.id, x: Math.round(at.x + drag.offset.x), y: Math.round(at.y + drag.offset.y) });
    else this.pending.set({ from: drag.from, ...at });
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
    if (drag.moves) {
      const at = this.point(event);
      if (at) this.placed.emit({ root: drag.from.node.root.id, x: Math.round(at.x + drag.offset.x), y: Math.round(at.y + drag.offset.y) });
      else this.moveCancelled.emit();
      return;
    }
    const target = document.elementFromPoint(event.clientX, event.clientY)?.closest<HTMLElement>('.vv-node button');
    const to = target?.dataset['root'];
    if (to && to !== drag.from.node.root.id) this.linked.emit({ from: drag.from.node.root.id, to });
  }

  protected cancelDrag(): void {
    if (this.dragging?.moves && this.dragging.moved) this.moveCancelled.emit();
    this.dragging = null;
    this.pending.set(null);
  }

  protected choose(root: string): void {
    if (this.swallowClick) {
      this.swallowClick = false;
      return;
    }
    this.leave();
    this.pressed = root;
    this.settling = true;
    this.selectedRoot.emit(root);
  }

  /** «Nora Vance y Theo», what the line says and what it is drawn from. */
  protected edgeTip(placed: PlacedEdge): TipText {
    const kinds = es.maps.edge.kinds;
    const kind = placed.edge.kind === 'suggested' ? kinds.suggestion : isRelation(placed.edge) ? kinds.relationship : kinds.text;
    return { title: this.edgeName(placed), body: this.edgeLabel(placed.edge), foot: kind };
  }
}
