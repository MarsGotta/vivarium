import { afterRenderEffect, ChangeDetectionStrategy, Component, computed, DestroyRef, effect, ElementRef, inject, input, linkedSignal, output, resource, signal } from '@angular/core';
import { KiButton, KiEmptyState, KiIcon, KiIconButton } from '@kimen/angular';
import { agree, es, fill } from '../../copy/es';
import type { MapView } from '../../engine/bindings';
import { Engine } from '../../engine/engine.service';
import { WorkStore } from '../../state/work.store';
import { MapControls } from './controls';
import { MapAlone } from './alone';
import { MapDetail } from './detail';
import { MapLegend } from './legend';
import { MapGraph } from './graph';
import { MapEdgePanel, type SuggestionEnds } from './edge-panel';
import { MapKnowledge } from './knowledge';
import { MapLink, type NewLink } from './link';
import { edgeKey, mapLayout, neighbours, type MapLayout, type PlacedEdge, type PlacedNode, rootConnections } from './layout';

const ORIGIN = { x: 0, y: 0, scale: 1 };
/** How far the map may be zoomed out: a whole space's roots fit in the window before the nodes are unreadable. */
const MIN_SCALE = 0.2;
/** The air kept between the nodes and the edges of the map, and around the panels that float over it. */
const MARGIN = 24;
/** The size the graph is drawn at before the camera moves and scales it (see work-map.css). */
const GRAPH = { width: 1440, height: 816 };
/** The room the panel that asks for the words of a new line needs: its width, and about its height with its words and buttons. */
const LINK_WIDTH = 300;
const LINK_HEIGHT = 300;
const PANS = new Map([['ArrowLeft', [-40, 0]], ['ArrowRight', [40, 0]], ['ArrowUp', [0, -40]], ['ArrowDown', [0, 40]]]);

@Component({
  selector: 'vv-map',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiButton, KiEmptyState, KiIcon, KiIconButton, MapAlone, MapControls, MapDetail, MapEdgePanel, MapGraph, MapKnowledge, MapLegend, MapLink],
  templateUrl: './work-map.html',
  styleUrl: './work-map.css',
})
export class WorkMap {
  readonly workId = input.required<string>();
  readonly current = input<string | null>(null);
  readonly openRoot = output<string>();
  readonly scopeChanged = output<string>();

  private readonly engine = inject(Engine);
  private readonly work = inject(WorkStore);
  private readonly group = signal<string | null>(null);
  private readonly lastGroup = signal<string | null>(null);
  protected readonly filters = signal(new Map<string, boolean>());
  /** Whether the lines the scenes suggest are drawn. */
  protected readonly suggestions = signal(true);
  /** The line whose panel is open, by its key. */
  private readonly edgeKeyChosen = signal<string | null>(null);
  /** A new line being asked for its words: where it starts and goes (the end may still be open), and where the panel sits. */
  protected readonly linking = signal<{ readonly from: string; readonly to: string | null; readonly x: number; readonly y: number } | null>(null);
  protected readonly linkBusy = signal(false);
  protected readonly linkFailed = signal(false);
  private readonly selection = signal<string | null>(null);
  /** The root whose neighbours alone are drawn, from the node menu. */
  protected readonly only = signal<string | null>(null);
  private readonly requested = effect(() => {
    const request = this.work.mapRequest();
    if (!request) return;
    this.work.mapRequest.set(null);
    this.selection.set(request.root);
    this.only.set(request.only ? request.root : null);
  });
  /** The root whose knowledge chapter by chapter the author asked to see, from the node menu. */
  protected readonly knowledgeRoot = signal<{ readonly id: string; readonly name: string } | null>(null);
  private readonly host = inject<ElementRef<HTMLElement>>(ElementRef);
  private readonly camera = signal(ORIGIN);
  /** What the camera was last fitted to: a map is fitted when it opens and when its scope changes, not when a filter moves a node. */
  private fitted = '';
  private readonly fitting = afterRenderEffect(() => {
    const nodes = this.layout()?.nodes.length ?? 0;
    const key = `${this.workId()}|${this.group()}|${this.only()}`;
    if (!nodes || this.fitted === key) return;
    this.fitted = key;
    this.fit();
  });
  private readonly revision = signal(0);
  private readonly listening = this.listenForChanges();
  private drag: { pointer: number; x: number; y: number } | null = null;

