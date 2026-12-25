import { ChangeDetectionStrategy, Component, computed, inject, input, linkedSignal, output, signal } from '@angular/core';
import { KiButton, KiIcon } from '@kimen/angular';
import { es, fill } from '../../copy/es';
import type { GuideChecklistView, GuideItemView, GuideView } from '../../engine/bindings';
import { viewDay } from '../../rules/document-views';
import { practisedSince, quoteParagraph, settledLine, settledRange, workedLine } from '../../rules/tone-guide';
import { type NewParagraph, PARAGRAPH_HOST } from '../../state/paragraph-host';
import { PracticeStore } from '../../state/practice.store';
import { InPlace } from './in-place';
import { Waits } from '../../shared/waits';

const year = (): number => new Date().getFullYear();

/** The squares of the last parts the practice log has, oldest first: full where it names what is practised. */
@Component({
  selector: 'vv-guide-trace',
  changeDetection: ChangeDetectionStrategy.OnPush,
  template: `
    <div class="dg-sq" [attr.aria-label]="line()">
      @for (on of trace(); track $index) {
        <i [attr.data-on]="on ? '' : null"></i>
      }
    </div>
  `,
  styles: `:host { display: contents; }`,
})
export class GuideTrace {
  readonly trace = input.required<readonly boolean[]>();
  protected readonly line = computed(() => workedLine(this.trace()) ?? '');
}

/**
 * What the author practises now, as DocGuia's moss box draws it: since when, its name and sentence, how it is not done and
 * how it is, in how many of the last parts the log says it was worked on, and «Dar por asentado», which asks first and then
 * moves its paragraphs to «Lo que ya tienes» with their days, as one write of the guide the versions can undo.
 */
@Component({
  selector: 'vv-guide-focus',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiButton, KiIcon, GuideTrace, InPlace, Waits],
  template: `
    <section class="dg-focus" [attr.aria-label]="copy.nowLabel" [vvInPlace]="item()?.blockId ?? ''">
      @if (item(); as item) {
        <span class="vv-eyebrow">{{ eyebrow() }}</span>
        @if (item.title) {
          <h2>{{ item.title }}</h2>
        }
        @if (item.text) {
          <p>{{ item.text }}</p>
        }
        @if (item.not || item.so) {
          <div class="dg-ex">
            <div><span><ki-icon name="x" aria-hidden="true" />{{ copy.not }}</span>{{ item.not ?? '' }}</div>
            <div><span class="so"><ki-icon name="check" aria-hidden="true" />{{ copy.so }}</span>{{ item.so ?? '' }}</div>
          </div>
        }
        @if (asking()) {
          <div class="dg-ask" role="alertdialog" [attr.aria-label]="question()">
            <p>{{ question() }}</p>
            <p class="vv-meta">{{ copy.settleBody }}</p>
            <span class="acts">
              <ki-button variant="quaternary" size="xs" (click)="asking.set(false)">{{ copy.cancel }}</ki-button>
              <ki-button variant="secondary" size="xs" [waits]="busy()" (click)="settle.emit(item)">{{ copy.settleConfirm }}</ki-button>
            </span>
          </div>
        } @else {
          <div class="dg-trace">
            @if (item.trace; as trace) {
              <vv-guide-trace [trace]="trace" />
              <span>{{ worked() }}</span>
            }
            <span class="trace-end"><ki-button variant="quaternary" size="xs" [waits]="busy()" (click)="asking.set(true)">{{ copy.settle }}</ki-button></span>
          </div>
        }
      } @else {
        <span class="vv-eyebrow">{{ copy.now }}</span>
        <p class="vv-meta">{{ copy.nowEmpty }}</p>
      }
    </section>
  `,
  styles: `:host { display: contents; }`,
})
export class GuideFocus {
  readonly item = input<GuideItemView | null>(null);
  readonly busy = input(false);
  readonly settle = output<GuideItemView>();
  protected readonly copy = es.guideView;
  /** «Dar por asentado» asks before it moves anything: the question is about what the box shows, and ends when that changes. */
  readonly asking = linkedSignal<string, boolean>({ source: () => JSON.stringify([this.item()?.blockId, this.item()?.title]), computation: () => false });
  protected readonly eyebrow = computed(() => {
    const item = this.item();
    return item ? practisedSince(item, true, year()) : '';
  });
  protected readonly worked = computed(() => workedLine(this.item()?.trace ?? null) ?? '');
  protected readonly question = computed(() => fill(this.copy.settleQuestion, { title: this.item()?.title ?? '' }));
}

/** Another thing practised now, as the board's second box draws it: since when, its name, its sentence and its trace. */
@Component({
  selector: 'vv-guide-second',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [GuideTrace, InPlace],
  template: `
    <section class="dg-box dg-second" [attr.aria-label]="copy.alsoLabel" [vvInPlace]="item().blockId">
      <span class="vv-eyebrow">{{ eyebrow() }}</span>
      <h3>{{ item().title }}</h3>
      @if (item().text) {
        <p>{{ item().text }}</p>
      }
      @if (item().trace; as trace) {
        <div class="dg-trace"><vv-guide-trace [trace]="trace" /><span>{{ worked() }}</span></div>
      }
    </section>
  `,
  styles: `:host { display: contents; }`,
})
export class GuideSecond {
  readonly item = input.required<GuideItemView>();
  protected readonly copy = es.guideView;
  protected readonly eyebrow = computed(() => practisedSince(this.item(), false, year()));
  protected readonly worked = computed(() => workedLine(this.item().trace, true) ?? '');
}

