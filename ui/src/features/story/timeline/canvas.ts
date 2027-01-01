import { afterRenderEffect, ChangeDetectionStrategy, Component, computed, DestroyRef, type ElementRef, inject, input, output, signal, viewChild } from '@angular/core';
import type { TimeScale } from '../../../engine/bindings';
import { KiButton, KiIcon, KiIconButton } from '@kimen/angular';
import { es } from '../../../copy/es';
import { EVENT_Y, PART_Y } from '../../../rules/story/timeline';

/** Where the telling's caption stands once the lane of events is folded away: it opens the drawing. */
const TELLING_TOP = 20;
/** The telling's caption, as the drawing puts it under the lane of events. */
const TELLING_CAPTION = 196;
import type { TimelineTips } from '../../../rules/story/timeline-tips';
import { TimelineScenes } from './scenes';
import { TimelineEvents } from './events';
import { TimelineParts } from './parts';
import type { Arrangement, DrawnTimeline, Selection } from './selection';
import { TimelineThreads } from './threads';

/** The drawing: both axes, the lines that join an event to the parts that tell it, the threads' spans, and what sits on them. */
@Component({
  selector: 'vv-timeline-canvas',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiButton, KiIcon, KiIconButton, TimelineEvents, TimelineParts, TimelineScenes, TimelineThreads],
  templateUrl: './canvas.html',
  styleUrl: './canvas.css',
})
export class TimelineCanvas {
  readonly drawing = input.required<DrawnTimeline>();
  readonly general = input.required<boolean>();
  readonly selection = input<Selection | null>(null);
  /** The branch open in the editor, when one is. */
  readonly current = input<string | null>(null);
  readonly tips = input.required<TimelineTips>();
  /** The scale of the events' marks. */
  readonly scale = input<TimeScale | null>(null);
  readonly picked = output<Selection>();
  readonly openRoot = output<string>();
  readonly openPart = output<string>();
  readonly arranged = output<Arrangement>();
  protected readonly copy = es.timeline;
  protected readonly scenesCopy = es.storyChecks.timeline;
  protected readonly geometry = { eventY: EVENT_Y, partY: PART_Y };

  /** The story has nothing to place yet: no event and no scene that says when it happens. */
  protected readonly bare = computed(() => {
    const view = this.drawing().view;
    return view.events.length === 0 && !view.scenes.some((scene) => scene.when !== null);
  });
  /** No event to draw, but the episodes say their days: «En la historia» shows them, so this lane only says where. */
  protected readonly quiet = computed(() => this.bare() && this.drawing().view.episodes.length > 0);
  /** How much of the top of the drawing is folded away: the empty lane of events, when the episodes say their days. */
  protected readonly hidden = computed(() => (this.quiet() ? TELLING_CAPTION - TELLING_TOP : 0));
  private readonly scroller = viewChild<ElementRef<HTMLElement>>('scroller');
  /** The telling is wider than the centre: it scrolls, and the arrows and the bar say so. */
  protected readonly wide = signal(false);
  /** How far the telling is scrolled: the lanes' captions follow it so that they stay at the left edge. */
  protected readonly scrolled = signal(0);
  private readonly watching = (() => {
    const watch = new ResizeObserver(() => this.measure());
    inject(DestroyRef).onDestroy(() => watch.disconnect());
    return watch;
  })();
  /** The telling opens on the part the author is in, a third of the way in, instead of at its start. */
  private shownFor = '';

  constructor() {
    afterRenderEffect(() => {
      const scroller = this.scroller()?.nativeElement;
      const current = this.current();
      if (!scroller) return;
      this.watching.observe(scroller);
      this.measure();
      const key = `${current}|${this.drawing().width}`;
      if (!current || key === this.shownFor) return;
      this.shownFor = key;
      const part = scroller.querySelector<HTMLElement>(`.vv-part[data-part="${CSS.escape(current)}"]`);
      if (part) scroller.scrollLeft = Math.max(0, part.offsetLeft - scroller.clientWidth / 3);
    });
  }

  private measure(): void {
    const scroller = this.scroller()?.nativeElement;
    if (scroller) this.wide.set(scroller.scrollWidth > scroller.clientWidth + 1);
  }

  /** Moves the telling by most of a screen, back (-1) or on (1). */
  protected page(direction: number): void {
    const scroller = this.scroller()?.nativeElement;
    scroller?.scrollBy({ left: direction * scroller.clientWidth * 0.8, behavior: 'smooth' });
  }

  /** The part whose scenes the author can open to fill in dates: the open one, else the first. */
  protected readonly scenesPart = computed(() => {
    const parts = this.drawing().view.parts;
    const current = this.current();
    return parts.find((part) => part.id === current)?.id ?? parts[0]?.id ?? null;
  });

  protected lit(event: string): boolean {
    const selection = this.selection();
    return selection?.kind === 'event' && selection.id === event;
  }
}
