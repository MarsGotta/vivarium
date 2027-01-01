import { ChangeDetectionStrategy, Component, computed, inject, signal } from '@angular/core';
import { KiIcon } from '@kimen/angular';
import { es } from '../../../copy/es';
import { protectedLine } from '../../../rules/writing/lock';
import { EditorSessionStore } from '../../../state/writing/editor-session.store';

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
  protected readonly session = inject(EditorSessionStore);
  protected readonly copy = es.lock;
  protected readonly failed = signal(false);
  protected readonly busy = signal(false);
  protected readonly text = computed(() => protectedLine(this.session.current()?.status));

  protected async unlock(): Promise<void> {
    if (this.busy()) return;
    this.busy.set(true);
    this.failed.set(false);
    const done = await this.session.unlock();
    this.busy.set(false);
    this.failed.set(!done);
  }
}
