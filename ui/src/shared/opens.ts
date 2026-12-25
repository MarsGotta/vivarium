import { Directive, output } from '@angular/core';

/**
 * Going to a thing from a view (ComoSeUsa): a double click on it, or ⌘↵ with the keyboard. One click never leaves the view;
 * it shows the detail, which has its own «Abrir».
 */
@Directive({ selector: '[opens]', host: { '(dblclick)': 'go($event)', '(keydown.meta.enter)': 'go($event)' } })
export class Opens {
  readonly opens = output<void>();

  protected go(event: Event): void {
    event.preventDefault();
    event.stopPropagation();
    this.opens.emit();
  }
}
