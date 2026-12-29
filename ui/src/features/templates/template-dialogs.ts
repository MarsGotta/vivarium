import { ChangeDetectionStrategy, Component, inject } from '@angular/core';
import { Toast } from '../../shared/toast';
import { es } from '../../copy/es';
import { TemplatesStore } from '../../state/templates.store';
import { ConfirmDialog } from './confirm-dialog';
import { CopyDialog } from './copy-dialog';
import { NameDialog } from './name-dialog';
import { SwitchDialog } from './switch-dialog';

/** The windows of the templates and what they say afterwards, wherever she is. */
@Component({
  selector: 'vv-template-dialogs',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [ConfirmDialog, CopyDialog, NameDialog, SwitchDialog, Toast],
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
    <vv-toast [text]="store.notice()?.text ?? null" [icon]="store.notice()?.undo ? 'check' : null" [action]="store.notice()?.undo ? copy.undo : null" (acted)="store.undo()" />
  `,
})
export class TemplateDialogs {
  protected readonly store = inject(TemplatesStore);
  protected readonly copy = es.templates;
}
