import { ChangeDetectionStrategy, Component, computed, inject, input, resource, signal } from '@angular/core';
import { KiIcon } from '@kimen/angular';
import { es, fill } from '../../copy/es';
import type { RootMentions } from '../../engine/bindings';
import { Engine } from '../../engine/engine.service';
import { chapterStrip, initials, knownBy, mentionTally, placesLine, type Presence, relationLabel } from '../../rules/connections';
import { replacedLine } from '../../rules/roots';
import { RootStore } from '../../state/root.store';
import { WorkStore } from '../../state/work.store';

/**
 * The column of connections of a root's page (PropPersonaje): its relations (with whom, their label and how many scenes), what it
 * knows, where it appears and its source. Links to places, objects and secrets show in the card, where the fields name them.
 */
@Component({
  selector: 'vv-root-connections',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiIcon],
  templateUrl: './root-connections.html',
  styleUrl: './root-connections.css',
})
export class RootConnections {
  readonly rootId = input.required<string>();
  readonly name = input.required<string>();
  /** The occurrences of the root's name, when they are read already. */
  readonly mentions = input<RootMentions | null>(null);
  private readonly engine = inject(Engine);
  private readonly work = inject(WorkStore);
  private readonly roots = inject(RootStore);
  protected readonly copy = es.roots.connections;
  protected readonly initials = initials;

  /** The relationships the root belongs to, read from their files: the rail never waits for the map. */
  private readonly related = resource({
    params: () => {
      const work = this.work.work()?.id;
      return work ? { work, root: this.rootId() } : undefined;
    },
    loader: ({ params }) => this.engine.rootRelations(params.work, params.root),
  });
  private readonly knowledge = resource({
    params: () => (this.person() && this.work.work()?.id ? { work: this.work.work()?.id ?? '', root: this.rootId() } : undefined),
    loader: ({ params }) => this.engine.knowledgeView(params.work),
  });
  /** Whether the root is somebody who is in the scenes: it is the one that knows things. */
  protected readonly person = computed(() => this.roots.type()?.relationMember === true);
  private readonly names = computed(() => new Map((this.roots.catalogue.hasValue() ? this.roots.catalogue.value().roots : []).map((root) => [root.id, root.name] as const)));
  private readonly relations = computed(() => (this.related.hasValue() ? this.related.value() : []).map((item) => ({
    relationId: item.relationId,
    other: { id: item.otherId, name: this.names().get(item.otherId) ?? item.otherId },
    label: item.label,
  })));
  /** Whether the author asked to see every relation, past the first three. */
  protected readonly everyRelation = signal(false);
  private readonly shownLines = computed(() => (this.everyRelation() ? this.relations() : this.relations().slice(0, 3)));
  /** How many scenes each shown relationship has, counted as its own page counts them. */
  private readonly scenes = resource({
    params: () => {
      const work = this.work.work()?.id;
      const ids = this.shownLines().map((line) => line.relationId);
      const plans = (this.work.work()?.nodes ?? []).filter((node) => node.level.holdsPlan).map((node) => node.id);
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
  protected readonly shownRelations = computed(() => {
    const counts = this.scenes.hasValue() ? this.scenes.value() : new Map<string, number | null>();
    return this.shownLines().map((line) => ({ ...line, note: this.note(relationLabel(line.label, this.names().get(line.relationId)), counts.get(line.relationId) ?? null) }));
  });
  protected readonly moreRelations = computed(() => (this.everyRelation() ? 0 : Math.max(0, this.relations().length - 3)));
  protected readonly knows = computed(() => (this.knowledge.hasValue() ? knownBy(this.knowledge.value().rows, this.name()) : []));
  private readonly nodes = computed(() => this.work.work()?.nodes ?? []);
  private readonly branchIds = computed(() => (this.mentions()?.rows ?? []).map((row) => row.branchId));
  protected readonly strip = computed(() => chapterStrip(this.nodes(), new Set(this.branchIds())));
  protected readonly appears = computed(() => {
    const mentions = this.mentions();
    if (!mentions?.rows.length) return null;
    const tally = mentionTally(this.nodes(), this.branchIds(), this.copy.plan);
    const line = fill(this.copy.appearsIn, { count: String(tally.count), places: placesLine(tally.places, this.copy.and) });
    return tally.last ? `${line} · ${fill(this.copy.last, { label: tally.last })}` : line;
  });
  /** What the root replaced, in a plain sentence under its own file: «Sustituye a la ficha 04 de la biblia y a su nota del grafo.» */
  protected readonly replaced = computed(() => replacedLine(this.roots.view()?.replaces ?? [], { ...this.copy.original, replaces: this.copy.replaces }));
  protected readonly label = computed(() => fill(this.copy.title, { name: this.name() }));
  protected readonly moreText = computed(() => fill(this.copy.more, { count: String(this.moreRelations()) }));

  /** «lo que no se dicen · 38 escenas»: the relationship's label and its scenes, whichever it has. */
  private note(label: string | null, scenes: number | null): string | null {
    const together = es.together;
    const count = scenes ? fill(scenes === 1 ? together.sceneOne : together.sceneMany, { count: String(scenes) }) : null;
    const words = label ?? this.copy.noLabel;
    return count ? fill(this.copy.withScenes, { label: words, scenes: count }) : words;
  }

  /** How dark a cell of the strip is: 2 when what it holds is published, 1 for drafts only, 0 for nothing. */
  protected level(state: Presence): number {
    return state === 'published' ? 2 : state === 'draft' ? 1 : 0;
  }

  protected open(event: Event, id: string): void {
    event.preventDefault();
    void this.work.openMentionRoot(id);
  }

  /** A secret's words but the last: the last one goes with «· desde …», so that never starts a line alone. */
  protected lead(text: string): string {
    return text.trim().split(/\s+/).slice(0, -1).join(' ');
  }

  protected lastWord(text: string): string {
    return text.trim().split(/\s+/).at(-1) ?? text;
  }

  protected since(since: string | null): string {
    return since ? fill(this.copy.since, { where: since }) : this.copy.always;
  }
}
