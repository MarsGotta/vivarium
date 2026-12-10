import { ChangeDetectionStrategy, Component, inject, input, output } from '@angular/core';
import { KiButton, KiIcon } from '@kimen/angular';
import { es } from '../../copy/es';
import { NormStore } from '../../state/norm.store';

/** The title bar: the system's window controls, the work and where the author is in it, and the cycle's "Comprobar". */
@Component({
  selector: 'vv-title-bar',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiButton, KiIcon],
  templateUrl: './title-bar.html',
  styleUrl: './title-bar.css',
})
export class TitleBar {
  readonly work = input.required<string>();
  readonly crumb = input<string>('');
  readonly closed = output<void>();
  protected readonly copy = es.titleBar;
  protected readonly normCopy = es.norm;
  protected readonly norm = inject(NormStore);

  protected check(): void {
    void this.norm.check();
  }
}
