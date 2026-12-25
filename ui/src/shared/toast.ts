import { ChangeDetectionStrategy, Component, input, output } from '@angular/core';
import { KiButton, KiIcon, KiToast, KiToaster } from '@kimen/angular';
import { es } from '../copy/es';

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
            <span slot="action" class="actions">
              <ki-button variant="ghost" size="sm" (click)="acted.emit()">{{ label }}</ki-button>
              @if (second(); as other) {
                <ki-button variant="ghost" size="sm" (click)="secondActed.emit()">{{ other }}</ki-button>
              }
            </span>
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
      --ki-toaster-inset-block: var(--vv-toast-inset, 44px);
      /* The boards draw every notice on one line: the stack is wide enough for the longest, and only the pill takes the pointer. */
      --ki-toast-width: 600px;
    }

    ki-toaster::part(stack) {
      pointer-events: none;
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
      align-self: center;
      pointer-events: auto;
      font-family: var(--vv-font-ui);
      font-size: 13px;
      /* Kimen's body text is medium; the notice's is regular, with its action in semibold. */
      --ki-typography-weight-body-normal: 400;
    }

    ki-toast::part(toast) {
      box-sizing: border-box;
      min-height: 40px;
      align-items: center;
      padding-inline: 14px;
    }

    /* The boards draw the notice with its own icon alone, not the toast's tone mark. */
    ki-toast::part(icon) {
      display: none;
    }

    ki-toast ki-button {
      --ki-button-ghost-neutral-rest-fg: var(--vv-inverse-ink);
      font-weight: 600;
    }

    .actions {
      display: inline-flex;
      gap: 2px;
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
  /** A second way out of the notice, beside the first («Abrir» and «Deshacer»). */
  readonly second = input<string | null>(null);
  readonly secondActed = output<void>();
  protected readonly copy = es.toast;
}
