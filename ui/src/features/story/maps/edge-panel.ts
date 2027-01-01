import { ChangeDetectionStrategy, Component, computed, inject, input, linkedSignal, output, resource, type Resource, type Signal, signal } from '@angular/core';
import { KiButton, KiIcon, KiIconButton } from '@kimen/angular';
import { es, fill } from '../../../copy/es';
import type { EdgeOrigin, MapEdge, MapEdgeKind, RelationScenes, RootSummary, RootType } from '../../../engine/bindings';
import { sceneTally } from '../../../rules/roots/connections';
import { initials } from '../../../rules/names';
import { partName } from '../../../rules/story/timeline-days';
import { firmWord } from '../../../rules/phrases';
import { Engine } from '../../../engine/engine.service';
import { RootStore } from '../../../state/roots/root.store';
import { RootCatalogueStore } from '../../../state/roots/root-catalogue.store';
import { RootLinksStore } from '../../../state/roots/root-links.store';
import { OpenWorkStore } from '../../../state/tree/open-work.store';
import { MapEdgeOrigin, type EdgeField } from './edge-origin';
import { edgeKey, type PlacedEdge } from '../../../rules/story/map-layout';
import { Waits } from '../../../shared/waits';
import { Wait } from '../../../shared/wait';

/** Where a suggested line starts and where it goes, so that accepting it asks for its words. */
export interface SuggestionEnds {
  readonly owner: string;
  readonly to: string;
}

const fromRelationship = (origin: EdgeOrigin, edge: MapEdge): boolean =>
  origin.kind === 'relationship' && (!edge.relationshipId || origin.rootId === edge.relationshipId);

/** Which reasons a line of each kind is drawn for: its own kind and words, not those of the other lines between the same two roots. */
const MATCHES: Record<MapEdgeKind, (origin: EdgeOrigin, edge: MapEdge) => boolean> = {
  suggested: (origin) => origin.kind === 'suggestion',
  labelled: (origin, edge) => origin.kind === 'labelled' && (origin.label ?? null) === (edge.label ?? null),
  link: (origin) => origin.kind === 'text' || origin.kind === 'field',
  draft: (origin, edge) => (edge.relationshipId ? fromRelationship(origin, edge) : origin.kind === 'field'),
  relationship: fromRelationship,
};

/**
 * What was read of a line stays while the same line is read again, so that what the author is choosing in its panel is not
 * made anew (as `view` does for the map). Another line, or a reading that fails, leaves nothing.
 */
function whileReadAgain<T>(line: Signal<string>, read: Resource<T | undefined>): Signal<T | null> {
  return linkedSignal<{ readonly line: string; readonly value: T | null; readonly failed: boolean }, T | null>({
    source: () => ({ line: line(), value: read.hasValue() ? read.value() : null, failed: Boolean(read.error()) }),
    computation: (now, before) => now.value ?? (now.failed || before?.source.line !== now.line ? null : before.value),
  });
}

/**
 * What the author sees when she presses a line of the map (Mapa «Detalle de la línea»): its two ends, its label on the
 * map, the scenes the two share, the last one and its state, the way to the relation and to change an end; archiving and
 * deleting are two quiet buttons at its foot (Mapa draws no «⋯» in the header: fix pass T30).
 */
@Component({
  selector: 'vv-map-edge',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiButton, KiIcon, KiIconButton, MapEdgeOrigin, Waits, Wait],
  templateUrl: './edge-panel.html',
  styleUrl: './edge-panel.css',
})
export class MapEdgePanel {
  readonly workId = input.required<string>();
  readonly edge = input.required<PlacedEdge>();
  readonly candidates = input.required<readonly RootSummary[]>();
  readonly types = input.required<readonly RootType[]>();
  /** Counts up whenever the map is read again, so that the panel reads its line again too. */
  readonly revision = input(0);
  readonly closed = output<void>();
  /** A change was written: the map reads again. */
  readonly changed = output<void>();
  readonly openRoot = output<string>();
  readonly accept = output<SuggestionEnds>();
  protected readonly copy = es.maps.edge;
  private readonly engine = inject(Engine);
  private readonly openWork = inject(OpenWorkStore);
  private readonly roots = inject(RootStore);
  private readonly links = inject(RootLinksStore);
  private readonly rootList = inject(RootCatalogueStore);
  private readonly line = computed(() => [this.workId(), edgeKey(this.edge().edge), this.edge().edge.relationshipId].join('|'));
  /** What is typed in the label of this line: it, the refusal and the archived relationship below are never another line's. */
  protected readonly label = linkedSignal<string, string | null>({ source: this.line, computation: () => null });
  protected readonly busy = signal(false);
  /** What the last change could not do, said under the line's reasons. */
  protected readonly problem = linkedSignal<string, string | null>({ source: this.line, computation: () => null });
  /** A relationship archived from here, so that it can be taken back. */
  protected readonly archived = linkedSignal<string, RootSummary | null>({ source: this.line, computation: () => null });

