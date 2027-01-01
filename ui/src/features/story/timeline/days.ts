import { ChangeDetectionStrategy, Component, computed, DestroyRef, effect, type ElementRef, inject, input, output, signal, viewChild } from '@angular/core';
import { KiEmptyState, KiIcon } from '@kimen/angular';
import { es } from '../../../copy/es';
import type { Timeline } from '../../../engine/bindings';
import { bandLabel, dayLayout, partMarker } from '../../../rules/story/timeline-days';
import type { TimelineTips } from '../../../rules/story/timeline-tips';
import type { TipText } from '../../../rules/tip';
import { Opens } from '../../../shared/opens';
import { Tip } from '../../../shared/tip';
import { TimelineCards } from './cards';
import type { Selection } from './selection';

/** The chronology as Cronologia draws it: a day axis with the episodes, the parts and the threads, and the open part marked. */
@Component({
  selector: 'vv-timeline-days',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiEmptyState, KiIcon, Opens, TimelineCards, Tip],
  templateUrl: './days.html',
  styleUrl: './days.css',
})
export class TimelineDays {
  readonly view = input.required<Timeline>();
  /** The part open in the editor, when one is. */
  readonly current = input<string | null>(null);
  readonly tips = input.required<TimelineTips>();
  readonly selection = input<Selection | null>(null);
  /** One click shows the detail at the right; opening is a double click, or the detail's own button. */
  readonly picked = output<Selection>();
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

  protected chosen(kind: Selection['kind'], id: string): boolean {
    return this.selection()?.kind === kind && this.selection()?.id === id;
  }

  protected eventTip(root: string): TipText | null {
    const event = this.view().events.find((item) => item.root.id === root);
    return event ? this.tips().event(event) : null;
  }

  protected threadTip(root: string): TipText | null {
    const thread = this.view().threads.find((item) => item.root.id === root);
    return thread ? this.tips().thread(thread) : null;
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
