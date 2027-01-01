import { ChangeDetectionStrategy, Component, computed, input, output, signal } from '@angular/core';
import { KiButton, KiDialog } from '@kimen/angular';
import { es } from '../../../copy/es';
import type { BranchView } from '../../../engine/bindings';
import { Waits } from '../../../shared/waits';
import { OutputsSave } from './outputs-save';
import { NoticesHost } from '../../base';

/**
 * «Preparar HTML y PDF»: the part's text as a file to paste where she publishes and a file to read on the phone,
 * written to a folder the author chose, never inside her prose. The branch's menu opens it.
 */
@Component({
  selector: 'vv-outputs-dialog',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiButton, KiDialog, Waits, OutputsSave, NoticesHost],
  templateUrl: './outputs-dialog.html',
  styleUrl: './outputs-dialog.css',
})
export class OutputsDialog {
  readonly workId = input.required<string>();
  readonly branch = input.required<BranchView>();
  readonly closed = output<void>();

  protected readonly copy = es.outputs;
  protected readonly busy = signal(false);
  protected readonly heading = computed(() => `${this.copy.title} · ${this.branch().label}`);

  protected close(): void {
    if (!this.busy()) this.closed.emit();
  }
}
