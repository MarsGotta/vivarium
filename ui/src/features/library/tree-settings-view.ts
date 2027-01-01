import { ChangeDetectionStrategy, Component, inject } from '@angular/core';
import { CentreStore } from '../../state/shell/centre.store';
import { TreeSettings } from './tree-settings/tree-settings';

/**
 * «Ajustes del árbol» in the centre. Its code is no part of the start: it is read once the app is idle. The page is made the
 * first time it is opened and stays after, hidden while it is closed, with what was typed in it.
 */
@Component({
  selector: 'vv-tree-settings-view',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [TreeSettings],
  template: `
    @defer (when centre.view() === 'tree-settings'; prefetch on idle) {
      <vv-tree-settings [hidden]="centre.view() !== 'tree-settings'" />
    }
  `,
  styles: ':host { display: contents; }',
})
export class TreeSettingsView {
  protected readonly centre = inject(CentreStore);
}
