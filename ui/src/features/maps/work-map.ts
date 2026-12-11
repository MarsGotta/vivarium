import { ChangeDetectionStrategy, Component, computed, DestroyRef, effect, inject, input, linkedSignal, output, resource, signal } from '@angular/core';
import { KiButton, KiEmptyState, KiIcon, KiIconButton } from '@kimen/angular';
import { agree, es, fill } from '../../copy/es';
import type { MapView } from '../../engine/bindings';
import { Engine } from '../../engine/engine.service';
import { WorkStore } from '../../state/work.store';
import { MapControls } from './controls';
import { MapAlone } from './alone';
import { MapGraph } from './graph';
import { MapKnowledge } from './knowledge';
import { mapLayout, neighbours, type MapLayout, type PlacedNode, rootConnections } from './layout';

const ORIGIN = { x: 0, y: 0, scale: 1 };
const PANS = new Map([['ArrowLeft', [-40, 0]], ['ArrowRight', [40, 0]], ['ArrowUp', [0, -40]], ['ArrowDown', [0, 40]]]);

@Component({
  selector: 'vv-map',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiButton, KiEmptyState, KiIcon, KiIconButton, MapAlone, MapControls, MapGraph, MapKnowledge],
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
  private readonly camera = signal(ORIGIN);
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
    return mapLayout(only ? neighbours(view, only) : view, this.filters());
  });
  protected readonly selected = computed(() => {
    const nodes = this.layout()?.nodes ?? [];
    return nodes.find(({ node }) => node.root.id === this.selection()) ?? nodes[0];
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
    this.center();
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

  protected mentionSummary(root: PlacedNode): string {
    const { mentions, groups } = root.node;
    const level = this.view()?.groupLevel;
    const group = groups === 1 ? level?.noun : level?.plural;
    return groups && group
      ? fill(this.copy.mentionsInGroups, { mentions: String(mentions), groups: String(groups), group })
      : fill(this.copy.mentions, { mentions: String(mentions) });
  }

  protected zoom(factor: number): void {
    this.camera.update((camera) => ({ ...camera, scale: Math.max(0.35, Math.min(3, camera.scale * factor)) }));
  }

  protected center(): void {
    this.camera.set(ORIGIN);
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
