import { ChangeDetectionStrategy, Component, computed, DestroyRef, effect, type ElementRef, inject, input, output, signal, viewChild } from '@angular/core';
import { KiEmptyState } from '@kimen/angular';
import { es } from '../../copy/es';
import type { Timeline } from '../../engine/bindings';
import { bandLabel, dayLayout, partMarker } from '../../rules/timeline-days';
import { TimelineCards } from './cards';

/** The chronology as PropCronologia draws it: a day axis with the episodes, the parts and the threads, and the open part marked. */
@Component({
  selector: 'vv-timeline-days',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiEmptyState, TimelineCards],
  templateUrl: './days.html',
  styleUrl: './days.css',
})
export class TimelineDays {
  readonly view = input.required<Timeline>();
  /** The part open in the editor, when one is. */
  readonly current = input<string | null>(null);
  readonly openPart = output<string>();
  readonly openRoot = output<string>();
  protected readonly copy = es.timeline;
  /** How wide the axis is drawn: crowded days widen to it, and a band shows only its number when its name does not fit. */
  private readonly axisWidth = signal(0);
  protected readonly layout = computed(() => dayLayout(this.view(), this.copy.days, this.axisWidth()));
  /** The marker for the part in the editor, when the plans date it. */
  protected readonly marker = computed(() => partMarker(this.layout(), this.view(), this.current()));
  private readonly axis = viewChild<ElementRef<HTMLElement>>('axis');

  constructor() {
    const destroy = inject(DestroyRef);
    const watch = new ResizeObserver(() => this.axisWidth.set(this.axis()?.nativeElement.clientWidth ?? 0));
    destroy.onDestroy(() => watch.disconnect());
    effect(() => {
      const element = this.axis()?.nativeElement;
      if (element) watch.observe(element);
    });
  }

  /** «2 · Santa Clarisa» when the band holds it, else «2»; the whole name stays in the band's title. */
  protected bandText(label: string, width: number): string {
    return bandLabel(label, (width / 100) * this.axisWidth());
  }

  /** A part is 14 px wide, or less where the days are crowded, so that parts side by side never cover each other. */
  protected dotWidth(room: number | undefined): string {
    return `min(14px, ${((room ?? 100) * 0.7).toFixed(2)}%)`;
  }
}
