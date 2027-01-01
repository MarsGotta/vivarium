import { ChangeDetectionStrategy, Component, inject } from '@angular/core';
import { TemplatesStore } from '../../../state/roots/templates.store';
import { ConfirmDialog } from './confirm-dialog';
import { CopyDialog } from './copy-dialog';
import { NameDialog } from './name-dialog';
import { SwitchDialog } from './switch-dialog';

/** The windows of the templates, wherever she is. */
@Component({
  selector: 'vv-template-dialogs',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [ConfirmDialog, CopyDialog, NameDialog, SwitchDialog],
  template: `
    @if (store.dialog(); as dialog) {
      @switch (dialog.kind) {
        @case ('new') { <vv-template-name-dialog [dialog]="dialog" /> }
        @case ('rename') { <vv-template-name-dialog [dialog]="dialog" /> }
        @case ('copy') { <vv-template-copy [dialog]="dialog" /> }
        @case ('switch') { <vv-template-switch [rootId]="dialog.rootId" /> }
        @default { <vv-template-confirm [dialog]="dialog" /> }
      }
    }
  `,
})
export class TemplateDialogs {
  protected readonly store = inject(TemplatesStore);
}
