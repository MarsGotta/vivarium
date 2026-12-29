import { afterEveryRender, ChangeDetectionStrategy, Component, computed, DestroyRef, ElementRef, inject, input, linkedSignal, output, resource, signal } from '@angular/core';
import { es, fill } from '../../copy/es';
import type { MapGroup, MentionRow, Timeline, TimelineEvent, TimelineThread, TimeScale } from '../../engine/bindings';
import { Engine } from '../../engine/engine.service';
import { timelineLayout } from '../../rules/timeline';
import { dayLayout, rangeText } from '../../rules/timeline-days';
import { TimelineTips } from '../../rules/timeline-tips';
import { PartNotesStore } from '../../state/part-notes.store';
import { ViewMemory } from '../../state/view-memory';
import { TimelineCards } from './cards';
import { TimelineBar } from './bar';
import { TimelineCanvas } from './canvas';
import { TimelineDays } from './days';
import { TimelineDetail } from './detail';
import { TimelineEmpty } from './empty';
import { TimelineMonths } from './months';
import type { Arrangement, DrawnTimeline, Selection } from './selection';

/** What the chronology had chosen when the author left it. */
interface Left {
  readonly mode: 'story' | 'telling';
  readonly group: string | null;
  readonly selection: Selection | null;
  readonly scale: TimeScale | null;
}

/** Cronología: the story's events in the order they happen, the parts in the order they are told, and the threads the story opens. */
@Component({
  selector: 'vv-timeline',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [TimelineBar, TimelineCanvas, TimelineCards, TimelineDays, TimelineDetail, TimelineEmpty, TimelineMonths],
  providers: [PartNotesStore],
  templateUrl: './timeline.html',
  styleUrl: './timeline.css',
  host: { '(keydown.escape)': 'selection.set(null)' },
})
export class WorkTimeline {
  readonly workId = input.required<string>();
  readonly current = input<string | null>(null);
  readonly openRoot = output<string>();
  readonly openPart = output<string>();
  readonly scopeChanged = output<string>();
  /** A passage that names a root, chosen in its detail. */
  readonly openMention = output<MentionRow>();

  private readonly engine = inject(Engine);
  private readonly notes = inject(PartNotesStore);
  private readonly memory = inject(ViewMemory);
  /** What was chosen when the author opened something from here, for going back to it. */
  private readonly left = this.memory.recall<Left>('timeline');
  private readonly group = signal<string | null>(this.left?.group ?? null);
  private readonly lastGroup = signal<string | null>(this.left?.group ?? null);
  private readonly revision = signal(0);
  private readonly listening = this.listenForChanges();
  /** How wide the drawing's window is: the rows narrow to it. */
  private readonly width = signal(0);
  private readonly watching = (() => {
    const host = inject<ElementRef<HTMLElement>>(ElementRef).nativeElement;
    // The window of the drawing is the telling's page inside its padding: what a selection's panel leaves of the host, less the page's margins.
    const inside = (): number => {
      const page = host.querySelector<HTMLElement>('.telling');
      if (!page) return host.clientWidth;
      const style = getComputedStyle(page);
      return page.clientWidth - parseFloat(style.paddingLeft) - parseFloat(style.paddingRight);
    };
    const watch = new ResizeObserver(() => this.width.set(Math.round(inside())));
    watch.observe(host);
    let page: Element | null = null;
    afterEveryRender(() => {
      const found = host.querySelector('.telling');
      if (found && found !== page) {
        page = found;
        watch.observe(found);
      }
    });
    inject(DestroyRef).onDestroy(() => watch.disconnect());
  })();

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
  /** A work that tells no time of its own draws what its roots say of the months (LibreCrono). */
  protected readonly yearly = computed(() => this.view()?.supported === false ? this.view() : null);
  /** The days of the story, or the parts in the order they are told. */
  protected readonly mode = signal<'story' | 'telling'>(this.left?.mode ?? 'story');
  protected readonly selection = signal<Selection | null>(this.left?.selection ?? null);
  /** The scale the author set by hand; none leaves the one the dates ask for. */
  protected readonly chosenScale = signal<TimeScale | null>(this.left?.scale ?? null);
  protected readonly scale = computed(() => this.chosenScale() ?? this.view()?.scale ?? null);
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
    return view && view.groupId === this.group() && !this.timeline.error() ? { view, ...timelineLayout(view, this.width()) } : null;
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
  /** What each thing says when it is pointed at; its parts, with the sentence the outline says of them. */
  protected readonly tips = computed(() => {
    const view = this.view();
    return view ? new TimelineTips(view, (part) => this.notes.note(part)?.line ?? '') : null;
  });
  /** Where the author left off, the part the library says «Sigues en»: the marker's part when no part is open. */
  private readonly resume = resource({
    params: () => ({ work: this.workId() }),
    loader: ({ params }) => this.engine.resume(params.work),
  });
  /** The part the chronology marks: the open one, else the one the author follows. */
  protected readonly focus = computed(() => {
    const parts = this.view()?.parts ?? [];
    const open = this.current();
    if (open && parts.some((part) => part.id === open)) return open;
    const followed = this.resume.hasValue() ? this.resume.value().follow?.branchId ?? null : null;
    return followed && parts.some((part) => part.id === followed) ? followed : null;
  });
  /** What the story's days span, said the same in both orders so that they never disagree about dates. */
  protected readonly meta = computed(() => {
    const view = this.view();
    return view ? rangeText(dayLayout(view, this.copy.days), this.copy.days) : '';
  });

  private async listenForChanges(): Promise<void> {
    const destroy = inject(DestroyRef);
    const stop = await this.engine.onGraphChanged((work) => {
      if (!destroy.destroyed && work === this.workId()) this.revision.update((value) => value + 1);
    }).catch(() => undefined);
    if (destroy.destroyed) stop?.();
    else if (stop) destroy.onDestroy(stop);
  }

  /** Going to a part or a root leaves what was chosen here, so that coming back finds it. */
  protected goPart(id: string): void {
    this.leave();
    this.openPart.emit(id);
  }

  protected goRoot(id: string): void {
    this.leave();
    this.openRoot.emit(id);
  }

  private leave(): void {
    this.memory.keep('timeline', { mode: this.mode(), group: this.group(), selection: this.selection(), scale: this.chosenScale() } satisfies Left);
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
