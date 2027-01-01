import { ChangeDetectionStrategy, Component, computed, DestroyRef, effect, inject, input, linkedSignal, output, resource, signal, type TemplateRef, untracked, viewChild } from '@angular/core';
import { KiButton, KiEmptyState, KiIcon, KiIconButton } from '@kimen/angular';
import { agree, es, fill } from '../../../copy/es';
import type { MapView } from '../../../engine/bindings';
import { Engine } from '../../../engine/engine.service';
import { placesLine, placesOf } from '../../../rules/roots/connections';
import type { TipText } from '../../../rules/tip';
import { MapPinsStore } from '../../../state/story/map-pins.store';
import { ShellActions } from '../../../state/shell/shell-actions';
import { ViewMemory } from '../../../state/shell/view-memory';
import { RootStore } from '../../../state/roots/root.store';
import { CentreStore } from '../../../state/shell/centre.store';
import { OpenWorkStore } from '../../../state/tree/open-work.store';
import { MapCamera } from './camera';
import { MapChapterKnows } from './chapter-knows';
import { MapChoice } from './choice';
import { MapControls } from './controls';
import { MapAlone } from './alone';
import { MapDetail } from './detail';
import { MapLegend } from './legend';
import { MapGraph } from './graph';
import { MapEdgePanel } from './edge-panel';
import { MapKnowledge } from './knowledge';
import { MapLink } from './link';
import type { Camera } from '../../../rules/story/map-camera';
import { aroundSentence, joinedTo, knowsShort, lineRows, type LineRow } from '../../../rules/story/map-words';
import { focusEdges, linesOf, mapLayout, typeShown, type MapMode, type PlacedNode } from '../../../rules/story/map-layout';
import { Press } from './press';
import { Wait } from '../../../shared/wait';

/** What the map had chosen when the author left it for a root. */
interface Left {
  readonly mode: MapMode;
  readonly centre: string | null;
  readonly only: string | null;
  readonly group: string | null;
  readonly selection: string | null;
  readonly filters: ReadonlyMap<string, boolean>;
  readonly suggestions: boolean;
  readonly camera: Camera;
}

@Component({
  selector: 'vv-map',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiButton, KiEmptyState, KiIcon, KiIconButton, MapAlone, MapChapterKnows, MapControls, MapDetail, MapEdgePanel, MapGraph, MapKnowledge, MapLegend, MapLink, Wait],
  providers: [Press, MapPinsStore],
  templateUrl: './work-map.html',
  styleUrl: './work-map.css',
  host: { '(keydown.escape)': 'choice.escape($event)' },
})
export class WorkMap {
  readonly workId = input.required<string>();
  readonly current = input<string | null>(null);
  readonly openRoot = output<string>();

  private readonly engine = inject(Engine);
  private readonly views = inject(CentreStore);
  private readonly openWork = inject(OpenWorkStore);
  private readonly rootStore = inject(RootStore);
  private readonly memory = inject(ViewMemory);
  private readonly left = this.memory.recall<Left>('map');
  private readonly group = signal<string | null>(this.left?.group ?? null);
  private readonly lastGroup = signal<string | null>(this.left?.group ?? null);
  protected readonly filters = signal(new Map<string, boolean>(this.left?.filters));
  /** Whether the lines the scenes suggest are drawn: off until the author asks (Mapa). */
  protected readonly suggestions = signal(this.left?.suggestions ?? false);
  /** The root whose neighbours alone are drawn, from the node menu. */
  protected readonly only = signal<string | null>(this.left?.only ?? null);
  /** What the map draws: what is around a root, one chapter, or everything. */
  protected readonly mode = signal<MapMode>(this.left?.mode ?? 'around');
  /** The root «Alrededor de» is around. */
  protected readonly centreId = signal<string | null>(this.left?.centre ?? null);
  private readonly detailTemplate = viewChild<TemplateRef<unknown>>('panelDetail');
  private readonly press = inject(Press);
  protected readonly pins = inject(MapPinsStore);

