import { ChangeDetectionStrategy, Component, computed, inject, input } from '@angular/core';
import { resolvePath, textPieces } from '../../../rules/roots/properties';
import { RootPageStore } from '../../../state/roots/root-page.store';
import { WorkStore } from '../../../state/writing/work.store';

/** A text as the card says it: what it links opens. */
@Component({
  selector: 'vv-value-said',
  changeDetection: ChangeDetectionStrategy.OnPush,
  template: `@for (piece of pieces(); track $index) {@if (piece.id; as id) {<a href="#" (click)="open($event, id)">{{ piece.words }}</a>} @else {<span>{{ piece.words }}</span>}}`,
  styles: `
    :host { white-space: pre-wrap; }
    a { color: var(--vv-moss); }
  `,
})
export class ValueSaid {
  readonly text = input.required<string>();
  private readonly page = inject(RootPageStore);
  private readonly work = inject(WorkStore);
  protected readonly pieces = computed(() => textPieces(this.text()).map((piece) => {
    const id = piece.target === null ? null : resolvePath(this.page.rootId(), piece.target);
    return { words: piece.words, id: this.page.catalogue().some((root) => root.id === id) ? id : null };
  }));

  protected open(event: Event, id: string): void {
    event.preventDefault();
    void this.work.openMentionRoot(id);
  }
}
