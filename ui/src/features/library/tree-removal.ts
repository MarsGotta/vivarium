import { ChangeDetectionStrategy, Component, computed, inject, resource } from '@angular/core';
import { KiButton } from '@kimen/angular';
import { es, fill } from '../../copy/es';
import { treeHolds } from '../../rules/library/library';
import { Engine } from '../../engine/engine.service';
import { CloudStore } from '../../state/cloud/cloud.store';
import { TreesStore } from '../../state/library/trees.store';
import { QuestionDialog } from '../../shared/question-dialog';

/** «¿Eliminar «Cuentos»?»: what goes, that it can be recovered, and putting it away as the way out. If it did not go, why (BibliotecaBorrar, EstadosArbol). */
@Component({
  selector: 'vv-tree-removal',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiButton, QuestionDialog],
  template: `
    @if (trees.removal(); as asked) {
      @if (asked.stayed; as why) {
        <vv-question-dialog alert [heading]="title(copy.stayed)" (kept)="trees.keep()">
          <p>{{ why }}</p>
          <ki-button slot="footer" variant="quaternary" size="sm" (click)="trees.reveal(asked.work)">{{ reveal }}</ki-button>
          <ki-button slot="footer" variant="secondary" size="sm" autofocus (click)="trees.remove()">{{ copy.retry }}</ki-button>
        </vv-question-dialog>
      } @else {
        <vv-question-dialog alert cautious tone="danger" [heading]="title(copy.title)" [cancel]="copy.cancel" [confirm]="copy.confirm"
          [busy]="asked.going" [cancelDisabled]="asked.going" [confirmDisabled]="counting()" (kept)="trees.keep()" (confirmed)="trees.remove()">
          <p>{{ body() }}</p>
          @if (lost(); as lostWords) { <p class="rather" role="alert">{{ lostWords }}</p> }
          @if (!asked.work.archived) { <p class="rather">{{ copy.rather }}</p> }
          @if (!asked.work.archived) {
            <ki-button slot="footer" class="start" variant="quaternary" size="sm" [disabled]="asked.going" (click)="trees.archive(asked.work)">{{ archive }}</ki-button>
          }
        </vv-question-dialog>
      }
    }
  `,
  styles: `
    vv-question-dialog { --ki-dialog-min-width: 440px; --ki-dialog-max-width: 440px; }
    p { margin: 0; font-size: 13px; line-height: 20px; color: var(--vv-ink-2); }
    .rather { margin-top: 12px; padding: 10px 12px; border-radius: 10px; background: var(--vv-panel); }
  `,
})
export class TreeRemoval {
  protected readonly trees = inject(TreesStore);
  protected readonly copy = es.library.removal;
  protected readonly archive = es.library.archive;
  protected readonly reveal = es.library.reveal;
  private readonly work = computed(() => this.trees.removal()?.work);
  private readonly cloud = inject(CloudStore);
  private readonly engine = inject(Engine);
  /** With a copy, what would not come back: it is told before she answers. */
  private readonly wouldLose = resource({
    params: () => (this.cloud.connected() ? this.work()?.id : undefined),
    loader: ({ params }) => this.engine.cloudWouldLose(params),
  });
  protected readonly counting = computed(() => this.wouldLose.isLoading());
  protected readonly body = computed(() => {
    const work = this.work();
    if (!work) return '';
    const pattern = this.cloud.connected() ? es.cloud.removal.body : this.copy.body;
    return fill(pattern, { holds: treeHolds(work) });
  });
  protected readonly lost = computed(() => {
    const files = this.wouldLose.hasValue() ? this.wouldLose.value() : [];
    if (files.length === 0) return '';
    return fill(es.cloud.removal.lostOne, { names: files.map((file) => file.path.slice(file.path.lastIndexOf('/') + 1)).join(', ') });
  });

  protected title(pattern: string): string {
    return fill(pattern, { title: this.work()?.title ?? '' });
  }
}
