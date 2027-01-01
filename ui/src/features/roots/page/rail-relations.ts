import { ChangeDetectionStrategy, Component, computed, inject, input, resource, signal } from '@angular/core';
import { KiIcon } from '@kimen/angular';
import { es, fill } from '../../../copy/es';
import { Engine } from '../../../engine/engine.service';
import { type Joined, type PlainConnection, joinedLines, joinedNote, linkedNow, plainConnections } from '../../../rules/roots/root-page';
import { RootPageStore } from '../../../state/roots/root-page.store';
import { RootStore } from '../../../state/roots/root.store';
import { WorkStore } from '../../../state/writing/work.store';
import { CentreStore } from '../../../state/shell/centre.store';
import { OpenWorkStore } from '../../../state/tree/open-work.store';
import { ConnectDialog } from './connect-dialog';
import { ConnectionDetail } from './connection-detail';
import { RootMark } from './root-mark';

/** «Conexiones»: one line for each other root, the relationships with their own root first (E141). */
@Component({
  selector: 'vv-rail-relations',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [ConnectDialog, ConnectionDetail, KiIcon, RootMark],
  templateUrl: './rail-relations.html',
  styleUrl: './rail-relations.css',
})
export class RailRelations {
  readonly rootId = input.required<string>();
  readonly name = input.required<string>();
  private readonly engine = inject(Engine);
  private readonly work = inject(WorkStore);
  private readonly centre = inject(CentreStore);
  private readonly openWork = inject(OpenWorkStore);
  private readonly roots = inject(RootStore);
  private readonly page = inject(RootPageStore);
  protected readonly side = es.rootPage.side;
  protected readonly connecting = signal(false);
  protected readonly shown = signal<string | null>(null);
  /** The connection whose label is being written again. */
  protected readonly changing = signal<{ from: string; to: string } | null>(null);

  /** The relationships the root belongs to, read from their files: the rail never waits for the map. */
  private readonly related = resource({
    params: () => {
      const work = this.openWork.id();
      return work ? { work, root: this.rootId() } : undefined;
    },
    loader: ({ params }) => this.engine.rootRelations(params.work, params.root),
  });
  private readonly relations = computed(() => (this.related.hasValue() ? this.related.value() : []));
  /** Whether the author asked to see every relation, past the first three. */
  protected readonly everyRelation = signal(false);
  /** The connections the root's own file holds, with the label that holds now. */
  private readonly joined = computed(() => joinedLines({
    relations: this.relations(),
    plain: plainConnections(this.page.connections(), this.page.nodes(), this.page.catalogue()),
    linked: [...linkedNow(this.rootId(), this.page.data()?.properties ?? [], this.page.nodes(), this.page.catalogue()), ...(this.page.page()?.linkedFrom ?? [])],
    roots: this.page.catalogue(),
  }));
  /** The first three roots with a relationship, and every other line. */
  private readonly within = computed(() => {
    const hidden = new Set(this.everyRelation() ? [] : this.joined().filter((line) => line.relationId).slice(3).map((line) => line.id));
    return this.joined().filter((line) => !hidden.has(line.id));
  });
  /** How many scenes each shown relationship has, counted as its own page counts them. */
  private readonly scenes = resource({
    params: () => {
      const work = this.openWork.id();
      const ids = this.within().flatMap((line) => (line.relationId ? [line.relationId] : []));
      const plans = (this.openWork.work()?.nodes ?? []).filter((node) => node.level.holdsPlan).map((node) => node.id);
      return work && ids.length ? { work, ids, plans } : undefined;
    },
    loader: async ({ params }) => new Map(await Promise.all(params.ids.map(async (id) => {
      const found = await this.engine.relationScenes(params.work, id).catch(() => null);
      // Scenes only, as the relation's own link counts them: an episode's plan names its people but holds no scene.
      const plans = new Set(params.plans);
      const count = found ? found.parts.filter((part) => !plans.has(part.branchId)).reduce((all, part) => all + part.scenes.filter((scene) => !scene.setAside).length, 0) : null;
      return [id, count] as const;
    }))),
  });
  protected readonly lines = computed(() => {
    const counts = this.scenes.hasValue() ? this.scenes.value() : new Map<string, number | null>();
    return this.within().map((line) => ({ ...line, note: joinedNote(line, line.relationId ? (counts.get(line.relationId) ?? null) : null) }));
  });
  protected readonly moreRelations = computed(() => this.joined().length - this.within().length);
  protected showOnMap(): void {
    void this.centre.goTo({ kind: 'view', view: 'map', root: this.rootId() });
  }

  /** The line whose detail is open, as the files stand now: a connection that was removed closes it. */
  protected readonly detail = computed(() => this.lines().find((line) => line.id === this.shown() && line.plain.length) ?? null);

  /** «Crear su raíz»: the connection becomes a relationship that keeps its label and since when. It opens if she is still here. */
  protected async makeRoot(one: PlainConnection): Promise<void> {
    this.shown.set(null);
    const from = this.rootId();
    const made = await this.roots.rootOfConnection(one.file, one.reference);
    if (made && this.roots.view()?.summary.id === from) await this.work.openMentionRoot(made);
  }

  protected disconnect(one: PlainConnection): void {
    this.shown.set(null);
    const change = { kind: 'disconnect', with: one.reference } as const;
    void (one.file === this.rootId() ? this.roots.change(change) : this.roots.changeElsewhere(one.file, change));
  }

  /** The label from another moment: the same question the connection was made with, from the file that holds it. */
  protected change(one: PlainConnection): void {
    this.shown.set(null);
    this.changing.set({ from: one.file, to: one.file === this.rootId() ? one.id : this.rootId() });
  }

  protected openRoot(id: string): void {
    this.shown.set(null);
    void this.work.openMentionRoot(id);
  }

  /** A connection opens its detail, with or without a relationship; a relationship alone opens its page; otherwise the other root. */
  protected choose(event: Event, line: Joined): void {
    event.preventDefault();
    if (line.plain.length) return this.shown.set(line.id);
    void this.work.openMentionRoot(line.relationId ?? line.id);
  }

  protected readonly moreText = computed(() => fill(this.side.moreOnMap, { count: String(this.moreRelations()) }));
}
