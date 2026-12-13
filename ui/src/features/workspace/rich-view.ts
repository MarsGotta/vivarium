import { ChangeDetectionStrategy, Component, ElementRef, effect, inject, input } from '@angular/core';
import type { RichBlock } from '../../engine/bindings';
import { richElement } from '../../editor/rich-view';

/** A heading, list, quote, table or code block drawn formatted, to be read: the prose's own styles draw it. */
@Component({
  selector: 'vv-rich-view',
  changeDetection: ChangeDetectionStrategy.OnPush,
  template: '',
  host: { style: 'display: contents' },
})
export class RichView {
  readonly block = input.required<RichBlock>();

  constructor() {
    const host = inject<ElementRef<HTMLElement>>(ElementRef).nativeElement;
    effect(() => host.replaceChildren(richElement(this.block())));
  }
}