  protected readonly detail = resource({
    params: () => ({ work: this.workId(), first: this.edge().edge.from, second: this.edge().edge.to, revision: this.revision() }),
    loader: ({ params }) => this.engine.mapEdge(params.work, params.first, params.second),
  });
  protected readonly data = whileReadAgain(this.line, this.detail);
  /** The scenes of the relationship the line stands for, when it stands for one: how many, in how many chapters, the last. */
  protected readonly together = resource<RelationScenes | undefined, { work: string; root: string; revision: number } | undefined>({
    params: () => {
      const root = this.edge().edge.relationshipId;
      return root ? { work: this.workId(), root, revision: this.revision() } : undefined;
    },
    loader: ({ params }) => this.engine.relationScenes(params.work, params.root),
  });
  private readonly shared = whileReadAgain(this.line, this.together);
  /** The reason the line is drawn when it is a relationship: its file, its label, and the archive and delete at its foot. */
  protected readonly relationOrigin = computed(() => this.origins().find((origin) => origin.kind === 'relationship'));
  /** The two ends as the board marks them, by their initials, joined in moss; what is not a person is drawn quieter. */
  protected readonly endMarks = computed(() => {
    const { from, to } = this.edge();
    return [from, to].map((end) => ({ ini: initials(end.node.root.name), thing: !end.person, icon: end.person ? null : (end.type?.icon ?? null) }));
  });
  protected readonly ends = computed(() => {
    const { from, to } = this.edge();
    return [from.node.root, to.node.root] as const;
  });
  protected readonly title = computed(() => this.relationOrigin()?.rootName ?? fill(this.copy.title, { first: this.ends()[0].name, second: this.ends()[1].name }));
  protected readonly kindLabel = computed(() => {
    const kind = this.edge().edge.kind;
    if (kind === 'suggested') return this.copy.kinds.suggestion;
    if (kind === 'labelled') return this.copy.kinds.labelled;
    return kind === 'link' ? this.copy.kinds.text : this.copy.kinds.relationship;
  });
  /** The reasons this very line is drawn: the line's own kind and words, not the other lines between the same two roots. */
  protected readonly origins = computed<EdgeOrigin[]>(() => {
    const edge = this.edge().edge;
    return (this.data()?.origins ?? []).filter((origin) => MATCHES[edge.kind](origin, edge));
  });

  /** The characters a relationship can take in place of one of its ends. */
  protected readonly newEnds = computed(() => {
    const people = new Set(this.types().filter((kind) => kind.relationMember).map((kind) => kind.id));
    const here = new Set(this.ends().map((root) => root.id));
    return this.candidates().filter((root) => !here.has(root.id) && people.has(root.typeId));
  });
  protected readonly anyEnds = computed(() => {
    const here = new Set(this.ends().map((root) => root.id));
    return this.candidates().filter((root) => !here.has(root.id));
  });

  /** Where the line comes from, in words; a relationship says it in its title instead. */
  protected sentence(origin: EdgeOrigin): string {
    if (origin.kind === 'relationship') return '';
    if (origin.kind === 'suggestion') {
      const person = this.ends().find((root) => root.id === origin.to)?.name ?? '';
      return fill(this.copy.origins.suggestion, { root: origin.rootName, person });
    }
    return fill(this.copy.origins[origin.kind], { root: origin.rootName });
  }

  protected openLabel(origin: EdgeOrigin): string {
    return origin.kind === 'relationship' ? this.copy.openRelation : this.copy.open;
  }

  /** The line's fields: the scenes the two share (for a relationship, in how many chapters, the last one and its state). */
  protected rows(origin: EdgeOrigin): EdgeField[] {
    const together = origin.kind === 'relationship' ? this.shared() : null;
    if (together) return this.relationRows(together);
    // Scenes in common mean something between two people (or for a line the scenes suggest); a link to a place or a secret has none to count.
    const { from, to } = this.edge();
    if (!(from.person && to.person) && origin.kind !== 'suggestion') return [];
    const count = this.data()?.scenes;
    return count === null || count === undefined ? [] : [{ label: this.copy.together, value: String(count) }];
  }

