import { ChangeDetectionStrategy, Component, DestroyRef, computed, inject, input, output, signal, type OnInit } from '@angular/core';
import { KiEmptyState, KiIcon } from '@kimen/angular';
import { es } from '../../../copy/es';
import type { MetricType, MetricsBoard, Question } from '../../../engine/bindings';
import { type PartTarget, type PartWords, type Picked, fewNote } from '../../../rules/story/metrics-board';
import { ViewMemory } from '../../../state/shell/view-memory';
import { MetricsAsked } from './asked';
import { MetricsGrid } from './grid';
import { MetricsSide } from './side';
import { MetricsTabs } from './tabs';
import { MetricsUnread } from './unread';
import { NamedEarly } from '../named-early';

/** What «La historia» had chosen when the author left it. */
interface Left {
  readonly filter: string;
  readonly picked: Picked | null;
}

/** «La historia» (Metricas.dc.html): the questions, who appears in each part and, at the right, what she presses. */
@Component({
  selector: 'vv-metrics-story',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [NamedEarly, KiEmptyState, KiIcon, MetricsAsked, MetricsGrid, MetricsSide, MetricsTabs, MetricsUnread],
  templateUrl: './story.html',
  styleUrl: './story.css',
})
export class MetricsStory implements OnInit {
  readonly board = input.required<MetricsBoard>();
  readonly types = input.required<readonly MetricType[]>();
  readonly words = input.required<PartWords>();
  readonly openRoot = output<string>();
  readonly openPart = output<PartTarget>();
  readonly openOutline = output<void>();
  private readonly memory = inject(ViewMemory);
  protected readonly copy = es.board;
  protected readonly filter = signal('');
  protected readonly picked = signal<Picked | null>(null);
  /** The parts name no root: there is nobody to draw, and an empty grid says nothing (EstadosRaiz, «Métricas sin datos»). */
  protected readonly nobody = computed(() => !this.board().rows.length && !this.board().sharedNames.length);
  protected readonly few = computed(() => fewNote(this.board().columns.length, this.words()));

  constructor() {
    inject(DestroyRef).onDestroy(() => this.memory.keep('metrics-roots', { filter: this.filter(), picked: this.picked() } satisfies Left));
  }

  ngOnInit(): void {
    const left = this.memory.recall<Left>('metrics-roots');
    this.filter.set(left?.filter ?? '');
    this.picked.set(left?.picked ?? null);
  }

  protected see(question: Question): void {
    const root = question.roots[0];
    if (!root) return;
    this.filter.set('');
    this.picked.set({ kind: 'route', root: root.id });
  }
}
