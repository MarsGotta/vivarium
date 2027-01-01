import { ChangeDetectionStrategy, Component, computed, inject, input, signal } from '@angular/core';
import { KiButton } from '@kimen/angular';
import { agree, es } from '../../copy/es';
import type { OutsideRow } from '../../rules/writing/outside-files';
import { Waits } from '../../shared/waits';
import { OutsideStore } from '../../state/writing/outside.store';

interface Action {
  readonly label: string;
  readonly run: () => Promise<boolean>;
}

/** What can be done with a file that is missing, that cannot be read or, when it is the only one, that changed. */
@Component({
  selector: 'vv-outside-actions',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiButton, Waits],
  template: `
    @for (action of actions(); track action.label) {
      <ki-button variant="quaternary" size="xs" [waits]="running()" (click)="act(action)">{{ action.label }}</ki-button>
    }
    @if (failed()) { <p class="vv-meta" role="alert">{{ copy.failed }}</p> }
  `,
  styles: `
    :host { display: block; }
    p { margin: 4px 8px; }
  `,
})
export class OutsideActions {
  readonly row = input.required<OutsideRow>();
  private readonly outside = inject(OutsideStore);
  protected readonly copy = es.outsideFiles;
  protected readonly running = signal(false);
  protected readonly failed = signal(false);
  protected readonly actions = computed<readonly Action[]>(() => {
    const row = this.row();
    const { copy, outside } = this;
    const takeBack = (label: string): Action => ({ label, run: () => outside.takeBack(outside.told()?.workId ?? '', row) });
    if (row.change === 'changed') return [takeBack(copy.takeBack)];
    if (row.change === 'unreadable') return [{ label: copy.reveal, run: () => outside.reveal(row) }, takeBack(copy.useGood)];
    if (row.change !== 'missing') return [];
    const recover = takeBack(agree(copy.recover, row.gender));
    return row.place === 'branch' ? [recover, { label: agree(copy.leaveOut, row.gender), run: () => outside.leaveOut(row) }] : [recover];
  });

  protected async act(action: Action): Promise<void> {
    if (this.running()) return;
    this.running.set(true);
    this.failed.set(false);
    const done = await action.run();
    this.running.set(false);
    this.failed.set(!done);
  }
}
