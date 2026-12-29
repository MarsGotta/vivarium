import { ChangeDetectionStrategy, Component, input, output } from '@angular/core';
import { WorkCanon } from '../canon';
import { WorkKnowledge } from '../knowledge';

/** The two views of Raíces that need nothing from the writing: Canon and Quién sabe qué. At most one is open. */
@Component({
  selector: 'vv-roots-views',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [WorkCanon, WorkKnowledge],
  template: `
    @if (canon()) {
      <vv-canon [workId]="workId()" (openRoot)="openRoot.emit($event)" (openPart)="openPart.emit($event)" />
    } @else if (knowledge()) {
      <vv-who-knows [workId]="workId()" />
    }
  `,
  // Each view takes the whole centre and never more: its own content gives way inside it.
  styles: ':host { display: contents; } vv-canon, vv-who-knows { flex: 1 1 0; min-width: 0; }',
})
export class RootsViews {
  readonly workId = input.required<string>();
  readonly canon = input(false);
  readonly knowledge = input(false);
  readonly openRoot = output<string>();
  readonly openPart = output<string>();
}