  constructor() {
    effect(() => {
      const root = this.views.mapRoot();
      if (!root) return;
      this.views.answered();
      this.camera.forget();
      this.choice.choose(root);
      this.around(root);
    });
    // Opening the map with no root asked for: around the root the author last opened, or else the work's first character, chosen.
    effect(() => {
      const view = this.view();
      if (!view || untracked(this.centreId) !== null || untracked(this.mode) !== 'around') return;
      const first = untracked(() => this.firstCentre(view));
      if (!first) return;
      this.centreId.set(first);
      this.only.set(first);
      this.choice.choose(first);
    });
    this.press.opens = (root) => { this.go(root); };
    this.pins.follow(this.workId);
    this.choice.publish(this.detailTemplate);
  }

  protected readonly camera: MapCamera = new MapCamera({
    scope: () => `${this.workId()}|${this.mode()}|${this.group()}|${this.only()}`,
    layout: () => this.layout(),
    drawn: () => this.drawn(),
    fitsWhole: () => this.mode() === 'around',
    chosen: () => this.choice.selected(),
  }, this.left?.camera ?? null);
  protected readonly choice: MapChoice = new MapChoice({
    view: () => this.view(),
    layout: () => this.layout(),
    mode: () => this.mode(),
    centre: () => this.centre(),
    opening: () => this.camera.awaitPanel(),
  }, this.left?.selection ?? null);
  private readonly revision = signal(0);
  private readonly listening = this.listenForChanges();
  protected readonly copy = es.maps;
  protected readonly newRoot = es.templates.newRoot;
  protected readonly shell = inject(ShellActions);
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
    return mapLayout(view, this.filters(), { mode: this.mode(), suggestions: this.suggestions(), centre, room: this.camera.room(), pins: this.pins.drawn() });
  });
  /** What the graph draws: the layout, and the links of the root pointed at that the view leaves out, while its card is open. */
  protected readonly drawn = computed(() => {
    const [layout, view, root] = [this.layout(), this.view(), this.choice.selected()];
    if (!layout || !view || !root || this.mode() === 'around') return layout;
    const lines = linesOf(view, this.filters(), this.suggestions(), root.node.root.id);
    return { ...layout, edges: [...layout.edges, ...focusEdges(layout, lines)] };
  });
  protected readonly roots = computed(() => (this.view()?.nodes ?? []).map(({ root }) => root));
  protected readonly centre = computed(() => this.roots().find((root) => root.id === this.centreId()) ?? null);
  /** The map as the author has it, for what is said of its roots. */
  private readonly shownMap = computed(() => {
    const view = this.view();
    return view ? { view, filters: this.filters(), suggestions: this.suggestions() } : null;
  });
  protected readonly aroundSummary = computed(() => {
    const [shown, centre] = [this.shownMap(), this.centre()];
    return this.mode() === 'around' && centre && shown && this.layout() ? aroundSentence(shown, centre) : '';
  });
  /** The types the drawing holds a root of, so that a type chip with nothing drawn does not look active. */
  protected readonly drawnTypes = computed(() => {
    const layout = this.layout();
    const roots = [...(layout?.nodes ?? []).map(({ node }) => node.root), ...(layout?.more ?? []).flatMap((chip) => chip.roots)];
    return new Set(roots.map((root) => root.typeId));
  });
  protected readonly canRelate = computed(() => this.view()?.types.some((kind) => kind.relation) ?? false);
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
    this.camera.reset();
  }

  protected toggle(id: string): void {
    const view = this.view();
    const kind = view?.types.find((type) => type.id === id);
    if (!view || !kind) return;
    const checked = typeShown(kind, this.filters(), view.groupId !== null);
    this.filters.update((filters) => new Map(filters).set(id, !checked));
  }

  protected showOnly(id: string): void {
    this.choice.closeMore();
    this.choice.choose(id);
    this.around(id);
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
    const nodes = new Map((this.openWork.work()?.nodes ?? []).map((node) => [node.id, node.parentId] as const));
    for (let id: string | null | undefined = partId; id; id = nodes.get(id)) {
      const group = view.groups.find((option) => option.id === id);
      if (group) return group;
    }
    return undefined;
  }

  /** The character the author last opened when the map has it (never a secret or a place), else the work's first character. */
  private firstCentre(view: MapView): string | null {
    const open = this.rootStore.view()?.summary.id;
    const people = new Set(view.types.filter((kind) => kind.relationMember).map((kind) => kind.id));
    const character = view.nodes.find(({ root }) => root.id === open && people.has(root.typeId));
    return character ? character.root.id : firstCharacter(view);
  }

  protected chooseMode(mode: MapMode): void {
    this.choice.closeMore();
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
    this.choice.clearForChapter();
  }

  /** A chapter chosen in its list: the map is of that chapter then. */
  protected chooseScope(id: string): void {
    this.lookAtChapter();
    this.showScope(id);
  }

  protected linesOf(root: PlacedNode): LineRow[] {
    const [shown, layout] = [this.shownMap(), this.layout()];
    return shown && layout ? lineRows(shown, layout, root.node.root.id) : [];
  }

  /** The map reads again once the engine says a file changed, and at once when the panel wrote one. */
  protected refresh(): void {
    this.revision.update((value) => value + 1);
  }

  protected relate(id: string): void {
    this.rootStore.showDialog({ kind: 'relation', first: id, open: false });
  }

  /** A chapter chosen in the knowledge list opens that chapter's map. */
  protected showChapter(id: string): void {
    this.choice.closeKnowledge();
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

  /** One click on a root: the map is drawn again around it, with its detail in the panel, opened if it was folded. */
  protected select(id: string): void {
    this.choice.press(id);
    this.around(id);
  }

  /** Going to a root leaves the map as it is, so that coming back finds the same root chosen in the same place. */
  protected go(id: string): void {
    this.memory.keep('map', {
      mode: this.mode(), centre: this.centreId(), only: this.only(), group: this.group(), selection: this.choice.rootId(),
      filters: this.filters(), suggestions: this.suggestions(), camera: this.camera.place(),
    } satisfies Left);
    this.openRoot.emit(id);
  }

  /** What a root says beside it when it is pointed at, while the panel does not: what it is joined to, and where it is named. */
  protected readonly tipOf = computed(() => {
    const beside = this.choice.pointing();
    return (root: PlacedNode): TipText | null =>
      beside ? null : { title: root.node.root.name, body: this.connections(root), foot: `${this.copy.mentionsLabel}: ${this.mentions(root)}` };
  });

  protected connections(root: PlacedNode): string {
    const shown = this.shownMap();
    return shown ? joinedTo(shown, root.node.root.id) : '';
  }

  protected readonly knows = knowsShort;

  /** How often a root is named and where, as its own page says it: «1183 en 17 capítulos y 3 vísperas». */
  protected mentions(root: PlacedNode): string {
    const { mentions, branches } = root.node;
    const places = placesLine(placesOf(this.openWork.work()?.nodes ?? [], branches, es.roots.connections.plan), es.roots.connections.and);
    return places
      ? fill(this.copy.mentionsShortInGroups, { mentions: String(mentions), places })
      : fill(this.copy.mentionsShort, { mentions: String(mentions) });
  }
}

/** The work's first character in the lateral's order (by its own order, then by name): where a map opens by itself. */
function firstCharacter(view: MapView): string | null {
  const people = new Set(view.types.filter((kind) => kind.relationMember).map((kind) => kind.id));
  const names = new Intl.Collator('es', { sensitivity: 'base' });
  const ranked = view.nodes.map(({ root }) => root).filter((root) => people.has(root.typeId))
    .sort((a, b) => ((a.order ?? Infinity) - (b.order ?? Infinity)) || names.compare(a.name, b.name));
  return ranked[0]?.id ?? view.nodes[0]?.root.id ?? null;
}
