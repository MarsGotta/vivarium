import { ChangeDetectionStrategy, Component, inject } from '@angular/core';
import { KiIcon, KiStatus } from '@kimen/angular';
import { es } from '../../copy/es';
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
  protected readonly copy = es.statusBar;
}
