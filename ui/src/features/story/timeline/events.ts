import { ChangeDetectionStrategy, Component, effect, ElementRef, inject, input, output, signal, untracked, computed } from '@angular/core';
import { KiIcon } from '@kimen/angular';
import { es } from '../../../copy/es';
import type { TimeScale, TimelineEvent } from '../../../engine/bindings';
import { dropBefore, EVENT_Y, stepBefore, type PlacedEvent, type TimelineLayout } from '../../../rules/story/timeline';
import { scaleMarks } from '../../../rules/story/time-scale';
import type { TimelineTips } from '../../../rules/story/timeline-tips';
import { Opens } from '../../../shared/opens';
import { Tip } from '../../../shared/tip';
import type { Arrangement, Selection } from './selection';

interface Drag {
  readonly pointer: number;
  readonly id: string;
  readonly start: number;
  moved: boolean;
}

/** The events on the story's axis. Those the words do not place can be dragged, or moved with Alt and the arrows. */
@Component({
  selector: 'vv-timeline-events',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiIcon, Opens, Tip],
  templateUrl: './events.html',
  styleUrl: './events.css',
})
export class TimelineEvents {
  readonly layout = input.required<TimelineLayout>();
  readonly selection = input<Selection | null>(null);
  readonly general = input.required<boolean>();
  /** The scale the author chose for the marks; the one the dates ask for when she chose none. */
  readonly scale = input<TimeScale | null>(null);
  protected readonly ticks = computed(() => scaleMarks(this.layout().events.map((item) => item.event), this.scale()));
  readonly tips = input.required<TimelineTips>();
  readonly picked = output<Selection>();
  readonly openRoot = output<string>();
  readonly arranged = output<Arrangement>();
  protected readonly copy = es.timeline;
  protected readonly y = EVENT_Y;
  protected readonly dragging = signal<{ readonly id: string; readonly dx: number } | null>(null);
  private readonly host = inject<ElementRef<HTMLElement>>(ElementRef);
  private drag: Drag | null = null;
  private refocus: string | null = null;

  constructor() {
    effect(() => {
      this.layout();
      const id = untracked(() => this.refocus);
      if (id === null) return;
      this.refocus = null;
      setTimeout(() => this.host.nativeElement.querySelector<HTMLElement>(`[data-event="${CSS.escape(id)}"] button`)?.focus());
    });
  }

  protected selected(placed: PlacedEvent): boolean {
    const selection = this.selection();
    return selection?.kind === 'event' && selection.id === placed.event.root.id;
  }

  /** Whether the author can place the event among the others: only when its words do not, and only with the whole story in view. */
  protected arrangeable(event: TimelineEvent): boolean {
    return event.placement !== 'words' && this.general();
  }

  protected chipWhen(event: TimelineEvent): string {
    if (event.placement === 'words') return event.when ?? '';
    return event.placement === 'arranged' ? this.copy.arranged : this.copy.noDate;
  }

  protected shift(placed: PlacedEvent): string | null {
    const dragging = this.dragging();
    return dragging?.id === placed.event.root.id ? `translate(calc(-50% + ${dragging.dx}px), -50%)` : null;
  }

  protected keyboard(event: KeyboardEvent, placed: PlacedEvent): void {
    const direction = event.key === 'ArrowLeft' ? -1 : event.key === 'ArrowRight' ? 1 : 0;
    if (!event.altKey || !direction || !this.arrangeable(placed.event)) return;
    event.preventDefault();
    const move = stepBefore(this.layout().events.map((item) => item.event), placed.event.root.id, direction);
    if (move) this.place(placed.event, move.before);
  }

  protected startDrag(event: PointerEvent, placed: PlacedEvent): void {
    if (event.button !== 0 || !this.arrangeable(placed.event)) return;
    // The pointer may be gone already (a synthetic one has no capture to take); the drag follows the events either way.
    try {
      (event.currentTarget as HTMLElement).setPointerCapture(event.pointerId);
    } catch {
      // Nothing to capture.
    }
    this.drag = { pointer: event.pointerId, id: placed.event.root.id, start: event.clientX, moved: false };
  }

  protected moveDrag(event: PointerEvent): void {
    const drag = this.drag;
    if (drag?.pointer !== event.pointerId) return;
    const dx = event.clientX - drag.start;
    if (Math.abs(dx) > 4) drag.moved = true;
    if (drag.moved) this.dragging.set({ id: drag.id, dx });
  }

  protected endDrag(event: PointerEvent, placed: PlacedEvent): void {
    const drag = this.drag;
    if (drag?.pointer !== event.pointerId) return;
    this.cancelDrag();
    if (drag.moved) this.place(placed.event, dropBefore(this.layout(), drag.id, placed.x + (event.clientX - drag.start)));
  }

  protected cancelDrag(): void {
    this.drag = null;
    this.dragging.set(null);
  }

  private place(event: TimelineEvent, before: string | null): void {
    this.refocus = event.root.id;
    this.arranged.emit({ event, before });
  }
}
