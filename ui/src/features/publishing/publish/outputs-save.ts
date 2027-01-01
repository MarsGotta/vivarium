import { ChangeDetectionStrategy, Component, DestroyRef, inject, input, model, signal } from '@angular/core';
import { KiButton } from '@kimen/angular';
import { es } from '../../../copy/es';
import type { BranchView } from '../../../engine/bindings';
import { Engine } from '../../../engine/engine.service';
import { type OutputsOutcome, outputsOutcome } from '../../../rules/publishing/outputs';
import { PublicationStore } from '../../../state/publishing/publication.store';
import { Waits } from '../../../shared/waits';
import { type Notice, Notices } from '../../../state/base/notices.store';

/**
 * «Guardar en HTML y PDF…», with what it does, what could not be saved and the notice of what was. It asks for the folder every
 * time; «Volver a intentarlo» saves into the same one.
 */
@Component({
  selector: 'vv-outputs-save',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiButton, Waits],
  template: `
    <div class="row">
      <span class="hint">{{ copy.hint }}</span>
      <ki-button variant="secondary" size="sm" [waits]="busy()" (click)="save(true)">{{ copy.button }}</ki-button>
    </div>
    @if (failure(); as message) {
      <div class="vv-cover-note failed" role="alert">
        <span>{{ message }}</span>
        <ki-button variant="quaternary" size="xs" [waits]="busy()" (click)="save(false)">{{ copy.retry }}</ki-button>
      </div>
    }
    @if (line(); as message) {
      <span class="hint" role="status">{{ message }}</span>
    }
  `,
  styles: `
    :host { display: flex; flex-direction: column; gap: 10px; font-size: 13px; line-height: 20px; }
    .row { display: flex; align-items: flex-start; gap: 14px; }
    .hint { color: var(--vv-ink-2); }
    .row .hint { flex: 1; }
    .row ki-button { flex: none; white-space: nowrap; }
    .failed { margin: 0; }
  `,
})
export class OutputsSave {
  private readonly publication = inject(PublicationStore);
  private readonly engine = inject(Engine);
  readonly workId = input.required<string>();
  readonly branch = input.required<BranchView>();
  /** Whether something of the dialog is under way: this and its other actions wait for each other. */
  readonly busy = model(false);
  protected readonly copy = es.outputs;
  protected readonly failure = signal<string | null>(null);
  protected readonly line = signal<string | null>(null);
  private readonly notices = inject(Notices);
  /** The notice of the saved files, which goes with the window that offers them. */
  private told: Notice | null = null;

  constructor() {
    inject(DestroyRef).onDestroy(() => this.notices.drop(this.told));
  }

  protected async save(ask: boolean): Promise<void> {
    if (this.busy()) return;
    this.busy.set(true);
    this.line.set(null);
    this.notices.drop(this.told);
    const branch = this.branch();
    const outcome = outputsOutcome(branch, await this.publication.saveOutputs(this.workId(), branch.id, ask));
    this.busy.set(false);
    this.tell(outcome);
  }

  private tell(outcome: OutputsOutcome): void {
    this.failure.set(outcome.kind === 'failed' ? outcome.text : null);
    this.line.set(outcome.kind === 'line' ? outcome.text : null);
    if (outcome.kind !== 'saved') return;
    this.told = this.notices.say({ text: outcome.text, icon: 'check', action: { label: this.copy.reveal, run: () => this.reveal() } });
  }

  /** «Mostrar en el Finder» of the notice: when it cannot be done, the notice after it says so. */
  private reveal(): void {
    void this.engine.revealInFinder({ kind: 'outputs', workId: this.workId(), branchId: this.branch().id }).catch(() => this.notices.say({ text: es.settings.revealFailed }));
  }
}
