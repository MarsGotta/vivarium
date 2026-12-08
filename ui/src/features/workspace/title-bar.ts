import { ChangeDetectionStrategy, Component, input, output } from '@angular/core';
import { es } from '../../copy/es';

/** The title bar: the system's window controls, then the work and where the author is in it. */
@Component({
  selector: 'vv-title-bar',
  changeDetection: ChangeDetectionStrategy.OnPush,
  templateUrl: './title-bar.html',
  styleUrl: './title-bar.css',
})
export class TitleBar {
  readonly work = input.required<string>();
  readonly crumb = input<string>('');
  readonly closed = output<void>();
  protected readonly copy = es.titleBar;
}
