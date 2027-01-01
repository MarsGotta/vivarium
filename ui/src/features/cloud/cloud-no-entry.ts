import { ChangeDetectionStrategy, Component, input } from '@angular/core';
import { KiIcon } from '@kimen/angular';

/** Why the copy could not be reached (CopiaEstados): a calm line under its address, which stays as she wrote it. */
@Component({
  selector: 'vv-cloud-no-entry',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiIcon],
  template: '<ki-icon name="info" aria-hidden="true" />{{ words() }}',
  styles: `
    :host { display: flex; gap: 8px; margin-top: 8px; font-size: 13px; line-height: 20px; color: var(--vv-ink); }
    :host([hidden]) { display: none; }
    ki-icon { flex: none; width: 15px; height: 15px; margin-top: 2px; color: var(--vv-ink-3); }
  `,
  host: { role: 'status', '[hidden]': '!words()' },
})
export class CloudNoEntry {
  readonly words = input.required<string | null>();
}
