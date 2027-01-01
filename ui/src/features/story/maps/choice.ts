import { computed, DestroyRef, effect, inject, signal, type TemplateRef, untracked } from '@angular/core';
import { es, fill } from '../../../copy/es';
import type { MapView, RootSummary } from '../../../engine/bindings';
import { edgeKey, type MapLayout, type MapMode, type MoreChip, type PlacedEdge, type PlacedNode } from '../../../rules/story/map-layout';
import { MapPanel } from '../../../state/shell/map-panel';

/** What the choice asks of the map it is made on. */
export interface Charted {
  view(): MapView | null;
  layout(): MapLayout | null;
  mode(): MapMode;
  centre(): RootSummary | null;
  /** The panel is folded and about to open for what was chosen. */
  opening(): void;
}

/**
 * What the author has chosen on the map (a root, a line, the roots of a «N más», what a root knows, the two ends of a new
 * line), which takes the shell's panel while there is something. Made where the map is, and gone with it.
 */
export class MapChoice {
  private readonly panel = inject(MapPanel);
  private readonly root = signal<string | null>(null);
  /** The ring whose «N más» the author opened. */
  private readonly ring = signal<MoreChip['ring'] | null>(null);
  /** The line whose panel is open, by its key. */
  private readonly line = signal<string | null>(null);
  /** The line chosen when it is not one the view draws (a link of a card in «Todo»): the panel still opens on it. */
  private readonly elsewhere = signal<PlacedEdge | null>(null);
  private readonly ends = signal<{ readonly from: string; readonly to: string } | null>(null);
  private readonly known = signal<{ readonly id: string; readonly name: string } | null>(null);
  /** Whether the author put away «Qué sabe cada personaje», until she looks at a chapter again. */
  private readonly knowsAway = signal(false);

  readonly rootId = this.root.asReadonly();
  /** The two roots «Conectar dos raíces» is asked for; the second is empty until she picks it. */
  readonly linking = this.ends.asReadonly();
  /** The root whose knowledge chapter by chapter the author asked to see, from the node menu. */
  readonly knowledge = this.known.asReadonly();
  /** The chosen root as it is drawn. Nothing is until the author picks one: no card opens by itself. */
  readonly selected = computed(() => (this.map.layout()?.nodes ?? []).find(({ node }) => node.root.id === this.root()));
  readonly edge = computed(() => {
    const key = this.line();
    const elsewhere = this.elsewhere();
    return this.map.layout()?.edges.find((placed) => edgeKey(placed.edge) === key) ?? (elsewhere && edgeKey(elsewhere.edge) === key ? elsewhere : undefined);
  });
  readonly drawnEdge = computed(() => {
    const placed = this.edge();
    return placed ? edgeKey(placed.edge) : null;
  });
  /** The roots a ring had no room for, listed in the panel when its «N más» is pressed. */
  readonly more = computed(() => {
    const ring = this.ring();
    const chip = this.map.layout()?.more.find((item) => item.ring === ring);
    const centre = this.map.centre();
    return chip && centre ? { title: fill(es.maps.moreTitle, { name: centre.name }), count: fill(es.maps.moreChip, { count: String(chip.roots.length) }), roots: chip.roots } : null;
  });
  /** The chapter whose people have their knowledge in the panel while nothing on its map is chosen (MapaCapitulo). */
  readonly chapterKnows = computed(() => {
    const view = this.map.view();
    if (this.map.mode() !== 'chapter' || this.knowsAway() || !view?.groupId) return null;
    const people = new Set(view.types.filter((kind) => kind.relationMember).map((kind) => kind.id));
    return view.nodes.some(({ root }) => people.has(root.typeId)) ? view.groups.find((group) => group.id === view.groupId) ?? null : null;
  });
  /**
   * Whether pointing at a root shows its detail beside the map: with the panel open, and never over what the author opened there
   * herself (a line, the words of a new one, a list), which stays until she closes it.
   */
  readonly pointing = computed(() => this.panel.shown() && !this.edge() && !this.knowledge() && !this.more());

  constructor(private readonly map: Charted, root: string | null) {
    this.root.set(root);
    inject(DestroyRef).onDestroy(() => this.panel.detail.set(null));
  }

  /** The detail of what is chosen takes the shell's panel with `template`, and gives it back when nothing is chosen. */
  publish(template: () => TemplateRef<unknown> | undefined): void {
    const some = computed(() => Boolean(this.edge() || this.knowledge() || this.more() || this.selected() || this.chapterKnows()));
    effect(() => {
      const shown = some() ? template() : null;
      untracked(() => this.panel.detail.set(shown ?? null));
    });
  }

  /** The root is the chosen one from now, or none is. */
  choose(root: string | null): void {
    this.root.set(root);
  }

  /** The pointer rests on a root: its detail takes the panel and nothing on the map moves. */
  point(root: string): void {
    if (this.pointing()) this.root.set(root);
  }

  /** A click on a root: its detail takes the panel, opened if it was folded, over whatever was there. */
  press(root: string): void {
    this.close();
    this.root.set(root);
    if (!this.panel.shown()) this.panel.ask();
  }

  /** Puts away all that was chosen. */
  clear(): void {
    this.close();
    this.root.set(null);
  }

  /** A chapter is looked at: nothing is chosen on it, and what its people know is beside it again. */
  clearForChapter(): void {
    this.clear();
    this.knowsAway.set(false);
  }

  /** Escape puts away what was chosen, unless a menu on the map took it. */
  escape(event: Event): void {
    if (!event.defaultPrevented) this.clear();
  }

  private close(): void {
    this.line.set(null);
    this.ends.set(null);
    this.ring.set(null);
    this.known.set(null);
  }

  showMore(ring: MoreChip['ring']): void {
    this.line.set(null);
    this.ring.set(ring);
  }

  closeMore(): void {
    this.ring.set(null);
  }

  showEdge(placed: PlacedEdge): void {
    this.ends.set(null);
    this.ring.set(null);
    this.elsewhere.set(placed);
    this.line.set(edgeKey(placed.edge));
    if (this.panel.shown()) return;
    this.map.opening();
    this.panel.ask();
  }

  /** A line chosen from the card of one of its ends, by its key: drawn or not in the view that is open. */
  showEdgeById(key: string): void {
    const placed = placedEdge(this.map.layout(), this.map.view(), key);
    if (placed) this.showEdge(placed);
  }

  closeEdge(): void {
    this.line.set(null);
  }

  /**
   * A node was dragged onto another, or «Vincular con…» was chosen (then there is no second end yet). A line between a
   * character and another root starts at the other root, where its words make sense.
   */
  startLink(from: string, to: string | null = null): void {
    this.line.set(null);
    const turned = to !== null && this.person(from) && !this.person(to);
    this.ends.set(turned ? { from: to, to: from } : { from, to: to ?? '' });
  }

  endLink(): void {
    this.ends.set(null);
  }

  showKnowledge(id: string): void {
    const node = this.map.view()?.nodes.find(({ root }) => root.id === id)?.root;
    if (node) this.known.set({ id, name: node.name });
  }

  closeKnowledge(): void {
    this.known.set(null);
  }

  putKnowsAway(): void {
    this.knowsAway.set(true);
  }

  private person(id: string): boolean {
    const view = this.map.view();
    const type = view?.nodes.find(({ root }) => root.id === id)?.root.typeId;
    return Boolean(view?.types.find((kind) => kind.id === type)?.relationMember);
  }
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
