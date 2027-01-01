import { ChangeDetectionStrategy, Component, inject, input, output, signal } from '@angular/core';
import { KiButton } from '@kimen/angular';
import { es, fill } from '../../../copy/es';
import type { ArchivedNote, ArchivedRoots } from '../../../engine/bindings';
import { EngineError } from '../../../engine/error';
import { HealthStore } from '../../../state/story/health.store';
import { Waits } from '../../../shared/waits';

/**
 * The notes the bring-in kept in the archive whose type the work's kit has now, offered as roots: their titles, and for each the
 * exact header it would be saved with, raw. Nothing moves until «Traer a Raíces»; «Ahora no» hides the proposal until the archive
 * changes. A note whose place is taken stays where it is, and is said.
 */
@Component({
  selector: 'vv-archived-roots',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiButton, Waits],
  template: `
    <div class="archived" role="group" [attr.aria-label]="plural()">
      <ul class="notes">
        @for (note of archived().notes; track note.id) {
          <li>
            <details>
              <summary>{{ note.title }} <span class="vv-meta">· {{ note.kind }}</span></summary>
              <p class="vv-meta">{{ say(note) }}</p>
              @if (!note.taken) {
                <p class="vv-meta">{{ copy.raw }}</p>
                <pre class="raw">{{ note.preview }}</pre>
              }
            </details>
          </li>
        }
      </ul>
      @if (report(); as text) {
        <span class="vv-meta" role="status">{{ text }}</span>
        <div class="actions"><ki-button variant="secondary" size="xs" (click)="settled.emit()">{{ copy.ok }}</ki-button></div>
      } @else {
        @if (failed(); as why) {
          <span class="vv-meta" role="status">{{ why }}</span>
        }
        <div class="actions">
          <ki-button variant="quaternary" size="xs" [waits]="busy()" (click)="decline()">{{ copy.later }}</ki-button>
          <ki-button variant="secondary" size="xs" [waits]="busy()" (click)="bring()">{{ copy.bring }}</ki-button>
        </div>
      }
    </div>
  `,
  styles: `
    :host { display: block; }
    .archived { display: flex; flex-direction: column; gap: var(--vv-s2); margin-top: 6px; }
    .notes { margin: 0; padding-left: 16px; font-size: 12px; line-height: 17px; overflow-wrap: anywhere; }
    .raw { margin: 4px 0 0; padding: 6px 8px; max-height: 160px; overflow: auto; white-space: pre-wrap; font: 11px/16px var(--vv-font-mono); background: var(--vv-raised); border-radius: 6px; }
    .actions { display: flex; justify-content: flex-end; gap: var(--vv-s2); }
  `,
})
export class ArchivedRootsProposal {
  private readonly health = inject(HealthStore);
  readonly workId = input.required<string>();
  readonly archived = input.required<ArchivedRoots>();
  /** The proposal was brought in or declined: Salud is read again. */
  readonly settled = output<void>();
  protected readonly copy = es.health.archived;
  protected readonly busy = signal(false);
  protected readonly failed = signal<string | null>(null);
  protected readonly report = signal<string | null>(null);

  protected plural(): string {
    return this.archived().kinds.join(', ');
  }

  protected say(note: ArchivedNote): string {
    if (note.taken) return this.copy.taken;
    return note.renamedFrom && note.renamedTo ? fill(this.copy.renamed, { from: note.renamedFrom, to: note.renamedTo }) : this.copy.same;
  }

  protected async bring(): Promise<void> {
    await this.run(async () => {
      const receipt = await this.health.bringArchived(this.workId(), this.archived().fingerprint);
      if (!receipt.refused.length) return this.settled.emit();
      this.report.set(fill(this.copy.done, { count: String(receipt.moved.length), titles: receipt.refused.map((note) => note.title).join(', ') }));
    });
  }

  protected async decline(): Promise<void> {
    await this.run(async () => {
      await this.health.declineArchived(this.workId(), this.archived().fingerprint);
      this.settled.emit();
    });
  }

  private async run(act: () => Promise<void>): Promise<void> {
    if (this.busy()) return;
    this.busy.set(true);
    this.failed.set(null);
    try {
      await act();
    } catch (error) {
      this.failed.set(error instanceof EngineError && error.code === 'staleComment' ? this.copy.stale : this.copy.failed);
    } finally {
      this.busy.set(false);
    }
  }
}
