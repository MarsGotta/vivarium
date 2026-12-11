import { ChangeDetectionStrategy, Component, inject } from '@angular/core';
import { KiButton, KiDialog, KiTextarea } from '@kimen/angular';
import { es } from '../../copy/es';
import { DraftStore } from '../../state/draft.store';

@Component({
  selector: 'vv-draft-dialog',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiButton, KiDialog, KiTextarea],
  templateUrl: './draft-dialog.html',
  styleUrl: './draft-dialog.css',
})
export class DraftDialog {
  protected readonly drafts = inject(DraftStore);
  protected readonly copy = es.drafts;
  protected readonly direction = this.drafts.requestDialog()?.direction ?? '';
}
