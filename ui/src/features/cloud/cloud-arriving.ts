import { CUSTOM_ELEMENTS_SCHEMA, ChangeDetectionStrategy, Component, computed, input } from '@angular/core';

import type { CloudProgress } from '../../engine/bindings';
import { arrivingLines } from '../../rules/cloud/cloud';

/** «Tu voz y tu guía de práctica», then each tree as it arrives; those still waiting share a line. */
@Component({
  selector: 'vv-cloud-arriving',
  changeDetection: ChangeDetectionStrategy.OnPush,
  schemas: [CUSTOM_ELEMENTS_SCHEMA],
  template: `
    @if (lines().length) {
      <ul>
        @for (one of lines(); track $index) {
          <li [attr.data-state]="one.state">
            @switch (one.state) {
              @case ('here') { <ki-icon name="check" aria-hidden="true" /> }
              @case ('coming') { <ki-icon name="cloud-download" aria-hidden="true" /> }
              @default { <span class="no-mark" aria-hidden="true"></span> }
            }
            {{ one.name }}
          </li>
        }
      </ul>
    }
  `,
  styles: `
    ul { display: flex; flex-direction: column; gap: 8px; margin: 0; padding: 0; list-style: none; }
    li { display: flex; gap: 8px; align-items: center; }
    ki-icon, .no-mark { flex: none; width: 16px; height: 16px; }
    [data-state='waiting'] { color: var(--vv-ink-3); }
  `,
})
export class CloudArriving {
  readonly progress = input.required<CloudProgress | null>();

  protected readonly lines = computed(() => {
    const all = arrivingLines(this.progress());
    const waiting = all.filter((one) => one.state === 'waiting').map((one) => one.name);
    const rest = waiting.length ? [{ name: new Intl.ListFormat('es').format(waiting), state: 'waiting' as const }] : [];
    return [...all.filter((one) => one.state !== 'waiting'), ...rest];
  });
}
