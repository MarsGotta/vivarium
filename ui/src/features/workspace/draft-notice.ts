import { ChangeDetectionStrategy, Component, computed, inject } from '@angular/core';
import { es } from '../../copy/es';
import { DraftStore } from '../../state/draft.store';
import { Toast } from './toast';

@Component({
  selector: 'vv-draft-notice',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [Toast],
  templateUrl: './draft-notice.html',
})
export class DraftNotice {
  protected readonly drafts = inject(DraftStore);
  protected readonly copy = es.drafts;
  protected readonly text = computed(() => {
    const notice = this.drafts.notice();
    return notice ? this.copy[notice] : null;
  });

  protected undo(): void {
    const id = this.drafts.undoDiscard();
    if (id) void this.drafts.restore(id);
  }
}