  /**
   * «48, en 18 capítulos»: the relation page's own tally (sceneTally), the scenes in the chapters its strip draws and how many
   * chapters hold them, so that the panel, the page and Métricas say one figure in one unit (fix pass T5).
   */
  private relationRows(together: RelationScenes): EdgeField[] {
    const tally = sceneTally(this.openWork.work()?.nodes ?? [], together.parts.map((part) => ({ branchId: part.branchId, count: part.scenes.filter((scene) => !scene.setAside).length })), es.roots.connections.plan);
    const group = tally.chapters === 1 ? together.noun : together.plural;
    const scenes = tally.chapters
      ? fill(this.copy.togetherValue, { count: String(tally.inside), groups: String(tally.chapters), group })
      : String(together.scenes);
    const last = this.lastScene(together);
    return [
      { label: this.copy.together, value: scenes },
      ...(last ? [{ label: this.copy.last, value: last }] : []),
      { label: this.copy.state, value: this.edge().edge.kind === 'draft' ? this.copy.inDraft : this.copy.firm },
    ];
  }

  /** The last part where the two are together, as the tree names it, and whether it is published: «8 · Aida (III), borrador». */
  private lastScene(together: RelationScenes): string | null {
    const last = [...together.parts].reverse().find((part) => part.scenes.some((scene) => !scene.setAside));
    if (!last) return null;
    const nodes = this.openWork.work()?.nodes ?? [];
    const node = nodes.find((item) => item.id === last.branchId);
    const chapter = nodes.find((item) => item.id === node?.parentId);
    const location = node ? partName({ label: node.label, groupLabel: chapter?.label ?? null }) : last.location;
    return fill(this.copy.lastValue, { location, state: node?.firm ? firmWord(node) : this.copy.draft });
  }

  protected labelValue(origin: EdgeOrigin): string {
    return this.label() ?? origin.label ?? '';
  }

  protected options(origin: EdgeOrigin): readonly RootSummary[] {
    return origin.kind === 'relationship' ? this.newEnds() : this.anyEnds();
  }

  /**
   * Runs a change. One that answers with words was done in part: she reads them, with the panel still there. Saving a label by
   * pressing another line ends when that other one is shown, which stays open.
   */
  private async run(action: () => Promise<string | void>, then: 'close' | 'stay' = 'close'): Promise<void> {
    if (this.busy()) return;
    const line = this.line();
    this.busy.set(true);
    this.problem.set(null);
    try {
      const left = await action();
      this.changed.emit();
      if (left) this.problem.set(left);
      else if (then === 'close' && this.line() === line) this.closed.emit();
    } catch {
      this.problem.set(this.copy.saveFailed);
    } finally {
      this.busy.set(false);
    }
  }

  protected saveLabel(origin: EdgeOrigin): Promise<void> {
    const words = this.labelValue(origin).trim();
    const work = this.workId();
    if (words === (origin.label ?? '').trim()) return Promise.resolve();
    return this.run(() => this.links.relabel(work, origin, words));
  }

  protected saveEnd(origin: EdgeOrigin, change: { readonly old: string; readonly next: string }): Promise<void> {
    return this.run(async () => (await this.links.changeEnd(this.workId(), origin, change.old, change.next) ? undefined : fill(this.copy.leftInBoth, { root: origin.rootName })));
  }

  protected remove(origin: EdgeOrigin): Promise<void> {
    return this.run(() => this.links.remove(this.workId(), origin));
  }

  protected hide(origin: EdgeOrigin): Promise<void> {
    return this.run(() => this.links.hide(this.workId(), origin));
  }

  protected dismiss(origin: EdgeOrigin): Promise<void> {
    return this.run(() => this.links.dismiss(this.workId(), origin));
  }

  protected suggest(origin: EdgeOrigin): void {
    if (origin.to) this.accept.emit({ owner: origin.rootId, to: origin.to });
  }

  /** There is no way to delete a root, so a relationship is archived: its file stays and the line leaves the map. */
  protected async archive(origin: EdgeOrigin): Promise<void> {
    const catalogue = this.rootList.catalogue;
    const summary = catalogue.hasValue() ? catalogue.value().roots.find((root) => root.id === origin.rootId) : undefined;
    if (!summary) {
      this.problem.set(this.copy.saveFailed);
      return;
    }
    await this.run(async () => {
      await this.roots.deprecate(summary, null);
      this.archived.set(summary);
    }, 'stay');
  }

  /** The same question as the root menu's «Eliminar…»: the dialog explains it and asks. */
  protected askDelete(origin: EdgeOrigin): void {
    const catalogue = this.rootList.catalogue;
    const summary = catalogue.hasValue() ? catalogue.value().roots.find((root) => root.id === origin.rootId) : undefined;
    if (summary) this.roots.showDialog({ kind: 'delete', root: summary });
    else this.problem.set(this.copy.saveFailed);
  }

  protected async restore(): Promise<void> {
    const summary = this.archived();
    if (!summary) return;
    await this.run(async () => {
      await this.roots.reactivate(summary);
      this.archived.set(null);
    }, 'stay');
  }
}
