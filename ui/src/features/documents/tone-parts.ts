import { ChangeDetectionStrategy, Component, ElementRef, computed, inject, input, signal, viewChild } from '@angular/core';
import { KiButton, KiIcon } from '@kimen/angular';
import { es, fill } from '../../copy/es';
import type { ToneDialView, ToneView } from '../../engine/bindings';
import { plainOf } from '../../rules/documents/document-views';
import type { TipText } from '../../rules/tip';
import { dialAt, dialParagraph, dialPercent, dialStep, foundLine } from '../../rules/documents/tone-guide';
import { Tip } from '../../shared/tip';
import { DocumentViewsStore } from '../../state/documents/document-views.store';
import { PARAGRAPH_HOST } from '../../state/writing/paragraph-host';
import type { NewParagraph } from '../../rules/documents/new-paragraph';
import { DocRuns } from './doc-prose';
import { InPlace } from './in-place';

/**
 * One dial of the Tono (DocTono): its name, its track with the position its paragraph writes, its two ends and the author's
 * sentence. Dragging it, a click on its track or an arrow key rewrites only the marker of that paragraph, «(3 de 10)», as one
 * write through the store that the versions can undo. With no position in the text the track is empty, with «Añadir»: never
 * a guessed place.
 */
@Component({
  selector: 'vv-tone-dial',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiButton, KiIcon, DocRuns, InPlace, Tip],
  template: `
    <div class="dn-dial" data-line [vvInPlace]="dial().blockId ?? ''">
      <h3>{{ dial().name }}</h3>
      <div #track class="dn-track" role="slider" [attr.tabindex]="dial().blockId ? 0 : -1" [attr.data-movable]="dial().blockId ? '' : null"
        [attr.aria-label]="dial().name" aria-valuemin="0" [attr.aria-valuemax]="scale()" [attr.aria-valuenow]="shown()"
        [attr.aria-valuetext]="valueText()" [vvTip]="tip()"
        (pointerdown)="press($event)" (pointermove)="drag($event)" (pointerup)="release($event)" (pointercancel)="cancel()" (keydown)="key($event)">
        @if (shown() !== null) {
          <s [style.width.%]="percent()"></s><i [style.left.%]="percent()"></i>
        }
      </div>
      <div class="dn-ends"><span>{{ dial().low }}</span><span>{{ dial().high }}</span></div>
      @if (dial().text.length) {
        <p [vvRuns]="dial().text"></p>
      }
      @if (pending(); as fresh) {
        <div class="new" data-line [vvInPlace]="''" [vvInPlaceNew]="fresh" (closed)="pending.set(null)"></div>
      } @else if (dial().value === null && dragging() === null) {
        <ki-button class="add" variant="quaternary" size="xs" [attr.aria-label]="addLabel()" (click)="add()"><ki-icon slot="start" name="plus" />{{ docCopy.add }}</ki-button>
      }
      @if (failed()) {
        <p class="vv-meta failed" role="status">{{ copy.failed }}</p>
      }
    </div>
  `,
  styles: `:host { display: contents; }`,
})
export class ToneDial {
  readonly documentId = input.required<string>();
  readonly tone = input.required<ToneView>();
  readonly dial = input.required<ToneDialView>();
  protected readonly copy = es.toneView;
  protected readonly docCopy = es.docViews;
  private readonly views = inject(DocumentViewsStore);
  private readonly paragraphs = inject(PARAGRAPH_HOST);
  private readonly track = viewChild.required<ElementRef<HTMLElement>>('track');
  /** Where the thumb is while the author drags it, before the value is written. */
  protected readonly dragging = signal<number | null>(null);
  protected readonly pending = signal<NewParagraph | null>(null);
  protected readonly failed = signal(false);
  private busy = false;

  protected readonly scale = computed(() => this.tone().scale);
  protected readonly shown = computed(() => this.dragging() ?? this.dial().value);
  protected readonly percent = computed(() => dialPercent(this.shown() ?? 0, this.scale()));
  protected readonly valueText = computed(() => {
    const value = this.shown();
    return value === null ? this.copy.dialEmpty : fill(this.copy.dialValue, { value: String(value), scale: String(this.scale()) });
  });
  /** What the author says of the dial at the point it stands. */
  protected readonly tip = computed<TipText | null>(() => {
    const { blockId, name, text } = this.dial();
    return blockId ? { title: name, body: plainOf(text).trim(), foot: this.valueText() } : null;
  });
  protected readonly addLabel = computed(() => fill(this.copy.addDial, { name: this.dial().name }));

