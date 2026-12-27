import { afterNextRender, afterRenderEffect, ChangeDetectionStrategy, Component, computed, DestroyRef, effect, ElementRef, inject, input, linkedSignal, output, resource, signal, type TemplateRef, untracked, viewChild } from '@angular/core';
import { KiButton, KiEmptyState, KiIcon, KiIconButton } from '@kimen/angular';
import { agree, es, fill } from '../../copy/es';
import type { MapView, RootSummary, RootType } from '../../engine/bindings';
import { Engine } from '../../engine/engine.service';
import { placesLine, placesOf } from '../../rules/connections';
import type { TipText } from '../../rules/tip';
import { MapPanel } from '../../state/map-panel';
import { ViewMemory } from '../../state/view-memory';
import { WorkStore } from '../../state/work.store';
import { MapChapterKnows } from './chapter-knows';
import { MapControls } from './controls';
import { MapAlone } from './alone';
import { MapDetail } from './detail';
import { MapLegend } from './legend';
import { MapGraph, type Moved } from './graph';
import { MapEdgePanel, type SuggestionEnds } from './edge-panel';
import { MapKnowledge } from './knowledge';
import { MapLink, type NewLink } from './link';
import { OPEN_SCALE, aroundRoots, edgeKey, focusEdges, isRelation, linesOf, mapLayout, typeShown, type MapLayout, type MapMode, type MoreChip, type PlacedEdge, type PlacedNode } from './layout';
import { Press } from './press';
import { Wait } from '../../shared/wait';

const ORIGIN = { x: 0, y: 0, scale: 1 };
/** How far the map may be zoomed out: a whole space's roots fit in the window before the nodes are unreadable. */
const MIN_SCALE = 0.2;
/** The least «Todo» and «Un capítulo» are shrunk to when they open: names stay about 11 px, and the rest is reached by panning. */
const FIT_MIN = OPEN_SCALE;
/** The air kept between the nodes and the edges of the map, and around the panels that float over it. */
const MARGIN = 24;
/** The legend and the zoom have their own band under the map, so the room below the drawing is only its margin. */
const BELOW = 0;
/** How long the window of the map may take to settle beside the panel, from the moment the panel starts to take its room. */
const HOLD_MS = 600;
/** Half a node and its margin: what must be left at the right of a chosen root for it to be whole. */
const NODE_ROOM = 110;
/** The size the graph is drawn at before the camera moves and scales it (see work-map.css). */
const GRAPH = { width: 1440, height: 816 };
/** The room the panel that asks for the words of a new line needs: its width, and about its height with its words and buttons. */
const LINK_WIDTH = 300;
const LINK_HEIGHT = 300;
const PANS = new Map([['ArrowLeft', [-40, 0]], ['ArrowRight', [40, 0]], ['ArrowUp', [0, -40]], ['ArrowDown', [0, 40]]]);

/** What the map had chosen when the author left it for a root. */
interface Left {
  readonly mode: MapMode;
  readonly centre: string | null;
  readonly only: string | null;
  readonly group: string | null;
  readonly selection: string | null;
  readonly filters: ReadonlyMap<string, boolean>;
  readonly suggestions: boolean;
  readonly camera: { readonly x: number; readonly y: number; readonly scale: number };
}

@Component({
  selector: 'vv-map',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiButton, KiEmptyState, KiIcon, KiIconButton, MapAlone, MapChapterKnows, MapControls, MapDetail, MapEdgePanel, MapGraph, MapKnowledge, MapLegend, MapLink, Wait],
  providers: [Press],
  templateUrl: './work-map.html',
  styleUrl: './work-map.css',
  host: { '(keydown.escape)': 'unselect($event)' },
})
export class WorkMap {
  readonly workId = input.required<string>();
  readonly current = input<string | null>(null);
  readonly openRoot = output<string>();
  readonly scopeChanged = output<string>();

