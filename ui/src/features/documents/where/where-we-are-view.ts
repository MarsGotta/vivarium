import { ChangeDetectionStrategy, Component, ElementRef, computed, inject, input, linkedSignal, resource, signal } from '@angular/core';
import { KiButton, KiIcon } from '@kimen/angular';
import { es } from '../../../copy/es';
import type { WhereWeAreView as View } from '../../../engine/bindings';
import { Engine } from '../../../engine/engine.service';
import { publishedType } from '../../../rules/phrases';
import { type WherePlace, type WhereThing, dayThing, pendingThings } from '../../../rules/documents/where-things';
import { headingDay, lastCloseLine, unitOf } from '../../../rules/documents/where-we-are';
import { AuthorPages } from '../../../state/shell/author-pages';
import { ViewMemory } from '../../../state/shell/view-memory';
import { WorkStore } from '../../../state/writing/work.store';
import { EditorSessionStore } from '../../../state/writing/editor-session.store';
import { OpenWorkStore } from '../../../state/tree/open-work.store';
import { WhereCalendar } from './where-calendar';
import { WhereNext } from './where-next';
import { DocNotes } from '../doc-notes';
import { WherePending } from './where-pending';
import { WhereSeason } from './where-season';
import { WhereSince } from './where-since';
import { MarkdownLine } from '../../../shared/markdown-line';
import { Side } from '../../../shared/side';
import { Wait } from '../../../shared/wait';
import { FoundStore } from '../../../state/story/found.store';

/**
 * «Dónde estamos» as a view, as DocDonde draws it: the day, what is to be written today, the run of the work and its
 * week, the delivery calendar, what came out and was decided, what is pending and the note of the last session. The
 * engine computes every value on the author's clock; this only names it. What the view does not use of the text sits
 * under the shared «Sin clasificar», where a press writes in a paragraph where it is, as in every view; the text stays the author's.
 * A press on a day or on something pending tells it at the right of the view, which stays (ComoSeUsa).
 */
@Component({
  selector: 'vv-where-we-are-view',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiButton, KiIcon, DocNotes, MarkdownLine, Side, WhereCalendar, WhereNext, WherePending, WhereSeason, WhereSince, Wait],
  // A button pressed with the pointer does not take the keyboard in WebKit, so the keys are heard in the whole page.
  host: { '(document:keydown.escape)': 'escape($event)', '(document:keydown.meta.enter)': 'enter($event)' },
  templateUrl: './where-we-are-view.html',
  styleUrl: './where-we-are-view.css',
})
export class WhereWeAreView {
  /** The work whose «Dónde estamos» is shown; nothing is read without one. */
  readonly workId = input<string | null>(null);

  private readonly engine = inject(Engine);
  private readonly work = inject(WorkStore);
  private readonly session = inject(EditorSessionStore);
  private readonly openWork = inject(OpenWorkStore);
  private readonly pages = inject(AuthorPages);
  private readonly memory = inject(ViewMemory);
  private readonly found = inject(FoundStore);
  private readonly element = inject<ElementRef<HTMLElement>>(ElementRef).nativeElement;
  protected readonly copy = es.whereView;
  protected readonly eyebrow = es.documentPage.eyebrow.whereWeAre;
  private readonly tick = signal(0);

  protected readonly data = resource({
    params: () => {
      const id = this.workId();
      // Read again after each save, so that a note edited in place shows as it was saved, and after every other change of
      // the note, one from outside included, so that what a press writes in is what the editor holds.
      return id ? { id, tick: this.tick(), saved: this.session.savedSerial(), from: this.session.loaded() } : undefined;
    },
    loader: ({ params }) => this.engine.whereWeAreView(params.id),
  });
  /** What was read last stays on screen while it is read again. */
  protected readonly view = linkedSignal<View | undefined, View | null>({
    source: () => (this.data.hasValue() ? this.data.value() : undefined),
    computation: (read, before) => read ?? before?.value ?? null,
  });

  /** What the work publishes, in its kit's words. */
  protected readonly unit = computed(() => unitOf(publishedType(this.openWork.work()?.types ?? [])));
  protected readonly heading = computed(() => {
    const view = this.view();
    return view ? headingDay(view.today) : '';
  });
  protected readonly lastClose = computed(() => lastCloseLine(this.view()?.lastClose ?? null));
  /** What the kit calls the run of the work («La temporada»), or the work's title when it names none. */
  protected readonly seasonHeading = computed(() => this.view()?.season?.whole ?? this.openWork.work()?.title ?? '');
  protected readonly pending = computed(() => {
    const [view, work] = [this.view(), this.openWork.work()];
    return view && work ? pendingThings(view, this.found.early(), work) : [];
  });
  /** Which of the two halves of the lower grid have something to show: one alone takes the whole width. */
  protected readonly halves = computed(() => {
    const view = this.view();
    const since = Boolean(view?.since.items.length);
    const pending = Boolean(this.pending().length || view?.note);
    return { since, pending, any: since || pending, both: since && pending };
  });
  /** The day or the pending thing whose detail is open, by its key: the one she went from with «Abrir», when she comes back. */
  protected readonly chosen = signal(this.memory.recall<string>('where'));
  protected readonly detail = computed<WhereThing | null>(() => {
    const things = [...this.pending(), ...(this.view()?.plan?.days.map(dayThing) ?? [])];
    return things.find((thing) => thing.key === this.chosen()) ?? null;
  });

  constructor() {
    this.found.reload();
    this.memory.forget('where');
  }

  /** Escape closes the detail, unless what is being written in a paragraph took it. */
  protected escape(event: Event): void {
    if (this.hears(event)) this.chosen.set(null);
  }

  /** ⌘↵ with a detail open goes where it says. */
  protected enter(event: Event): void {
    const thing = this.detail();
    if (thing && this.hears(event)) this.open(thing.key);
  }

  /** Whether a key is this view's: pressed in it, or with the keyboard nowhere, and taken by nothing else. */
  private hears(event: Event): boolean {
    const on = event.target;
    return !event.defaultPrevented && (on === document.body || (on instanceof Node && this.element.contains(on)));
  }

  /** A double click or ⌘↵ on a thing: where its first «Abrir» goes. */
  protected open(key: string): void {
    this.chosen.set(key);
    const way = this.detail()?.ways[0];
    if (way) this.go(way.to);
  }

  protected go(to: WherePlace): void {
    this.memory.keep('where', this.chosen());
    if (to.kind === 'part') void this.work.openBranch(to.id);
    else if (to.kind === 'root') void this.work.openMentionRoot(to.id);
    else if (to.kind === 'decisions') void this.work.openNotebook(null, 'decision');
    else void this.pages.showPractice();
  }

  protected reload(): void {
    this.tick.update((value) => value + 1);
  }
}
