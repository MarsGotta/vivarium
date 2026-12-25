import { ChangeDetectionStrategy, Component, computed, inject } from '@angular/core';
import { KiButton, KiDialog } from '@kimen/angular';
import { es, fill } from '../../copy/es';
import { treeHolds } from '../../rules/library';
import { Waits } from '../../shared/waits';
import { TreesStore } from '../../state/trees.store';

/** «¿Eliminar «Cuentos»?»: what goes, that it can be recovered, and putting it away as the way out. If it did not go, why (BibliotecaBorrar, EstadosArbol). */
@Component({
  selector: 'vv-tree-removal',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiButton, KiDialog, Waits],
  template: `
    @if (trees.removal(); as asked) {
      @if (asked.stayed; as why) {
        <ki-dialog open class="vv-dlg" [heading]="title(copy.stayed)" (ki-close)="trees.keep()">
          <p>{{ why }}</p>
          <div slot="footer" class="vv-dlg-f">
            <ki-button variant="quaternary" size="sm" (click)="trees.reveal(asked.work)">{{ reveal }}</ki-button>
            <ki-button variant="secondary" size="sm" autofocus (click)="trees.remove()">{{ copy.retry }}</ki-button>
          </div>
        </ki-dialog>
      } @else {
        <ki-dialog open class="vv-dlg" [heading]="title(copy.title)" (ki-close)="trees.keep()">
          <p>{{ body() }}</p>
          @if (!asked.work.archived) { <p class="rather">{{ copy.rather }}</p> }
          <div slot="footer" class="vv-dlg-f">
            @if (!asked.work.archived) { <ki-button class="start" variant="quaternary" size="sm" [disabled]="asked.going" (click)="trees.archive(asked.work)">{{ archive }}</ki-button> }
            <ki-button variant="secondary" size="sm" autofocus [disabled]="asked.going" (click)="trees.keep()">{{ copy.cancel }}</ki-button>
            <ki-button variant="primary" tone="danger" size="sm" [waits]="asked.going" (click)="trees.remove()">{{ copy.confirm }}</ki-button>
          </div>
        </ki-dialog>
      }
    }
  `,
  styles: `
    ki-dialog { --ki-dialog-min-width: 440px; --ki-dialog-max-width: 440px; }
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
  protected readonly body = computed(() => {
    const work = this.work();
    return work ? fill(this.copy.body, { holds: treeHolds(work) }) : '';
  });

  protected title(pattern: string): string {
    return fill(pattern, { title: this.work()?.title ?? '' });
  }
}