/** What a reader said, with who and when, and «Añadir lo que te dicen», which opens a new paragraph in place. */
@Component({
  selector: 'vv-guide-quote',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [InPlace],
  template: `
    <figure class="dg-quote" [attr.aria-label]="copy.quoteLabel" [vvInPlace]="guide().quote?.blockId ?? ''">
      @if (guide().quote; as quote) {
        <p class="dg-q">{{ quote.quote }}</p>
      }
      @if (pending(); as fresh) {
        <div class="dg-q" [vvInPlace]="''" [vvInPlaceNew]="fresh" (closed)="pending.set(null)"></div>
      }
      <span class="who">@if (who(); as who) {<span>{{ who }} · </span>}<a href="" (click)="add($event)">{{ copy.addQuote }}</a></span>
    </figure>
  `,
  styles: `:host { display: contents; }`,
})
export class GuideQuote {
  readonly guide = input.required<GuideView>();
  protected readonly copy = es.guideView;
  private readonly paragraphs = inject(PARAGRAPH_HOST);
  protected readonly pending = signal<NewParagraph | null>(null);
  protected readonly who = computed(() => {
    const quote = this.guide().quote;
    if (!quote) return '';
    const day = quote.day ? viewDay(quote.day, year()) : '';
    return [quote.who, day].filter(Boolean).join(' · ');
  });

  protected add(event: Event): void {
    event.preventDefault();
    if (this.paragraphs.editable() && !this.pending()) this.pending.set(quoteParagraph(this.guide().quoteAfter));
  }
}

/**
 * «Antes de publicar, mírate esto», the list from the guide's text, in its Vista and in Revisar. A tick is a change of the
 * guide's text, the character in that item's box, written through the engine; a list with no task boxes shows its boxes off.
 */
@Component({
  selector: 'vv-guide-checklist',
  changeDetection: ChangeDetectionStrategy.OnPush,
  template: `
    <ul class="dg-check">
      @for (item of list().items; track $index; let at = $index) {
        <li>
          <input type="checkbox" [checked]="item.checked === true" [disabled]="item.checked === null || busy()" [attr.aria-label]="copy.done" (change)="tick(at, $event)">
          <div>{{ item.text }}@if (item.note; as note) {<small>{{ note }}</small>}</div>
        </li>
      }
    </ul>
    @if (failed()) {
      <p class="vv-meta" role="status">{{ copy.failed }}</p>
    }
  `,
  styles: `
    :host { display: block; }
    .dg-check { list-style: none; margin: 8px 0 0; padding: 0; }
    .dg-check li { display: flex; gap: 10px; align-items: flex-start; padding: 7px 0; border-top: 1px solid var(--vv-line); font-size: 13px; line-height: 19px; color: var(--vv-ink); }
    .dg-check li:first-child { border-top: 0; }
    .dg-check input { margin: 3px 0 0; accent-color: var(--vv-moss); }
    .dg-check small { display: block; font-size: 12px; color: var(--vv-ink-3); }
    p { margin: 6px 0 0; }
  `,
})
export class GuideChecklist {
  readonly list = input.required<GuideChecklistView>();
  /** The guide's bytes the list was read from. */
  readonly revision = input.required<string>();
  /** The guide's text changed. */
  readonly changed = output<void>();
  protected readonly copy = es.guideView;
  private readonly practice = inject(PracticeStore);
  protected readonly busy = signal(false);
  protected readonly failed = signal(false);

  protected async tick(item: number, event: Event): Promise<void> {
    const checked = (event.target as HTMLInputElement).checked;
    if (this.busy()) return;
    this.busy.set(true);
    const done = await this.practice.guideAction(this.revision(), { kind: 'check', blockId: this.list().blockId, item, checked });
    this.failed.set(!done);
    this.busy.set(false);
    if (done) this.changed.emit();
  }
}

/** «Lo que ya tienes»: what is practised now, in course since its day, then what settled with its months. */
@Component({
  selector: 'vv-guide-history',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [InPlace],
  template: `
    <ol class="dg-hist">
      @for (item of guide().now; track item.blockId) {
        <li [vvInPlace]="item.blockId"><i></i><div>{{ item.title }}<small>{{ copy.inProgress }}</small></div><span class="vv-meta">{{ since(item) }}</span></li>
      }
      @for (item of guide().settled; track item.blockId) {
        <li [vvInPlace]="item.blockId"><i data-done></i><div>{{ item.title }}<small>{{ state(item) }}</small></div><span class="vv-meta">{{ range(item) }}</span></li>
      }
    </ol>
  `,
  styles: `:host { display: contents; }`,
})
export class GuideHistory {
  readonly guide = input.required<GuideView>();
  protected readonly copy = es.guideView;
  protected readonly state = settledLine;
  protected readonly range = settledRange;

  protected since(item: GuideItemView): string {
    return item.since ? fill(this.copy.since, { day: viewDay(item.since, year()) }) : '';
  }
}
