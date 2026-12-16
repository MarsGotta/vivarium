import { ChangeDetectionStrategy, Component, input, output } from '@angular/core';
import { KiButton } from '@kimen/angular';
import { es } from '../../copy/es';

/** One proposal of the check of who is present, as the cards of Comprobar draw it: where (on a relation page), what and the two answers. */
@Component({
  selector: 'vv-presence-card',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiButton],
  host: { style: 'display: contents' },
  template: `
    <div class="card" role="group" [attr.aria-label]="copy.card">
      @if (where()) {
        <span class="vv-meta">{{ where() }}</span>
      }
      <span>{{ text() }}</span>
      <div class="actions">
        <ki-button variant="secondary" size="xs" (click)="accept.emit()">{{ copy.accept }}</ki-button>
        <ki-button variant="quaternary" size="xs" (click)="dismiss.emit()">{{ copy.dismiss }}</ki-button>
      </div>
    </div>
  `,
  styleUrl: './presence-check.css',
})
export class PresenceCard {
  /** The part and scene, shown on a relation page; empty in Comprobar, where the part is the place. */
  readonly where = input('');
  readonly text = input.required<string>();
  readonly accept = output<void>();
  readonly dismiss = output<void>();
  protected readonly copy = es.presence;
}
