import { ChangeDetectionStrategy, Component, computed, inject, input, output, resource } from '@angular/core';
import { KiButton } from '@kimen/angular';
import { es, fill } from '../../../copy/es';
import type { KnowledgeFact, RootKnowledge } from '../../../engine/bindings';
import { Engine } from '../../../engine/engine.service';
import { Wait } from '../../../shared/wait';

/** One scope of the work with what the root knows in it, or who knows the root. */
interface Line {
  readonly group: RootKnowledge;
  readonly knows: string;
  readonly unaware: string;
}

/**
 * «Qué sabe en cada capítulo» from the node menu: the scopes of the work in order, and for each what the root
 * knows (or, for a root others know, who knows it). A scope that rests on an unpublished part says «borrador».
 * Choosing one opens its map.
 */
@Component({
  selector: 'vv-map-knowledge',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiButton, Wait],
  templateUrl: './knowledge.html',
  styleUrl: './knowledge.css',
})
export class MapKnowledge {
  readonly workId = input.required<string>();
  readonly rootId = input.required<string>();
  readonly name = input.required<string>();
  readonly chosen = output<string>();
  readonly closed = output<void>();
  private readonly engine = inject(Engine);
  protected readonly copy = es.maps.knowledge;
  protected readonly rows = resource({
    params: () => ({ work: this.workId(), root: this.rootId() }),
    loader: ({ params }) => this.engine.rootKnowledge(params.work, params.root),
  });
  protected readonly declares = computed(() => this.rows.hasValue() && this.rows.value().some((row) => row.declares));
  protected readonly heading = computed(() => fill(this.declares() ? this.copy.secretTitle : this.copy.title, { name: this.name() }));
  protected readonly lines = computed<Line[]>(() => {
    if (!this.rows.hasValue()) return [];
    const declares = this.declares();
    return this.rows.value()
      .filter((row) => row.knows.length || row.unaware.length)
      .map((group) => ({
        group,
        knows: group.knows.length ? fill(declares ? this.copy.knownBy : this.copy.knows, { roots: this.names(group.knows) }) : '',
        unaware: group.unaware.length ? fill(declares ? this.copy.notKnownBy : this.copy.unaware, { roots: this.names(group.unaware) }) : '',
      }));
  });
  protected readonly nothing = computed(() => this.rows.hasValue() && !this.lines().length);

  private names(facts: readonly KnowledgeFact[]): string {
    return facts.map((fact) => (fact.draft ? `${fact.name} · ${this.copy.draft}` : fact.name)).join(', ');
  }

  protected where(group: RootKnowledge): string {
    return group.parentLabel ? `${group.parentLabel} · ${group.label}` : group.label;
  }
}
