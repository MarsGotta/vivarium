import { ChangeDetectionStrategy, Component, computed, inject, input } from '@angular/core';
import { es } from '../../../copy/es';
import { RootPageStore } from '../../../state/roots/root-page.store';
import { WorkStore } from '../../../state/writing/work.store';
import { linksOf } from '../../../rules/roots/root-page';

/** The roots a property links, each one openable, and the one that is gone said as such. */
@Component({
  selector: 'vv-value-links',
  changeDetection: ChangeDetectionStrategy.OnPush,
  template: `
    @for (link of links(); track link.written; let last = $last) {
      @if (link.id; as id) {
        <a href="#" (click)="open($event, id)">{{ link.name }}</a>
      } @else {
        <span>{{ link.name }}@if (link.gone) {<span class="vv-meta"> · {{ goneWords }}</span>}</span>
      }
      @if (!last) {<span>, </span>}
    }
  `,
  styles: `a { color: var(--vv-moss); }`,
})
export class ValueLinks {
  readonly words = input.required<readonly string[]>();
  private readonly page = inject(RootPageStore);
  private readonly work = inject(WorkStore);
  protected readonly goneWords = es.rootPage.properties.gone.split('· ')[1] ?? '';
  protected readonly links = computed(() => linksOf(this.page.rootId(), this.words(), this.page.catalogue()));

  protected open(event: Event, id: string): void {
    event.preventDefault();
    void this.work.openMentionRoot(id);
  }
}
