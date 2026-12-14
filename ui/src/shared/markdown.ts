import { ChangeDetectionStrategy, Component, computed, inject, input } from '@angular/core';
import { MarkdownInline } from './markdown-inline';
import { markdownBlocks } from '../rules/markdown';
import { WorkStore } from '../state/work.store';

/**
 * A text written in Markdown, drawn as the author reads it: headings, lists, quotes and emphasis as such, a link as its words
 * (a link to one of the work's branches opens it) and every day in short Spanish. The marks never show. The one place that reads
 * Markdown for a screen: lists, panels, notes, comments, cards.
 */
@Component({
  selector: 'vv-markdown',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [MarkdownInline],
  templateUrl: './markdown.html',
  styleUrl: './markdown.css',
})
export class Markdown {
  readonly text = input.required<string>();
  private readonly store = inject(WorkStore);
  private readonly known = computed(() => new Set((this.store.work()?.nodes ?? []).filter((node) => !node.container).map((node) => node.id)));
  protected readonly blocks = computed(() => markdownBlocks(this.text(), this.known()));

  protected open(id: string): void {
    void this.store.openBranch(id);
  }
}
