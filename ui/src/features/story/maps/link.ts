import { ChangeDetectionStrategy, Component, input, output } from '@angular/core';
import { ConnectDialog } from '../../roots';

/** The words of a new line of the Map, asked with the same dialog as a root's page: «Conectar dos raíces». */
@Component({
  selector: 'vv-map-link',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [ConnectDialog],
  template: `@if (ends(); as asked) {
    <vv-connect-dialog [from]="asked.from" [to]="asked.to" (connected)="connected.emit()" (closed)="closed.emit()" />
  }`,
})
export class MapLink {
  readonly ends = input<{ readonly from: string; readonly to: string } | null>(null);
  readonly connected = output<void>();
  readonly closed = output<void>();
}
