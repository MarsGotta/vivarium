import { ChangeDetectionStrategy, Component, type ElementRef, afterRenderEffect, input, linkedSignal, output, signal, viewChild } from '@angular/core';

/** What the popover of one field holds: whether it shows, and the write it waits for or could not make. */
export class FieldState {
  readonly open;
  readonly busy = signal(false);
  readonly failed = signal(false);

  /** `owner` names whose field it is: another one puts the popover away. */
  constructor(owner: () => unknown) {
    this.open = linkedSignal({ source: owner, computation: () => false });
  }

  show(): void {
    this.failed.set(false);
    this.open.set(true);
  }

  /** While it writes it stays, to say how that went. */
  close(): void {
    if (!this.busy()) this.open.set(false);
  }

  /** Makes a write and closes on success; `true` when it was made. */
  async write(change: () => Promise<boolean>): Promise<boolean> {
    if (this.busy()) return false;
    this.busy.set(true);
    const done = await change();
    this.busy.set(false);
    if (done) this.open.set(false);
    else this.failed.set(true);
    return done;
  }
}

/**
 * The small popover that sets one field, hung from the control named by `--vv-field-anchor`: its title, what the screen
 * puts in it, its buttons in a line and, when the write failed, the words that say so. Escape and a press outside put it
 * away, and what was not saved goes with it.
 */
@Component({
  selector: 'vv-field-popover',
  changeDetection: ChangeDetectionStrategy.OnPush,
  template: `
    <form #form popover="manual" class="vv-pop popover" role="dialog" [attr.aria-label]="heading()"
      (submit)="$event.preventDefault(); submitted.emit()">
      <span class="popover-title">{{ heading() }}</span>
      <ng-content />
      <div class="actions"><ng-content select="ki-button" /></div>
      @if (state().failed()) {
        <span class="vv-meta" role="status">{{ failure() }}</span>
      }
    </form>
  `,
  styleUrl: './field-popover.css',
  host: { '(document:keydown.escape)': 'state().close()', '(document:pointerdown)': 'outside($event)' },
})
export class FieldPopover {
  readonly state = input.required<FieldState>();
  readonly heading = input.required<string>();
  readonly failure = input.required<string>();
  /** The control that opens and closes it: a press on it is its own to answer. */
  readonly from = input<HTMLElement | null>(null);
  /** ↵ in one of its fields. */
  readonly submitted = output<void>();

  private readonly form = viewChild.required<ElementRef<HTMLFormElement>>('form');

  constructor() {
    afterRenderEffect({ write: () => this.form().nativeElement.showPopover() });
  }

  protected outside(event: Event): void {
    const path = event.composedPath();
    const from = this.from();
    if (path.includes(this.form().nativeElement) || (from !== null && path.includes(from))) return;
    this.state().close();
  }
}
