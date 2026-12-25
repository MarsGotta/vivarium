import { ChangeDetectionStrategy, Component, input, model } from '@angular/core';

/** The title of an open entry, as its field: one line where the entry opens in place, wrapping in the column at the right. */
@Component({
  selector: 'vv-entry-title',
  changeDetection: ChangeDetectionStrategy.OnPush,
  template: `
    @if (wraps()) {
      <span class="grow" [attr.data-value]="title()">
        <textarea rows="1" class="entry-title-field" [attr.aria-label]="label()" [value]="title()" (input)="title.set(oneLine($event))" (keydown.enter)="$event.preventDefault()" spellcheck="false" autocorrect="off" autocapitalize="off"></textarea>
      </span>
    } @else {
      <input class="entry-title-field" [attr.aria-label]="label()" [value]="title()" (input)="title.set(oneLine($event))" spellcheck="false" autocorrect="off" autocapitalize="off" />
    }
  `,
  styleUrl: './entry-title.css',
})
export class EntryTitle {
  readonly title = model.required<string>();
  readonly label = input.required<string>();
  readonly wraps = input(false);

  /** A title is one line: what is pasted over several is joined, as a one-line field does by itself. */
  protected oneLine(event: Event): string {
    return (event.target as HTMLInputElement | HTMLTextAreaElement).value.replace(/[\r\n]+/g, ' ');
  }
}
