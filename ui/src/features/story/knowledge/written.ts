import { ChangeDetectionStrategy, Component, input, output } from '@angular/core';
import { KiButton } from '@kimen/angular';
import { discoveries as copy } from '../../../copy/discoveries';
import type { Go, Written } from './selection';

/** «Ya está escrita. ¿En qué frase se entera?», inside the panel. */
@Component({
  selector: 'vv-discovery-written',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiButton],
  template: `
    @if (written(); as pending) {
      <div class="written" role="status">
        <span>{{ copy.written }}</span>
        <span class="ways">
          <ki-button variant="secondary" size="sm" (click)="go.emit({ open: pending.part })">{{ copy.pointAt }}</ki-button>
          <ki-button variant="quaternary" size="sm" (click)="go.emit({ unpointed: true })">{{ copy.notNow }}</ki-button>
        </span>
      </div>
    }
  `,
  styleUrl: './panel.css',
  host: { style: 'display: contents' },
})
export class DiscoveryWritten {
  readonly written = input<Written | null>(null);
  readonly go = output<Go>();
  protected readonly copy = copy;
}
