import { ChangeDetectionStrategy, Component, input, output } from '@angular/core';
import { KiButton, KiIcon, KiToast, KiToaster } from '@kimen/angular';
import { es } from '../../copy/es';

/**
 * A passing notice, as EstadosEditor's «Avisos pasajeros» draws it: a dark pill at the bottom centre with its words,
 * and one action when there is something to take back. The owner of the notice decides how long it stays.
 */
@Component({
  selector: 'vv-toast',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiButton, KiIcon, KiToast, KiToaster],
  template: `
    <ki-toaster placement="bottom-center" [label]="copy.label">
      @if (text(); as message) {
        <ki-toast [duration]="0" [dismissible]="false">
          @if (icon(); as name) {
            <ki-icon class="icon" [name]="name" aria-hidden="true" />
          }
          {{ message }}
          @if (action(); as label) {
            <ki-button slot="action" variant="ghost" size="sm" (click)="acted.emit()">{{ label }}</ki-button>
          }
        </ki-toast>
      }
    </ki-toaster>
  `,
  styles: `
    :host {
      display: contents;
    }

    ki-toaster {
      /* Above the status bar (28 px) with room to spare, never astride its edge. */
      --ki-toaster-inset-block: 44px;
    }

    ki-toast {
      --ki-toast-bg: var(--vv-inverse);
      --ki-toast-bg-image: none;
      --ki-toast-border: transparent;
      --ki-toast-border-width: 0;
      --ki-toast-fg: var(--vv-inverse-ink);
      --ki-toast-message-fg: var(--vv-inverse-ink);
      --ki-toast-radius: 10px;
      --ki-toast-padding: 10px 14px;
      --ki-toast-gap: 10px;
      /* The tone icon in the toast's own ink: the default tone colour vanished on the dark pill. */
      --ki-toast-neutral-icon: var(--vv-inverse-ink);
      --ki-toast-info-icon: var(--vv-inverse-ink);
      --ki-toast-success-icon: var(--vv-inverse-ink);
      --ki-toast-warning-icon: var(--vv-inverse-ink);
      --ki-toast-danger-icon: var(--vv-inverse-ink);
      --ki-toast-shadow: none;
      --ki-toast-width: max-content;
      font-family: var(--vv-font-ui);
      font-size: 13px;
    }

    ki-toast::part(toast) {
      align-items: center;
    }

    ki-toast ki-button {
      --ki-button-ghost-neutral-rest-fg: var(--vv-moss-4);
      font-weight: 600;
    }

    .icon {
      width: 14px;
      height: 14px;
      margin-inline-end: 6px;
      vertical-align: -2px;
      color: var(--vv-moss-3);
    }
  `,
})
export class Toast {
  readonly text = input<string | null>(null);
  readonly icon = input<string | null>(null);
  readonly action = input<string | null>(null);
  readonly acted = output<void>();
  protected readonly copy = es.toast;
}