  /** «Añadir»: a new paragraph for a dial the text lacks, or the track to place one whose paragraph says no position. */
  protected add(): void {
    if (this.dial().blockId) {
      this.track().nativeElement.focus();
      return;
    }
    if (this.paragraphs.editable() && !this.pending()) this.pending.set(dialParagraph(this.tone(), this.dial().name));
  }

  protected press(event: PointerEvent): void {
    if (!this.dial().blockId || event.button !== 0) return;
    event.preventDefault();
    this.dragging.set(this.at(event));
    try {
      this.track().nativeElement.setPointerCapture(event.pointerId);
    } catch {
      // A pointer the system no longer tracks cannot be captured: the drag still ends where it is let go.
    }
  }

  protected drag(event: PointerEvent): void {
    if (this.dragging() !== null) this.dragging.set(this.at(event));
  }

  protected release(event: PointerEvent): void {
    if (this.dragging() === null) return;
    const value = this.at(event);
    void this.write(value);
  }

  protected cancel(): void {
    this.dragging.set(null);
  }

  protected key(event: KeyboardEvent): void {
    if (!this.dial().blockId) return;
    const value = dialStep(this.dial().value, event.key, this.scale());
    if (value === null) return;
    event.preventDefault();
    void this.write(value);
  }

  private at(event: PointerEvent): number {
    const box = this.track().nativeElement.getBoundingClientRect();
    return dialAt(event.clientX, box.left, box.width, this.scale());
  }

  /** Writes the dial's new place in its paragraph, unless it is where the text already puts it. */
  private async write(value: number): Promise<void> {
    const blockId = this.dial().blockId;
    if (!blockId || this.busy || value === this.dial().value) {
      this.dragging.set(null);
      return;
    }
    this.busy = true;
    this.dragging.set(value);
    this.failed.set(!(await this.views.act(this.documentId(), { kind: 'dial', blockId, value }, this.paragraphs.seen())));
    this.dragging.set(null);
    this.busy = false;
  }
}

/** The two lists, «Sí» and «Nunca», and beside each «nunca» rule what Revisar finds of it when it makes that check. */
@Component({
  selector: 'vv-tone-lists',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiIcon, InPlace],
  template: `
    <div class="dn-sec"><h2 class="vv-doc-h2">{{ copy.rules }} <span class="vv-meta">{{ copy.rulesHint }}</span></h2></div>
    <div class="dn-yn">
      <div class="dn-list" [vvInPlace]="tone().yes?.blockId ?? ''">
        <h3 class="yes" data-stays><ki-icon name="circle-check" aria-hidden="true" />{{ copy.yes }}</h3>
        @if (tone().yes; as list) {
          <ul>
            @for (rule of list.items; track $index) {
              <li>{{ rule.text }}</li>
            }
          </ul>
        } @else {
          <p class="vv-meta">{{ missing(copy.yes) }}</p>
        }
      </div>
      <div class="dn-list" [vvInPlace]="tone().never?.blockId ?? ''">
        <h3 data-stays><ki-icon name="circle-minus" aria-hidden="true" />{{ copy.never }}</h3>
        @if (tone().never; as list) {
          <ul>
            @for (rule of list.items; track $index) {
              <li>{{ rule.text }}@if (rule.count !== null) {<span>{{ found(rule.count) }}</span>}</li>
            }
          </ul>
        } @else {
          <p class="vv-meta">{{ missing(copy.never) }}</p>
        }
      </div>
    </div>
  `,
  styles: `:host { display: contents; }`,
})
export class ToneLists {
  readonly tone = input.required<ToneView>();
  protected readonly copy = es.toneView;

  protected found(count: number): string {
    return foundLine(count);
  }

  protected missing(name: string): string {
    return fill(this.copy.noList, { name });
  }
}
