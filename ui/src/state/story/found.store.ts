import { Injectable, computed, inject, resource, signal } from '@angular/core';
import type { DiscoveryLook } from '../../engine/bindings';
import { Engine } from '../../engine/engine.service';
import { namedEarly } from '../../rules/story/discoveries';
import { foundIn } from '../../rules/story/discoveries-scene';
import { EditorSessionStore } from '../writing/editor-session.store';
import { OpenWorkStore } from '../tree/open-work.store';

/** What is found out in each branch, for the outline and the board: read once for all of them. */
@Injectable({ providedIn: 'root' })
export class FoundStore {
  private readonly engine = inject(Engine);
  private readonly session = inject(EditorSessionStore);
  private readonly openWork = inject(OpenWorkStore);
  private readonly read = resource({
    params: () => {
      const work = this.openWork.id();
      return work ? { work, saved: this.session.savedSerial() } : undefined;
    },
    loader: ({ params }) => this.engine.discoveries(params.work).catch(() => null),
  });
  private readonly lines = computed(() => {
    const read = this.read.hasValue() ? this.read.value() : null;
    return new Map((read?.parts ?? []).map((part, at) => [part.id, read ? foundIn(read, at) : []]));
  });

  /** What is found out in the open work, once read. */
  readonly all = computed(() => (this.read.hasValue() ? this.read.value() : null));

  /** What is named before it is explained: the same read for Métricas, «Dónde estamos» and Revisar. */
  readonly early = computed(() => {
    const read = this.all();
    return read ? namedEarly(read, null) : [];
  });

  /** «Está bien así»: set aside everywhere at once. */
  async fine(look: DiscoveryLook): Promise<void> {
    await this.engine.setMetricsAside(this.openWork.id() ?? '', { kind: 'question', key: look.key, fact: look.fact });
    this.reload();
  }

  /** The root «Descubrimientos» opens on, asked for from a comment about it; spent as the view opens. */
  readonly asked = signal<string | null>(null);

  /** Whether the root keeps who knows it, so that a comment about it can be looked at there. */
  hides(root: string): boolean {
    const read = this.read.hasValue() ? this.read.value() : null;
    return read?.secrets.some((one) => one.id === root) ?? false;
  }

  /** «5 (II)», what the branch is called among the parts. */
  label(branch: string): string {
    const read = this.read.hasValue() ? this.read.value() : null;
    return read?.parts.find((part) => part.id === branch)?.label ?? '';
  }

  reload(): void {
    this.read.reload();
  }

  in(branch: string): readonly string[] {
    return this.lines().get(branch) ?? [];
  }
}