  protected readonly copy = es.maps;
  protected readonly graph = resource({
    params: () => ({ work: this.workId(), group: this.group(), current: this.current(), revision: this.revision() }),
    loader: async ({ params }) => {
      await this.listening;
      return this.engine.workMap(params.work, params.group, params.current);
    },
  });
  protected readonly view = linkedSignal<MapView | null, MapView | null>({
    source: () => this.graph.hasValue() ? this.graph.value() : null,
    computation: (next, previous) => next ?? previous?.value ?? null,
  });
  protected readonly groupOption = computed(() => {
    const view = this.view();
    return view?.groups.find((option) => option.id === this.lastGroup())
      ?? view?.groups.find((option) => option.id === view.suggestedGroup);
  });
  protected readonly general = computed(() => this.group() === null);
  protected readonly layout = computed(() => {
    const view = this.view();
    if (view?.groupId !== this.group() || this.graph.error()) return null;
    const only = this.only();
    return mapLayout(only ? neighbours(view, only) : view, this.filters(), this.suggestions());
  });
  protected readonly chosenEdge = computed(() => this.layout()?.edges.find((placed) => edgeKey(placed.edge) === this.edgeKeyChosen()));
  protected readonly roots = computed(() => (this.view()?.nodes ?? []).map(({ root }) => root));
  protected readonly canRelate = computed(() => this.view()?.types.some((kind) => kind.relation) ?? false);
  protected readonly linkEnds = computed(() => {
    const link = this.linking();
    const roots = this.roots();
    const from = roots.find((root) => root.id === link?.from);
    return link && from ? { from, to: roots.find((root) => root.id === link.to) ?? null, x: link.x, y: link.y } : null;
  });
  protected readonly selected = computed(() => {
    const nodes = this.layout()?.nodes ?? [];
    // Nothing is selected until the author picks a root: no card opens by itself.
    return nodes.find(({ node }) => node.root.id === this.selection());
  });
  protected readonly transform = computed(() => {
    const { x, y, scale } = this.camera();
    return `translate(${x}px, ${y}px) scale(${scale})`;
  });
  protected readonly mapLabel = computed(() => {
    const level = this.view()?.groupLevel;
    const group = this.groupOption();
    if (this.general() || !group) return this.copy.workMap;
    return level
      ? fill(agree(this.copy.scopeMap, level.gender), { scope: group.label.toLocaleLowerCase('es') })
      : fill(this.copy.scopeTitle, { scope: group.label });
  });

  private async listenForChanges(): Promise<void> {
    const destroy = inject(DestroyRef);
    const stop = await this.engine.onGraphChanged((work) => {
      if (!destroy.destroyed && work === this.workId()) this.revision.update((value) => value + 1);
    }).catch(() => undefined);
    if (destroy.destroyed) stop?.();
    else if (stop) destroy.onDestroy(stop);
  }

  protected showScope(id: string | null): void {
    this.only.set(null);
    if (id === this.group()) return;
    this.group.set(id);
    if (id) this.lastGroup.set(id);
    this.camera.set(ORIGIN);
    this.scopeChanged.emit(id ? this.groupOption()?.label ?? '' : '');
  }

  protected toggle(id: string): void {
    const kind = this.view()?.types.find((type) => type.id === id);
    if (!kind) return;
    const checked = this.filters().get(id) ?? !kind.mapHidden;
    this.filters.update((filters) => new Map(filters).set(id, !checked));
  }

  protected showOnly(id: string): void {
    this.selection.set(id);
    this.only.set(id);
  }

  protected edgeKeyOf(placed: PlacedEdge | undefined): string | null {
    return placed ? edgeKey(placed.edge) : null;
  }

  protected chooseEdge(placed: PlacedEdge): void {
    this.linking.set(null);
    this.edgeKeyChosen.set(edgeKey(placed.edge));
  }

  protected closeEdge(): void {
    this.edgeKeyChosen.set(null);
  }