  private readonly engine = inject(Engine);
  private readonly work = inject(WorkStore);
  private readonly panel = inject(MapPanel);
  private readonly memory = inject(ViewMemory);
  private readonly left = this.memory.recall<Left>('map');
  /** Where the camera stood when the author left, put back once the map is drawn again. */
  private leftCamera = this.left?.camera ?? null;
  private readonly group = signal<string | null>(this.left?.group ?? null);
  private readonly lastGroup = signal<string | null>(this.left?.group ?? null);
  protected readonly filters = signal(new Map<string, boolean>(this.left?.filters));
  /** Whether the lines the scenes suggest are drawn: off until the author asks (PropMapa). */
  protected readonly suggestions = signal(this.left?.suggestions ?? false);
  /** The ring whose «N más» the author opened, listed in the panel. */
  protected readonly moreRing = signal<MoreChip['ring'] | null>(null);
  /** The line whose panel is open, by its key. */
  private readonly edgeKeyChosen = signal<string | null>(null);
  /** A new line being asked for its words: where it starts and goes (the end may still be open), and where the panel sits. */
  protected readonly linking = signal<{ readonly from: string; readonly to: string | null; readonly x: number; readonly y: number } | null>(null);
  protected readonly linkBusy = signal(false);
  protected readonly linkFailed = signal(false);
  protected readonly selection = signal<string | null>(this.left?.selection ?? null);
  /** The root whose neighbours alone are drawn, from the node menu. */
  protected readonly only = signal<string | null>(this.left?.only ?? null);
  /** What the map draws: what is around a root, one chapter, or everything. */
  protected readonly mode = signal<MapMode>(this.left?.mode ?? 'around');
  /** The root «Alrededor de» is around. */
  protected readonly centreId = signal<string | null>(this.left?.centre ?? null);
  private readonly requested = effect(() => {
    const request = this.work.mapRequest();
    if (!request) return;
    this.work.mapRequest.set(null);
    this.leftCamera = null;
    this.selection.set(request.root);
    this.around(request.root);
  });
  /** Opening the map with no root asked for: around the root the author last opened, or else the work's first character, chosen. */
  private readonly starting = effect(() => {
    const view = this.view();
    if (!view || untracked(this.centreId) !== null || untracked(this.mode) !== 'around') return;
    const first = untracked(() => this.firstCentre(view));
    if (!first) return;
    this.centreId.set(first);
    this.only.set(first);
    this.selection.set(first);
  });
  private readonly detailTemplate = viewChild<TemplateRef<unknown>>('panelDetail');
  /** The detail of what is chosen takes the shell's panel; it gives it back when nothing is chosen. */
  private readonly hasDetail = computed(() => Boolean(this.chosenEdge() || this.linkEnds() || this.knowledgeRoot() || this.moreShown() || this.selected() || this.chapterKnows()));
  private readonly publishDetail = effect(() => {
    const template = this.hasDetail() ? this.detailTemplate() : null;
    untracked(() => this.panel.detail.set(template ?? null));
  });
  /** The root whose knowledge chapter by chapter the author asked to see, from the node menu. */
  protected readonly knowledgeRoot = signal<{ readonly id: string; readonly name: string } | null>(null);
  private readonly host = inject<ElementRef<HTMLElement>>(ElementRef);
  private readonly press = inject(Press);
  /** The room the map has at its usual size, without its margins and the legend and zoom below: «Todo» packs to fit it. */
  private readonly room = signal<{ width: number; height: number } | undefined>(undefined);
  private readonly measuring = (() => {
    const watch = new ResizeObserver(([entry]) => {
      const { width, height } = entry.contentRect;
      if (!width || !height) return;
      const before = this.frame;
      this.frame = { width, height };
      if (before && performance.now() < this.holdingUntil) {
        this.holdingUntil = Math.min(this.holdingUntil, performance.now() + HOLD_MS);
        this.hold(before);
      } else this.room.set({ width: Math.round(width - 2 * MARGIN), height: Math.round(height - MARGIN - BELOW) });
    });
    inject(DestroyRef).onDestroy(() => watch.disconnect());
    afterNextRender(() => {
      const map = this.host.nativeElement.querySelector<HTMLElement>('.map');
      if (map) watch.observe(map);
    });
  })();

