import { ChangeDetectionStrategy, Component, computed, inject, input, output, resource } from '@angular/core';
import { KiButton, KiDialog } from '@kimen/angular';
import { es, fill } from '../../../copy/es';
import { Engine } from '../../../engine/engine.service';
import { sharedSaid, togetherSaid } from '../../../rules/roots/connections';
import type { PlainConnection } from '../../../rules/roots/root-page';
import { OpenWorkStore } from '../../../state/tree/open-work.store';
import { RootMark } from './root-mark';

/**
 * «Conexión sin raíz propia»: what the connection says and since when, the scenes the two share, and
 * what can be done with it. With a relationship of its own too, that one opens from here (P11).
 */
@Component({
  selector: 'vv-connection-detail',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiButton, KiDialog, RootMark],
  templateUrl: './connection-detail.html',
  styleUrl: './connection-detail.css',
})
export class ConnectionDetail {
  readonly rootId = input.required<string>();
  readonly name = input.required<string>();
  readonly other = input.required<{ id: string; name: string }>();
  readonly plain = input.required<readonly PlainConnection[]>();
  /** The relationship root the two also have, if any. */
  readonly relationId = input<string | null>(null);
  readonly closed = output<void>();
  readonly opened = output<string>();
  readonly made = output<PlainConnection>();
  readonly changed = output<PlainConnection>();
  readonly removed = output<PlainConnection>();
  private readonly engine = inject(Engine);
  private readonly openWork = inject(OpenWorkStore);
  protected readonly copy = es.rootPage.connect;
  protected readonly words = es.roots.connections;
  protected readonly changeWords = es.rootPage.since.change;
  protected readonly title = computed(() => fill(this.words.pair, { name: this.name(), other: this.other().name }));

  private readonly tallied = resource({
    params: () => {
      const work = this.openWork.id();
      return work ? { work, first: this.rootId(), second: this.other().id, relation: this.relationId() } : undefined;
    },
    loader: async ({ params }) => {
      if (params.relation) return togetherSaid(await this.engine.relationScenes(params.work, params.relation), this.openWork.work()?.nodes ?? []);
      return sharedSaid(await this.engine.mapEdge(params.work, params.first, params.second));
    },
  });
  protected readonly scenes = computed(() => (this.tallied.hasValue() ? this.tallied.value() : null));
}