  /** Where the panel for a new line opens: under the middle of the two nodes, as the camera shows them. */
  private anchor(from: string, to: string | null): { x: number; y: number } {
    const nodes = this.layout()?.nodes ?? [];
    const [first, second] = [nodes.find(({ node }) => node.root.id === from), nodes.find(({ node }) => node.root.id === to)];
    const middle = first && second ? { x: (first.x + second.x) / 2, y: (first.y + second.y) / 2 } : first ?? { x: GRAPH.width / 2, y: GRAPH.height / 2 };
    const frame = this.host.nativeElement.querySelector<HTMLElement>('.map');
    const [width, height] = [frame?.clientWidth ?? GRAPH.width, frame?.clientHeight ?? GRAPH.height];
    const { x, y, scale } = this.camera();
    // The panel stays inside the map: it is as wide as LINK_WIDTH and about as tall as LINK_HEIGHT.
    return {
      x: Math.max(LINK_WIDTH / 2, Math.min(width - LINK_WIDTH / 2, width / 2 + x + scale * (middle.x - GRAPH.width / 2))),
      y: Math.max(MARGIN, Math.min(height - LINK_HEIGHT, height / 2 + y + scale * (middle.y - GRAPH.height / 2))),
    };
  }

  /** A node was dragged onto another, or «Vincular con…» was chosen (then there is no second end yet). */
  protected startLink(from: string, to: string | null = null): void {
    this.edgeKeyChosen.set(null);
    this.linkFailed.set(false);
    this.linking.set({ from, to, ...this.anchor(from, to) });
  }

  protected acceptSuggestion(ends: SuggestionEnds): void {
    this.startLink(ends.owner, ends.to);
  }

  protected cancelLink(): void {
    this.linking.set(null);
    this.linkFailed.set(false);
  }

  /** Writes the line the author asked for: a labelled link in the root it starts from, or a relationship root. */
  protected async saveLink(link: NewLink): Promise<void> {
    if (this.linkBusy()) return;
    this.linkBusy.set(true);
    this.linkFailed.set(false);
    try {
      if (link.relation) await this.work.roots.createRelation(link.owner, link.to, link.label);
      else await this.engine.addLink(this.workId(), link.owner, link.to, link.label);
      this.linking.set(null);
      this.revision.update((value) => value + 1);
    } catch {
      this.linkFailed.set(true);
    } finally {
      this.linkBusy.set(false);
    }
  }

  /** The map reads again once the engine says a file changed, and at once when the panel wrote one. */
  protected refresh(): void {
    this.revision.update((value) => value + 1);
  }

  protected newRelation(): void {
    this.work.roots.dialog.set({ kind: 'relation', first: null, open: false });
  }

  protected relate(id: string): void {
    this.work.roots.dialog.set({ kind: 'relation', first: id, open: false });
  }

  protected showKnowledge(id: string): void {
    const node = this.view()?.nodes.find(({ root }) => root.id === id)?.root;
    if (node) this.knowledgeRoot.set({ id, name: node.name });
  }

  /** A chapter chosen in the knowledge list opens that chapter's map. */
  protected showChapter(id: string): void {
    this.knowledgeRoot.set(null);
    this.showScope(id);
  }

  /** The root alone on the map, with nothing drawn to it: the words that say so, and the way to add a relation. */
  protected readonly alone = computed(() => {
    const layout = this.layout();
    const root = this.only();
    if (!layout || !root || layout.nodes.length !== 1 || layout.edges.length) return null;
    const node = layout.nodes[0].node;
    const level = this.view()?.groupLevel;
    const text = node.groups && level
      ? fill(this.copy.noRelations, { count: String(node.groups), group: node.groups === 1 ? level.noun : level.plural })
      : this.copy.noRelationsAnywhere;
    return { id: node.root.id, text };
  });

  protected select(id: string): void {
    this.selection.set(id);
  }

  protected summary(root: PlacedNode): string {
    const facts = root.node.facts.filter((fact) => fact.state === 'known');
    const names = facts.map((fact) => fact.name).join(', ');
    return names ? fill(this.copy.knowsSummary, { roots: names }) : '';
  }

  protected connections(root: PlacedNode, layout: MapLayout): string {
    return rootConnections(root, layout, this.view()?.types ?? []);
  }

  /** What a root appears in: names for most, and for a relationship the scenes where both members are. */
  protected mentionSummary(root: PlacedNode): string {
    const { mentions, groups } = root.node;
    const level = this.view()?.groupLevel;
    const group = groups === 1 ? level?.noun : level?.plural;
    const relation = this.view()?.edges.some((edge) => edge.relationshipId === root.node.root.id) ?? false;
    const [alone, inGroups] = relation ? [this.copy.scenes, this.copy.scenesInGroups] : [this.copy.mentions, this.copy.mentionsInGroups];
    return groups && group
      ? fill(inGroups, { mentions: String(mentions), groups: String(groups), group })
      : fill(alone, { mentions: String(mentions) });
  }

