import { Pipe, type PipeTransform } from '@angular/core';
import { markdownLine } from '../rules/markdown';

/** A text written in Markdown as one line of plain words, for a row, a card or a title: the marks never show. */
@Pipe({ name: 'markdownLine' })
export class MarkdownLine implements PipeTransform {
  transform(text: string | null | undefined): string {
    return markdownLine(text ?? '');
  }
}
