import { ChangeDetectionStrategy, Component, afterNextRender, computed, inject, input, output, signal } from '@angular/core';
import { KiButton, KiDialog, KiIcon } from '@kimen/angular';
import { es, fill } from '../../copy/es';
import type { BranchView } from '../../engine/bindings';
import { Engine } from '../../engine/engine.service';
import { folderName } from '../../rules/library';
import { outputsNotice } from '../../rules/outputs';
import { WorkStore } from '../../state/work.store';
import { Waits } from '../../shared/waits';

/**
 * «Preparar HTML y PDF»: the part's text as a file to paste where she publishes and a file to read on the phone,
 * written to a folder the author chose, never inside her prose. The branch's menu opens it.
 */
@Component({
  selector: 'vv-outputs-dialog',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiButton, KiDialog, KiIcon, Waits],
  templateUrl: './outputs-dialog.html',
  styleUrl: './outputs-dialog.css',
})
export class OutputsDialog {
  private readonly engine = inject(Engine);
  private readonly store = inject(WorkStore);

  readonly workId = input.required<string>();
  readonly branch = input.required<BranchView>();
  readonly closed = output<void>();

  protected readonly copy = es.outputs;
  protected readonly folder = signal<string | null>(null);
  protected readonly notice = signal<string | null>(null);
  protected readonly busy = signal(false);
  protected readonly ready = signal(false);
  protected readonly heading = computed(() => `${this.copy.title} · ${this.branch().label}`);
  protected readonly folderLine = computed(() => {
    const folder = this.folder();
    return folder ? fill(this.copy.chosen, { folder: folderName(folder) }) : null;
  });

  constructor() {
    afterNextRender(() => void this.load());
  }

  private async load(): Promise<void> {
    this.folder.set(await this.engine.outputsFolder(this.workId()).catch(() => null));
    this.ready.set(true);
  }

  protected async choose(): Promise<void> {
    if (this.busy()) return;
    this.busy.set(true);
    const chosen = await this.store.chooseOutputsFolder(this.workId());
    this.busy.set(false);
    this.notice.set(chosen === null ? this.copy.cancelled : null);
    if (chosen !== null) this.folder.set(chosen);
  }

  protected async save(): Promise<void> {
    if (this.busy()) return;
    this.busy.set(true);
    this.notice.set(null);
    const result = await this.store.saveOutputs(this.workId(), this.branch().id);
    this.busy.set(false);
    this.notice.set(outputsNotice(this.branch(), result));
    if (typeof result === 'object') this.folder.set(result.folder);
  }

  protected close(): void {
    if (!this.busy()) this.closed.emit();
  }
}
