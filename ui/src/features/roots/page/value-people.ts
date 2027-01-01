import { ChangeDetectionStrategy, Component, computed, inject, input } from '@angular/core';
import { knowersOf } from '../../../rules/roots/root-page';
import { RootPageStore, type RootRow } from '../../../state/roots/root-page.store';
import { WorkStore } from '../../../state/writing/work.store';

/** Who knows it, each with their dot and since when. Only who is on the list shows. */
@Component({
  selector: 'vv-value-people',
  changeDetection: ChangeDetectionStrategy.OnPush,
  template: `
    @for (person of people(); track person.who) {
      <div class="known"><span class="vv-sabe" [attr.data-s]="person.dot"></span><span>@if (person.id; as id) {<a href="#" (click)="open($event, id)">{{ person.name }}</a>} @else {{{ person.name }}} <small>{{ person.said }}</small></span></div>
    }
  `,
  styles: `
    a { color: var(--vv-ink); text-decoration: none; }
    a:hover { text-decoration: underline; }
    .known { display: flex; align-items: center; gap: 8px; min-height: 24px; }
    small { margin-left: 8px; font-size: calc(12px * var(--vv-text-scale, 1)); color: var(--vv-ink-3); }
  `,
})
export class ValuePeople {
  readonly row = input.required<RootRow>();
  private readonly page = inject(RootPageStore);
  private readonly work = inject(WorkStore);
  protected readonly people = computed(() => knowersOf(this.page.rootId(), this.row().property, this.page.nodes(), this.page.catalogue()));

  protected open(event: Event, id: string): void {
    event.preventDefault();
    void this.work.openMentionRoot(id);
  }
}
