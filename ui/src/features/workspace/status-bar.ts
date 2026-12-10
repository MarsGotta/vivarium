import { ChangeDetectionStrategy, Component, computed, inject } from '@angular/core';
import { KiIcon, KiStatus } from '@kimen/angular';
import { es } from '../../copy/es';
import { ListenStore } from '../../state/listen.store';
import { WorkStore } from '../../state/work.store';

/** The status bar: whether the text is saved, and that no AI is connected. */
@Component({
  selector: 'vv-status-bar',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiIcon, KiStatus],
  templateUrl: './status-bar.html',
  styleUrl: './status-bar.css',
})
export class StatusBar {
  protected readonly store = inject(WorkStore);
  private readonly listen = inject(ListenStore);
  protected readonly activity = computed(() => {
    const session = this.listen.session();
    return session && !session.paused ? es.listen.speaking : es.statusBar.noAi;
  });
  protected readonly copy = es.statusBar;
}
