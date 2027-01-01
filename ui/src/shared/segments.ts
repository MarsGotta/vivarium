import { ChangeDetectionStrategy, Component, ElementRef, Injector, afterNextRender, booleanAttribute, inject, input, output, viewChild } from '@angular/core';
import { KiIcon, KiSegment, KiSegmentedControl } from '@kimen/angular';

export interface Segment<T extends string = string> {
  readonly value: T;
  readonly label: string;
  readonly icon?: string;
  /** The font its words show, when the choice is a font. */
  readonly font?: string | null;
  readonly disabled?: boolean;
}

/**
 * The segmented control (macOS): the chosen way is raised, never filled with ink. It shows `value` and no more: whoever
 * takes a choice says so by changing it. A screen that draws it smaller or rounder says so with the `--vv-seg-*` properties.
 */
@Component({
  selector: 'vv-segments',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiIcon, KiSegment, KiSegmentedControl],
  template: `
    <ki-segmented-control #control class="vv-seg" size="sm" [fullWidth]="!fit()" [attr.label]="label()" [label]="label()" [value]="value()" (ki-change)="changed($event)">
      @for (segment of segments(); track segment.value) {
        <ki-segment [value]="segment.value" [disabled]="segment.disabled ?? false" [class.chosen]="segment.value === value()" (click)="again(segment)">
          @if (segment.icon) { <ki-icon slot="start" [name]="segment.icon" aria-hidden="true" /> }<span [style.font-family]="segment.font ?? null">{{ segment.label }}</span>
        </ki-segment>
      }
    </ki-segmented-control>
  `,
  styles: `
    :host { display: block; }
    /* The track is drawn by the control itself, so that its width is what is left inside its padding, as the boards draw it. */
    .vv-seg {
      display: block;
      box-sizing: content-box;
      inline-size: auto;
      padding: 2px;
      border-radius: var(--vv-seg-radius, 8px);
      background: var(--vv-seg-track, var(--vv-sunk));
      white-space: nowrap;
      --ki-segmented-track-bg: transparent;
      --ki-segmented-track-padding: 0px;
      --ki-segmented-track-gap: var(--vv-seg-track-gap, 2px);
      --ki-segmented-control-track-size-sm: var(--vv-seg-height, 26px);
      --ki-segmented-item-radius: var(--vv-seg-item-radius, 6px);
      --ki-segmented-item-bg: transparent;
      --ki-segmented-item-fg: var(--vv-ink-2);
      --ki-segmented-item-hover-fg: var(--vv-ink-2);
      --ki-segmented-selected-bg: var(--vv-seg-chosen, var(--vv-raised));
      --ki-segmented-selected-fg: var(--vv-ink);
      --ki-segmented-selected-border-width: 0;
      --ki-segmented-selected-shadow: var(--vv-seg-shadow, 0 0 0 0.5px rgba(var(--vv-ink-rgb), 0.14), 0 1px 2px rgba(var(--vv-shadow-rgb), 0.10));
      --ki-segment-font-size: var(--vv-seg-font-size, 12px);
      --ki-segment-line-height: 16px;
      --ki-segment-padding-inline: var(--vv-seg-padding, 8px);
      --ki-segment-gap: var(--vv-seg-gap, 6px);
      --ki-segment-icon-size: 14px;
    }
    /* The ways share the width, none narrower than its words: a word would be cut in the middle of a letter. */
    ki-segment { min-width: var(--vv-seg-min-width, max-content); font-weight: var(--vv-seg-weight, 500); }
    ki-segment.chosen { font-weight: var(--vv-seg-chosen-weight, var(--vv-seg-weight, 500)); }
    ki-segment::part(button) { padding-block: var(--vv-seg-padding-block, 0); cursor: var(--vv-seg-cursor, default); }
  `,
})
export class Segments<T extends string> {
  readonly segments = input.required<readonly Segment<T>[]>();
  readonly value = input.required<T>();
  readonly label = input.required<string>();
  /** Each way as wide as its words, where the others share the width of the control. */
  readonly fit = input(false, { transform: booleanAttribute });
  /** A way was pressed or reached with the arrows; pressing the one already chosen says it again. */
  readonly chosen = output<T>();

  private readonly control = viewChild.required('control', { read: ElementRef<HTMLElement & { value: string }> });
  private readonly injector = inject(Injector);

  protected again(segment: Segment<T>): void {
    if (segment.value === this.value() && !segment.disabled) this.chosen.emit(segment.value);
  }

  protected changed(event: Event): void {
    const value = (event as CustomEvent<{ value: string }>).detail.value;
    const segment = this.segments().find((one) => one.value === value);
    if (segment) this.chosen.emit(segment.value);
    // The control has moved by itself; it goes back unless the choice was taken, as when saving it fails.
    afterNextRender(() => (this.control().nativeElement.value = this.value()), { injector: this.injector });
  }
}
