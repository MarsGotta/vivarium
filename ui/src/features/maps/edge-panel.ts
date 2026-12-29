import { ChangeDetectionStrategy, Component, computed, inject, input, output, resource, signal } from '@angular/core';
import { KiButton, KiIcon, KiIconButton } from '@kimen/angular';
import { es, fill } from '../../copy/es';
import type { EdgeOrigin, MapEdge, MapEdgeKind, RelationScenes, RootSummary, RootType } from '../../engine/bindings';
import { initials, sceneTally } from '../../rules/connections';
import { partName } from '../../rules/timeline-days';
import { approvedWord } from '../../rules/phrases';
import { Engine } from '../../engine/engine.service';
import { WorkStore } from '../../state/work.store';
import { MapEdgeOrigin, type EdgeField } from './edge-origin';
import type { PlacedEdge } from './layout';
import { Waits } from '../../shared/waits';
import { Wait } from '../../shared/wait';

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
 * What the author sees when she presses a line of the map (PropMapa «Detalle de la línea»): its two ends, its label on the
 * map, the scenes the two share, the last one and its state, the way to the relation and to change an end; archiving and
 * deleting are two quiet buttons at its foot (PropMapa draws no «⋯» in the header: fix pass T30).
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
  private readonly work = inject(WorkStore);
  protected readonly label = signal<string | null>(null);
  protected readonly busy = signal(false);
  protected readonly failed = signal(false);
  /** A relationship archived from here, so that it can be taken back. */
  protected readonly archived = signal<RootSummary | null>(null);

  protected readonly detail = resource({
    params: () => ({ work: this.workId(), first: this.edge().edge.from, second: this.edge().edge.to, revision: this.revision() }),
    loader: ({ params }) => this.engine.mapEdge(params.work, params.first, params.second),
  });
  protected readonly data = computed(() => (this.detail.hasValue() ? this.detail.value() : null));
  /** The scenes of the relationship the line stands for, when it stands for one: how many, in how many chapters, the last. */
  protected readonly together = resource<RelationScenes | undefined, { work: string; root: string; revision: number } | undefined>({
    params: () => {
      const root = this.edge().edge.relationshipId;
      return root ? { work: this.workId(), root, revision: this.revision() } : undefined;
    },
    loader: ({ params }) => this.engine.relationScenes(params.work, params.root),
  });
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
  protected readonly scenes = computed(() => {
    const count = this.data()?.scenes;
    return count === null || count === undefined ? '' : fill(this.copy.scenes, { count: String(count) });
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
    const together = origin.kind === 'relationship' && this.together.hasValue() ? this.together.value() : undefined;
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
    const tally = sceneTally(this.work.work()?.nodes ?? [], together.parts.map((part) => ({ branchId: part.branchId, count: part.scenes.filter((scene) => !scene.setAside).length })), es.roots.connections.plan);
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
    const nodes = this.work.work()?.nodes ?? [];
    const node = nodes.find((item) => item.id === last.branchId);
    const chapter = nodes.find((item) => item.id === node?.parentId);
    const location = node ? partName({ label: node.label, groupLabel: chapter?.label ?? null }) : last.location;
    return fill(this.copy.lastValue, { location, state: node?.firm ? approvedWord(node) ?? this.copy.published : this.copy.draft });
  }

  protected labelValue(origin: EdgeOrigin): string {
    return this.label() ?? origin.label ?? '';
  }

  protected options(origin: EdgeOrigin): readonly RootSummary[] {
    return origin.kind === 'relationship' ? this.newEnds() : this.anyEnds();
  }

  private async run(action: () => Promise<void>, then: 'close' | 'stay' = 'close'): Promise<void> {
    if (this.busy()) return;
    this.busy.set(true);
    this.failed.set(false);
    try {
      await action();
      this.changed.emit();
      if (then === 'close') this.closed.emit();
    } catch {
      this.failed.set(true);
    } finally {
      this.busy.set(false);
    }
  }

  protected saveLabel(origin: EdgeOrigin): Promise<void> {
    const words = this.labelValue(origin).trim();
    const work = this.workId();
    if (words === (origin.label ?? '').trim()) return Promise.resolve();
    return this.run(async () => {
      if (origin.kind === 'relationship') await this.engine.changeRelationLabel(work, origin.rootId, words);
      else if (origin.to) await this.engine.changeLink(work, { owner: origin.rootId, to: origin.to, label: origin.label ?? '' }, { to: null, label: words });
    });
  }

  protected saveEnd(origin: EdgeOrigin, change: { readonly old: string; readonly next: string }): Promise<void> {
    const { old, next } = change;
    const work = this.workId();
    return this.run(async () => {
      if (origin.kind === 'relationship') {
        await this.engine.changeRelationEnd(work, origin.rootId, old, next);
      } else if (origin.to && old === origin.to) {
        await this.engine.changeLink(work, { owner: origin.rootId, to: origin.to, label: origin.label ?? '' }, { to: next, label: null });
      } else if (origin.to) {
        await this.engine.addLink(work, next, origin.to, origin.label ?? '');
        await this.engine.removeLink(work, { owner: origin.rootId, to: origin.to, label: origin.label ?? '' });
      }
    });
  }

  protected remove(origin: EdgeOrigin): Promise<void> {
    const work = this.workId();
    return this.run(async () => {
      if (origin.to) await this.engine.removeLink(work, { owner: origin.rootId, to: origin.to, label: origin.label ?? '' });
    });
  }

  protected hide(origin: EdgeOrigin): Promise<void> {
    const work = this.workId();
    return this.run(async () => {
      if (origin.to) await this.engine.hideTextLink(work, origin.rootId, origin.to);
    });
  }

  protected dismiss(origin: EdgeOrigin): Promise<void> {
    const work = this.workId();
    return this.run(async () => {
      if (origin.to) await this.engine.dismissSuggestion(work, origin.rootId, origin.to);
    });
  }

  protected suggest(origin: EdgeOrigin): void {
    if (origin.to) this.accept.emit({ owner: origin.rootId, to: origin.to });
  }

  /** There is no way to delete a root, so a relationship is archived: its file stays and the line leaves the map. */
  protected async archive(origin: EdgeOrigin): Promise<void> {
    const catalogue = this.work.roots.catalogue;
    const summary = catalogue.hasValue() ? catalogue.value().roots.find((root) => root.id === origin.rootId) : undefined;
    if (!summary) {
      this.failed.set(true);
      return;
    }
    await this.run(async () => {
      await this.work.roots.deprecate(summary, null);
      this.archived.set(summary);
    }, 'stay');
  }

  /** The same question as the root menu's «Eliminar…»: the dialog explains it and asks. */
  protected askDelete(origin: EdgeOrigin): void {
    const catalogue = this.work.roots.catalogue;
    const summary = catalogue.hasValue() ? catalogue.value().roots.find((root) => root.id === origin.rootId) : undefined;
    if (summary) this.work.roots.dialog.set({ kind: 'delete', root: summary });
    else this.failed.set(true);
  }

  protected async restore(): Promise<void> {
    const summary = this.archived();
    if (!summary) return;
    await this.run(async () => {
      await this.work.roots.reactivate({ id: summary.id, revision: this.latest(summary) });
      this.archived.set(null);
    }, 'stay');
  }

  private latest(summary: RootSummary): string {
    const catalogue = this.work.roots.catalogue;
    return (catalogue.hasValue() ? catalogue.value().roots.find((root) => root.id === summary.id)?.revision : undefined) ?? summary.revision;
  }
}
