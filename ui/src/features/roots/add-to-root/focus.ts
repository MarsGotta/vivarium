import { Directive, ElementRef, afterNextRender, booleanAttribute, inject, input } from '@angular/core';

/** Takes the keyboard to what she answers, once it is drawn: what a step asks for may arrive after the step itself. */
@Directive({ selector: '[vvFocus]' })
export class Focus {
  readonly vvFocus = input(true, { transform: booleanAttribute });

  constructor() {
    const host = inject<ElementRef<HTMLElement>>(ElementRef);
    afterNextRender(() => {
      if (this.vvFocus()) host.nativeElement.focus();
    });
  }
}
