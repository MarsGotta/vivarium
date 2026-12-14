import { ChangeDetectionStrategy, Component, input, output } from '@angular/core';
import { KiButton } from '@kimen/angular';
import type { Piece } from '../rules/links';

/** The pieces of a line of Markdown as the words they are: emphasis as emphasis, a link to a branch of the work as a button. */
@Component({
  selector: '[vv-markdown-inline]',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiButton],
  template: `
    @for (piece of pieces(); track $index) {
      @if (piece.branchId; as id) {
        <ki-button variant="quaternary" size="xs" (click)="opened.emit(id)">{{ piece.text }}</ki-button>
      } @else if (piece.bold && piece.italic) {
        <strong><em>{{ piece.text }}</em></strong>
      } @else if (piece.bold) {
        <strong>{{ piece.text }}</strong>
      } @else if (piece.italic) {
        <em>{{ piece.text }}</em>
      } @else {{{ piece.text }}}
    }
  `,
  styles: 'ki-button { vertical-align: baseline; }',
})
export class MarkdownInline {
  readonly pieces = input.required<readonly Piece[]>();
  readonly opened = output<string>();
}
