import { ChangeDetectionStrategy, Component, computed, inject, signal } from '@angular/core';
import { KiIcon } from '@kimen/angular';
import { agree, es, fill } from '../../copy/es';
import { lowerFirst } from '../../rules/phrases';
import { WorkStore } from '../../state/work.store';

/**
 * The line under the title of a part whose text is locked: approved, scheduled or published text changes
 * only when the author asks. «Desbloquear para editar» asks, and the engine writes the unlock down first.
 */
@Component({
  selector: 'vv-lock-notice',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiIcon],
  templateUrl: './lock-notice.html',
  styleUrl: './lock-notice.css',
})
export class LockNotice {
  protected readonly store = inject(WorkStore);
  protected readonly copy = es.lock;
  protected readonly failed = signal(false);
  protected readonly busy = signal(false);
  protected readonly text = computed(() => {
    const view = this.store.current();
    const status = view?.status;
    if (!view || !status || status === 'draft') return null;
    // The sentence speaks of the text, which is masculine whatever the part is.
    const state = status === 'published' ? agree(es.status.published, 'masculine')
      : agree(status === 'approved' ? es.state.approved : es.state.scheduled, 'masculine');
    return fill(this.copy.protected, { state: lowerFirst(state) });
  });

  protected async unlock(): Promise<void> {
    if (this.busy()) return;
    this.busy.set(true);
    this.failed.set(false);
    const done = await this.store.unlock();
    this.busy.set(false);
    this.failed.set(!done);
  }
}
