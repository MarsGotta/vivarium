import { ChangeDetectionStrategy, Component, computed, inject, input, linkedSignal, resource, signal } from '@angular/core';
import { KiAlert, KiButton } from '@kimen/angular';
import { es } from '../../../copy/es';
import type { OutlineStructure } from '../../../engine/bindings';
import { Engine } from '../../../engine/engine.service';
import { columnsOf } from '../../../rules/documents/outline';
import { OpenWorkStore } from '../../../state/tree/open-work.store';
import { OutlineSectionView } from './outline-section';
import { OutlineSince } from './outline-since';
import { Wait } from '../../../shared/wait';

/**
 * «La obra, rama a rama»: below the Escaleta's own text, the work's tree in reading order, section by section. What a
 * kit does not have (a point of view, a type) leaves no column. It reads the work only while it is shown.
 */
@Component({
  selector: 'vv-outline-structure',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiAlert, KiButton, OutlineSectionView, OutlineSince, Wait],
  templateUrl: './outline-structure.html',
  styleUrl: './outline-structure.css',
  host: { '[hidden]': '!shown()' },
})
export class OutlineStructureView {
  private readonly openWork = inject(OpenWorkStore);
  private readonly engine = inject(Engine);
  protected readonly copy = es.outline;
  readonly shown = input(false);
  private readonly tick = signal(0);

  protected readonly data = resource({
    params: () => {
      const work = this.openWork.work();
      return work && this.shown() ? { id: work.id, nodes: work.nodes, tick: this.tick() } : undefined;
    },
    loader: ({ params }) => this.engine.outlineStructure(params.id),
  });
  /** What was read last stays on screen while the work is read again. */
  protected readonly structure = linkedSignal<OutlineStructure | undefined, OutlineStructure | null>({
    source: () => (this.data.hasValue() ? this.data.value() : undefined),
    computation: (read, before) => read ?? before?.value ?? null,
  });
  protected readonly sections = computed(() => this.structure()?.sections ?? []);
  protected readonly columns = computed(() => columnsOf(this.sections()));

  protected reload(): void {
    this.tick.update((value) => value + 1);
  }
}
