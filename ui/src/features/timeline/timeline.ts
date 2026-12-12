import { ChangeDetectionStrategy, Component, computed, DestroyRef, inject, input, linkedSignal, output, resource, signal } from '@angular/core';
import { es, fill } from '../../copy/es';
import type { MapGroup, Timeline, TimelineEvent, TimelineThread } from '../../engine/bindings';
import { Engine } from '../../engine/engine.service';
import { timelineLayout } from '../../rules/timeline';
import { TimelineBar } from './bar';
import { TimelineCanvas } from './canvas';
import { TimelineDetail } from './detail';
import { TimelineEmpty } from './empty';
import { TimelineLegend } from './legend';
import type { Arrangement, DrawnTimeline, Selection } from './selection';

/** Cronología: the story's events in the order they happen, the parts in the order they are told, and the threads the story opens. */
@Component({
  selector: 'vv-timeline',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [TimelineBar, TimelineCanvas, TimelineDetail, TimelineEmpty, TimelineLegend],
  templateUrl: './timeline.html',
  styleUrl: './timeline.css',
})
export class WorkTimeline {
  readonly workId = input.required<string>();
  readonly current = input<string | null>(null);
  readonly openRoot = output<string>();
  readonly openPart = output<string>();
  readonly scopeChanged = output<string>();

  private readonly engine = inject(Engine);
  private readonly group = signal<string | null>(null);
  private readonly lastGroup = signal<string | null>(null);
  private readonly revision = signal(0);
  private readonly listening = this.listenForChanges();

  protected readonly copy = es.timeline;
  protected readonly timeline = resource({
    params: () => ({ work: this.workId(), group: this.group(), current: this.current(), revision: this.revision() }),
    loader: async ({ params }) => {
      await this.listening;
      return this.engine.workTimeline(params.work, params.group, params.current);
    },
  });
  protected readonly view = linkedSignal<Timeline | null, Timeline | null>({
    source: () => this.timeline.hasValue() ? this.timeline.value() : null,
    computation: (next, previous) => next ?? previous?.value ?? null,
  });
  protected readonly selection = signal<Selection | null>(null);
  protected readonly announcement = signal('');
  protected readonly failed = signal(false);
  protected readonly general = computed(() => this.group() === null);
  protected readonly groupOption = computed<MapGroup | undefined>(() => {
    const view = this.view();
    return view?.groups.find((option) => option.id === this.lastGroup())
      ?? view?.groups.find((option) => option.id === view.suggestedGroup);
  });
  protected readonly drawing = computed<DrawnTimeline | null>(() => {
    const view = this.view();
    return view && view.groupId === this.group() && !this.timeline.error() ? { view, ...timelineLayout(view) } : null;
  });
  protected readonly empty = computed(() => {
    const view = this.drawing()?.view;
    if (!view) return null;
    if (!view.supported) return 'unsupported';
    if (view.events.length || view.threads.length || view.scenes.length) return null;
    if (this.general() && view.parts.length) return null;
    return this.general() ? 'nothing' : 'scope';
  });
  protected readonly label = computed(() => this.copy.workTimeline);

  private async listenForChanges(): Promise<void> {
    const destroy = inject(DestroyRef);
    const stop = await this.engine.onGraphChanged((work) => {
      if (!destroy.destroyed && work === this.workId()) this.revision.update((value) => value + 1);
    }).catch(() => undefined);
    if (destroy.destroyed) stop?.();
    else if (stop) destroy.onDestroy(stop);
  }

  protected showScope(id: string | null): void {
    if (id === this.group()) return;
    this.group.set(id);
    if (id) this.lastGroup.set(id);
    this.scopeChanged.emit(id ? this.groupOption()?.label ?? '' : '');
  }

  /** Writes the event's order through the engine, then keeps the author's place on the event. */
  protected async arrange(request: Arrangement): Promise<void> {
    const events = this.view()?.events ?? [];
    const id = request.event.root.id;
    const others = events.filter((other) => other.root.id !== id);
    const at = request.before === null ? others.length : others.findIndex((other) => other.root.id === request.before);
    if (at === events.findIndex((other) => other.root.id === id)) return;
    this.failed.set(false);
    try {
      this.view.set(await this.engine.arrangeEvent(this.workId(), id, request.event.root.revision, request.before));
    } catch {
      this.failed.set(true);
      return;
    }
    this.selection.set({ kind: 'event', id });
    this.announcement.set(this.moved(request.event, others, at));
  }

  private moved(event: TimelineEvent, others: readonly TimelineEvent[], at: number): string {
    const before = others[at];
    const position = at === 0 ? this.copy.movedFirst : before ? fill(this.copy.movedBefore, { other: before.root.name }) : this.copy.movedLast;
    return fill(this.copy.moved, { event: event.root.name, position });
  }

  protected thread(id: string | undefined): TimelineThread | null {
    return this.view()?.threads.find((thread) => thread.root.id === id) ?? null;
  }
}
