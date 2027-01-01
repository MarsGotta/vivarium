import { ChangeDetectionStrategy, Component, computed, inject, input } from '@angular/core';
import { KiIcon } from '@kimen/angular';
import { FoundStore } from '../../../state/story/found.store';

/** What is found out in one part, under what happens in it: it goes with the part when the part is moved. */
@Component({
  selector: 'vv-outline-found',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiIcon],
  template: `
    @for (line of lines(); track $index) {
      <p><ki-icon name="key-round" aria-hidden="true" />{{ line }}</p>
    }
  `,
  styles: `
    :host { display: block; }
    :host(:empty) { display: none; }
    p { display: flex; gap: 6px; align-items: baseline; margin: 6px 0 0; font-size: 12px; line-height: 18px; color: var(--vv-ink-2); }
    ki-icon { flex: none; width: 12px; height: 12px; align-self: center; color: var(--vv-ink-3); }
  `,
})
export class OutlineFound {
  readonly part = input.required<string>();
  private readonly found = inject(FoundStore);
  protected readonly lines = computed(() => this.found.in(this.part()));
}