  constructor() {
    this.press.opens = (root) => { this.go(root); };
  }
  private readonly camera = signal(ORIGIN);
  /** The size of the map's window now. */
  private frame: { readonly width: number; readonly height: number } | null = null;
  /** The panel is opening for what the author chose: until then the map keeps its place, instead of being fitted again. */
  private holdingUntil = 0;
  /** What the camera was last fitted to: a map is fitted when it opens and when its scope changes, not when a filter moves a node. */
  private fitted = '';
  private readonly fitting = afterRenderEffect(() => {
    const nodes = this.layout()?.nodes.length ?? 0;
    const room = this.room();
    const key = `${this.workId()}|${this.mode()}|${this.group()}|${this.only()}|${room?.width}x${room?.height}`;
    if (!nodes || this.fitted === key) return;
    this.fitted = key;
    this.fit();
    if (this.leftCamera) this.camera.set(this.leftCamera);
    this.leftCamera = null;
  });
  private readonly revision = signal(0);
  private readonly listening = this.listenForChanges();
  /** The nodes the author put in place, by root; the file is her own choice and the engine keeps it. */
  private readonly saved = resource({
    params: () => ({ work: this.workId() }),
    loader: ({ params }) => this.engine.mapPins(params.work).catch(() => []),
  });
  protected readonly pins = linkedSignal<ReadonlyMap<string, { x: number; y: number }>>(() => new Map((this.saved.hasValue() ? this.saved.value() : []).map((pin) => [pin.root, { x: pin.x, y: pin.y }] as const)));
  /** The node being moved right now, drawn where the pointer holds it before it is kept. */
  protected readonly moved = signal<Moved | null>(null);
  /** The pins the map is drawn with: the kept ones, and the node being moved over them. */
  private readonly drawnPins = computed(() => {
    const moving = this.moved();
    return moving ? new Map(this.pins()).set(moving.root, { x: moving.x, y: moving.y }) : this.pins();
  });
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
  /** Where the author left off, the part the library says «Sigues en»: «Un capítulo» opens on its chapter when no part is open. */
  private readonly resume = resource({
    params: () => ({ work: this.workId() }),
    loader: ({ params }) => this.engine.resume(params.work),
  });
  /**
   * The chapter «Un capítulo» draws: the one last chosen, else the chapter of the part in progress (the open part, else «Sigues
   * en»), as the chronology marks it (fix pass T15), else the engine's suggestion.
   */
  protected readonly groupOption = computed(() => {
    const view = this.view();
    if (!view) return undefined;
    const followed = this.resume.hasValue() ? this.resume.value().follow?.branchId ?? null : null;
    const inProgress = this.chapterOf(view, this.current()) ?? this.chapterOf(view, followed);
    return view.groups.find((option) => option.id === this.lastGroup())
      ?? inProgress
      ?? view.groups.find((option) => option.id === view.suggestedGroup);
  });
  protected readonly general = computed(() => this.group() === null);
  protected readonly layout = computed(() => {
    const view = this.view();
    if (view?.groupId !== this.group() || this.graph.error()) return null;
    const centre = this.mode() === 'around' ? this.centreId() : null;
    return mapLayout(view, this.filters(), { mode: this.mode(), suggestions: this.suggestions(), centre, room: this.room(), pins: this.drawnPins() });
  });
  /** What the graph draws: the layout, and the links of the root pointed at that the view leaves out, while its card is open. */
  protected readonly drawn = computed(() => {
    const [layout, view, root] = [this.layout(), this.view(), this.selected()];
    if (!layout || !view || !root || this.mode() === 'around') return layout;
    const lines = linesOf(view, this.filters(), this.suggestions(), root.node.root.id);
    return { ...layout, edges: [...layout.edges, ...focusEdges(layout, lines)] };
  });
  /** The line chosen when it is not one the view draws (a link of a card in «Todo» or «Un capítulo»): the panel still opens on it. */
  private readonly chosenElsewhere = signal<PlacedEdge | null>(null);
  protected readonly chosenEdge = computed(() => {
    const key = this.edgeKeyChosen();
    const elsewhere = this.chosenElsewhere();
    return this.layout()?.edges.find((placed) => edgeKey(placed.edge) === key) ?? (elsewhere && edgeKey(elsewhere.edge) === key ? elsewhere : undefined);
  });
  protected readonly roots = computed(() => (this.view()?.nodes ?? []).map(({ root }) => root));
  protected readonly centre = computed(() => this.roots().find((root) => root.id === this.centreId()) ?? null);
  /** What «Alrededor de» draws, in a sentence: «Alrededor de Nora: 5 personas, 2 lugares y 1 secreto. «Todo» las dibuja todas.» */
  protected readonly aroundSummary = computed(() => {
    const centre = this.centre();
    const layout = this.layout();
    if (this.mode() !== 'around' || !centre || !layout) return '';
    const view = this.view();
    const around = view ? aroundRoots(view, this.filters(), this.suggestions(), centre.id) : [];
    const list = describeAround(centre.id, around, view?.types ?? [], this.copy.nothingAround);
    return fill(this.copy.aroundSummary, { name: centre.name, list });
  });
  /** The types the drawing holds a root of, so that a type chip with nothing drawn does not look active. */
  protected readonly drawnTypes = computed(() => {
    const layout = this.layout();
    const roots = [...(layout?.nodes ?? []).map(({ node }) => node.root), ...(layout?.more ?? []).flatMap((chip) => chip.roots)];
    return new Set(roots.map((root) => root.typeId));
  });
  /** Whether the author put away «Qué sabe cada personaje», until she looks at a chapter again. */
  protected readonly knowsClosed = signal(false);
  /** The chapter whose people have their knowledge in the panel while nothing on its map is chosen (MapaCapitulo). */
  protected readonly chapterKnows = computed(() => {
    const view = this.view();
    if (this.mode() !== 'chapter' || this.knowsClosed() || !view?.groupId) return null;
    const people = new Set(view.types.filter((kind) => kind.relationMember).map((kind) => kind.id));
    return view.nodes.some(({ root }) => people.has(root.typeId)) ? view.groups.find((group) => group.id === view.groupId) ?? null : null;
  });
  /** The roots a ring had no room for, listed in the panel when its «N más» is pressed. */
  protected readonly moreShown = computed(() => {
    const ring = this.moreRing();
    const chip = this.layout()?.more.find((item) => item.ring === ring);
    const centre = this.centre();
    return chip && centre ? { title: fill(this.copy.moreTitle, { name: centre.name }), count: fill(this.copy.moreChip, { count: String(chip.roots.length) }), roots: chip.roots } : null;
  });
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
    destroy.onDestroy(() => this.panel.detail.set(null));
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
    const view = this.view();
    const kind = view?.types.find((type) => type.id === id);
    if (!view || !kind) return;
    const checked = typeShown(kind, this.filters(), view.groupId !== null);
    this.filters.update((filters) => new Map(filters).set(id, !checked));
  }

  protected showOnly(id: string): void {
    this.moreRing.set(null);
    this.selection.set(id);
    this.around(id);
  }

  protected moveNode(at: Moved): void {
    this.moved.set(at);
  }

  /** The node was put down: it stays there, as the author's own choice. A failed write leaves it where the links put it. */
  protected putNode(at: Moved): void {
    this.moved.set(null);
    const before = this.pins();
    this.pins.set(new Map(before).set(at.root, { x: at.x, y: at.y }));
    void this.engine.pinMapNode(this.workId(), at.root, at.x, at.y).catch(() => this.pins.set(before));
  }

  /** «Reordenar»: the links place every node again. */
  protected clearPins(): void {
    const before = this.pins();
    this.pins.set(new Map());
    void this.engine.clearMapPins(this.workId()).catch(() => this.pins.set(before));
  }

  protected showMore(ring: MoreChip['ring']): void {
    this.edgeKeyChosen.set(null);
    this.moreRing.set(ring);
  }

  /** «Alrededor de»: the root and what is joined to it, with nothing else drawn. */
  private around(id: string): void {
    this.mode.set('around');
    this.centreId.set(id);
    this.showScope(null);
    this.only.set(id);
  }

  /** The chapter a part sits in, as the map lists them: the part's own branch or the nearest one above it. */
  private chapterOf(view: MapView, partId: string | null): MapView['groups'][number] | undefined {
    const nodes = new Map((this.work.work()?.nodes ?? []).map((node) => [node.id, node.parentId] as const));
    for (let id: string | null | undefined = partId; id; id = nodes.get(id)) {
      const group = view.groups.find((option) => option.id === id);
      if (group) return group;
    }
    return undefined;
  }

  /** The character the author last opened when the map has it (never a secret or a place), else the work's first character. */
  private firstCentre(view: MapView): string | null {
    const open = this.work.roots.view()?.summary.id;
    const people = new Set(view.types.filter((kind) => kind.relationMember).map((kind) => kind.id));
    const character = view.nodes.find(({ root }) => root.id === open && people.has(root.typeId));
    return character ? character.root.id : firstCharacter(view);
  }

  protected chooseMode(mode: MapMode): void {
    this.moreRing.set(null);
    if (mode === 'around') {
      const view = this.view();
      const centre = this.centreId() ?? (view ? this.firstCentre(view) : null);
      if (centre) this.around(centre);
      else {
        this.mode.set('around');
        this.showScope(null);
      }
    } else if (mode === 'all') {
      this.mode.set('all');
      this.showScope(null);
    } else {
      const group = this.groupOption();
      this.lookAtChapter();
      if (group) this.showScope(group.id);
    }
  }

  /** The map of a chapter opens with nothing chosen on it, and what its people know beside it. */
  private lookAtChapter(): void {
    this.mode.set('chapter');
    this.closePanels();
    this.selection.set(null);
    this.knowsClosed.set(false);
  }

  /** A chapter chosen in its list: the map is of that chapter then. */
  protected chooseScope(id: string): void {
    this.lookAtChapter();
    this.showScope(id);
  }

  protected edgeKeyOf(placed: PlacedEdge | undefined): string | null {
    return placed ? edgeKey(placed.edge) : null;
  }

  protected chooseEdge(placed: PlacedEdge): void {
    this.linking.set(null);
    this.moreRing.set(null);
    this.chosenElsewhere.set(placed);
    this.edgeKeyChosen.set(edgeKey(placed.edge));
    this.showPanel();
  }

  /** The lines that start or end at a root, as its card lists them: the same list in every view, each with its label. */
  protected linesOf(root: PlacedNode): { id: string; with: string; kind: string; name: string }[] {
    const [view, layout] = [this.view(), this.layout()];
    if (!view || !layout) return [];
    const id = root.node.root.id;
    const nodes = new Map(layout.nodes.map((node) => [node.node.root.id, node]));
    return linesOf(view, this.filters(), this.suggestions(), id).flatMap((edge) => {
      const other = nodes.get(edge.from === id ? edge.to : edge.from);
      if (!other) return [];
      const kind = edge.label ?? (edge.kind === 'suggested' ? this.copy.lineKinds.suggested : isRelation(edge) ? this.copy.lineNoLabel : this.copy.lineKinds.link);
      return [{ id: edgeKey(edge), with: other.node.root.name, kind, name: fill(this.copy.lineWith, { name: other.node.root.name, kind }) }];
    });
  }

  /** A line chosen from the card of one of its ends, by its key: drawn or not in the view that is open. */
  protected chooseEdgeById(key: string): void {
    const placed = placedEdge(this.layout(), this.view(), key);
    if (placed) this.chooseEdge(placed);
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
    this.chooseScope(id);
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

  /**
   * Whether pointing at a root shows its detail beside the map: with the panel open, and never over what the author opened there
   * herself (a line, the words of a new one, a list), which stays until she closes it.
   */
  private readonly pointing = computed(() => this.panel.shown() && !this.chosenEdge() && !this.linkEnds() && !this.knowledgeRoot() && !this.moreShown());

  /** The pointer rests on a root: its detail takes the panel and nothing on the map moves. */
  protected point(id: string): void {
    if (this.pointing()) this.selection.set(id);
  }

  /** One click on a root: the map is drawn again around it, with its detail in the panel, opened if it was folded. */
  protected select(id: string): void {
    this.closePanels();
    this.selection.set(id);
    this.around(id);
    if (!this.panel.shown()) this.panel.ask();
  }

  /** Escape puts away what was chosen, unless a menu on the map took it. */
  protected unselect(event: Event): void {
    if (event.defaultPrevented) return;
    this.closePanels();
    this.selection.set(null);
  }

  private closePanels(): void {
    this.edgeKeyChosen.set(null);
    this.linking.set(null);
    this.moreRing.set(null);
    this.knowledgeRoot.set(null);
  }

  private showPanel(): void {
    if (this.panel.shown()) return;
    // However long the panel takes to open: on a busy computer it may be more than a moment.
    this.holdingUntil = Infinity;
    this.panel.ask();
  }

  /** The panel took part of the window: the drawing stays where it was on screen, or moves just enough to keep the chosen root in it. */
  private hold(before: { readonly width: number; readonly height: number }): void {
    const now = this.frame ?? before;
    this.camera.update((camera) => {
      const [x, y] = [camera.x + (before.width - now.width) / 2, camera.y + (before.height - now.height) / 2];
      const root = this.selected();
      const at = root ? now.width / 2 + x + camera.scale * (root.x - GRAPH.width / 2) : 0;
      return { ...camera, x: x - Math.max(0, at + NODE_ROOM - now.width), y };
    });
    // Written at once, in the frame the panel opens: a frame later the drawing would be seen to jump.
    this.host.nativeElement.querySelector<HTMLElement>('.graph')?.style.setProperty('transform', this.transform());
  }

  /** Going to a root leaves the map as it is, so that coming back finds the same root chosen in the same place. */
  protected go(id: string): void {
    this.memory.keep('map', {
      mode: this.mode(), centre: this.centreId(), only: this.only(), group: this.group(), selection: this.selection(),
      filters: this.filters(), suggestions: this.suggestions(), camera: this.camera(),
    } satisfies Left);
    this.openRoot.emit(id);
  }

  /** What a root says beside it when it is pointed at, while the panel does not: what it is joined to, and where it is named. */
  protected readonly tipOf = computed(() => {
    const beside = this.pointing();
    return (root: PlacedNode): TipText | null =>
      beside ? null : { title: root.node.root.name, body: this.connections(root), foot: `${this.copy.mentionsLabel}: ${this.mentions(root)}` };
  });

  /** What the root is joined to, counted by type as «Alrededor de» would draw it: «7 personajes · 4 secretos». */
  protected connections(root: PlacedNode): string {
    const view = this.view();
    if (!view) return '';
    const counts = new Map<string, number>();
    for (const other of aroundRoots(view, this.filters(), this.suggestions(), root.node.root.id)) counts.set(other.typeId, (counts.get(other.typeId) ?? 0) + 1);
    return view.types.flatMap((kind) => {
      const total = counts.get(kind.id);
      return total ? [`${total} ${(total === 1 ? kind.label : kind.plural).toLocaleLowerCase('es')}`] : [];
    }).join(' · ');
  }

  /** What the root knows, short: «Las cartas y 3 más». */
  protected knows(root: PlacedNode): string {
    const facts = root.node.facts.filter((fact) => fact.state === 'known' && !fact.suspects);
    if (!facts.length) return '';
    return facts.length === 1 ? facts[0].name : fill(this.copy.knowsShort, { first: facts[0].name, count: String(facts.length - 1) });
  }

  /** How often a root is named and where, as its own page says it: «1183 en 17 capítulos y 3 vísperas». */
  protected mentions(root: PlacedNode): string {
    const { mentions, branches } = root.node;
    const places = placesLine(placesOf(this.work.work()?.nodes ?? [], branches, es.roots.connections.plan), es.roots.connections.and);
    return places
      ? fill(this.copy.mentionsShortInGroups, { mentions: String(mentions), places })
      : fill(this.copy.mentionsShort, { mentions: String(mentions) });
  }

  protected zoom(factor: number): void {
    this.camera.update((camera) => this.kept({ ...camera, scale: Math.max(MIN_SCALE, Math.min(3, camera.scale * factor)) }));
  }

  protected center(): void {
    this.fit();
  }

  /**
   * Puts the map in view, in the part the floating pieces leave free (the legend and the zoom below), never larger than it is
   * drawn. «Alrededor de» fits whole. «Todo» and «Un capítulo» open readable: when everything would be shrunk below legible,
   * they open at legible size from the top of the drawing (the people first), and the rest is reached by panning. The scale
   * is the whole map's, never its first block's alone, so that a map that fits at a legible size opens whole (fix pass T2).
   */
  private fit(): void {
    const measured = this.measure();
    if (!measured) {
      this.camera.set(ORIGIN);
      return;
    }
    const { nodes, whole, room, frame, half, crowded } = measured;
    this.extent = { box: whole, room, frame: { width: frame.width, height: frame.height }, half };
    // A crowded map opens on its roots (the lines that bend far out are reached by moving it), so that none is cut at the sides.
    this.camera.set(cameraFor(crowded ? boundsOf(nodes) : whole, frame, room, { half, crowded }));
  }

  /** What the drawing takes now and the room it has, or none when nothing is drawn. */
  private measure() {
    const root = this.host.nativeElement;
    const map = root.querySelector<HTMLElement>('.map');
    const graph = root.querySelector<HTMLElement>('.graph');
    const nodes = [...(graph?.querySelectorAll<HTMLElement>('.vv-node') ?? [])];
    if (!map || !graph || !nodes.length) return null;
    const frame = map.getBoundingClientRect();
    const panels = [...root.querySelectorAll('.legend, .zoom')].map((panel) => panel.getBoundingClientRect());
    const room = roomOf(frame, panels);
    const whole = withLines(boundsOf(nodes), [...graph.querySelectorAll<SVGPathElement>('svg path[data-from]')]);
    const crowded = this.mode() !== 'around' && Math.min(room.width / whole.width, room.height / whole.height) < FIT_MIN;
    const half = { width: graph.offsetWidth / 2, height: graph.offsetHeight / 2 };
    return { nodes, whole, room, frame, half, crowded };
  }

  /**
   * The part the camera may reach follows the drawing, not only the last fit: a type switched on, a root or a line added makes it larger
   * (or smaller), and the camera stays where it is. A map with nothing drawn keeps none.
   */
  private readonly reaching = afterRenderEffect(() => {
    this.layout();
    this.drawn();
    const measured = this.measure();
    if (!measured) {
      this.extent = null;
      return;
    }
    const { whole, room, frame, half } = measured;
    this.extent = { box: whole, room, frame: { width: frame.width, height: frame.height }, half };
  });

  /** What the camera was last fitted to, so that moving it never takes the drawing out of reach. */
  private extent: { box: Bounds; room: Room; frame: { width: number; height: number }; half: { width: number; height: number } } | null = null;

  /**
   * The camera kept where the drawing can be seen: a drawing larger than the room (a crowded chapter) can be moved until its last
   * row stands whole above the band under the map and its first below the top; a smaller one stays inside the room.
   */
  private kept(camera: { x: number; y: number; scale: number }): { x: number; y: number; scale: number } {
    const { extent } = this;
    if (!extent) return camera;
    const { box, room, frame, half } = extent;
    const scale = camera.scale;
    return {
      ...camera,
      x: keptAlong({ start: box.left - half.width, end: box.right - half.width }, { start: room.left, size: room.width }, { centre: frame.width / 2, offset: camera.x, scale }),
      y: keptAlong({ start: box.top - half.height, end: box.bottom - half.height }, { start: room.top, size: room.height }, { centre: frame.height / 2, offset: camera.y, scale }),
    };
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

  /** Two fingers on the trackpad, or the wheel, move the drawing as dragging it does. */
  protected wheelPan(event: WheelEvent): void {
    if (event.ctrlKey) return;
    event.preventDefault();
    this.pan(-event.deltaX, -event.deltaY);
  }

  private pan(dx: number, dy: number): void {
    this.camera.update((camera) => this.kept({ ...camera, x: camera.x + dx, y: camera.y + dy }));
  }
}

/**
 * Where the camera may stand along one axis: a drawing longer than the room is moved until its far edge stands on the room's end and
 * its near edge on the room's start; a shorter one stays inside the room.
 */
function keptAlong(drawing: { start: number; end: number }, room: { start: number; size: number }, camera: { centre: number; offset: number; scale: number }): number {
  const [near, far] = [camera.centre + camera.offset + camera.scale * drawing.start, camera.centre + camera.offset + camera.scale * drawing.end];
  // The offsets that put the near edge on the room's start and the far edge on its end.
  const [atStart, atEnd] = [camera.offset + (room.start - near), camera.offset + (room.start + room.size - far)];
  return far - near > room.size ? Math.min(atStart, Math.max(atEnd, camera.offset)) : Math.min(atEnd, Math.max(atStart, camera.offset));
}

/** The line with this key as the panel takes it: the one drawn, or one the view does not draw, between the roots it does. */
function placedEdge(layout: MapLayout | null, view: MapView | null, key: string): PlacedEdge | undefined {
  const drawn = layout?.edges.find((placed) => edgeKey(placed.edge) === key);
  if (drawn) return drawn;
  const edge = view?.edges.find((item) => edgeKey(item) === key);
  const find = (id: string | undefined): PlacedNode | undefined => layout?.nodes.find((node) => node.node.root.id === id);
  const [from, to] = [find(edge?.from), find(edge?.to)];
  return edge && from && to ? { edge, from, to, x: 0, y: 0, id: key, d: '' } : undefined;
}

/** The work's first character in the lateral's order (by its own order, then by name): where a map opens by itself. */
function firstCharacter(view: MapView): string | null {
  const people = new Set(view.types.filter((kind) => kind.relationMember).map((kind) => kind.id));
  const names = new Intl.Collator('es', { sensitivity: 'base' });
  const ranked = view.nodes.map(({ root }) => root).filter((root) => people.has(root.typeId))
    .sort((a, b) => ((a.order ?? Infinity) - (b.order ?? Infinity)) || names.compare(a.name, b.name));
  return ranked[0]?.id ?? view.nodes[0]?.root.id ?? null;
}

/** The part of the map the floating pieces leave free (the legend and the zoom below), inside a margin. */
function roomOf(frame: DOMRect, panels: readonly DOMRect[]): { left: number; top: number; width: number; height: number } {
  const bottom = Math.max(MARGIN, ...panels.map((box) => frame.bottom - box.top + MARGIN));
  return { left: MARGIN, top: MARGIN, width: Math.max(1, frame.width - 2 * MARGIN), height: Math.max(1, frame.height - MARGIN - bottom) };
}

type Bounds = ReturnType<typeof boundsOf>;
type Room = ReturnType<typeof roomOf>;

/**
 * Where the camera puts a box of the graph: a box that fits at its size keeps it, a larger one is shrunk to fit (never
 * below legible when the map is crowded). A crowded map starts at the top of the drawing; any other is centred.
 */
function cameraFor(box: Bounds, frame: DOMRect, room: Room, how: { half: { width: number; height: number }; crowded: boolean }): { x: number; y: number; scale: number } {
  const { half, crowded } = how;
  const fits = Math.min(room.width / box.width, room.height / box.height);
  // A crowded map opens as wide as the room holds it (never smaller than legible), and is reached downward by moving it.
  const scale = fits >= 1 ? 1 : crowded ? Math.max(FIT_MIN, Math.min(1, room.width / box.width)) : Math.max(MIN_SCALE, fits);
  const [centreX, centreY] = [(box.left + box.right) / 2 - half.width, (box.top + box.bottom) / 2 - half.height];
  const x = room.left + room.width / 2 - frame.width / 2 - scale * centreX;
  const y = crowded
    ? room.top - frame.height / 2 - scale * (box.top - half.height)
    : room.top + room.height / 2 - frame.height / 2 - scale * centreY;
  return { x, y, scale };
}

/** The box the nodes take widened to the lines that bend past them, so that none leaves the view. */
function withLines(box: Bounds, lines: readonly SVGPathElement[]): Bounds {
  const found = lines.map((line) => line.getBBox());
  const [left, right] = [Math.min(box.left, ...found.map((b) => b.x)), Math.max(box.right, ...found.map((b) => b.x + b.width))];
  const [top, bottom] = [Math.min(box.top, ...found.map((b) => b.y)), Math.max(box.bottom, ...found.map((b) => b.y + b.height))];
  return { left, right, top, bottom, width: Math.max(1, right - left), height: Math.max(1, bottom - top) };
}

/** The box the nodes take, in the graph's own coordinates. */
function boundsOf(nodes: readonly HTMLElement[]): { left: number; right: number; top: number; bottom: number; width: number; height: number } {
  const box = nodes.reduce(
    (found, node) => {
      const [x, y] = [parseFloat(node.style.left), parseFloat(node.style.top)];
      const [halfWidth, halfHeight] = [node.offsetWidth / 2, node.offsetHeight / 2];
      return { left: Math.min(found.left, x - halfWidth), right: Math.max(found.right, x + halfWidth), top: Math.min(found.top, y - halfHeight), bottom: Math.max(found.bottom, y + halfHeight) };
    },
    { left: Infinity, right: -Infinity, top: Infinity, bottom: -Infinity },
  );
  return { ...box, width: Math.max(1, box.right - box.left), height: Math.max(1, box.bottom - box.top) };
}

/** What is around a root, in words: «2 personajes, 1 lugar y 1 secreto». */
function describeAround(centre: string, roots: readonly RootSummary[], kinds: readonly RootType[], nothing: string): string {
  const counts = new Map<string, number>();
  for (const root of roots) {
    if (root.id !== centre) counts.set(root.typeId, (counts.get(root.typeId) ?? 0) + 1);
  }
  const parts = kinds.filter((kind) => counts.has(kind.id)).map((kind) => {
    const count = counts.get(kind.id) ?? 0;
    return `${count} ${(count === 1 ? kind.label : kind.plural).toLocaleLowerCase('es')}`;
  });
  return parts.length > 1 ? `${parts.slice(0, -1).join(', ')} y ${parts.at(-1)}` : (parts[0] ?? nothing);
}