  protected zoom(factor: number): void {
    this.camera.update((camera) => ({ ...camera, scale: Math.max(MIN_SCALE, Math.min(3, camera.scale * factor)) }));
  }

  protected center(): void {
    this.fit();
  }

  /**
   * Puts every node in view: the graph is scaled and moved into the part of the map the floating panels leave free (the
   * filters on the left, the legend and the zoom below), never larger than it is drawn.
   */
  private fit(): void {
    const root = this.host.nativeElement;
    const map = root.querySelector<HTMLElement>('.map');
    const graph = root.querySelector<HTMLElement>('.graph');
    const nodes = [...(graph?.querySelectorAll<HTMLElement>('.vv-node') ?? [])];
    if (!map || !graph || !nodes.length) {
      this.camera.set(ORIGIN);
      return;
    }
    const bounds = nodes.reduce(
      (box, node) => {
        const [x, y] = [parseFloat(node.style.left), parseFloat(node.style.top)];
        const [halfWidth, halfHeight] = [node.offsetWidth / 2, node.offsetHeight / 2];
        return { left: Math.min(box.left, x - halfWidth), right: Math.max(box.right, x + halfWidth), top: Math.min(box.top, y - halfHeight), bottom: Math.max(box.bottom, y + halfHeight) };
      },
      { left: Infinity, right: -Infinity, top: Infinity, bottom: -Infinity },
    );
    const frame = map.getBoundingClientRect();
    const panels = (selector: string): DOMRect[] => [...root.querySelectorAll(selector)].map((panel) => panel.getBoundingClientRect());
    const inset = {
      left: Math.max(MARGIN, ...panels('.controls').map((box) => box.right - frame.left + MARGIN)),
      right: MARGIN,
      top: MARGIN,
      bottom: Math.max(MARGIN, ...panels('.legend, .zoom').map((box) => frame.bottom - box.top + MARGIN)),
    };
    const free = { width: Math.max(1, frame.width - inset.left - inset.right), height: Math.max(1, frame.height - inset.top - inset.bottom) };
    const [width, height] = [bounds.right - bounds.left, bounds.bottom - bounds.top];
    // A map that already sits inside the free part, as it is drawn, stays as it is drawn.
    const drawn = {
      left: frame.width / 2 + bounds.left - graph.offsetWidth / 2,
      right: frame.width / 2 + bounds.right - graph.offsetWidth / 2,
      top: frame.height / 2 + bounds.top - graph.offsetHeight / 2,
      bottom: frame.height / 2 + bounds.bottom - graph.offsetHeight / 2,
    };
    if (drawn.left >= inset.left && drawn.right <= frame.width - inset.right && drawn.top >= inset.top && drawn.bottom <= frame.height - inset.bottom) {
      this.camera.set(ORIGIN);
      return;
    }
    const scale = Math.max(MIN_SCALE, Math.min(1, free.width / width, free.height / height));
    const target = { x: inset.left + free.width / 2 - frame.width / 2, y: inset.top + free.height / 2 - frame.height / 2 };
    const [centerX, centerY] = [(bounds.left + bounds.right) / 2 - graph.offsetWidth / 2, (bounds.top + bounds.bottom) / 2 - graph.offsetHeight / 2];
    this.camera.set({ x: target.x - scale * centerX, y: target.y - scale * centerY, scale });
  }

  protected startPan(event: PointerEvent): void {
    if (event.button !== 0 || event.target !== event.currentTarget) return;
    const surface = event.currentTarget as HTMLElement;
    surface.setPointerCapture(event.pointerId);
    this.drag = { pointer: event.pointerId, x: event.clientX, y: event.clientY };
  }

  protected movePan(event: PointerEvent): void {
    const drag = this.drag;
    if (drag?.pointer !== event.pointerId) return;
    this.pan(event.clientX - drag.x, event.clientY - drag.y);
    this.drag = { pointer: drag.pointer, x: event.clientX, y: event.clientY };
  }

  protected stopPan(): void {
    this.drag = null;
  }

  protected keyboardPan(event: KeyboardEvent): void {
    const delta = PANS.get(event.key);
    if (!delta || event.target !== event.currentTarget) return;
    event.preventDefault();
    this.pan(delta[0], delta[1]);
  }

  private pan(dx: number, dy: number): void {
    this.camera.update((camera) => ({ ...camera, x: camera.x + dx, y: camera.y + dy }));
  }
}
